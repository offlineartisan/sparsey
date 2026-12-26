use crate::entity::Entity;
use crate::query::Query;
use rayon::iter::plumbing::UnindexedConsumer;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

/// Sparse parallel iterator over all items that match a query.
#[must_use]
pub struct SparseParIter<'a, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    entities: &'a [Entity],
    get_driver: usize,
    include_driver: usize,
    exclude_sparse: E::Sparse<'a>,
    include_sparse: I::Sparse<'a>,
    get_sparse: G::Sparse<'a>,
    get_data: G::Data<'a>,
}

impl<'a, G, I, E> SparseParIter<'a, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    pub(crate) fn new(
        entities: &'a [Entity],
        get_driver: usize,
        include_driver: usize,
        exclude_sparse: E::Sparse<'a>,
        include_sparse: I::Sparse<'a>,
        get_sparse: G::Sparse<'a>,
        get_data: G::Data<'a>,
    ) -> Self {
        Self {
            entities,
            get_driver,
            include_driver,
            exclude_sparse,
            include_sparse,
            get_sparse,
            get_data,
        }
    }

    #[inline]
    #[must_use]
    unsafe fn get(&self, dense_index: usize, entity: Entity) -> Option<G::Item<'a>> {
        let sparse = entity.sparse();

        if !E::contains_none_raw(self.exclude_sparse, sparse) {
            return None;
        }

        if !I::contains_all_raw_skip(self.include_sparse, sparse, self.include_driver) {
            return None;
        }

        unsafe {
            G::get_sparse_raw_with_driver(
                self.get_sparse,
                self.get_data,
                dense_index,
                entity,
                self.get_driver,
            )
        }
    }
}

unsafe impl<G, I, E> Send for SparseParIter<'_, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    // Empty
}

unsafe impl<G, I, E> Sync for SparseParIter<'_, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    // Empty
}

impl<'a, G, I, E> ParallelIterator for SparseParIter<'a, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    type Item = G::Item<'a>;

    fn drive_unindexed<C>(self, consumer: C) -> C::Result
    where
        C: UnindexedConsumer<Self::Item>,
    {
        self.entities
            .par_iter()
            .enumerate()
            .filter_map(|(dense_index, &entity)| unsafe { self.get(dense_index, entity) })
            .drive_unindexed(consumer)
    }
}

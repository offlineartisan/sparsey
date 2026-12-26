use crate::entity::Entity;
use crate::query::Query;
use core::iter::FusedIterator;

/// Sparse iterator over all items that match a query.
#[must_use]
pub struct SparseIter<'a, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    entities: &'a [Entity],
    index: usize,
    get_driver: usize,
    include_driver: usize,
    exclude_sparse: E::Sparse<'a>,
    include_sparse: I::Sparse<'a>,
    get_sparse: G::Sparse<'a>,
    get_data: G::Data<'a>,
}

impl<'a, G, I, E> SparseIter<'a, G, I, E>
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
            index: 0,
            get_driver,
            include_driver,
            exclude_sparse,
            include_sparse,
            get_sparse,
            get_data,
        }
    }
}

impl<'a, G, I, E> Iterator for SparseIter<'a, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    type Item = G::Item<'a>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.entities.len() {
            let dense_index = self.index;
            self.index = dense_index + 1;

            let entity = unsafe { *self.entities.get_unchecked(dense_index) };
            let sparse = entity.sparse();

            if !E::contains_none_raw(self.exclude_sparse, sparse) {
                continue;
            }

            if !I::contains_all_raw_skip(self.include_sparse, sparse, self.include_driver) {
                continue;
            }

            unsafe {
                if let Some(item) = G::get_sparse_raw_with_driver(
                    self.get_sparse,
                    self.get_data,
                    dense_index,
                    entity,
                    self.get_driver,
                ) {
                    return Some(item);
                }
            }
        }

        None
    }

    #[inline]
    fn fold<B, F>(self, mut init: B, mut f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        for dense_index in self.index..self.entities.len() {
            let entity = unsafe { *self.entities.get_unchecked(dense_index) };
            let sparse = entity.sparse();

            if !E::contains_none_raw(self.exclude_sparse, sparse) {
                continue;
            }

            if !I::contains_all_raw_skip(self.include_sparse, sparse, self.include_driver) {
                continue;
            }

            unsafe {
                if let Some(item) = G::get_sparse_raw_with_driver(
                    self.get_sparse,
                    self.get_data,
                    dense_index,
                    entity,
                    self.get_driver,
                ) {
                    init = f(init, item);
                }
            }
        }

        init
    }
}

impl<G, I, E> FusedIterator for SparseIter<'_, G, I, E>
where
    G: Query,
    I: Query,
    E: Query,
{
    // Empty
}

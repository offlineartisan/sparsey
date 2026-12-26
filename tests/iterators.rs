mod common;

use common::*;
use sparsey::World;
use sparsey::entity::Entity;
use sparsey::query::Query;
use std::collections::HashSet;
use std::iter::FromIterator;

#[test]
fn test_sparse() {
    let mut world = World::builder()
        .register::<A>()
        .register::<B>()
        .register::<C>()
        .register::<D>()
        .build();

    let e0 = world.create((A(0), B(0)));
    let e1 = world.create((A(1), B(1), C(1)));
    let e2 = world.create((A(2), B(2), C(2), D(2)));

    let world = &mut world;
    test_iter::<(&A, &B), ()>(world, false, &[e0, e1, e2]);
    test_iter::<(&A, &B, &C), ()>(world, false, &[e1, e2]);
    test_iter::<(&A, &B, &C, &D), ()>(world, false, &[e2]);
    test_iter::<(&A, &B), &C>(world, false, &[e0]);
    test_iter::<(&A, &B, &C), &D>(world, false, &[e1]);
}

#[test]
fn test_sparse_driver_values_after_deletions() {
    let mut world = World::builder()
        .register::<A>()
        .register::<B>()
        .register::<C>()
        .register::<D>()
        .build();

    let mut entities = Vec::new();
    for i in 0..64 {
        let e = world.create((A(i), B(i * 10)));
        if i % 2 == 0 {
            world.insert(e, (C(i * 100),));
        }
        if i % 3 == 0 {
            world.insert(e, (D(i * 1000),));
        }
        entities.push(e);
    }

    // Delete every 5th entity to force swap-remove and non-identity sparse/dense mapping.
    for (i, &e) in entities.iter().enumerate() {
        if i % 5 == 0 {
            world.destroy(e);
        }
    }

    // 1-component query driven by A with exclude filter on D: verify exact values via next() and fold().
    {
        let mut q = world.query_all::<(Entity, &A)>().exclude::<&D>();
        let mut it = q.iter();
        let first = it.next().unwrap();
        assert_ne!(first.1.0 % 3, 0);
        let mut seen = HashSet::from([first.0]);
        it.for_each(|(e, a)| {
            assert_ne!(a.0 % 3, 0);
            assert_ne!(a.0 % 5, 0);
            assert!(seen.insert(e));
        });
        assert_eq!(seen.len(), 34);
    }

    // 2-component query where C is shorter than A (second tuple slot is driver).
    {
        let mut q = world.query_all::<(&mut A, &C)>();
        let mut count = 0usize;
        q.for_each(|(a, c)| {
            assert_eq!(c.0, a.0 * 100);
            count += 1;
        });
        assert_eq!(count, 25);
    }

    // Query where include<&D> is shorter than &A (include drives iteration).
    {
        let mut q = world.query_all::<&A>().include::<&D>();
        let mut d_count = 0usize;
        q.for_each(|a| {
            assert_eq!(a.0 % 3, 0);
            assert_ne!(a.0 % 5, 0);
            d_count += 1;
        });
        assert_eq!(d_count, 17);
    }
}

#[test]
fn test_dense() {
    let mut world = World::builder()
        .add_group::<(A, B)>()
        .add_group::<(A, B, C)>()
        .add_group::<(A, B, C, D)>()
        .build();

    let e0 = world.create((A(0), B(0)));
    let e1 = world.create((A(1), B(1), C(1)));
    let e2 = world.create((A(2), B(2), C(2), D(2)));

    let world = &mut world;
    test_iter::<(&A, &B), ()>(world, true, &[e0, e1, e2]);
    test_iter::<(&A, &B, &C), ()>(world, true, &[e1, e2]);
    test_iter::<(&A, &B, &C, &D), ()>(world, true, &[e2]);
    test_iter::<(&A, &B), &C>(world, true, &[e0]);
    test_iter::<(&A, &B, &C), &D>(world, true, &[e1]);
}

#[track_caller]
fn test_iter<I, E>(world: &World, is_dense: bool, expected_entities: &[Entity])
where
    I: Query,
    E: Query,
{
    let mut query = world.query_all::<Entity>().include::<I>().exclude::<E>();

    let iter = query.iter();
    assert_eq!(iter.is_dense(), is_dense);

    let entities = iter.collect::<HashSet<_>>();
    assert_eq!(
        entities,
        HashSet::from_iter(expected_entities.iter().copied()),
    );
}

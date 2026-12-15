// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::matrix::Matrix;
use crate::num::conversion::traits::ExactFrom;
use alloc::vec::Vec;

// The classes of equal columns of any matrix, numbered in order of first appearance, and their
// number, by comparing each column with all the earlier ones.
pub fn column_partition_naive<M: Matrix>(a: &M) -> (Vec<u64>, u64) {
    let mut labels: Vec<u64> = Vec::new();
    let mut count = 0;
    for j in 0..a.width() {
        let label = (0..j).find(|&k| a.equal_columns(k, j)).map_or_else(
            || {
                count += 1;
                count - 1
            },
            |k| labels[usize::exact_from(k)],
        );
        labels.push(label);
    }
    (labels, count)
}

// Checks the partition of `a` against the naive algorithm, its definition, and the checked form,
// and returns it.
pub fn verify_column_partition<M: Matrix>(a: &M) -> (Vec<u64>, u64)
where
    M::Element: Ord,
{
    let (labels, count) = a.column_partition();
    assert_eq!((labels.clone(), count), column_partition_naive(a));
    assert_eq!(u64::exact_from(labels.len()), a.width());
    // Two columns are in the same class exactly when they are equal.
    for i in 0..a.width() {
        for j in 0..a.width() {
            assert_eq!(
                labels[usize::exact_from(i)] == labels[usize::exact_from(j)],
                a.equal_columns(i, j)
            );
        }
    }
    // The classes are numbered in order of first appearance.
    let mut next = 0;
    for &l in &labels {
        assert!(l <= next);
        if l == next {
            next += 1;
        }
    }
    assert_eq!(next, count);
    // The checked form agrees, and fails exactly when the limit is too small.
    assert_eq!(
        a.checked_column_partition(count),
        Some((labels.clone(), count))
    );
    assert_eq!(
        a.checked_column_partition(u64::MAX),
        Some((labels.clone(), count))
    );
    if count > 0 {
        assert_eq!(a.checked_column_partition(count - 1), None);
    }
    (labels, count)
}

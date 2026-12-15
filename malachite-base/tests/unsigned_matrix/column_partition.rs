// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::test_util::generators::unsigned_matrix_gen;
use malachite_base::test_util::unsigned_matrix::column_partition::*;
use malachite_base::unsigned_matrix::UnsignedMatrix;

#[test]
fn test_column_partition() {
    fn test<T: PrimitiveUnsigned>(s: &str, labels: &[u64], count: u64) {
        let a = UnsignedMatrix::<T>::from_str(s).unwrap();
        assert_eq!(verify_column_partition(&a), (labels.to_vec(), count));
    }
    // - no columns
    test::<u8>("[]_{0,0}", &[], 0);
    test::<u8>("[]_{3,0}", &[], 0);
    // - no rows: all columns equal
    test::<u8>("[]_{0,4}", &[0, 0, 0, 0], 1);
    test::<u8>("[5]", &[0], 1);
    test::<u8>("[1, 2, 3]", &[0, 1, 2], 3);
    test::<u8>("[7, 7, 7]", &[0, 0, 0], 1);
    // - classes numbered by first appearance, not by value
    test::<u8>("[3, 1, 3, 2, 1]", &[0, 1, 0, 2, 1], 3);
    test::<u64>("[1, 2, 1, 3, 2; 4, 5, 4, 6, 5]", &[0, 1, 0, 2, 1], 3);
    // - columns that agree in their first row only
    test::<u64>("[1, 1, 1; 2, 3, 2]", &[0, 1, 0], 2);
    test::<u64>(
        "[18446744073709551615, 0, 18446744073709551615; 0, 0, 0]",
        &[0, 1, 0],
        2,
    );
}

#[test]
fn column_partition_properties() {
    unsigned_matrix_gen().test_properties(|a| {
        let (labels, count) = verify_column_partition(&a);
        // Doubling the matrix side by side doubles the labels and keeps the count.
        let b = a.concat_horizontal(&a);
        let (b_labels, b_count) = b.column_partition();
        assert_eq!(b_count, count);
        assert_eq!(b_labels, [labels.clone(), labels.clone()].concat());
        // The transpose's partition is the partition of the rows.
        let t = a.transpose();
        let t_labels = verify_column_partition(&t).0;
        for i in 0..a.height() {
            for j in 0..a.height() {
                assert_eq!(
                    t_labels[usize::exact_from(i)] == t_labels[usize::exact_from(j)],
                    a.equal_rows(i, j)
                );
            }
        }
    });
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::test_util::unsigned_matrix::column_partition::*;
use malachite_q::rational_matrix::RationalMatrix;
use malachite_q::test_util::generators::rational_matrix_gen;

#[test]
fn test_column_partition() {
    let test = |s, labels: &[u64], count| {
        let a = RationalMatrix::from_str(s).unwrap();
        assert_eq!(verify_column_partition(&a), (labels.to_vec(), count));
    };
    test("[]_{0,0}", &[], 0);
    test("[]_{0,2}", &[0, 0], 1);
    test("[1/2, 2, 1/2; 3, 4/3, 3]", &[0, 1, 0], 2);
}

#[test]
fn column_partition_properties() {
    rational_matrix_gen().test_properties(|a| {
        let (labels, count) = verify_column_partition(&a);
        let b = a.concat_horizontal(&a);
        assert_eq!(
            b.column_partition(),
            ([labels.clone(), labels].concat(), count)
        );
    });
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::test_util::generators::integer_matrix_pair_gen;
use std::str::FromStr;

#[test]
fn test_clone_and_clone_from() {
    let test = |u, v| {
        let x = IntegerMatrix::from_str(v).unwrap().clone();
        assert_eq!(x.to_string(), v);
        assert!(x.is_valid());

        let mut x = IntegerMatrix::from_str(u).unwrap();
        x.clone_from(&IntegerMatrix::from_str(v).unwrap());
        assert_eq!(x.to_string(), v);
        assert!(x.is_valid());
    };
    // - heap-allocated values into small ones, and small values into heap-allocated ones
    test(
        "[1000000000000000000000000, -1; 2, 3]",
        "[1, -2, 3; 4, 5, -6]",
    );
    test(
        "[1, -2, 3; 4, 5, -6]",
        "[1000000000000000000000000, -1; 2, 3]",
    );
    test("[1, -2, 3; 4, 5, -6]", "[1, -2, 3; 4, 5, -6]");
}

#[test]
fn clone_and_clone_from_properties() {
    integer_matrix_pair_gen().test_properties(|(x, y)| {
        let mut mut_x = x.clone();
        assert_eq!(mut_x, x);
        mut_x.clone_from(&y);
        assert!(mut_x.is_valid());
        assert_eq!(mut_x, y);
    });
}

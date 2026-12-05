// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_q::rational_polynomial::RationalPolynomial;
use malachite_q::test_util::generators::rational_polynomial_pair_gen;
use std::str::FromStr;

#[test]
fn test_clone_and_clone_from() {
    let test = |u, v| {
        let x = RationalPolynomial::from_str(v).unwrap().clone();
        assert_eq!(x.to_string(), v);
        assert!(x.is_valid());

        let mut x = RationalPolynomial::from_str(u).unwrap();
        x.clone_from(&RationalPolynomial::from_str(v).unwrap());
        assert_eq!(x.to_string(), v);
        assert!(x.is_valid());
    };
    // - heap-allocated values into small ones, and small values into heap-allocated ones
    test("1/3*x+1000000000000000000000000", "1/2*x^2+1/3*x+1/4");
    test("1/2*x^2+1/3*x+1/4", "1/3*x+1000000000000000000000000");
    test("1/2*x^2+1/3*x+1/4", "1/2*x^2+1/3*x+1/4");
}

#[test]
fn clone_and_clone_from_properties() {
    rational_polynomial_pair_gen().test_properties(|(x, y)| {
        let mut mut_x = x.clone();
        assert_eq!(mut_x, x);
        mut_x.clone_from(&y);
        assert!(mut_x.is_valid());
        assert_eq!(mut_x, y);
    });
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::natural_matrix::NaturalMatrix;
use malachite_nz::test_util::generators::natural_matrix_gen_var_1;
use std::panic::catch_unwind;

#[test]
fn test_minimal_polynomial() {
    let test = |s, out| {
        let a = NaturalMatrix::from_str(s).unwrap();
        let p = a.clone().minimal_polynomial();
        assert!(p.is_valid());
        assert_eq!((&a).minimal_polynomial(), p);
        assert_eq!(p.to_string(), out);
    };
    test("[]_{0,0}", "1");
    test("[5]", "x-5");
    test("[0, 0; 0, 0]", "x");
    test("[3, 0; 0, 3]", "x-3");
    test("[2, 1; 0, 2]", "x^2-4*x+4");
    test("[0, 1, 0; 0, 0, 1; 1, 0, 0]", "x^3-1");
    test(
        "[1, 2, 0, 0; 3, 4, 0, 0; 0, 0, 1, 2; 0, 0, 3, 4]",
        "x^2-5*x-2",
    );
}

#[test]
fn minimal_polynomial_fail() {
    let a = NaturalMatrix::from_str("[1, 2]").unwrap();
    assert_panic!(a.minimal_polynomial());
    let a = NaturalMatrix::from_str("[1, 2]").unwrap();
    assert_panic!((&a).minimal_polynomial());
}

#[test]
fn minimal_polynomial_properties() {
    natural_matrix_gen_var_1().test_properties(|a| {
        let p = (&a).minimal_polynomial();
        assert!(p.is_valid());
        assert_eq!(a.clone().minimal_polynomial(), p);
        assert_eq!(IntegerMatrix::from(a).minimal_polynomial(), p);
    });
}

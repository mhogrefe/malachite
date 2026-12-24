// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::generators::complex_big_exponent_float_rational_pair_gen;
use malachite_q::Rational;
use std::cmp::Ordering::*;

#[test]
fn test_eq_abs_rational() {
    let test = |s, t, out: bool| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = Rational::from_str(t).unwrap();
        assert_eq!(x.eq_abs(&y), out);
        assert_eq!(x.ne_abs(&y), !out);
        assert_eq!(y.eq_abs(&x), out);
        assert_eq!(y.ne_abs(&x), !out);
    };
    test("0.0", "0", true);
    test("0.0", "5", false);
    test("3.0+4.0i", "5", true);
    test("-4.0+3.0i", "5", true);
    test("3.0-4.0i", "6", false);
    test("3.0+4.0i", "4", false);
    test("5.0", "5", true);
    test("-5.0i", "5", true);
    test("4.0+4.0i", "5", false);
    test("3.0+3.0i", "4", false);
    test("2.0+2.0i", "3", false);
    test("Infinity", "5", false);
    test("NaN-Infinity*i", "5", false);
    test("NaN", "5", false);
    test("1.0+NaN*i", "0", false);
    test("3.0+4.0i", "-5", true);
    test("3.0+4.0i", "-6", false);
    test("3.0+4.0i", "-4", false);
    test("0.75+1.0i", "5/4", true);
    test("0.75-1.0i", "-5/4", true);
    test("1.0+1.0i", "7/5", false);
    test("1.0+1.0i", "10/7", false);
    test("0.5", "1/3", false);
}

#[test]
fn eq_abs_rational_properties() {
    complex_big_exponent_float_rational_pair_gen().test_properties(|(x, y)| {
        let eq = x.eq_abs(&y);
        assert_eq!(y.eq_abs(&x), eq);
        assert_eq!(x.ne_abs(&y), !eq);
        assert_eq!(x.partial_cmp_abs(&y) == Some(Equal), eq);
    });
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::comparison::traits::{EqAbs, OrdAbs, PartialOrdAbs};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use malachite_float::test_util::generators::complex_big_exponent_float_pair_gen;
use std::cmp::Ordering::*;

#[test]
fn test_eq_abs() {
    let test = |s, t, out: bool| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        assert_eq!(x.eq_abs(&y), out);
        assert_eq!(x.ne_abs(&y), !out);
        assert_eq!(y.eq_abs(&x), out);
    };
    test("0.0", "0.0", true);
    test("0.0", "5.0", false);
    test("3.0+4.0i", "5.0", true);
    test("-4.0+3.0i", "5.0", true);
    test("3.0-4.0i", "6.0", false);
    test("3.0+4.0i", "4.0", false);
    test("5.0", "5.0", true);
    test("-5.0i", "5.0", true);
    test("4.0+4.0i", "5.0", false);
    test("3.0+3.0i", "4.0", false);
    test("2.0+2.0i", "3.0", false);
    test("Infinity", "5.0", false);
    test("NaN-Infinity*i", "5.0", false);
    test("NaN", "5.0", false);
    test("1.0+NaN*i", "0.0", false);
    test("3.0+4.0i", "-5.0", true);
    test("3.0+4.0i", "-6.0", false);
    test("3.0+4.0i", "-4.0", false);
    test("1.0+8.0i", "4.0+7.0i", true);
    test("1.0+8.0i", "4.0-7.0i", true);
    test("1.0+8.0i", "5.0+6.0i", false);
    test("1.0+8.0i", "6.0+6.0i", false);
    test("2.0+3.0i", "-3.0+2.0i", true);
    test("2.0+3.0i", "3.0+4.0i", false);
    test("2.0+3.0i", "2.0+4.0i", false);
    test("Infinity", "-Infinity+NaN*i", true);
    test("Infinity", "NaN+1.0i", false);
    test("NaN", "NaN", false);
    test("0.0", "NaN", false);
    test("3.0+4.0i", "NaN+Infinity*i", false);
}

#[test]
fn eq_abs_properties() {
    complex_big_exponent_float_pair_gen().test_properties(|(x, y)| {
        assert_eq!(x.eq_abs(&y), x.partial_cmp_abs(&y) == Some(Equal));
        let (cx, cy) = (
            ComparableComplexBigExponentFloatRef(&x),
            ComparableComplexBigExponentFloatRef(&y),
        );
        assert_eq!(cx.eq_abs(&cy), cx.cmp_abs(&cy) == Equal);
        assert_eq!(
            ComparableComplexBigExponentFloat(x.clone())
                .eq_abs(&ComparableComplexBigExponentFloat(y.clone())),
            cx.eq_abs(&cy)
        );
        assert!(cx.eq_abs(&cx));
    });
}

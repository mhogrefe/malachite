// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::comparison::traits::EqAbs;
use malachite_float::test_util::generators::complex_big_exponent_float_primitive_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_eq_abs_f32() {
    let test = |s, y: f32, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.eq_abs(&y), out);
        assert_eq!(y.eq_abs(&x), out);
    };
    test("0.0", 0.0, true);
    test("0.0", 5.0, false);
    test("3.0+4.0i", 5.0, true);
    test("-4.0+3.0i", 5.0, true);
    test("3.0-4.0i", 6.0, false);
    test("3.0+4.0i", 4.0, false);
    test("5.0", 5.0, true);
    test("-5.0i", 5.0, true);
    test("4.0+4.0i", 5.0, false);
    test("3.0+3.0i", 4.0, false);
    test("2.0+2.0i", 3.0, false);
    test("Infinity", 5.0, false);
    test("NaN-Infinity*i", 5.0, false);
    test("NaN", 5.0, false);
    test("1.0+NaN*i", 0.0, false);
    test("3.0+4.0i", -5.0, true);
    test("3.0+4.0i", -6.0, false);
    test("3.0+4.0i", -4.0, false);
    test("0.75+1.0i", 1.25, true);
    test("3.0+4.0i", f32::NAN, false);
    test("3.0+4.0i", f32::NEG_INFINITY, false);
    test("Infinity", f32::NEG_INFINITY, true);
    test("NaN+Infinity*i", f32::INFINITY, true);
    test("Infinity", f32::NAN, false);
    test("NaN", f32::INFINITY, false);
}

#[test]
fn test_eq_abs_f64() {
    let test = |s, y: f64, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.eq_abs(&y), out);
        assert_eq!(y.eq_abs(&x), out);
    };
    test("0.0", 0.0, true);
    test("0.0", 5.0, false);
    test("3.0+4.0i", 5.0, true);
    test("-4.0+3.0i", 5.0, true);
    test("3.0-4.0i", 6.0, false);
    test("3.0+4.0i", 4.0, false);
    test("5.0", 5.0, true);
    test("-5.0i", 5.0, true);
    test("4.0+4.0i", 5.0, false);
    test("3.0+3.0i", 4.0, false);
    test("2.0+2.0i", 3.0, false);
    test("Infinity", 5.0, false);
    test("NaN-Infinity*i", 5.0, false);
    test("NaN", 5.0, false);
    test("1.0+NaN*i", 0.0, false);
    test("3.0+4.0i", -5.0, true);
    test("3.0+4.0i", -6.0, false);
    test("3.0+4.0i", -4.0, false);
    test("0.75+1.0i", 1.25, true);
    test("3.0+4.0i", f64::NAN, false);
    test("3.0+4.0i", f64::NEG_INFINITY, false);
    test("Infinity", f64::NEG_INFINITY, true);
    test("NaN+Infinity*i", f64::INFINITY, true);
    test("Infinity", f64::NAN, false);
    test("NaN", f64::INFINITY, false);
}

fn eq_abs_primitive_float_helper<T: EqAbs<ComplexBigExponentFloat> + PrimitiveFloat>()
where
    ComplexBigExponentFloat: EqAbs<T> + EqAbs<BigExponentFloat>,
    BigExponentFloat: From<T>,
{
    complex_big_exponent_float_primitive_float_pair_gen::<T>().test_properties(|(x, y)| {
        let eq = x.eq_abs(&y);
        assert_eq!(y.eq_abs(&x), eq);
        assert_eq!(x.eq_abs(&BigExponentFloat::from(y)), eq);
    });
}

#[test]
fn eq_abs_primitive_float_properties() {
    apply_fn_to_primitive_floats!(eq_abs_primitive_float_helper);
}

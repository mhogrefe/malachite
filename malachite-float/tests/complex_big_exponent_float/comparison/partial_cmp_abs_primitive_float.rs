// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_float::test_util::generators::complex_big_exponent_float_primitive_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::*;

#[test]
fn test_partial_cmp_abs_f32() {
    let test = |s, y: f32, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.partial_cmp_abs(&y), out);
        assert_eq!(y.partial_cmp_abs(&x), out.map(std::cmp::Ordering::reverse));
    };
    test("0.0", 0.0, Some(Equal));
    test("0.0", 5.0, Some(Less));
    test("3.0+4.0i", 5.0, Some(Equal));
    test("-4.0+3.0i", 5.0, Some(Equal));
    test("3.0-4.0i", 6.0, Some(Less));
    test("3.0+4.0i", 4.0, Some(Greater));
    test("5.0", 5.0, Some(Equal));
    test("-5.0i", 5.0, Some(Equal));
    test("4.0+4.0i", 5.0, Some(Greater));
    test("3.0+3.0i", 4.0, Some(Greater));
    test("2.0+2.0i", 3.0, Some(Less));
    test("Infinity", 5.0, Some(Greater));
    test("NaN-Infinity*i", 5.0, Some(Greater));
    test("NaN", 5.0, None);
    test("1.0+NaN*i", 0.0, None);
    test("3.0+4.0i", -5.0, Some(Equal));
    test("3.0+4.0i", -6.0, Some(Less));
    test("3.0+4.0i", -4.0, Some(Greater));
    test("0.75+1.0i", 1.25, Some(Equal));
    test("3.0+4.0i", f32::NAN, None);
    test("3.0+4.0i", f32::NEG_INFINITY, Some(Less));
    test("Infinity", f32::NEG_INFINITY, Some(Equal));
    test("NaN+Infinity*i", f32::INFINITY, Some(Equal));
    test("Infinity", f32::NAN, None);
    test("NaN", f32::INFINITY, None);
}

#[test]
fn test_partial_cmp_abs_f64() {
    let test = |s, y: f64, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.partial_cmp_abs(&y), out);
        assert_eq!(y.partial_cmp_abs(&x), out.map(std::cmp::Ordering::reverse));
    };
    test("0.0", 0.0, Some(Equal));
    test("0.0", 5.0, Some(Less));
    test("3.0+4.0i", 5.0, Some(Equal));
    test("-4.0+3.0i", 5.0, Some(Equal));
    test("3.0-4.0i", 6.0, Some(Less));
    test("3.0+4.0i", 4.0, Some(Greater));
    test("5.0", 5.0, Some(Equal));
    test("-5.0i", 5.0, Some(Equal));
    test("4.0+4.0i", 5.0, Some(Greater));
    test("3.0+3.0i", 4.0, Some(Greater));
    test("2.0+2.0i", 3.0, Some(Less));
    test("Infinity", 5.0, Some(Greater));
    test("NaN-Infinity*i", 5.0, Some(Greater));
    test("NaN", 5.0, None);
    test("1.0+NaN*i", 0.0, None);
    test("3.0+4.0i", -5.0, Some(Equal));
    test("3.0+4.0i", -6.0, Some(Less));
    test("3.0+4.0i", -4.0, Some(Greater));
    test("0.75+1.0i", 1.25, Some(Equal));
    test("3.0+4.0i", f64::NAN, None);
    test("3.0+4.0i", f64::NEG_INFINITY, Some(Less));
    test("Infinity", f64::NEG_INFINITY, Some(Equal));
    test("NaN+Infinity*i", f64::INFINITY, Some(Equal));
    test("Infinity", f64::NAN, None);
    test("NaN", f64::INFINITY, None);
}

fn partial_cmp_abs_primitive_float_helper<
    T: PartialOrdAbs<ComplexBigExponentFloat> + PrimitiveFloat,
>()
where
    ComplexBigExponentFloat: PartialOrdAbs<T> + PartialOrdAbs<BigExponentFloat>,
    BigExponentFloat: From<T>,
{
    complex_big_exponent_float_primitive_float_pair_gen::<T>().test_properties(|(x, y)| {
        let ord = x.partial_cmp_abs(&y);
        assert_eq!(y.partial_cmp_abs(&x), ord.map(std::cmp::Ordering::reverse));
        assert_eq!(x.partial_cmp_abs(&BigExponentFloat::from(y)), ord);
    });
}

#[test]
fn partial_cmp_abs_primitive_float_properties() {
    apply_fn_to_primitive_floats!(partial_cmp_abs_primitive_float_helper);
}

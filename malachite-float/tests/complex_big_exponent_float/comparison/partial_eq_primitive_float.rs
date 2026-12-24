// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Zero};
use malachite_float::test_util::generators::big_exponent_float_primitive_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_partial_eq_f32() {
    let test = |s, y: f32, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", 0.0, true);
    test("-0.0-0.0i", 0.0, true);
    test("0.0", -0.0, true);
    test("0.5", 0.5, true);
    test("-0.5", 0.5, false);
    test("0.5+0.5i", 0.5, false);
    test("0.5i", 0.5, false);
    test("Infinity", f32::INFINITY, true);
    test("-Infinity", f32::INFINITY, false);
    test("-Infinity-0.0i", f32::NEGATIVE_INFINITY, true);
    test("Infinity+NaN*i", f32::INFINITY, false);
    test("NaN", f32::NAN, false);
    test("NaN", 0.0, false);
}

#[test]
fn test_partial_eq_f64() {
    let test = |s, y: f64, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", 0.0, true);
    test("-0.0-0.0i", 0.0, true);
    test("0.0", -0.0, true);
    test("0.5", 0.5, true);
    test("-0.5", 0.5, false);
    test("0.5+0.5i", 0.5, false);
    test("0.5i", 0.5, false);
    test("Infinity", f64::INFINITY, true);
    test("-Infinity", f64::INFINITY, false);
    test("-Infinity-0.0i", f64::NEGATIVE_INFINITY, true);
    test("Infinity+NaN*i", f64::INFINITY, false);
    test("NaN", f64::NAN, false);
    test("NaN", 0.0, false);
}

fn partial_eq_primitive_float_properties_helper<
    T: PartialEq<ComplexBigExponentFloat> + PrimitiveFloat,
>()
where
    ComplexBigExponentFloat: PartialEq<T>,
    BigExponentFloat: PartialEq<T>,
{
    big_exponent_float_primitive_float_pair_gen::<T>().test_properties(|(x, y)| {
        let eq = x == y;
        let z = ComplexBigExponentFloat {
            real: x.clone(),
            imaginary: BigExponentFloat::ZERO,
        };
        assert_eq!(z == y, eq);
        assert_eq!(y == z, eq);
        // - a value that is not real is never equal
        for imaginary in [BigExponentFloat::ONE, BigExponentFloat::NAN, BigExponentFloat::INFINITY]
        {
            let z = ComplexBigExponentFloat {
                real: x.clone(),
                imaginary,
            };
            assert!(z != y);
            assert!(y != z);
        }
    });
}

#[test]
fn partial_eq_primitive_float_properties() {
    apply_fn_to_primitive_floats!(partial_eq_primitive_float_properties_helper);
}

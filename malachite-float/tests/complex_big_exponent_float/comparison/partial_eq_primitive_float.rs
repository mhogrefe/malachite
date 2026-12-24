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

fn complex(real: &str, imaginary: &str) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat {
        real: BigExponentFloat::from_str(real).unwrap(),
        imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
    }
}

#[test]
fn test_partial_eq_f32() {
    let test = |real, imaginary, y: f32, out| {
        let x = complex(real, imaginary);
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", 0.0, true);
    test("-0.0", "-0.0", 0.0, true);
    test("0.0", "0.0", -0.0, true);
    test("0.5", "0.0", 0.5, true);
    test("-0.5", "0.0", 0.5, false);
    test("0.5", "0.5", 0.5, false);
    test("0.0", "0.5", 0.5, false);
    test("Infinity", "0.0", f32::INFINITY, true);
    test("-Infinity", "0.0", f32::INFINITY, false);
    test("-Infinity", "-0.0", f32::NEGATIVE_INFINITY, true);
    test("Infinity", "NaN", f32::INFINITY, false);
    test("NaN", "0.0", f32::NAN, false);
    test("NaN", "0.0", 0.0, false);
}

#[test]
fn test_partial_eq_f64() {
    let test = |real, imaginary, y: f64, out| {
        let x = complex(real, imaginary);
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", 0.0, true);
    test("-0.0", "-0.0", 0.0, true);
    test("0.0", "0.0", -0.0, true);
    test("0.5", "0.0", 0.5, true);
    test("-0.5", "0.0", 0.5, false);
    test("0.5", "0.5", 0.5, false);
    test("0.0", "0.5", 0.5, false);
    test("Infinity", "0.0", f64::INFINITY, true);
    test("-Infinity", "0.0", f64::INFINITY, false);
    test("-Infinity", "-0.0", f64::NEGATIVE_INFINITY, true);
    test("Infinity", "NaN", f64::INFINITY, false);
    test("NaN", "0.0", f64::NAN, false);
    test("NaN", "0.0", 0.0, false);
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

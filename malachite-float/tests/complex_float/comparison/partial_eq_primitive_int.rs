// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::{Infinity, NaN, One, Zero};
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_float::test_util::generators::{float_signed_pair_gen, float_unsigned_pair_gen};
use malachite_float::{ComplexFloat, Float};

fn complex(real: &str, imaginary: &str) -> ComplexFloat {
    ComplexFloat {
        real: Float::from_str(real).unwrap(),
        imaginary: Float::from_str(imaginary).unwrap(),
    }
}

#[test]
fn test_partial_eq_u32() {
    let test = |real, imaginary, y: u32, out| {
        let x = complex(real, imaginary);
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", 0, true);
    test("-0.0", "-0.0", 0, true);
    test("123.0", "0.0", 123, true);
    test("-123.0", "0.0", 123, false);
    test("123.0", "1.0", 123, false);
    test("123.5", "0.0", 123, false);
    test("0.0", "1.0", 0, false);
    test("123.0", "NaN", 123, false);
    test("NaN", "0.0", 0, false);
    test("Infinity", "0.0", 123, false);
}

#[test]
fn test_partial_eq_u64() {
    let test = |real, imaginary, y: u64, out| {
        let x = complex(real, imaginary);
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", 0, true);
    test("-0.0", "-0.0", 0, true);
    test("123.0", "0.0", 123, true);
    test("-123.0", "0.0", 123, false);
    test("123.0", "1.0", 123, false);
    test("123.5", "0.0", 123, false);
    test("0.0", "1.0", 0, false);
    test("123.0", "NaN", 123, false);
    test("NaN", "0.0", 0, false);
    test("Infinity", "0.0", 123, false);
}

#[test]
fn test_partial_eq_i32() {
    let test = |real, imaginary, y: i32, out| {
        let x = complex(real, imaginary);
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", 0, true);
    test("-0.0", "-0.0", 0, true);
    test("123.0", "0.0", 123, true);
    test("-123.0", "0.0", 123, false);
    test("123.0", "1.0", 123, false);
    test("123.5", "0.0", 123, false);
    test("0.0", "1.0", 0, false);
    test("123.0", "NaN", 123, false);
    test("NaN", "0.0", 0, false);
    test("Infinity", "0.0", 123, false);
    test("-123.0", "0.0", -123, true);
    test("-123.0", "1.0", -123, false);
}

#[test]
fn test_partial_eq_i64() {
    let test = |real, imaginary, y: i64, out| {
        let x = complex(real, imaginary);
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", 0, true);
    test("-0.0", "-0.0", 0, true);
    test("123.0", "0.0", 123, true);
    test("-123.0", "0.0", 123, false);
    test("123.0", "1.0", 123, false);
    test("123.5", "0.0", 123, false);
    test("0.0", "1.0", 0, false);
    test("123.0", "NaN", 123, false);
    test("NaN", "0.0", 0, false);
    test("Infinity", "0.0", 123, false);
    test("-123.0", "0.0", -123, true);
    test("-123.0", "1.0", -123, false);
}

fn partial_eq_unsigned_properties_helper<T: PartialEq<ComplexFloat> + PrimitiveUnsigned>()
where
    ComplexFloat: PartialEq<T>,
    Float: PartialEq<T>,
{
    float_unsigned_pair_gen::<T>().test_properties(|(x, y)| {
        let eq = x == y;
        let z = ComplexFloat {
            real: x.clone(),
            imaginary: Float::ZERO,
        };
        assert_eq!(z == y, eq);
        assert_eq!(y == z, eq);
        // - a value that is not real is never equal
        for imaginary in [Float::ONE, Float::NAN, Float::INFINITY] {
            let z = ComplexFloat {
                real: x.clone(),
                imaginary,
            };
            assert!(z != y);
            assert!(y != z);
        }
    });
}

fn partial_eq_signed_properties_helper<T: PartialEq<ComplexFloat> + PrimitiveSigned>()
where
    ComplexFloat: PartialEq<T>,
    Float: PartialEq<T>,
{
    float_signed_pair_gen::<T>().test_properties(|(x, y)| {
        let eq = x == y;
        let z = ComplexFloat {
            real: x.clone(),
            imaginary: Float::ZERO,
        };
        assert_eq!(z == y, eq);
        assert_eq!(y == z, eq);
        // - a value that is not real is never equal
        for imaginary in [Float::ONE, Float::NAN, Float::INFINITY] {
            let z = ComplexFloat {
                real: x.clone(),
                imaginary,
            };
            assert!(z != y);
            assert!(y != z);
        }
    });
}

#[test]
fn partial_eq_primitive_int_properties() {
    apply_fn_to_unsigneds!(partial_eq_unsigned_properties_helper);
    apply_fn_to_signeds!(partial_eq_signed_properties_helper);
}

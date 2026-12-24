// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeZero, One, Zero};
use malachite_float::test_util::generators::big_exponent_float_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexFloat, Float};

fn complex(real: &str, imaginary: &str) -> ComplexFloat {
    ComplexFloat {
        real: Float::from_str(real).unwrap(),
        imaginary: Float::from_str(imaginary).unwrap(),
    }
}

#[test]
fn test_partial_eq_big_exponent_float() {
    let test = |real, imaginary, t, out| {
        let x = complex(real, imaginary);
        let y = BigExponentFloat::from_str(t).unwrap();
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", "0.0", true);
    test("-0.0", "-0.0", "0.0", true);
    test("123.0", "0.0", "123.0", true);
    test("-123.0", "0.0", "123.0", false);
    test("123.0", "1.0", "123.0", false);
    test("123.5", "0.0", "123.0", false);
    test("0.0", "123.0", "123.0", false);
    test("123.0", "NaN", "123.0", false);
    test("NaN", "0.0", "0.0", false);
    test("Infinity", "0.0", "123.0", false);
    test("-123.0", "-0.0", "-123.0", true);
    test("-123.0", "1.0", "-123.0", false);
    test("0.5", "0.0", "0.5", true);
    test("Infinity", "0.0", "Infinity", true);
    test("-Infinity", "0.0", "Infinity", false);
    test("Infinity", "Infinity", "Infinity", false);
    test("NaN", "0.0", "NaN", false);
    test("NaN", "NaN", "NaN", false);
}

#[test]
fn partial_eq_big_exponent_float_properties() {
    big_exponent_float_float_pair_gen().test_properties(|(y, x)| {
        let eq = x == y;
        let z = ComplexFloat {
            real: x.clone(),
            imaginary: Float::ZERO,
        };
        assert_eq!(z == y, eq);
        assert_eq!(y == z, eq);
        let z = ComplexFloat {
            real: x.clone(),
            imaginary: Float::NEGATIVE_ZERO,
        };
        assert_eq!(z == y, eq);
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

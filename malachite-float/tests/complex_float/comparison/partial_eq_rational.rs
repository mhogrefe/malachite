// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeZero, One, Zero};
use malachite_float::test_util::generators::float_rational_pair_gen;
use malachite_float::{ComplexFloat, Float};
use malachite_q::Rational;

#[test]
fn test_partial_eq_rational() {
    let test = |s, t, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = Rational::from_str(t).unwrap();
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0", true);
    test("-0.0-0.0i", "0", true);
    test("123.0", "123", true);
    test("-123.0", "123", false);
    test("123.0+1.0i", "123", false);
    test("123.5", "123", false);
    test("123.0i", "123", false);
    test("123.0+NaN*i", "123", false);
    test("NaN", "0", false);
    test("Infinity", "123", false);
    test("-123.0-0.0i", "-123", true);
    test("-123.0+1.0i", "-123", false);
    test("0.5", "1/2", true);
    test("-0.75", "-3/4", true);
    test("0.5+0.5i", "1/2", false);
    test("0.333", "1/3", false);
}

#[test]
fn partial_eq_rational_properties() {
    float_rational_pair_gen().test_properties(|(x, y)| {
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

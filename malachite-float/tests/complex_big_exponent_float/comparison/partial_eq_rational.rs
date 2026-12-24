// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::{Infinity, NaN, One, Zero};
use malachite_float::test_util::generators::big_exponent_float_rational_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;

fn complex(real: &str, imaginary: &str) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat {
        real: BigExponentFloat::from_str(real).unwrap(),
        imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
    }
}

#[test]
fn test_partial_eq_rational() {
    let test = |real, imaginary, t, out| {
        let x = complex(real, imaginary);
        let y = Rational::from_str(t).unwrap();
        assert_eq!(x == y, out);
        assert_eq!(y == x, out);
    };
    test("0.0", "0.0", "0", true);
    test("-0.0", "-0.0", "0", true);
    test("123.0", "0.0", "123", true);
    test("-123.0", "0.0", "123", false);
    test("123.0", "1.0", "123", false);
    test("123.5", "0.0", "123", false);
    test("0.0", "123.0", "123", false);
    test("123.0", "NaN", "123", false);
    test("NaN", "0.0", "0", false);
    test("Infinity", "0.0", "123", false);
    test("-123.0", "-0.0", "-123", true);
    test("-123.0", "1.0", "-123", false);
    test("0.5", "0.0", "1/2", true);
    test("-0.75", "0.0", "-3/4", true);
    test("0.5", "0.5", "1/2", false);
    test("0.333", "0.0", "1/3", false);
}

#[test]
fn partial_eq_rational_properties() {
    big_exponent_float_rational_pair_gen().test_properties(|(x, y)| {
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

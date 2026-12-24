// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_float::test_util::generators::big_exponent_float_gaussian_integer_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::test_util::generators::gaussian_integer_gen;

fn complex(real: &str, imaginary: &str) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat {
        real: BigExponentFloat::from_str(real).unwrap(),
        imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
    }
}

#[test]
fn test_partial_eq_gaussian_integer() {
    let test = |real, imaginary, t, out| {
        let x = complex(real, imaginary);
        let y = GaussianInteger::from_str(t).unwrap();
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
    test("0.0", "1.0", "i", true);
    test("-0.0", "-1.0", "-i", true);
    test("123.0", "-45.0", "123-45i", true);
    test("-45.0", "123.0", "123-45i", false);
    test("123.0", "-45.5", "123-45i", false);
    test("123.0", "Infinity", "123-45i", false);
}

#[test]
fn partial_eq_gaussian_integer_properties() {
    // - each part is compared with the corresponding part
    big_exponent_float_gaussian_integer_pair_gen().test_properties(|(x, y)| {
        for (real, imaginary) in [
            (x.clone(), x.clone()),
            (x.clone(), BigExponentFloat::ZERO),
            (BigExponentFloat::ZERO, x),
        ] {
            let eq = real == y.real && imaginary == y.imaginary;
            let z = ComplexBigExponentFloat { real, imaginary };
            assert_eq!(z == y, eq);
            assert_eq!(y == z, eq);
        }
    });

    // - every value is equal to its conversion
    gaussian_integer_gen().test_properties(|y| {
        let x = ComplexBigExponentFloat {
            real: BigExponentFloat::from(&y.real),
            imaginary: BigExponentFloat::from(&y.imaginary),
        };
        assert!(x == y);
        assert!(y == x);
    });
}

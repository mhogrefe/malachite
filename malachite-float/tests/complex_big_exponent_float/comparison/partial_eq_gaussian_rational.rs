// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_float::test_util::generators::big_exponent_float_gaussian_rational_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use malachite_q::test_util::generators::gaussian_rational_gen;

#[test]
fn test_partial_eq_gaussian_rational() {
    let test = |s, t, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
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
    test("1.0i", "i", true);
    test("-0.0-1.0i", "-i", true);
    test("123.0-45.0i", "123-45i", true);
    test("-45.0+123.0i", "123-45i", false);
    test("123.0-45.5i", "123-45i", false);
    test("123.0+Infinity*i", "123-45i", false);
    test("0.5-0.75i", "1/2-3i/4", true);
    test("0.5+0.333i", "1/2+i/3", false);
    test("0.333+0.5i", "1/3+i/2", false);
    test("0.5+2.0i", "1/2+2i", true);
    test("0.5", "1/2", true);
}

#[test]
fn partial_eq_gaussian_rational_properties() {
    // - each part is compared with the corresponding part
    big_exponent_float_gaussian_rational_pair_gen().test_properties(|(x, y)| {
        for (real, imaginary) in [
            (x.clone(), x.clone()),
            (x.clone(), BigExponentFloat::ZERO),
            (BigExponentFloat::ZERO, x),
        ] {
            let eq = real == y.real() && imaginary == y.imaginary();
            let z = ComplexBigExponentFloat { real, imaginary };
            assert_eq!(z == y, eq);
            assert_eq!(y == z, eq);
        }
    });

    // - a value whose parts convert exactly is equal to its conversion
    gaussian_rational_gen().test_properties(|y| {
        if let (Ok(real), Ok(imaginary)) = (
            BigExponentFloat::try_from(y.real()),
            BigExponentFloat::try_from(y.imaginary()),
        ) {
            let x = ComplexBigExponentFloat { real, imaginary };
            assert!(x == y);
            assert!(y == x);
        }
    });
}

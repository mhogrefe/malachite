// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

#[test]
fn test_try_from_complex_big_exponent_float() {
    let test = |real, imaginary, out: Option<&str>| {
        let z = ComplexBigExponentFloat {
            real: BigExponentFloat::from_str(real).unwrap(),
            imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
        };
        assert_eq!(GaussianRational::convertible_from(&z), out.is_some());
        let x = GaussianRational::try_from(&z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
        let x = GaussianRational::try_from(z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
    };
    test("0.0", "0.0", Some("0"));
    test("123.0", "-45.0", Some("123-45i"));
    test("0.5", "-0.75", Some("1/2-3i/4"));
    test("NaN", "0.0", None);
    test("0.0", "NaN", None);
    test("Infinity", "0.0", None);
    test("0.0", "-Infinity", None);
}

#[test]
fn try_from_complex_big_exponent_float_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        // An exact conversion of a value with a huge exponent would need too much memory.
        if !big_exponent_float_exponent_is_small(&a) || !big_exponent_float_exponent_is_small(&b) {
            return;
        }
        let expected = Rational::try_from(&a)
            .ok()
            .zip(Rational::try_from(&b).ok())
            .map(|(real, imaginary)| GaussianRational::from_real_and_imaginary(real, imaginary));
        let z = ComplexBigExponentFloat {
            real: a,
            imaginary: b,
        };
        assert_eq!(GaussianRational::convertible_from(&z), expected.is_some());
        assert_eq!(GaussianRational::try_from(&z).ok(), expected);
        if let Some(y) = &expected {
            // - the conversion is exact
            assert!(z == *y);
        }
        assert_eq!(GaussianRational::try_from(z).ok(), expected);
    });
}

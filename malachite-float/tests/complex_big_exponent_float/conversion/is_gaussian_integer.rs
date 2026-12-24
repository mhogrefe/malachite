// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::{ConvertibleFrom, IsGaussianInteger};
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::gaussian_integer::GaussianInteger;

#[test]
fn test_is_gaussian_integer() {
    let test = |s, out| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(z.is_gaussian_integer(), out);
    };
    test("0.0", true);
    test("123.0", true);
    test("0.5", false);
    test("1.0i", true);
    test("0.5i", false);
    test("123.0-45.0i", true);
    test("NaN", false);
    test("NaN*i", false);
    test("Infinity", false);
    test("-Infinity*i", false);
}

#[test]
fn is_gaussian_integer_properties() {
    let check = |z: ComplexBigExponentFloat| {
        assert_eq!(
            z.is_gaussian_integer(),
            GaussianInteger::convertible_from(&z)
        );
    };
    big_exponent_float_pair_gen().test_properties(|(real, imaginary)| {
        check(ComplexBigExponentFloat {
            real: real.clone(),
            imaginary: BigExponentFloat::ZERO,
        });
        check(ComplexBigExponentFloat { real, imaginary });
    });
}

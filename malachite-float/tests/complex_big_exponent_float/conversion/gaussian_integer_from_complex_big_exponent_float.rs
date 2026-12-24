// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;

#[test]
fn test_try_from_complex_big_exponent_float() {
    let test = |s, out: Option<&str>| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(GaussianInteger::convertible_from(&z), out.is_some());
        let x = GaussianInteger::try_from(&z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
        let x = GaussianInteger::try_from(z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
    };
    test("0.0", Some("0"));
    test("123.0-45.0i", Some("123-45i"));
    test("1.0i", Some("i"));
    test("1.0+0.5i", None);
    test("0.5+1.0i", None);
    test("NaN", None);
    test("NaN*i", None);
    test("Infinity", None);
    test("-Infinity*i", None);
}

#[test]
fn try_from_complex_big_exponent_float_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        // An exact conversion of a value with a huge exponent would need too much memory.
        if !big_exponent_float_exponent_is_small(&a) || !big_exponent_float_exponent_is_small(&b) {
            return;
        }
        let expected = Integer::try_from(&a)
            .ok()
            .zip(Integer::try_from(&b).ok())
            .map(|(real, imaginary)| GaussianInteger { real, imaginary });
        let z = ComplexBigExponentFloat {
            real: a,
            imaginary: b,
        };
        assert_eq!(GaussianInteger::convertible_from(&z), expected.is_some());
        assert_eq!(GaussianInteger::try_from(&z).ok(), expected);
        if let Some(y) = &expected {
            // - the conversion is exact
            assert!(z == *y);
        }
        assert_eq!(GaussianInteger::try_from(z).ok(), expected);
    });
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_float::big_exponent_float::ComparableBigExponentFloat;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_try_from_complex_big_exponent_float() {
    let test = |real, imaginary, out: Option<&str>| {
        let z = ComplexBigExponentFloat {
            real: BigExponentFloat::from_str(real).unwrap(),
            imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
        };
        assert_eq!(BigExponentFloat::convertible_from(&z), out.is_some());
        let x = BigExponentFloat::try_from(&z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
        let x = BigExponentFloat::try_from(z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
    };
    test("0.0", "0.0", Some("0.0"));
    test("123.0", "0.0", Some("123.0"));
    test("-0.75", "0.0", Some("-0.75"));
    test("123.0", "1.0", None);
    test("0.0", "1.0", None);
    test("123.0", "NaN", None);
    test("123.0", "Infinity", None);
    test("NaN", "0.0", Some("NaN"));
    test("Infinity", "0.0", Some("Infinity"));
    test("-Infinity", "0.0", Some("-Infinity"));
    test("NaN", "NaN", None);
}

#[test]
fn try_from_complex_big_exponent_float_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        for imaginary in [BigExponentFloat::ZERO, b] {
            let expected = if imaginary == 0u32 {
                Some(a.clone())
            } else {
                None
            };
            let z = ComplexBigExponentFloat {
                real: a.clone(),
                imaginary,
            };
            assert_eq!(BigExponentFloat::convertible_from(&z), expected.is_some());
            if let Some(y) = &expected {
                // - the conversion is exact
                assert_eq!(z == *y, !a.is_nan());
            }
            let expected = expected.map(ComparableBigExponentFloat);
            assert_eq!(
                BigExponentFloat::try_from(&z)
                    .ok()
                    .map(ComparableBigExponentFloat),
                expected
            );
            assert_eq!(
                BigExponentFloat::try_from(z)
                    .ok()
                    .map(ComparableBigExponentFloat),
                expected
            );
        }
    });
}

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
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::integer::Integer;

#[test]
fn test_try_from_complex_big_exponent_float() {
    let test = |s, out: Option<&str>| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(Integer::convertible_from(&z), out.is_some());
        let x = Integer::try_from(&z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
        let x = Integer::try_from(z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
    };
    test("0.0", Some("0"));
    test("123.0", Some("123"));
    test("-123.0", Some("-123"));
    test("0.5", None);
    test("123.0+1.0i", None);
    test("1.0i", None);
    test("123.0+NaN*i", None);
    test("123.0+Infinity*i", None);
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
        for imaginary in [BigExponentFloat::ZERO, b] {
            let expected = if imaginary == 0u32 {
                Integer::try_from(&a).ok()
            } else {
                None
            };
            let z = ComplexBigExponentFloat {
                real: a.clone(),
                imaginary,
            };
            assert_eq!(Integer::convertible_from(&z), expected.is_some());
            if let Some(y) = &expected {
                // - the conversion is exact
                assert!(z == *y);
            }
            assert_eq!(Integer::try_from(&z).ok(), expected);
            assert_eq!(Integer::try_from(z).ok(), expected);
        }
    });
}

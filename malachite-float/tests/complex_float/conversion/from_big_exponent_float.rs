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
use malachite_float::test_util::generators::big_exponent_float_gen;
use malachite_float::{BigExponentFloat, ComparableFloatRef, ComplexFloat, Float};

#[test]
fn test_try_from_big_exponent_float() {
    let test = |s, out: Option<(&str, &str)>| {
        let x = BigExponentFloat::from_str(s).unwrap();
        assert_eq!(ComplexFloat::convertible_from(&x), out.is_some());
        for z in [ComplexFloat::try_from(&x), ComplexFloat::try_from(x)] {
            let z = z.ok();
            assert!(z.as_ref().is_none_or(ComplexFloat::is_valid));
            let strings = z.map(|z| (z.real.to_string(), z.imaginary.to_string()));
            assert_eq!(strings.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), out);
        }
    };
    test("0.0", Some(("0.0", "0.0")));
    test("1.0", Some(("1.0", "0.0")));
    test("-0.5", Some(("-0.50", "0.0")));
    test("NaN", Some(("NaN", "0.0")));
    test("Infinity", Some(("Infinity", "0.0")));
    test("-Infinity", Some(("-Infinity", "0.0")));
}

#[test]
fn try_from_big_exponent_float_properties() {
    big_exponent_float_gen().test_properties(|x| {
        let expected = Float::try_from(&x).ok().map(|real| (real, Float::ZERO));
        assert_eq!(ComplexFloat::convertible_from(&x), expected.is_some());
        let z = ComplexFloat::try_from(&x).ok();
        let w = ComplexFloat::try_from(x.clone()).ok();
        assert_eq!(z.is_some(), expected.is_some());
        assert_eq!(w.is_some(), expected.is_some());
        if let (Some(z), Some(w), Some((real, imaginary))) = (z, w, expected) {
            assert!(z.is_valid());
            assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
            assert_eq!(
                ComparableFloatRef(&z.imaginary),
                ComparableFloatRef(&imaginary)
            );
            assert_eq!(ComparableFloatRef(&w.real), ComparableFloatRef(&real));
            assert_eq!(
                ComparableFloatRef(&w.imaginary),
                ComparableFloatRef(&imaginary)
            );
            assert_eq!(z == x, !x.is_nan());
        }
    });
}

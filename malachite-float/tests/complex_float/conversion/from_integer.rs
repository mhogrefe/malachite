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
use malachite_float::{ComparableFloatRef, ComplexFloat, Float};
use malachite_nz::integer::Integer;
use malachite_nz::test_util::generators::integer_gen;

#[test]
fn test_try_from_integer() {
    let test = |s, out: Option<(&str, &str)>| {
        let x = Integer::from_str(s).unwrap();
        assert_eq!(ComplexFloat::convertible_from(&x), out.is_some());
        for z in [ComplexFloat::try_from(&x), ComplexFloat::try_from(x)] {
            let z = z.ok();
            assert!(z.as_ref().is_none_or(ComplexFloat::is_valid));
            let strings = z.map(|z| (z.real.to_string(), z.imaginary.to_string()));
            assert_eq!(strings.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), out);
        }
    };
    test("0", Some(("0.0", "0.0")));
    test("1", Some(("1.0", "0.0")));
    test("123", Some(("123.0", "0.0")));
    test("1000000000000", Some(("1.000000000e12", "0.0")));
    test("-1", Some(("-1.0", "0.0")));
    test("-123", Some(("-123.0", "0.0")));
}

#[test]
fn try_from_integer_properties() {
    integer_gen().test_properties(|x| {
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
            assert!(z == x);
            assert_eq!(Integer::try_from(&z).unwrap(), x);
        }
    });
}

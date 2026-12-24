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
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_gen;

#[test]
fn test_try_from_rational() {
    let test = |s, out: Option<(&str, &str)>| {
        let x = Rational::from_str(s).unwrap();
        assert_eq!(ComplexBigExponentFloat::convertible_from(&x), out.is_some());
        for z in [ComplexBigExponentFloat::try_from(&x), ComplexBigExponentFloat::try_from(x)] {
            let z = z.ok();
            assert!(z.as_ref().is_none_or(ComplexBigExponentFloat::is_valid));
            let strings = z.map(|z| (z.real.to_string(), z.imaginary.to_string()));
            assert_eq!(strings.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), out);
        }
    };
    test("0", Some(("0.0", "0.0")));
    test("1", Some(("1.0", "0.0")));
    test("-123", Some(("-123.0", "0.0")));
    test("1/2", Some(("0.50", "0.0")));
    test("-3/4", Some(("-0.75", "0.0")));
    test("1/3", None);
    test("22/7", None);
}

#[test]
fn try_from_rational_properties() {
    rational_gen().test_properties(|x| {
        let expected = BigExponentFloat::try_from(&x)
            .ok()
            .map(|real| (real, BigExponentFloat::ZERO));
        assert_eq!(
            ComplexBigExponentFloat::convertible_from(&x),
            expected.is_some()
        );
        let z = ComplexBigExponentFloat::try_from(&x).ok();
        let w = ComplexBigExponentFloat::try_from(x.clone()).ok();
        assert_eq!(z.is_some(), expected.is_some());
        assert_eq!(w.is_some(), expected.is_some());
        if let (Some(z), Some(w), Some((real, imaginary))) = (z, w, expected) {
            assert!(z.is_valid());
            assert_eq!(
                ComparableBigExponentFloatRef(&z.real),
                ComparableBigExponentFloatRef(&real)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&z.imaginary),
                ComparableBigExponentFloatRef(&imaginary)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&w.real),
                ComparableBigExponentFloatRef(&real)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&w.imaginary),
                ComparableBigExponentFloatRef(&imaginary)
            );
            assert!(z == x);
            assert_eq!(Rational::try_from(&z).unwrap(), x);
        }
    });
}

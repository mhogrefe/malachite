// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::big_exponent_float_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_from_big_exponent_float() {
    let test = |s, real, imaginary| {
        let x = BigExponentFloat::from_str(s).unwrap();
        for z in [ComplexBigExponentFloat::from(&x), ComplexBigExponentFloat::from(x)] {
            assert!(z.is_valid());
            assert_eq!(z.real.to_string(), real);
            assert_eq!(z.imaginary.to_string(), imaginary);
        }
    };
    test("0.0", "0.0", "0.0");
    test("1.0", "1.0", "0.0");
    test("-0.5", "-0.50", "0.0");
    test("NaN", "NaN", "0.0");
    test("Infinity", "Infinity", "0.0");
    test("-Infinity", "-Infinity", "0.0");
}

#[test]
fn from_big_exponent_float_properties() {
    big_exponent_float_gen().test_properties(|x| {
        let z = ComplexBigExponentFloat::from(&x);
        assert!(z.is_valid());
        let real = x.clone();
        let imaginary = BigExponentFloat::ZERO;
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&imaginary)
        );
        assert_eq!(z == x, !x.is_nan());

        let w = ComplexBigExponentFloat::from(x);
        assert_eq!(
            ComparableBigExponentFloatRef(&w.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&w.imaginary),
            ComparableBigExponentFloatRef(&imaginary)
        );
    });
}

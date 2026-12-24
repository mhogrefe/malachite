// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat};

#[test]
fn test_from_complex_float() {
    let test = |s, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        for z in [ComplexBigExponentFloat::from(&x), ComplexBigExponentFloat::from(x)] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        }
    };
    test("0.0", "0.0");
    // - the signs of zeros are lost
    test("-0.0-0.0i", "0.0");
    test("1.5-0.75i", "1.5-0.75i");
    test("NaN+Infinity*i", "NaN+Infinity*i");
}

#[test]
fn from_complex_float_properties() {
    float_pair_gen().test_properties(|(a, b)| {
        let real = BigExponentFloat::from(&a);
        let imaginary = BigExponentFloat::from(&b);
        let x = ComplexFloat {
            real: a,
            imaginary: b,
        };
        for z in [ComplexBigExponentFloat::from(&x), ComplexBigExponentFloat::from(x.clone())] {
            assert!(z.is_valid());
            assert_eq!(
                ComparableBigExponentFloatRef(&z.real),
                ComparableBigExponentFloatRef(&real)
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&z.imaginary),
                ComparableBigExponentFloatRef(&imaginary)
            );
            // - the conversion is exact in both directions
            assert_eq!(z == x, !x.real.is_nan() && !x.imaginary.is_nan());
            assert_eq!(
                ComplexFloat::try_from(&z).unwrap() == x,
                !x.real.is_nan() && !x.imaginary.is_nan()
            );
        }
    });
}

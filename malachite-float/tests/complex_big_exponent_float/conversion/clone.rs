// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;

#[test]
fn test_clone_and_clone_from() {
    let test = |s, t| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        let y_clone = y.clone();
        assert!(y_clone.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y_clone),
            ComparableComplexBigExponentFloatRef(&y)
        );

        let mut x = x;
        x.clone_from(&y);
        assert!(x.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x),
            ComparableComplexBigExponentFloatRef(&y)
        );
    };
    let values = [
        "NaN+NaN*i",
        "NaN",
        "NaN*i",
        "Infinity",
        "-Infinity*i",
        "0.0",
        "1.5-2.0i",
        "-0.1",
        "-0.1i",
        "1.0e300+1.5i",
        "NaN-1.0e300i",
        "-Infinity+0.1i",
    ];
    // - every pair of values with special and finite parts, in both directions
    for s in values {
        for t in values {
            test(s, t);
        }
    }
}

#[test]
fn clone_and_clone_from_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        let x = ComplexBigExponentFloat {
            real: a.clone(),
            imaginary: b.clone(),
        };
        let y = ComplexBigExponentFloat {
            real: b,
            imaginary: a,
        };
        let mut mut_x = x.clone();
        assert!(mut_x.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&mut_x),
            ComparableComplexBigExponentFloatRef(&x)
        );
        mut_x.clone_from(&y);
        assert!(mut_x.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&mut_x),
            ComparableComplexBigExponentFloatRef(&y)
        );
    });
}

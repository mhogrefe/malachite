// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_float::test_util::generators::float_pair_gen;
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};

#[test]
fn test_clone_and_clone_from() {
    let test = |s, t| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        let y_clone = y.clone();
        assert!(y_clone.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&y_clone),
            ComparableComplexFloatRef(&y)
        );

        let mut x = x;
        x.clone_from(&y);
        assert!(x.is_valid());
        assert_eq!(ComparableComplexFloatRef(&x), ComparableComplexFloatRef(&y));
    };
    let values = [
        "NaN+NaN*i",
        "NaN",
        "NaN*i",
        "Infinity",
        "-Infinity*i",
        "0.0",
        "-0.0-0.0i",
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
    float_pair_gen().test_properties(|(a, b)| {
        let x = ComplexFloat {
            real: a.clone(),
            imaginary: b.clone(),
        };
        let y = ComplexFloat {
            real: b,
            imaginary: a,
        };
        let mut mut_x = x.clone();
        assert!(mut_x.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&mut_x),
            ComparableComplexFloatRef(&x)
        );
        mut_x.clone_from(&y);
        assert!(mut_x.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&mut_x),
            ComparableComplexFloatRef(&y)
        );
    });
}

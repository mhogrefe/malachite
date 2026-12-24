// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_float::test_util::generators::float_gen;
use malachite_float::{ComparableFloatRef, ComplexFloat, Float};

#[test]
fn test_from_float() {
    let test = |s, real, imaginary| {
        let x = Float::from_str(s).unwrap();
        for z in [ComplexFloat::from(&x), ComplexFloat::from(x)] {
            assert!(z.is_valid());
            assert_eq!(z.real.to_string(), real);
            assert_eq!(z.imaginary.to_string(), imaginary);
        }
    };
    test("0.0", "0.0", "0.0");
    test("-0.0", "-0.0", "0.0");
    test("1.0", "1.0", "0.0");
    test("-0.5", "-0.50", "0.0");
    test("NaN", "NaN", "0.0");
    test("Infinity", "Infinity", "0.0");
    test("-Infinity", "-Infinity", "0.0");
}

#[test]
fn from_float_properties() {
    float_gen().test_properties(|x| {
        let z = ComplexFloat::from(&x);
        assert!(z.is_valid());
        let real = x.clone();
        let imaginary = Float::ZERO;
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&imaginary)
        );
        assert_eq!(z == x, !x.is_nan());

        let w = ComplexFloat::from(x);
        assert_eq!(ComparableFloatRef(&w.real), ComparableFloatRef(&real));
        assert_eq!(
            ComparableFloatRef(&w.imaginary),
            ComparableFloatRef(&imaginary)
        );
    });
}

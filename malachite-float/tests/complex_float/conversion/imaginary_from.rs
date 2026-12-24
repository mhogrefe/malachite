// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{I, Zero};
use malachite_base::num::conversion::traits::ImaginaryFrom;
use malachite_base::test_util::generators::signed_gen;
use malachite_float::test_util::generators::float_gen;
use malachite_float::{ComparableFloatRef, ComplexFloat, Float};

#[test]
fn test_imaginary_from() {
    let test = |z: ComplexFloat, imaginary| {
        assert!(z.is_valid());
        assert_eq!(z.real.to_string(), "0.0");
        assert_eq!(z.imaginary.to_string(), imaginary);
    };
    test(ComplexFloat::imaginary_from(0u8), "0.0");
    test(ComplexFloat::imaginary_from(-123i64), "-123.0");
    test(ComplexFloat::imaginary_from(1.5f32), "1.5");
    test(ComplexFloat::imaginary_from(Float::from(1.5)), "1.5");
    assert!(ComplexFloat::imaginary_from(1u32) == ComplexFloat::I);
}

#[test]
fn imaginary_from_properties() {
    float_gen().test_properties(|x| {
        let z = ComplexFloat::imaginary_from(x.clone());
        assert!(z.is_valid());
        assert_eq!(
            ComparableFloatRef(&z.real),
            ComparableFloatRef(&Float::ZERO)
        );
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&x));
    });

    signed_gen::<i64>().test_properties(|x| {
        let z = ComplexFloat::imaginary_from(x);
        assert_eq!(
            ComparableFloatRef(&z.real),
            ComparableFloatRef(&Float::ZERO)
        );
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::from(x))
        );
    });
}

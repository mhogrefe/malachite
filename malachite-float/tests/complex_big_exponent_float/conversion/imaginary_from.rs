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
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::big_exponent_float_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_imaginary_from() {
    let test = |z: ComplexBigExponentFloat, imaginary| {
        assert!(z.is_valid());
        assert_eq!(z.real.to_string(), "0.0");
        assert_eq!(z.imaginary.to_string(), imaginary);
    };
    test(ComplexBigExponentFloat::imaginary_from(0u8), "0.0");
    test(ComplexBigExponentFloat::imaginary_from(-123i64), "-123.0");
    test(ComplexBigExponentFloat::imaginary_from(1.5f32), "1.5");
    test(
        ComplexBigExponentFloat::imaginary_from(BigExponentFloat::from(1.5)),
        "1.5",
    );
    assert!(ComplexBigExponentFloat::imaginary_from(1u32) == ComplexBigExponentFloat::I);
}

#[test]
fn imaginary_from_properties() {
    big_exponent_float_gen().test_properties(|x| {
        let z = ComplexBigExponentFloat::imaginary_from(x.clone());
        assert!(z.is_valid());
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&BigExponentFloat::ZERO)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&x)
        );
    });

    signed_gen::<i64>().test_properties(|x| {
        let z = ComplexBigExponentFloat::imaginary_from(x);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&BigExponentFloat::ZERO)
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&BigExponentFloat::from(x))
        );
    });
}

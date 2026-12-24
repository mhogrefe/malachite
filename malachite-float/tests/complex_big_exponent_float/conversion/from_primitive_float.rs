// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::Zero;
use malachite_base::test_util::generators::primitive_float_gen;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_from_primitive_float() {
    let test = |z: ComplexBigExponentFloat, real, imaginary| {
        assert!(z.is_valid());
        assert_eq!(z.real.to_string(), real);
        assert_eq!(z.imaginary.to_string(), imaginary);
    };
    test(ComplexBigExponentFloat::from(0.0f32), "0.0", "0.0");
    test(ComplexBigExponentFloat::from(-0.0f64), "0.0", "0.0");
    test(ComplexBigExponentFloat::from(1.5f32), "1.5", "0.0");
    test(ComplexBigExponentFloat::from(-1.5f64), "-1.5", "0.0");
    test(ComplexBigExponentFloat::from(f64::NAN), "NaN", "0.0");
    test(
        ComplexBigExponentFloat::from(f64::NEG_INFINITY),
        "-Infinity",
        "0.0",
    );
}

fn from_primitive_float_helper<T: PrimitiveFloat>()
where
    ComplexBigExponentFloat: From<T>,
    BigExponentFloat: From<T>,
{
    primitive_float_gen::<T>().test_properties(|x| {
        let z = ComplexBigExponentFloat::from(x);
        assert!(z.is_valid());
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&BigExponentFloat::from(x))
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&BigExponentFloat::ZERO)
        );
    });
}

#[test]
fn from_primitive_float_properties() {
    apply_fn_to_primitive_floats!(from_primitive_float_helper);
}

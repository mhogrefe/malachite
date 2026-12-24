// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::test_util::generators::{signed_gen, unsigned_gen};
use malachite_float::{ComparableFloatRef, ComplexFloat, Float};

#[test]
fn test_from_primitive_int() {
    let test = |z: ComplexFloat, real, imaginary| {
        assert!(z.is_valid());
        assert_eq!(z.real.to_string(), real);
        assert_eq!(z.imaginary.to_string(), imaginary);
    };
    test(ComplexFloat::from(0u8), "0.0", "0.0");
    test(ComplexFloat::from(123u32), "123.0", "0.0");
    test(ComplexFloat::from(123u64), "123.0", "0.0");
    test(ComplexFloat::from(0i8), "0.0", "0.0");
    test(ComplexFloat::from(-123i32), "-123.0", "0.0");
    test(ComplexFloat::from(-123i64), "-123.0", "0.0");
}

fn from_unsigned_helper<T: PrimitiveUnsigned>()
where
    ComplexFloat: From<T>,
    Float: From<T>,
{
    unsigned_gen::<T>().test_properties(|x| {
        let z = ComplexFloat::from(x);
        assert!(z.is_valid());
        assert_eq!(
            ComparableFloatRef(&z.real),
            ComparableFloatRef(&Float::from(x))
        );
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
    });
}

fn from_signed_helper<T: PrimitiveSigned>()
where
    ComplexFloat: From<T>,
    Float: From<T>,
{
    signed_gen::<T>().test_properties(|x| {
        let z = ComplexFloat::from(x);
        assert!(z.is_valid());
        assert_eq!(
            ComparableFloatRef(&z.real),
            ComparableFloatRef(&Float::from(x))
        );
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
    });
}

#[test]
fn from_primitive_int_properties() {
    apply_fn_to_unsigneds!(from_unsigned_helper);
    apply_fn_to_signeds!(from_signed_helper);
}

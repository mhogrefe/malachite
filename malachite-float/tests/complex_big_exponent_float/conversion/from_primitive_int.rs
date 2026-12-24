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
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_from_primitive_int() {
    let test = |z: ComplexBigExponentFloat, real, imaginary| {
        assert!(z.is_valid());
        assert_eq!(z.real.to_string(), real);
        assert_eq!(z.imaginary.to_string(), imaginary);
    };
    test(ComplexBigExponentFloat::from(0u8), "0.0", "0.0");
    test(ComplexBigExponentFloat::from(123u32), "123.0", "0.0");
    test(ComplexBigExponentFloat::from(123u64), "123.0", "0.0");
    test(ComplexBigExponentFloat::from(0i8), "0.0", "0.0");
    test(ComplexBigExponentFloat::from(-123i32), "-123.0", "0.0");
    test(ComplexBigExponentFloat::from(-123i64), "-123.0", "0.0");
}

fn from_unsigned_helper<T: PrimitiveUnsigned>()
where
    ComplexBigExponentFloat: From<T>,
    BigExponentFloat: From<T>,
{
    unsigned_gen::<T>().test_properties(|x| {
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

fn from_signed_helper<T: PrimitiveSigned>()
where
    ComplexBigExponentFloat: From<T>,
    BigExponentFloat: From<T>,
{
    signed_gen::<T>().test_properties(|x| {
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
fn from_primitive_int_properties() {
    apply_fn_to_unsigneds!(from_unsigned_helper);
    apply_fn_to_signeds!(from_signed_helper);
}

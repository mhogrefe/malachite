// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, MulI};
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_signed_pair_gen_var_1,
    complex_big_exponent_float_unsigned_pair_gen_var_2,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::ops::{Shl, ShlAssign, Shr};

fn test_shl_unsigned_helper<T: PrimitiveUnsigned>()
where
    ComplexBigExponentFloat: Shl<T, Output = ComplexBigExponentFloat> + ShlAssign<T>,
    for<'a> &'a ComplexBigExponentFloat: Shl<T, Output = ComplexBigExponentFloat>,
{
    let test = |s, v: u8, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let v = T::from(v);
        let y = x.clone() << v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let y = &x << v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let mut y = x;
        y <<= v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", 10, "0.0");
    test("1.0", 1, "2.0");
    test("1.0i", 3, "8.0i");
    test("1.5-2.0i", 0, "1.5-2.0i");
    test("1.5-2.0i", 2, "6.0-8.0i");
    test("Infinity+NaN*i", 5, "Infinity+NaN*i");
    test("NaN-1.0i", 2, "NaN-4.0i");
}

#[test]
fn test_shl_unsigned() {
    apply_fn_to_unsigneds!(test_shl_unsigned_helper);
}

fn shl_properties_helper_unsigned<T: PrimitiveUnsigned>()
where
    ComplexBigExponentFloat: Shl<T, Output = ComplexBigExponentFloat> + ShlAssign<T>,
    for<'a> &'a ComplexBigExponentFloat:
        Shl<T, Output = ComplexBigExponentFloat> + Shr<T, Output = ComplexBigExponentFloat>,
    for<'a> &'a BigExponentFloat: Shl<T, Output = BigExponentFloat>,
{
    complex_big_exponent_float_unsigned_pair_gen_var_2::<T>().test_properties(|(x, i)| {
        let y = &x << i;
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(x.clone() << i)),
            ComparableComplexBigExponentFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt <<= i;
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y_alt),
            ComparableComplexBigExponentFloatRef(&y)
        );

        let expected = ComplexBigExponentFloat {
            real: &x.real << i,
            imaginary: &x.imaginary << i,
        };
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y),
            ComparableComplexBigExponentFloatRef(&expected)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(-&x << i)),
            ComparableComplexBigExponentFloatRef(&-&y)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&((&x).conjugate() << i)),
            ComparableComplexBigExponentFloatRef(&(&y).conjugate())
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&((&x).mul_i() << i)),
            ComparableComplexBigExponentFloatRef(&(&y).mul_i())
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y >> i)),
            ComparableComplexBigExponentFloatRef(&x)
        );
    });

    complex_big_exponent_float_gen().test_properties(|x| {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x << T::ZERO)),
            ComparableComplexBigExponentFloatRef(&x)
        );
    });
}

fn test_shl_signed_helper<T: PrimitiveSigned>()
where
    ComplexBigExponentFloat: Shl<T, Output = ComplexBigExponentFloat> + ShlAssign<T>,
    for<'a> &'a ComplexBigExponentFloat: Shl<T, Output = ComplexBigExponentFloat>,
{
    let test = |s, v: i8, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let v = T::from(v);
        let y = x.clone() << v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let y = &x << v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let mut y = x;
        y <<= v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", 10, "0.0");
    test("1.0", 1, "2.0");
    test("1.0i", 3, "8.0i");
    test("1.5-2.0i", 0, "1.5-2.0i");
    test("1.5-2.0i", 2, "6.0-8.0i");
    test("Infinity+NaN*i", 5, "Infinity+NaN*i");
    test("NaN-1.0i", 2, "NaN-4.0i");
    test("0.0", -10, "0.0");
    test("2.0", -1, "1.0");
    test("8.0i", -3, "1.0i");
    test("6.0-8.0i", -2, "1.5-2.0i");
    test("Infinity+NaN*i", -5, "Infinity+NaN*i");
    test("NaN-4.0i", -2, "NaN-1.0i");
}

#[test]
fn test_shl_signed() {
    apply_fn_to_signeds!(test_shl_signed_helper);
}

fn shl_properties_helper_signed<T: PrimitiveSigned>()
where
    ComplexBigExponentFloat: Shl<T, Output = ComplexBigExponentFloat> + ShlAssign<T>,
    for<'a> &'a ComplexBigExponentFloat:
        Shl<T, Output = ComplexBigExponentFloat> + Shr<T, Output = ComplexBigExponentFloat>,
    for<'a> &'a BigExponentFloat: Shl<T, Output = BigExponentFloat>,
{
    complex_big_exponent_float_signed_pair_gen_var_1::<T>().test_properties(|(x, i)| {
        let y = &x << i;
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(x.clone() << i)),
            ComparableComplexBigExponentFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt <<= i;
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y_alt),
            ComparableComplexBigExponentFloatRef(&y)
        );

        let expected = ComplexBigExponentFloat {
            real: &x.real << i,
            imaginary: &x.imaginary << i,
        };
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&y),
            ComparableComplexBigExponentFloatRef(&expected)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(-&x << i)),
            ComparableComplexBigExponentFloatRef(&-&y)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&((&x).conjugate() << i)),
            ComparableComplexBigExponentFloatRef(&(&y).conjugate())
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&((&x).mul_i() << i)),
            ComparableComplexBigExponentFloatRef(&(&y).mul_i())
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&y >> i)),
            ComparableComplexBigExponentFloatRef(&x)
        );
        if i != T::MIN {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&(&x >> -i)),
                ComparableComplexBigExponentFloatRef(&y)
            );
        }
    });

    complex_big_exponent_float_gen().test_properties(|x| {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x << T::ZERO)),
            ComparableComplexBigExponentFloatRef(&x)
        );
    });
}

#[test]
fn shl_properties() {
    apply_fn_to_unsigneds!(shl_properties_helper_unsigned);
    apply_fn_to_signeds!(shl_properties_helper_signed);
}

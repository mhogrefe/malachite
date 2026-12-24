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
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_signed_pair_gen_var_1, complex_float_unsigned_pair_gen_var_2,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use std::ops::{Shl, Shr, ShrAssign};

fn test_shr_unsigned_helper<T: PrimitiveUnsigned>()
where
    ComplexFloat: Shr<T, Output = ComplexFloat> + ShrAssign<T>,
    for<'a> &'a ComplexFloat: Shr<T, Output = ComplexFloat>,
{
    let test = |s, v: u8, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        let v = T::from(v);
        let y = x.clone() >> v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let y = &x >> v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let mut y = x;
        y >>= v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", 10, "0.0");
    test("2.0", 1, "1.0");
    test("8.0i", 3, "1.0i");
    test("1.5-2.0i", 0, "1.5-2.0i");
    test("6.0-8.0i", 2, "1.5-2.0i");
    test("Infinity+NaN*i", 5, "Infinity+NaN*i");
    test("NaN-4.0i", 2, "NaN-1.0i");
    test("-0.0-0.0i", 10, "-0.0-0.0i");
}

#[test]
fn test_shr_unsigned() {
    apply_fn_to_unsigneds!(test_shr_unsigned_helper);
}

fn shr_properties_helper_unsigned<T: PrimitiveUnsigned>()
where
    ComplexFloat: Shr<T, Output = ComplexFloat> + ShrAssign<T>,
    for<'a> &'a ComplexFloat: Shr<T, Output = ComplexFloat>,
    for<'a> &'a Float: Shr<T, Output = Float>,
{
    complex_float_unsigned_pair_gen_var_2::<T>().test_properties(|(x, i)| {
        let y = &x >> i;
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&(x.clone() >> i)),
            ComparableComplexFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt >>= i;
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&y_alt),
            ComparableComplexFloatRef(&y)
        );

        let expected = ComplexFloat {
            real: &x.real >> i,
            imaginary: &x.imaginary >> i,
        };
        assert_eq!(
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&expected)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(-&x >> i)),
            ComparableComplexFloatRef(&-&y)
        );
        assert_eq!(
            ComparableComplexFloatRef(&((&x).conjugate() >> i)),
            ComparableComplexFloatRef(&(&y).conjugate())
        );
        assert_eq!(
            ComparableComplexFloatRef(&((&x).mul_i() >> i)),
            ComparableComplexFloatRef(&(&y).mul_i())
        );
    });

    complex_float_gen().test_properties(|x| {
        assert_eq!(
            ComparableComplexFloatRef(&(&x >> T::ZERO)),
            ComparableComplexFloatRef(&x)
        );
    });
}

fn test_shr_signed_helper<T: PrimitiveSigned>()
where
    ComplexFloat: Shr<T, Output = ComplexFloat> + ShrAssign<T>,
    for<'a> &'a ComplexFloat: Shr<T, Output = ComplexFloat>,
{
    let test = |s, v: i8, out| {
        let x = ComplexFloat::from_str(s).unwrap();
        let v = T::from(v);
        let y = x.clone() >> v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let y = &x >> v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
        let mut y = x;
        y >>= v;
        assert!(y.is_valid());
        assert_eq!(y.to_string(), out);
    };
    test("0.0", 10, "0.0");
    test("2.0", 1, "1.0");
    test("8.0i", 3, "1.0i");
    test("1.5-2.0i", 0, "1.5-2.0i");
    test("6.0-8.0i", 2, "1.5-2.0i");
    test("Infinity+NaN*i", 5, "Infinity+NaN*i");
    test("NaN-4.0i", 2, "NaN-1.0i");
    test("-0.0-0.0i", 10, "-0.0-0.0i");
    test("0.0", -10, "0.0");
    test("1.0", -1, "2.0");
    test("1.0i", -3, "8.0i");
    test("1.5-2.0i", -2, "6.0-8.0i");
    test("Infinity+NaN*i", -5, "Infinity+NaN*i");
    test("NaN-1.0i", -2, "NaN-4.0i");
    test("-0.0-0.0i", -10, "-0.0-0.0i");
}

#[test]
fn test_shr_signed() {
    apply_fn_to_signeds!(test_shr_signed_helper);
}

fn shr_properties_helper_signed<T: PrimitiveSigned>()
where
    ComplexFloat: Shr<T, Output = ComplexFloat> + ShrAssign<T>,
    for<'a> &'a ComplexFloat: Shr<T, Output = ComplexFloat> + Shl<T, Output = ComplexFloat>,
    for<'a> &'a Float: Shr<T, Output = Float>,
{
    complex_float_signed_pair_gen_var_1::<T>().test_properties(|(x, i)| {
        let y = &x >> i;
        assert!(y.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&(x.clone() >> i)),
            ComparableComplexFloatRef(&y)
        );
        let mut y_alt = x.clone();
        y_alt >>= i;
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&y_alt),
            ComparableComplexFloatRef(&y)
        );

        let expected = ComplexFloat {
            real: &x.real >> i,
            imaginary: &x.imaginary >> i,
        };
        assert_eq!(
            ComparableComplexFloatRef(&y),
            ComparableComplexFloatRef(&expected)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(-&x >> i)),
            ComparableComplexFloatRef(&-&y)
        );
        assert_eq!(
            ComparableComplexFloatRef(&((&x).conjugate() >> i)),
            ComparableComplexFloatRef(&(&y).conjugate())
        );
        assert_eq!(
            ComparableComplexFloatRef(&((&x).mul_i() >> i)),
            ComparableComplexFloatRef(&(&y).mul_i())
        );
        if i != T::MIN {
            assert_eq!(
                ComparableComplexFloatRef(&(&x << -i)),
                ComparableComplexFloatRef(&y)
            );
        }
    });

    complex_float_gen().test_properties(|x| {
        assert_eq!(
            ComparableComplexFloatRef(&(&x >> T::ZERO)),
            ComparableComplexFloatRef(&x)
        );
    });
}

// Each part overflows or underflows on its own.
#[test]
fn test_shr_extreme() {
    let test = |s, v: i64, out: &str| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        assert_eq!((&x >> v).to_string_base(16), out);
        assert_eq!((x >> v).to_string_base(16), out);
    };
    let big = 1 - i64::from(Float::MAX_EXPONENT);
    let small = 1 - i64::from(Float::MIN_EXPONENT);
    test("1.0+2.0i", big, "4.0E+268435455+Infinity*i");
    test("-2.0+1.0i", big, "-Infinity+4.0E+268435455i");
    test("1.0+0.8i", small, "1.0E-268435456");
    test("0.8-1.0i", small, "-1.0E-268435456i");
    test("-0.8+1.0i", small, "-0.0+1.0E-268435456i");
}

#[test]
fn shr_properties() {
    apply_fn_to_unsigneds!(shr_properties_helper_unsigned);
    apply_fn_to_signeds!(shr_properties_helper_signed);
}

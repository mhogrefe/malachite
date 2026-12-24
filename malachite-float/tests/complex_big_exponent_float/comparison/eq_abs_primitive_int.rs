// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::comparison::traits::EqAbs;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_signed_pair_gen, complex_big_exponent_float_unsigned_pair_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_eq_abs_u32() {
    let test = |s, y: u32, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.eq_abs(&y), out);
        assert_eq!(y.eq_abs(&x), out);
    };
    test("0.0", 0, true);
    test("0.0", 5, false);
    test("3.0+4.0i", 5, true);
    test("-4.0+3.0i", 5, true);
    test("3.0-4.0i", 6, false);
    test("3.0+4.0i", 4, false);
    test("5.0", 5, true);
    test("-5.0i", 5, true);
    test("4.0+4.0i", 5, false);
    test("3.0+3.0i", 4, false);
    test("2.0+2.0i", 3, false);
    test("Infinity", 5, false);
    test("NaN-Infinity*i", 5, false);
    test("NaN", 5, false);
    test("1.0+NaN*i", 0, false);
}

#[test]
fn test_eq_abs_i64() {
    let test = |s, y: i64, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.eq_abs(&y), out);
        assert_eq!(y.eq_abs(&x), out);
    };
    test("0.0", 0, true);
    test("0.0", 5, false);
    test("3.0+4.0i", 5, true);
    test("-4.0+3.0i", 5, true);
    test("3.0-4.0i", 6, false);
    test("3.0+4.0i", 4, false);
    test("5.0", 5, true);
    test("-5.0i", 5, true);
    test("4.0+4.0i", 5, false);
    test("3.0+3.0i", 4, false);
    test("2.0+2.0i", 3, false);
    test("Infinity", 5, false);
    test("NaN-Infinity*i", 5, false);
    test("NaN", 5, false);
    test("1.0+NaN*i", 0, false);
    test("3.0+4.0i", -5, true);
    test("3.0+4.0i", -6, false);
    test("3.0+4.0i", -4, false);
}

fn eq_abs_unsigned_helper<T: EqAbs<ComplexBigExponentFloat> + PrimitiveUnsigned>()
where
    ComplexBigExponentFloat: EqAbs<T> + EqAbs<BigExponentFloat>,
    BigExponentFloat: From<T>,
{
    complex_big_exponent_float_unsigned_pair_gen::<T>().test_properties(|(x, y)| {
        let eq = x.eq_abs(&y);
        assert_eq!(y.eq_abs(&x), eq);
        assert_eq!(x.eq_abs(&BigExponentFloat::from(y)), eq);
    });
}

fn eq_abs_signed_helper<T: EqAbs<ComplexBigExponentFloat> + PrimitiveSigned>()
where
    ComplexBigExponentFloat: EqAbs<T> + EqAbs<BigExponentFloat>,
    BigExponentFloat: From<T>,
{
    complex_big_exponent_float_signed_pair_gen::<T>().test_properties(|(x, y)| {
        let eq = x.eq_abs(&y);
        assert_eq!(y.eq_abs(&x), eq);
        assert_eq!(x.eq_abs(&BigExponentFloat::from(y)), eq);
    });
}

#[test]
fn eq_abs_primitive_int_properties() {
    apply_fn_to_unsigneds!(eq_abs_unsigned_helper);
    apply_fn_to_signeds!(eq_abs_signed_helper);
}

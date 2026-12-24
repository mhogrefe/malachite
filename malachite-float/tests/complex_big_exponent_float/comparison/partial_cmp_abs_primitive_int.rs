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
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_signed_pair_gen, complex_big_exponent_float_unsigned_pair_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::*;

#[test]
fn test_partial_cmp_abs_u32() {
    let test = |s, y: u32, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.partial_cmp_abs(&y), out);
        assert_eq!(y.partial_cmp_abs(&x), out.map(std::cmp::Ordering::reverse));
    };
    test("0.0", 0, Some(Equal));
    test("0.0", 5, Some(Less));
    test("3.0+4.0i", 5, Some(Equal));
    test("-4.0+3.0i", 5, Some(Equal));
    test("3.0-4.0i", 6, Some(Less));
    test("3.0+4.0i", 4, Some(Greater));
    test("5.0", 5, Some(Equal));
    test("-5.0i", 5, Some(Equal));
    test("4.0+4.0i", 5, Some(Greater));
    test("3.0+3.0i", 4, Some(Greater));
    test("2.0+2.0i", 3, Some(Less));
    test("Infinity", 5, Some(Greater));
    test("NaN-Infinity*i", 5, Some(Greater));
    test("NaN", 5, None);
    test("1.0+NaN*i", 0, None);
}

#[test]
fn test_partial_cmp_abs_i64() {
    let test = |s, y: i64, out| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(x.partial_cmp_abs(&y), out);
        assert_eq!(y.partial_cmp_abs(&x), out.map(std::cmp::Ordering::reverse));
    };
    test("0.0", 0, Some(Equal));
    test("0.0", 5, Some(Less));
    test("3.0+4.0i", 5, Some(Equal));
    test("-4.0+3.0i", 5, Some(Equal));
    test("3.0-4.0i", 6, Some(Less));
    test("3.0+4.0i", 4, Some(Greater));
    test("5.0", 5, Some(Equal));
    test("-5.0i", 5, Some(Equal));
    test("4.0+4.0i", 5, Some(Greater));
    test("3.0+3.0i", 4, Some(Greater));
    test("2.0+2.0i", 3, Some(Less));
    test("Infinity", 5, Some(Greater));
    test("NaN-Infinity*i", 5, Some(Greater));
    test("NaN", 5, None);
    test("1.0+NaN*i", 0, None);
    test("3.0+4.0i", -5, Some(Equal));
    test("3.0+4.0i", -6, Some(Less));
    test("3.0+4.0i", -4, Some(Greater));
}

fn partial_cmp_abs_unsigned_helper<T: PartialOrdAbs<ComplexBigExponentFloat> + PrimitiveUnsigned>()
where
    ComplexBigExponentFloat: PartialOrdAbs<T> + PartialOrdAbs<BigExponentFloat>,
    BigExponentFloat: From<T>,
{
    complex_big_exponent_float_unsigned_pair_gen::<T>().test_properties(|(x, y)| {
        let ord = x.partial_cmp_abs(&y);
        assert_eq!(y.partial_cmp_abs(&x), ord.map(std::cmp::Ordering::reverse));
        assert_eq!(x.partial_cmp_abs(&BigExponentFloat::from(y)), ord);
    });
}

fn partial_cmp_abs_signed_helper<T: PartialOrdAbs<ComplexBigExponentFloat> + PrimitiveSigned>()
where
    ComplexBigExponentFloat: PartialOrdAbs<T> + PartialOrdAbs<BigExponentFloat>,
    BigExponentFloat: From<T>,
{
    complex_big_exponent_float_signed_pair_gen::<T>().test_properties(|(x, y)| {
        let ord = x.partial_cmp_abs(&y);
        assert_eq!(y.partial_cmp_abs(&x), ord.map(std::cmp::Ordering::reverse));
        assert_eq!(x.partial_cmp_abs(&BigExponentFloat::from(y)), ord);
    });
}

#[test]
fn partial_cmp_abs_primitive_int_properties() {
    apply_fn_to_unsigneds!(partial_cmp_abs_unsigned_helper);
    apply_fn_to_signeds!(partial_cmp_abs_signed_helper);
}

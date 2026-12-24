// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_try_from_complex_big_exponent_float_u8() {
    let test = |real, imaginary, out: Option<&str>| {
        let z = ComplexBigExponentFloat {
            real: BigExponentFloat::from_str(real).unwrap(),
            imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
        };
        assert_eq!(u8::convertible_from(&z), out.is_some());
        let x = u8::try_from(&z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
        let x = u8::try_from(z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
    };
    test("0.0", "0.0", Some("0"));
    test("123.0", "0.0", Some("123"));
    test("256.0", "0.0", None);
    test("-1.0", "0.0", None);
    test("123.0", "1.0", None);
    test("0.5", "0.0", None);
    test("NaN", "0.0", None);
    test("1.0", "NaN", None);
}

#[test]
fn test_try_from_complex_big_exponent_float_i64() {
    let test = |real, imaginary, out: Option<&str>| {
        let z = ComplexBigExponentFloat {
            real: BigExponentFloat::from_str(real).unwrap(),
            imaginary: BigExponentFloat::from_str(imaginary).unwrap(),
        };
        assert_eq!(i64::convertible_from(&z), out.is_some());
        let x = i64::try_from(&z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
        let x = i64::try_from(z).ok();
        assert_eq!(x.map(|x| x.to_string()).as_deref(), out);
    };
    test("0.0", "0.0", Some("0"));
    test("-123.0", "0.0", Some("-123"));
    test("-123.0", "1.0", None);
    test("0.5", "0.0", None);
    test("Infinity", "0.0", None);
    test("1.0", "Infinity", None);
}

fn try_from_complex_big_exponent_float_helper<
    T: for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>
        + PrimitiveInt
        + TryFrom<ComplexBigExponentFloat>
        + for<'a> TryFrom<&'a ComplexBigExponentFloat>
        + for<'a> TryFrom<&'a BigExponentFloat>,
>()
where
    ComplexBigExponentFloat: PartialEq<T>,
{
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        for imaginary in [BigExponentFloat::ZERO, b] {
            let expected = if imaginary == 0u32 {
                T::try_from(&a).ok()
            } else {
                None
            };
            let z = ComplexBigExponentFloat {
                real: a.clone(),
                imaginary,
            };
            assert_eq!(T::convertible_from(&z), expected.is_some());
            if let Some(y) = expected {
                // - the conversion is exact
                assert!(z == y);
            }
            assert_eq!(T::try_from(&z).ok(), expected);
            assert_eq!(T::try_from(z).ok(), expected);
        }
    });
}

#[test]
fn try_from_complex_big_exponent_float_properties() {
    apply_fn_to_primitive_ints!(try_from_complex_big_exponent_float_helper);
}

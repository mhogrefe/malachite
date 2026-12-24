// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ConvertibleFrom;
use malachite_base::num::float::NiceFloat;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};

#[test]
fn test_try_from_complex_big_exponent_float_f32() {
    let test = |s, out: Option<&str>| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(f32::convertible_from(&z), out.is_some());
        let x = f32::try_from(&z).ok();
        assert_eq!(x.map(|x| NiceFloat(x).to_string()).as_deref(), out);
        let x = f32::try_from(z).ok();
        assert_eq!(x.map(|x| NiceFloat(x).to_string()).as_deref(), out);
    };
    test("0.0", Some("0.0"));
    test("1.5", Some("1.5"));
    test("1.5+1.0i", None);
    test("NaN", Some("NaN"));
    test("Infinity", Some("Infinity"));
    test("1.5+NaN*i", None);
    test("16777217.0", None);
}

#[test]
fn test_try_from_complex_big_exponent_float_f64() {
    let test = |s, out: Option<&str>| {
        let z = ComplexBigExponentFloat::from_str(s).unwrap();
        assert_eq!(f64::convertible_from(&z), out.is_some());
        let x = f64::try_from(&z).ok();
        assert_eq!(x.map(|x| NiceFloat(x).to_string()).as_deref(), out);
        let x = f64::try_from(z).ok();
        assert_eq!(x.map(|x| NiceFloat(x).to_string()).as_deref(), out);
    };
    test("0.0", Some("0.0"));
    test("1.5", Some("1.5"));
    test("1.5+1.0i", None);
    test("NaN", Some("NaN"));
    test("Infinity", Some("Infinity"));
    test("1.5+NaN*i", None);
    test("16777217.0", Some("16777217.0"));
}

fn try_from_complex_big_exponent_float_helper<
    T: for<'a> ConvertibleFrom<&'a ComplexBigExponentFloat>
        + PrimitiveFloat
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
                assert_eq!(z == y, !a.is_nan());
            }
            let expected = expected.map(NiceFloat);
            assert_eq!(T::try_from(&z).ok().map(NiceFloat), expected);
            assert_eq!(T::try_from(z).ok().map(NiceFloat), expected);
        }
    });
}

#[test]
fn try_from_complex_big_exponent_float_properties() {
    apply_fn_to_primitive_floats!(try_from_complex_big_exponent_float_helper);
}

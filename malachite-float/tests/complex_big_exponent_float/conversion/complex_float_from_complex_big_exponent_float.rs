// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::{ConvertibleFrom, FromStringBase};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::test_util::generators::big_exponent_float_pair_gen;
use malachite_float::{ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat, Float};
use std::panic::catch_unwind;

#[test]
fn test_try_from_complex_big_exponent_float() {
    let test = |s, out: Option<&str>| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        assert_eq!(ComplexFloat::convertible_from(&x), out.is_some());
        for z in [ComplexFloat::try_from(&x), ComplexFloat::try_from(x)] {
            let z = z.ok();
            assert!(z.as_ref().is_none_or(ComplexFloat::is_valid));
            assert_eq!(z.map(|z| z.to_string()).as_deref(), out);
        }
    };
    test("0x0.0", Some("0.0"));
    test("0x1.8-0x0.ci", Some("1.5-0.75i"));
    test("NaN+Infinity*i", Some("NaN+Infinity*i"));
    // - a part is too large or too small
    test("0x1.0E+25000000000000000000", None);
    test("-0x1.0E+25000000000000000000i", None);
    test("0x1.0E-25000000000000000000", None);
    test("0x1.0E-25000000000000000000i", None);
}

#[test]
fn try_from_complex_big_exponent_float_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        let expected = Float::try_from(&a).ok().zip(Float::try_from(&b).ok());
        let x = ComplexBigExponentFloat {
            real: a,
            imaginary: b,
        };
        assert_eq!(ComplexFloat::convertible_from(&x), expected.is_some());
        for z in [ComplexFloat::try_from(&x).ok(), ComplexFloat::try_from(x.clone()).ok()] {
            assert_eq!(z.is_some(), expected.is_some());
            if let (Some(z), Some((real, imaginary))) = (z, expected.as_ref()) {
                assert!(z.is_valid());
                assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(real));
                assert_eq!(
                    ComparableFloatRef(&z.imaginary),
                    ComparableFloatRef(imaginary)
                );
                assert_eq!(z == x, !x.real.is_nan() && !x.imaginary.is_nan());
            }
        }
    });
}

#[test]
fn from_complex_big_exponent_float_prec_round_properties() {
    big_exponent_float_pair_gen().test_properties(|(a, b)| {
        let x = ComplexBigExponentFloat {
            real: a,
            imaginary: b,
        };
        for (prec_re, prec_im) in [(1, 53), (10, 2), (100, 100)] {
            for (rm_re, rm_im) in
                [(Floor, Ceiling), (Ceiling, Nearest), (Down, Up), (Up, Down), (Nearest, Floor)]
            {
                let (real, o_re) =
                    Float::from_big_exponent_float_prec_round_ref(&x.real, prec_re, rm_re);
                let (imaginary, o_im) =
                    Float::from_big_exponent_float_prec_round_ref(&x.imaginary, prec_im, rm_im);
                for (z, o_re_alt, o_im_alt) in [
                    ComplexFloat::from_complex_big_exponent_float_prec_round_ref(
                        &x, prec_re, prec_im, rm_re, rm_im,
                    ),
                    ComplexFloat::from_complex_big_exponent_float_prec_round(
                        x.clone(),
                        prec_re,
                        prec_im,
                        rm_re,
                        rm_im,
                    ),
                ] {
                    assert!(z.is_valid());
                    assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
                    assert_eq!(
                        ComparableFloatRef(&z.imaginary),
                        ComparableFloatRef(&imaginary)
                    );
                    assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
                }
            }

            // - without rounding modes, both parts are rounded to nearest
            let (z, o_re, o_im) = ComplexFloat::from_complex_big_exponent_float_prec_round_ref(
                &x, prec_re, prec_im, Nearest, Nearest,
            );
            for (w, o_re_alt, o_im_alt) in [
                ComplexFloat::from_complex_big_exponent_float_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::from_complex_big_exponent_float_prec(x.clone(), prec_re, prec_im),
            ] {
                assert_eq!(ComparableFloatRef(&w.real), ComparableFloatRef(&z.real));
                assert_eq!(
                    ComparableFloatRef(&w.imaginary),
                    ComparableFloatRef(&z.imaginary)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }
        }
    });
}

#[test]
fn from_complex_big_exponent_float_prec_round_fail() {
    let x = ComplexBigExponentFloat::from_str("1.75-1.25i").unwrap();
    // - a precision is zero
    assert_panic!(
        ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&x, 0, 10, Floor, Floor)
    );
    assert_panic!(
        ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&x, 10, 0, Floor, Floor)
    );
    assert_panic!(ComplexFloat::from_complex_big_exponent_float_prec_round(
        x.clone(),
        0,
        10,
        Floor,
        Floor
    ));
    assert_panic!(ComplexFloat::from_complex_big_exponent_float_prec_round(
        x.clone(),
        10,
        0,
        Floor,
        Floor
    ));
    assert_panic!(ComplexFloat::from_complex_big_exponent_float_prec_ref(
        &x, 0, 10
    ));
    assert_panic!(ComplexFloat::from_complex_big_exponent_float_prec(
        x.clone(),
        10,
        0
    ));
    // - a part is not exactly representable
    assert_panic!(
        ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&x, 1, 100, Exact, Floor)
    );
    assert_panic!(
        ComplexFloat::from_complex_big_exponent_float_prec_round_ref(&x, 100, 1, Floor, Exact)
    );
    assert_panic!(ComplexFloat::from_complex_big_exponent_float_prec_round(
        x.clone(),
        1,
        100,
        Exact,
        Floor
    ));
    assert_panic!(ComplexFloat::from_complex_big_exponent_float_prec_round(
        x, 100, 1, Floor, Exact
    ));
}

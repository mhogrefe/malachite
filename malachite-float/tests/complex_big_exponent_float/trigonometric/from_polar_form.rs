// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    big_exponent_float_pair_part_precs_and_rms_gen_var_1,
    big_exponent_float_pair_part_precs_and_rms_gen_var_2, big_exponent_float_pair_part_precs_gen,
    big_exponent_float_pair_part_precs_gen_var_1,
    big_exponent_float_pair_period_part_precs_and_rms_gen,
    big_exponent_float_pair_period_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::{self, *};
use std::mem::swap;

// Checks a part of a result by rounding a lower and an upper bound of the exact value.
fn check_part(
    part: &BigExponentFloat,
    o: Ordering,
    r: &BigExponentFloat,
    trig: &dyn Fn(u64, RoundingMode) -> BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) {
    let mut lower = trig(prec + 100, Floor) * r;
    let mut upper = trig(prec + 100, Ceiling) * r;
    if *r < 0u32 {
        swap(&mut lower, &mut upper);
    }
    if lower == upper {
        let (part_alt, o_alt) = lower.round_to_prec_round(prec, rm);
        assert_eq!(*part, part_alt);
        assert_eq!(o, o_alt);
    } else {
        // The exact value is irrational.
        assert_ne!(o, Equal);
        let (lower, o_lower) = lower.round_to_prec_round(prec, rm);
        let (upper, o_upper) = upper.round_to_prec_round(prec, rm);
        assert!(*part >= lower);
        assert!(*part <= upper);
        if lower == upper && o_lower == o_upper {
            assert_eq!(o, o_lower);
        }
    }
}

#[test]
fn test_from_polar_form_prec_round() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = BigExponentFloat::from_str(r).unwrap();
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_prec_round(
                r.clone(),
                theta.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::from_polar_form_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Floor,
        Ceiling,
        "1.0-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-4.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Down,
        Up,
        "1.0-4.0i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Up,
        Down,
        "2.0-2.0i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-2.354101158080672118112928900938i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-2.3541011580806721181129289009414i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Down,
        Up,
        "1.0-2.3541011580806721181129289009414i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Up,
        Down,
        "2.0-2.354101158080672118112928900938i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-2.3541011580806721181129289009414i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Floor,
        Ceiling,
        "1.3591407990781159318364148385013-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Ceiling,
        Floor,
        "1.359140799078115931836414838503-4.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Down,
        Up,
        "1.3591407990781159318364148385013-4.0i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Up,
        Down,
        "1.359140799078115931836414838503-2.0i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Nearest,
        Nearest,
        "1.3591407990781159318364148385013-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Floor,
        Ceiling,
        "1.3591404-2.3541011580806721i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Ceiling,
        Floor,
        "1.359142-2.3541011580806726i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Down,
        Up,
        "1.3591404-2.3541011580806726i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Up,
        Down,
        "1.359142-2.3541011580806721i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Nearest,
        Nearest,
        "1.3591404-2.3541011580806721i",
        Less,
        Greater,
    );
    test(
        "NaN",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "0.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test("NaN", "-0.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "NaN",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-0.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "Infinity", 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "2.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-2.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "NaN", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0", "Infinity", 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("-0.0", "0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "-0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "-1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "2.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "-2.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", "0.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("1.0", "-0.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "1.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.54004+0.844i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.54004-0.844i",
        Less,
        Less,
    );
    test(
        "1.0",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.4160+0.906i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.4160-0.906i",
        Greater,
        Greater,
    );
    test(
        "-1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1.0", "0.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal);
    test(
        "-1.0", "-0.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "-1.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.54004-0.844i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.54004+0.844i",
        Greater,
        Greater,
    );
    test(
        "-1.0",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.4160-0.906i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.4160+0.906i",
        Less,
        Less,
    );
    test(
        "3.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("3.0", "0.0", 10, 5, Nearest, Nearest, "3.0", Equal, Equal);
    test("3.0", "-0.0", 10, 5, Nearest, Nearest, "3.0", Equal, Equal);
    test(
        "3.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.621+2.5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.621-2.5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2480+2.75i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2480-2.75i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "2.88+3.06e-30i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "3.0+2.96e-30i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "2.88+3.06e-30i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "3.0+2.96e-30i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "3.0+2.96e-30i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0-3.2e-29i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0-3.31e-29i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "-32.0-3.31e-29i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "-34.0-3.2e-29i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0-3.31e-29i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "2.88-2.97e-1000i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "3.0-3.09e-1000i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "2.88-3.09e-1000i",
        Less,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "3.0-2.97e-1000i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "3.0-2.97e-1000i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0+3.42e-999i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0+3.23e-999i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "-32.0+3.42e-999i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "-34.0+3.23e-999i",
        Less,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0+3.23e-999i",
        Greater,
        Less,
    );
    test("3.0", "0.0", 2, 1, Exact, Exact, "3.0", Equal, Equal);
    // - real.is_none() && imaginary.is_some()
    test(
        "3.0",
        "1.0e-20",
        200,
        5,
        Floor,
        Ceiling,
        "2.999999999999999999999999999999999999999851418+3.05e-20i",
        Less,
        Greater,
    );
    // - real.is_some() && imaginary.is_none()
    test(
        "3.0",
        "1.0e-20",
        5,
        200,
        Floor,
        Ceiling,
        "2.88+2.9857911390714086952158368148957379162311061025913090990207354e-20i",
        Less,
        Greater,
    );
}

#[test]
fn test_from_polar_form_prec() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = BigExponentFloat::from_str(r).unwrap();
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_prec(
                r.clone(),
                theta.clone(),
                prec_re,
                prec_im,
            ),
            ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("2.7182818", "-1.0471976", 1, 1, "1.0-2.0i", Less, Greater);
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        "1.0-2.3541011580806721181129289009414i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        "1.3591407990781159318364148385013-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        "1.3591404-2.3541011580806721i",
        Less,
        Greater,
    );
    test("NaN", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "-0.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "NaN", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test(
        "Infinity",
        "Infinity",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0.0", 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "-0.0", 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity",
        "1.0",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-1.0",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "2.0",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "NaN", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        "Infinity",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", "-0.0", 10, 5, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "1.0",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-2.0",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, "0.0", Equal, Equal);
    test("0.0", "Infinity", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-Infinity", 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-1.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "2.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-2.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "NaN", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "Infinity", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-1.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "2.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-2.0", 10, 5, "0.0", Equal, Equal);
    test("1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "0.0", 10, 5, "1.0", Equal, Equal);
    test("1.0", "-0.0", 10, 5, "1.0", Equal, Equal);
    test("1.0", "1.0", 10, 5, "0.54004+0.844i", Less, Greater);
    test("1.0", "-1.0", 10, 5, "0.54004-0.844i", Less, Less);
    test("1.0", "2.0", 10, 5, "-0.4160+0.906i", Greater, Less);
    test("1.0", "-2.0", 10, 5, "-0.4160-0.906i", Greater, Greater);
    test("-1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "0.0", 10, 5, "-1.0", Equal, Equal);
    test("-1.0", "-0.0", 10, 5, "-1.0", Equal, Equal);
    test("-1.0", "1.0", 10, 5, "-0.54004-0.844i", Greater, Less);
    test("-1.0", "-1.0", 10, 5, "-0.54004+0.844i", Greater, Greater);
    test("-1.0", "2.0", 10, 5, "0.4160-0.906i", Less, Greater);
    test("-1.0", "-2.0", 10, 5, "0.4160+0.906i", Less, Less);
    test("3.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 10, 5, "3.0", Equal, Equal);
    test("3.0", "-0.0", 10, 5, "3.0", Equal, Equal);
    test("3.0", "1.0", 10, 5, "1.621+2.5i", Greater, Less);
    test("3.0", "-1.0", 10, 5, "1.621-2.5i", Greater, Greater);
    test("3.0", "2.0", 10, 5, "-1.2480+2.75i", Greater, Greater);
    test("3.0", "-2.0", 10, 5, "-1.2480-2.75i", Greater, Less);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round(r, theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round_ref(&r, &theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round(r, theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_3() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round(r, theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_3() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_4() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round(r, theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_4() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_prec_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec(r, theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_prec_ref_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_prec_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec(r, theta, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_prec_ref_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &theta, 10, 0);
}

fn from_polar_form_prec_round_helper(
    (r, theta, prec_re, prec_im, rm_re, rm_im): (
        BigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
        &r, &theta, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec_round(
        r.clone(),
        theta.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
            &r, &-&theta, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
            &-&r, &theta, prec_re, prec_im, -rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if r.is_finite() && r != 0u32 && theta.is_finite() {
        check_part(
            &z.real,
            o_re,
            &r,
            &|p, rm| theta.cos_prec_round_ref(p, rm).0,
            prec_re,
            rm_re,
        );
        check_part(
            &z.imaginary,
            o_im,
            &r,
            &|p, rm| theta.sin_prec_round_ref(p, rm).0,
            prec_im,
            rm_im,
        );
    }
}

#[test]
fn from_polar_form_prec_round_properties() {
    big_exponent_float_pair_part_precs_and_rms_gen_var_1()
        .test_properties(from_polar_form_prec_round_helper);
}

fn from_polar_form_prec_helper(
    (r, theta, prec_re, prec_im): (BigExponentFloat, BigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_prec(r.clone(), theta.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
        &r, &theta, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_prec_ref(&r, &-&theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_prec_ref(&-&r, &theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn from_polar_form_prec_properties() {
    big_exponent_float_pair_part_precs_gen_var_1().test_properties(from_polar_form_prec_helper);
}

#[test]
fn test_from_polar_form_with_period_prec_round() {
    let test = |r,
                theta,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = BigExponentFloat::from_str(r).unwrap();
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
                r.clone(),
                theta.clone(),
                u,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "-0.50-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "-0.25-4.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Down,
        Up,
        "-0.25-4.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Up,
        Down,
        "-0.50-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "-0.50-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "-0.50-2.6745033024419679369608769744996i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "-0.25-2.674503302441967936960876974503i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Down,
        Up,
        "-0.25-2.674503302441967936960876974503i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Up,
        Down,
        "-0.50-2.6745033024419679369608769744996i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "-0.50-2.6745033024419679369608769744996i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "-0.48588893733287291279071623788935-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "-0.4858889373328729127907162378890-4.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Down,
        Up,
        "-0.4858889373328729127907162378890-4.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Up,
        Down,
        "-0.48588893733287291279071623788935-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "-0.48588893733287291279071623788935-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "-0.48588896-2.6745033024419675i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "-0.4858885-2.6745033024419680i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Down,
        Up,
        "-0.4858885-2.6745033024419680i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Up,
        Down,
        "-0.48588896-2.6745033024419675i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "-0.48588896-2.6745033024419680i",
        Less,
        Less,
    );
    test(
        "NaN",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "0.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "NaN", "-0.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "NaN",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "90.0", 360, 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test(
        "NaN", "-90.0", 360, 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test(
        "NaN",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "180.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "NaN", "-180.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "NaN",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "270.0", 360, 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test(
        "NaN",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "360.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "Infinity",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 360, 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-0.0", 360, 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "270.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "360.0", 360, 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-Infinity",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "270.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "360.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "0.0", "NaN", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0", "0.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-0.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "30.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "60.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-60.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "90.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-90.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "120.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "150.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "180.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-180.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "210.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "270.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "45.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "360.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "NaN", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0", "0.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "-0.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "30.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "60.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "-60.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "90.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "-90.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "120.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "150.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "180.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "-180.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "210.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "270.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "45.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "360.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "1.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0", "0.0", 360, 10, 5, Nearest, Nearest, "1.0", Equal, Equal,
    );
    test(
        "1.0", "-0.0", 360, 10, 5, Nearest, Nearest, "1.0", Equal, Equal,
    );
    test(
        "1.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.50+0.88i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "1.0", "90.0", 360, 10, 5, Nearest, Nearest, "1.0i", Equal, Equal,
    );
    test(
        "1.0", "-90.0", 360, 10, 5, Nearest, Nearest, "-1.0i", Equal, Equal,
    );
    test(
        "1.0",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.50+0.88i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.86621+0.50i",
        Less,
        Equal,
    );
    test(
        "1.0", "180.0", 360, 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "1.0", "-180.0", 360, 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "1.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.86621-0.50i",
        Less,
        Equal,
    );
    test(
        "1.0", "270.0", 360, 10, 5, Nearest, Nearest, "-1.0i", Equal, Equal,
    );
    test(
        "1.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.7070+0.719i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0+0.0176i",
        Greater,
        Greater,
    );
    test(
        "1.0", "360.0", 360, 10, 5, Nearest, Nearest, "1.0", Equal, Equal,
    );
    test(
        "-1.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0", "0.0", 360, 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "-1.0", "-0.0", 360, 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "-1.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.86621-0.50i",
        Less,
        Equal,
    );
    test(
        "-1.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.50+0.88i",
        Equal,
        Greater,
    );
    test(
        "-1.0", "90.0", 360, 10, 5, Nearest, Nearest, "-1.0i", Equal, Equal,
    );
    test(
        "-1.0", "-90.0", 360, 10, 5, Nearest, Nearest, "1.0i", Equal, Equal,
    );
    test(
        "-1.0",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.86621-0.50i",
        Greater,
        Equal,
    );
    test(
        "-1.0", "180.0", 360, 10, 5, Nearest, Nearest, "1.0", Equal, Equal,
    );
    test(
        "-1.0", "-180.0", 360, 10, 5, Nearest, Nearest, "1.0", Equal, Equal,
    );
    test(
        "-1.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test(
        "-1.0", "270.0", 360, 10, 5, Nearest, Nearest, "1.0i", Equal, Equal,
    );
    test(
        "-1.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.7070-0.719i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0-0.0176i",
        Less,
        Less,
    );
    test(
        "-1.0", "360.0", 360, 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "3.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0", "0.0", 360, 10, 5, Nearest, Nearest, "3.0", Equal, Equal,
    );
    test(
        "3.0", "-0.0", 360, 10, 5, Nearest, Nearest, "3.0", Equal, Equal,
    );
    test(
        "3.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "2.5977+1.5i",
        Less,
        Equal,
    );
    test(
        "3.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.5+2.62i",
        Equal,
        Greater,
    );
    test(
        "3.0",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.5-2.62i",
        Equal,
        Less,
    );
    test(
        "3.0", "90.0", 360, 10, 5, Nearest, Nearest, "3.0i", Equal, Equal,
    );
    test(
        "3.0", "-90.0", 360, 10, 5, Nearest, Nearest, "-3.0i", Equal, Equal,
    );
    test(
        "3.0",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.5+2.62i",
        Equal,
        Greater,
    );
    test(
        "3.0",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-2.5977+1.5i",
        Greater,
        Equal,
    );
    test(
        "3.0", "180.0", 360, 10, 5, Nearest, Nearest, "-3.0", Equal, Equal,
    );
    test(
        "3.0", "-180.0", 360, 10, 5, Nearest, Nearest, "-3.0", Equal, Equal,
    );
    test(
        "3.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-2.5977-1.5i",
        Greater,
        Equal,
    );
    test(
        "3.0", "270.0", 360, 10, 5, Nearest, Nearest, "-3.0i", Equal, Equal,
    );
    test(
        "3.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "2.1211+2.12i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "3.0+0.0527i",
        Greater,
        Greater,
    );
    test(
        "3.0", "360.0", 360, 10, 5, Nearest, Nearest, "3.0", Equal, Equal,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "2.88+5.24e-32i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "3.0+4.9e-32i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Down,
        Up,
        "2.88+5.24e-32i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Up,
        Down,
        "3.0+4.9e-32i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "3.0+5.24e-32i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "-34.0-5.67e-31i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "-32.0-5.9e-31i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Down,
        Up,
        "-32.0-5.9e-31i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Up,
        Down,
        "-34.0-5.67e-31i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "-32.0-5.67e-31i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "2.88-5.2e-1002i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "3.0-5.39e-1002i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Down,
        Up,
        "2.88-5.39e-1002i",
        Less,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Up,
        Down,
        "3.0-5.2e-1002i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "3.0-5.2e-1002i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "-34.0+5.9e-1001i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "-32.0+5.65e-1001i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Down,
        Up,
        "-32.0+5.9e-1001i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Up,
        Down,
        "-34.0+5.65e-1001i",
        Less,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "-32.0+5.65e-1001i",
        Greater,
        Less,
    );
    test("3.0", "0.0", 360, 2, 1, Exact, Exact, "3.0", Equal, Equal);
    test(
        "3.0", "180.0", 360, 2, 1, Exact, Exact, "-3.0", Equal, Equal,
    );
    test("3.0", "90.0", 360, 1, 2, Exact, Exact, "3.0i", Equal, Equal);
    test(
        "3.0", "30.0", 360, 5, 2, Floor, Exact, "2.5+1.5i", Less, Equal,
    );
    test(
        "33.0",
        "30.0",
        360,
        5,
        5,
        Up,
        Nearest,
        "29.0+16.0i",
        Greater,
        Less,
    );
    test(
        "33.0",
        "60.0",
        360,
        5,
        5,
        Nearest,
        Down,
        "16.0+28.0i",
        Less,
        Less,
    );
    test(
        "0.0", "1.0", 0, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", 0, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "Infinity",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0",
        7,
        10,
        5,
        Nearest,
        Nearest,
        "1.871+2.38i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "1.0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Nearest,
        "3.0+1.03e-18i",
        Greater,
        Greater,
    );
}

#[test]
fn test_from_polar_form_with_period_prec() {
    let test = |r,
                theta,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = BigExponentFloat::from_str(r).unwrap();
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_with_period_prec(
                r.clone(),
                theta.clone(),
                u,
                prec_re,
                prec_im,
            ),
            ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(
                &r, &theta, u, prec_re, prec_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        "-0.50-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        "-0.50-2.6745033024419679369608769744996i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        "-0.48588893733287291279071623788935-2.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        "-0.48588896-2.6745033024419680i",
        Less,
        Less,
    );
    test("NaN", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 360, 10, 5, "NaN", Equal, Equal);
    test("NaN", "-0.0", 360, 10, 5, "NaN", Equal, Equal);
    test("NaN", "30.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "60.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-60.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "90.0", 360, 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "-90.0", 360, 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "120.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "150.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "180.0", 360, 10, 5, "NaN", Equal, Equal);
    test("NaN", "-180.0", 360, 10, 5, "NaN", Equal, Equal);
    test("NaN", "210.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "270.0", 360, 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "45.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "360.0", 360, 10, 5, "NaN", Equal, Equal);
    test(
        "Infinity",
        "NaN",
        360,
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        360,
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0.0", 360, 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "-0.0", 360, 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity",
        "30.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "60.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-60.0",
        360,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "90.0", 360, 10, 5, "Infinity*i", Equal, Equal);
    test("Infinity", "-90.0", 360, 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "Infinity",
        "120.0",
        360,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "150.0",
        360,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "180.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test("Infinity", "-180.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test(
        "Infinity",
        "210.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "270.0", 360, 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "Infinity",
        "45.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "360.0", 360, 10, 5, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "NaN",
        360,
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        360,
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", "-0.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "30.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "60.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-60.0",
        360,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "90.0", 360, 10, 5, "-Infinity*i", Equal, Equal);
    test("-Infinity", "-90.0", 360, 10, 5, "Infinity*i", Equal, Equal);
    test(
        "-Infinity",
        "120.0",
        360,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "150.0",
        360,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "180.0", 360, 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", "-180.0", 360, 10, 5, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "210.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "270.0", 360, 10, 5, "Infinity*i", Equal, Equal);
    test(
        "-Infinity",
        "45.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "360.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test("0.0", "NaN", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-Infinity", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "30.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "60.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-60.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "90.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-90.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "120.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "150.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "180.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-180.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "210.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "270.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "45.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "360.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "NaN", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-Infinity", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "0.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-0.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "30.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "60.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-60.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "90.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-90.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "120.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "150.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "180.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-180.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "210.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "270.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "45.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "360.0", 360, 10, 5, "0.0", Equal, Equal);
    test("1.0", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "0.0", 360, 10, 5, "1.0", Equal, Equal);
    test("1.0", "-0.0", 360, 10, 5, "1.0", Equal, Equal);
    test("1.0", "30.0", 360, 10, 5, "0.86621+0.50i", Greater, Equal);
    test("1.0", "60.0", 360, 10, 5, "0.50+0.88i", Equal, Greater);
    test("1.0", "-60.0", 360, 10, 5, "0.50-0.88i", Equal, Less);
    test("1.0", "90.0", 360, 10, 5, "1.0i", Equal, Equal);
    test("1.0", "-90.0", 360, 10, 5, "-1.0i", Equal, Equal);
    test("1.0", "120.0", 360, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("1.0", "150.0", 360, 10, 5, "-0.86621+0.50i", Less, Equal);
    test("1.0", "180.0", 360, 10, 5, "-1.0", Equal, Equal);
    test("1.0", "-180.0", 360, 10, 5, "-1.0", Equal, Equal);
    test("1.0", "210.0", 360, 10, 5, "-0.86621-0.50i", Less, Equal);
    test("1.0", "270.0", 360, 10, 5, "-1.0i", Equal, Equal);
    test("1.0", "45.0", 360, 10, 5, "0.7070+0.719i", Less, Greater);
    test("1.0", "1.0", 360, 10, 5, "1.0+0.0176i", Greater, Greater);
    test("1.0", "360.0", 360, 10, 5, "1.0", Equal, Equal);
    test("-1.0", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "0.0", 360, 10, 5, "-1.0", Equal, Equal);
    test("-1.0", "-0.0", 360, 10, 5, "-1.0", Equal, Equal);
    test("-1.0", "30.0", 360, 10, 5, "-0.86621-0.50i", Less, Equal);
    test("-1.0", "60.0", 360, 10, 5, "-0.50-0.88i", Equal, Less);
    test("-1.0", "-60.0", 360, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("-1.0", "90.0", 360, 10, 5, "-1.0i", Equal, Equal);
    test("-1.0", "-90.0", 360, 10, 5, "1.0i", Equal, Equal);
    test("-1.0", "120.0", 360, 10, 5, "0.50-0.88i", Equal, Less);
    test("-1.0", "150.0", 360, 10, 5, "0.86621-0.50i", Greater, Equal);
    test("-1.0", "180.0", 360, 10, 5, "1.0", Equal, Equal);
    test("-1.0", "-180.0", 360, 10, 5, "1.0", Equal, Equal);
    test("-1.0", "210.0", 360, 10, 5, "0.86621+0.50i", Greater, Equal);
    test("-1.0", "270.0", 360, 10, 5, "1.0i", Equal, Equal);
    test("-1.0", "45.0", 360, 10, 5, "-0.7070-0.719i", Greater, Less);
    test("-1.0", "1.0", 360, 10, 5, "-1.0-0.0176i", Less, Less);
    test("-1.0", "360.0", 360, 10, 5, "-1.0", Equal, Equal);
    test("3.0", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 360, 10, 5, "3.0", Equal, Equal);
    test("3.0", "-0.0", 360, 10, 5, "3.0", Equal, Equal);
    test("3.0", "30.0", 360, 10, 5, "2.5977+1.5i", Less, Equal);
    test("3.0", "60.0", 360, 10, 5, "1.5+2.62i", Equal, Greater);
    test("3.0", "-60.0", 360, 10, 5, "1.5-2.62i", Equal, Less);
    test("3.0", "90.0", 360, 10, 5, "3.0i", Equal, Equal);
    test("3.0", "-90.0", 360, 10, 5, "-3.0i", Equal, Equal);
    test("3.0", "120.0", 360, 10, 5, "-1.5+2.62i", Equal, Greater);
    test("3.0", "150.0", 360, 10, 5, "-2.5977+1.5i", Greater, Equal);
    test("3.0", "180.0", 360, 10, 5, "-3.0", Equal, Equal);
    test("3.0", "-180.0", 360, 10, 5, "-3.0", Equal, Equal);
    test("3.0", "210.0", 360, 10, 5, "-2.5977-1.5i", Greater, Equal);
    test("3.0", "270.0", 360, 10, 5, "-3.0i", Equal, Equal);
    test("3.0", "45.0", 360, 10, 5, "2.1211+2.12i", Less, Greater);
    test("3.0", "1.0", 360, 10, 5, "3.0+0.0527i", Greater, Greater);
    test("3.0", "360.0", 360, 10, 5, "3.0", Equal, Equal);
    test("0.0", "1.0", 0, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", 0, 10, 5, "0.0", Equal, Equal);
    test("Infinity", "1.0", 0, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("1.0", "1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "1.0", 7, 10, 5, "1.871+2.38i", Greater, Greater);
    test(
        "3.0",
        "1.0",
        18446744073709551615,
        10,
        5,
        "3.0+1.03e-18i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
        r, theta, 360, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, 360, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
        r, theta, 360, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, 360, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_3() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
        r, theta, 360, 10, 10, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_3() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, 360, 10, 10, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_4() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
        r, theta, 360, 10, 10, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_4() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, 360, 10, 10, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec(r, theta, 360, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_ref_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec(r, theta, 360, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_ref_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 10, 0);
}

fn from_polar_form_with_period_prec_round_helper(
    (r, theta, u, prec_re, prec_im, rm_re, rm_im): (
        BigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
            r.clone(),
            theta.clone(),
            u,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() && u != 0 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
                &r, &-&theta, u, prec_re, prec_im, rm_re, -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
                &-&r, &theta, u, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if r.is_finite() && r != 0u32 && theta.is_finite() && u != 0 {
        check_part(
            &z.real,
            o_re,
            &r,
            &|p, rm| theta.cos_with_period_prec_round_ref(u, p, rm).0,
            prec_re,
            rm_re,
        );
        check_part(
            &z.imaginary,
            o_im,
            &r,
            &|p, rm| theta.sin_with_period_prec_round_ref(u, p, rm).0,
            prec_im,
            rm_im,
        );
    }
}

#[test]
fn from_polar_form_with_period_prec_round_properties() {
    big_exponent_float_pair_period_part_precs_and_rms_gen()
        .test_properties(from_polar_form_with_period_prec_round_helper);
}

fn from_polar_form_with_period_prec_helper(
    (r, theta, u, prec_re, prec_im): (BigExponentFloat, BigExponentFloat, u64, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(
        &r, &theta, u, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_with_period_prec(
        r.clone(),
        theta.clone(),
        u,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
            &r, &theta, u, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() && u != 0 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(
                &r, &-&theta, u, prec_re, prec_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(
                &-&r, &theta, u, prec_re, prec_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn from_polar_form_with_period_prec_properties() {
    big_exponent_float_pair_period_part_precs_gen()
        .test_properties(from_polar_form_with_period_prec_helper);
}

#[test]
fn test_from_polar_form_pi_prec_round() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = BigExponentFloat::from_str(r).unwrap();
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_pi_prec_round(
                r.clone(),
                theta.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Floor,
        Ceiling,
        "-2.0+4.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Ceiling,
        Floor,
        "-1.0+2.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Down,
        Up,
        "-1.0+4.0i",
        Greater,
        Greater,
    );
    test("2.7182818", "0.7", 1, 1, Up, Down, "-2.0+2.0i", Less, Less);
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0+2.0i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Floor,
        Ceiling,
        "-2.0+2.260168718960860273156809615954i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Ceiling,
        Floor,
        "-1.0+2.2601687189608602731568096159512i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Down,
        Up,
        "-1.0+2.260168718960860273156809615954i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Up,
        Down,
        "-2.0+2.2601687189608602731568096159512i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Nearest,
        Nearest,
        "-2.0+2.260168718960860273156809615954i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Floor,
        Ceiling,
        "-1.510196456103074336018799101063+4.0i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Ceiling,
        Floor,
        "-1.5101964561030743360187991010615+2.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Down,
        Up,
        "-1.5101964561030743360187991010615+4.0i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Up,
        Down,
        "-1.510196456103074336018799101063+2.0i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Nearest,
        Nearest,
        "-1.5101964561030743360187991010615+2.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Floor,
        Ceiling,
        "-1.510197+2.2601687189608604i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Ceiling,
        Floor,
        "-1.5101948+2.2601687189608599i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Down,
        Up,
        "-1.5101948+2.2601687189608604i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Up,
        Down,
        "-1.510197+2.2601687189608599i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Nearest,
        Nearest,
        "-1.510197+2.2601687189608604i",
        Less,
        Greater,
    );
    test(
        "NaN",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "0.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test("NaN", "-0.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test("NaN", "0.5", 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal);
    test(
        "NaN", "-0.5", 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test("NaN", "1.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test("NaN", "-1.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test("NaN", "1.5", 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal);
    test(
        "NaN",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "4.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-0.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "0.5",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.5",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "4.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.5",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.5",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "4.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "0.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-0.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "1.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "0.25", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "-0.75", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "4.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "NaN", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("-0.0", "0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "-0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "-0.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "-1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "1.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "0.25", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0", "-0.75", 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("-0.0", "4.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", "0.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("1.0", "-0.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("1.0", "0.5", 10, 5, Nearest, Nearest, "1.0i", Equal, Equal);
    test(
        "1.0", "-0.5", 10, 5, Nearest, Nearest, "-1.0i", Equal, Equal,
    );
    test("1.0", "1.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal);
    test("1.0", "-1.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal);
    test("1.0", "1.5", 10, 5, Nearest, Nearest, "-1.0i", Equal, Equal);
    test(
        "1.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "0.7070+0.719i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-0.7070-0.719i",
        Greater,
        Less,
    );
    test("1.0", "4.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "-1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1.0", "0.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal);
    test(
        "-1.0", "-0.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "-1.0", "0.5", 10, 5, Nearest, Nearest, "-1.0i", Equal, Equal,
    );
    test(
        "-1.0", "-0.5", 10, 5, Nearest, Nearest, "1.0i", Equal, Equal,
    );
    test("-1.0", "1.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1.0", "-1.0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1.0", "1.5", 10, 5, Nearest, Nearest, "1.0i", Equal, Equal);
    test(
        "-1.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "-0.7070-0.719i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "0.7070+0.719i",
        Less,
        Greater,
    );
    test("-1.0", "4.0", 10, 5, Nearest, Nearest, "-1.0", Equal, Equal);
    test(
        "3.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("3.0", "0.0", 10, 5, Nearest, Nearest, "3.0", Equal, Equal);
    test("3.0", "-0.0", 10, 5, Nearest, Nearest, "3.0", Equal, Equal);
    test("3.0", "0.5", 10, 5, Nearest, Nearest, "3.0i", Equal, Equal);
    test(
        "3.0", "-0.5", 10, 5, Nearest, Nearest, "-3.0i", Equal, Equal,
    );
    test("3.0", "1.0", 10, 5, Nearest, Nearest, "-3.0", Equal, Equal);
    test("3.0", "-1.0", 10, 5, Nearest, Nearest, "-3.0", Equal, Equal);
    test("3.0", "1.5", 10, 5, Nearest, Nearest, "-3.0i", Equal, Equal);
    test(
        "3.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "2.1211+2.12i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-2.1211-2.12i",
        Greater,
        Less,
    );
    test("3.0", "4.0", 10, 5, Nearest, Nearest, "3.0", Equal, Equal);
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "2.88+9.5e-30i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "3.0+9.07e-30i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "2.88+9.5e-30i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "3.0+9.07e-30i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "3.0+9.5e-30i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0-1.0e-28i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0-1.07e-28i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "-32.0-1.07e-28i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "-34.0-1.0e-28i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0-1.0e-28i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "2.88-9.04e-1000i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "3.0-9.5e-1000i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "2.88-9.5e-1000i",
        Less,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "3.0-9.04e-1000i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "3.0-9.5e-1000i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0+1.1e-998i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0+1.03e-998i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "-32.0+1.1e-998i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "-34.0+1.03e-998i",
        Less,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0+1.03e-998i",
        Greater,
        Less,
    );
    test("3.0", "0.0", 2, 1, Exact, Exact, "3.0", Equal, Equal);
    test("3.0", "1.0", 2, 1, Exact, Exact, "-3.0", Equal, Equal);
    test("3.0", "0.5", 1, 2, Exact, Exact, "3.0i", Equal, Equal);
}

#[test]
fn test_from_polar_form_pi_prec() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = BigExponentFloat::from_str(r).unwrap();
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::from_polar_form_pi_prec(
                r.clone(),
                theta.clone(),
                prec_re,
                prec_im,
            ),
            ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("2.7182818", "0.7", 1, 1, "-2.0+2.0i", Less, Less);
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        "-2.0+2.260168718960860273156809615954i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        "-1.5101964561030743360187991010615+2.0i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        "-1.510197+2.2601687189608604i",
        Less,
        Greater,
    );
    test("NaN", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "-0.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "0.5", 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "-0.5", 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "1.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "-1.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "1.5", 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "0.25", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-0.75", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "4.0", 10, 5, "NaN", Equal, Equal);
    test("Infinity", "NaN", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0.0", 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "-0.0", 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "0.5", 10, 5, "Infinity*i", Equal, Equal);
    test("Infinity", "-0.5", 10, 5, "-Infinity*i", Equal, Equal);
    test("Infinity", "1.0", 10, 5, "-Infinity", Equal, Equal);
    test("Infinity", "-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("Infinity", "1.5", 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "Infinity",
        "0.25",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.75",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "4.0", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", "NaN", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", "-0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", "0.5", 10, 5, "-Infinity*i", Equal, Equal);
    test("-Infinity", "-0.5", 10, 5, "Infinity*i", Equal, Equal);
    test("-Infinity", "1.0", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", "-1.0", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", "1.5", 10, 5, "Infinity*i", Equal, Equal);
    test(
        "-Infinity",
        "0.25",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.75",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "4.0", 10, 5, "-Infinity", Equal, Equal);
    test("0.0", "NaN", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-Infinity", 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.5", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.5", 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-1.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.5", 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.25", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.75", 10, 5, "0.0", Equal, Equal);
    test("0.0", "4.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "NaN", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-0.5", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-1.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.5", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "0.25", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "-0.75", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "4.0", 10, 5, "0.0", Equal, Equal);
    test("1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "0.0", 10, 5, "1.0", Equal, Equal);
    test("1.0", "-0.0", 10, 5, "1.0", Equal, Equal);
    test("1.0", "0.5", 10, 5, "1.0i", Equal, Equal);
    test("1.0", "-0.5", 10, 5, "-1.0i", Equal, Equal);
    test("1.0", "1.0", 10, 5, "-1.0", Equal, Equal);
    test("1.0", "-1.0", 10, 5, "-1.0", Equal, Equal);
    test("1.0", "1.5", 10, 5, "-1.0i", Equal, Equal);
    test("1.0", "0.25", 10, 5, "0.7070+0.719i", Less, Greater);
    test("1.0", "-0.75", 10, 5, "-0.7070-0.719i", Greater, Less);
    test("1.0", "4.0", 10, 5, "1.0", Equal, Equal);
    test("-1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "0.0", 10, 5, "-1.0", Equal, Equal);
    test("-1.0", "-0.0", 10, 5, "-1.0", Equal, Equal);
    test("-1.0", "0.5", 10, 5, "-1.0i", Equal, Equal);
    test("-1.0", "-0.5", 10, 5, "1.0i", Equal, Equal);
    test("-1.0", "1.0", 10, 5, "1.0", Equal, Equal);
    test("-1.0", "-1.0", 10, 5, "1.0", Equal, Equal);
    test("-1.0", "1.5", 10, 5, "1.0i", Equal, Equal);
    test("-1.0", "0.25", 10, 5, "-0.7070-0.719i", Greater, Less);
    test("-1.0", "-0.75", 10, 5, "0.7070+0.719i", Less, Greater);
    test("-1.0", "4.0", 10, 5, "-1.0", Equal, Equal);
    test("3.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 10, 5, "3.0", Equal, Equal);
    test("3.0", "-0.0", 10, 5, "3.0", Equal, Equal);
    test("3.0", "0.5", 10, 5, "3.0i", Equal, Equal);
    test("3.0", "-0.5", 10, 5, "-3.0i", Equal, Equal);
    test("3.0", "1.0", 10, 5, "-3.0", Equal, Equal);
    test("3.0", "-1.0", 10, 5, "-3.0", Equal, Equal);
    test("3.0", "1.5", 10, 5, "-3.0i", Equal, Equal);
    test("3.0", "0.25", 10, 5, "2.1211+2.12i", Less, Greater);
    test("3.0", "-0.75", 10, 5, "-2.1211-2.12i", Greater, Less);
    test("3.0", "4.0", 10, 5, "3.0", Equal, Equal);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round(r, theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round(r, theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_3() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("0.25").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round(r, theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_3() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("0.25").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_4() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("0.25").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round(r, theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_4() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("0.25").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec(r, theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_ref_fail_1() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec(r, theta, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_ref_fail_2() {
    let r = BigExponentFloat::from_str("3.0").unwrap();
    let theta = BigExponentFloat::from_str("1.0").unwrap();
    ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, 10, 0);
}

fn from_polar_form_pi_prec_round_helper(
    (r, theta, prec_re, prec_im, rm_re, rm_im): (
        BigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
        &r, &theta, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_prec_round(
        r.clone(),
        theta.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
            &r, &theta, 2, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
                &r, &-&theta, prec_re, prec_im, rm_re, -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
                &-&r, &theta, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if r.is_finite() && r != 0u32 && theta.is_finite() {
        check_part(
            &z.real,
            o_re,
            &r,
            &|p, rm| theta.cos_pi_prec_round_ref(p, rm).0,
            prec_re,
            rm_re,
        );
        check_part(
            &z.imaginary,
            o_im,
            &r,
            &|p, rm| theta.sin_pi_prec_round_ref(p, rm).0,
            prec_im,
            rm_im,
        );
    }
}

#[test]
fn from_polar_form_pi_prec_round_properties() {
    big_exponent_float_pair_part_precs_and_rms_gen_var_2()
        .test_properties(from_polar_form_pi_prec_round_helper);
}

fn from_polar_form_pi_prec_helper(
    (r, theta, prec_re, prec_im): (BigExponentFloat, BigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_prec(
        r.clone(),
        theta.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
        &r, &theta, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_with_period_prec_ref(
        &r, &theta, 2, prec_re, prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&r, &-&theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_polar_form_pi_prec_ref(&-&r, &theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn from_polar_form_pi_prec_properties() {
    big_exponent_float_pair_part_precs_gen().test_properties(from_polar_form_pi_prec_helper);
}

#[test]
fn from_polar_form_extreme() {
    let test = |r, theta, pi, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let r = BigExponentFloat::from_string_base(16, r).unwrap();
        let theta = BigExponentFloat::from_string_base(16, theta).unwrap();
        let (z, o_re, o_im) = if pi {
            ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
                &r, &theta, 5, 10, rm_re, rm_im,
            )
        } else {
            ComplexBigExponentFloat::from_polar_form_prec_round_ref(&r, &theta, 5, 10, rm_re, rm_im)
        };
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        false,
        Floor,
        Ceiling,
        "8.8E+9999999999999999999999+d.78E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        false,
        Ceiling,
        Floor,
        "9.0E+9999999999999999999999+d.74E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        false,
        Down,
        Up,
        "8.8E+9999999999999999999999+d.78E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        false,
        Up,
        Down,
        "9.0E+9999999999999999999999+d.74E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0",
        false,
        Nearest,
        Nearest,
        "8.8E+9999999999999999999999+d.78E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000",
        "2.0",
        false,
        Floor,
        Ceiling,
        "1.3E-10000000000000000000000-2.baE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000",
        "2.0",
        false,
        Ceiling,
        Floor,
        "1.4E-10000000000000000000000-2.bbE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000",
        "2.0",
        false,
        Down,
        Up,
        "1.3E-10000000000000000000000-2.bbE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000",
        "2.0",
        false,
        Up,
        Down,
        "1.4E-10000000000000000000000-2.baE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000",
        "2.0",
        false,
        Nearest,
        Nearest,
        "1.4E-10000000000000000000000-2.baE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        false,
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        false,
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        false,
        Down,
        Up,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        false,
        Up,
        Down,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000",
        false,
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+1.0i",
        Greater,
        Greater,
    );
    test(
        "-5.0",
        "3.8E-10000000000000000000000",
        false,
        Floor,
        Ceiling,
        "-5.0-1.178E-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-5.0",
        "3.8E-10000000000000000000000",
        false,
        Ceiling,
        Floor,
        "-4.c-1.18E-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-5.0",
        "3.8E-10000000000000000000000",
        false,
        Down,
        Up,
        "-4.c-1.18E-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-5.0",
        "3.8E-10000000000000000000000",
        false,
        Up,
        Down,
        "-5.0-1.178E-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-5.0",
        "3.8E-10000000000000000000000",
        false,
        Nearest,
        Nearest,
        "-5.0-1.18E-9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        true,
        Floor,
        Ceiling,
        "2.eE-10000000000000000000000+9.7E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        true,
        Ceiling,
        Floor,
        "3.0E-10000000000000000000000+9.6cE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        true,
        Down,
        Up,
        "2.eE-10000000000000000000000+9.7E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        true,
        Up,
        Down,
        "3.0E-10000000000000000000000+9.6cE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        true,
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+9.6cE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "0.4",
        true,
        Floor,
        Ceiling,
        "2.0E+10000000000000000000000+2.2E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000",
        "0.4",
        true,
        Ceiling,
        Floor,
        "2.2E+10000000000000000000000+2.1fE+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "0.4",
        true,
        Down,
        Up,
        "2.0E+10000000000000000000000+2.2E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000",
        "0.4",
        true,
        Up,
        Down,
        "2.2E+10000000000000000000000+2.1fE+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "0.4",
        true,
        Nearest,
        Nearest,
        "2.2E+10000000000000000000000+2.1fE+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0E+10000000000000000000000",
        true,
        Floor,
        Ceiling,
        "3.0",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0E+10000000000000000000000",
        true,
        Ceiling,
        Floor,
        "3.0",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0E+10000000000000000000000",
        true,
        Down,
        Up,
        "3.0",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0E+10000000000000000000000",
        true,
        Up,
        Down,
        "3.0",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0E+10000000000000000000000",
        true,
        Nearest,
        Nearest,
        "3.0",
        Equal,
        Equal,
    );
}

// One part is within about 2^-200 of 1, so that the first approximation doesn't determine how it
// rounds.
#[test]
fn from_polar_form_close_to_one() {
    let one = BigExponentFloat::ONE;
    for theta in ["1.0", "0.3", "1.5"] {
        let theta = BigExponentFloat::from_str(theta).unwrap();
        for (r_rm, o_nearest) in [(Floor, Greater), (Ceiling, Less)] {
            for (is_real, r) in [
                (true, theta.sec_prec_round_ref(200, r_rm).0),
                (false, theta.csc_prec_round_ref(200, r_rm).0),
            ] {
                for rm in [Floor, Ceiling, Down, Up, Nearest] {
                    let (z, o_re, o_im) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
                        &r, &theta, 10, 10, rm, rm,
                    );
                    let (part, o) = if is_real {
                        (z.real, o_re)
                    } else {
                        (z.imaginary, o_im)
                    };
                    // The exact part is less than 1 if r was rounded down, and greater otherwise.
                    let below = o_nearest == Greater;
                    let rounds_up = matches!(rm, Ceiling | Up);
                    let to_one = rm == Nearest || rounds_up == below;
                    assert_eq!(part == one, to_one);
                    assert_eq!(
                        o,
                        if to_one {
                            o_nearest
                        } else {
                            o_nearest.reverse()
                        }
                    );
                }
            }
        }
    }
}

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
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_11,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_1_plus_x_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.ln_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.ln_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.114772784921450038859598466318i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.1147727849214500388595984663197i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-1.1147727849214500388595984663197i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-1.114772784921450038859598466318i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.114772784921450038859598466318i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.107795970940676114366352052424-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.1077959709406761143663520524254-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.107795970940676114366352052424-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.1077959709406761143663520524254-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.1077959709406761143663520524254-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.107796-1.1147727849214499i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.1077976-1.1147727849214502i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.107796-1.1147727849214502i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.1077976-1.1147727849214499i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.107796-1.1147727849214499i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.56i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.781i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.38i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.6934", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.6934", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.3467+0.781i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.3467-0.812i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test("-1.0-1.0i", 10, 5, Nearest, Floor, "-1.62i", Equal, Less);
    test("-2.0", 10, 5, Nearest, Floor, "3.12i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "3.12i", Equal, Less);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.6934+3.12i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.3467+2.25i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.098", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.4580-0.328i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "69.125-1.04e-30i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.6934", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7324+0.781i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.59668+0.453i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.0063095+0.938i",
        Greater,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_ln_1_plus_x_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.ln_1_plus_x_prec_ref(prec_re, prec_im),
                x.ln_1_plus_x_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0-1.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0-1.114772784921450038859598466318i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.1077959709406761143663520524254-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.107796-1.1147727849214499i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+1.56i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+0.781i", Equal, Less);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+3.12i", Equal, Less);
    test("-Infinity-0.0i", 10, 5, "Infinity+3.12i", Equal, Less);
    test("-Infinity+1.0i", 10, 5, "Infinity+3.12i", Equal, Less);
    test("-Infinity-Infinity*i", 10, 5, "Infinity-2.38i", Equal, Less);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "0.6934", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.6934", Greater, Equal);
    test("-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("1.0i", 10, 5, "0.3467+0.781i", Greater, Less);
    test("-1.0i", 10, 5, "0.3467-0.781i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "1.56i", Equal, Less);
    test("-1.0-1.0i", 10, 5, "-1.56i", Equal, Greater);
    test("-2.0", 10, 5, "3.12i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "3.12i", Equal, Less);
    test("-3.0-0.0i", 10, 5, "0.6934+3.12i", Greater, Less);
    test("-2.0+1.0i", 10, 5, "0.3467+2.38i", Greater, Greater);
    test("2.0", 10, 5, "1.098", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.4580-0.328i", Less, Less);
    test("1.0e30-1.0i", 10, 5, "69.125-9.9e-31i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.6934", Less, Equal);
    test("3.0+4.0i", 10, 5, "1.7324+0.781i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.59668+0.469i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "0.0063095+0.938i", Greater, Less);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec(0, 10);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec(10, 0);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn ln_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_1_plus_x_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_1_plus_x_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.ln_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .ln_1_plus_x_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::ln_1_plus_x_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with the logarithm of 1 + x
        let (z_alt, o_re_alt, o_im_alt) =
            (&x + ComplexBigExponentFloat::ONE).ln_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn ln_1_plus_x_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_11()
        .test_properties(ln_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_1_plus_x_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.ln_1_plus_x_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().ln_1_plus_x_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.ln_1_plus_x_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.ln_1_plus_x_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().ln_1_plus_x_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn ln_1_plus_x_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(ln_1_plus_x_prec_helper);
}

// Inputs for which the result is extremely close to a number with few bits, and other values that
// need care.
#[test]
fn ln_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.ln_1_plus_x_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).ln_1_plus_x_prec_round(5, 10, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.b+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.b8+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.b+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.b8+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.b+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.58+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.5c+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.58+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.5c+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.58+0.c9i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-6.0E+18-1.92i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.cE+18-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-5.cE+18-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-6.0E+18-1.92i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.cE+18-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E-20000000000000000000001+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.cE-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0E-20000000000000000000001+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-40000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.0E-40000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.fE-40000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.0E-40000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-40000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "5.cE+18+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "6.0E+18+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "5.cE+18+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "6.0E+18+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "5.cE+18+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE-20000000000000000000001+3.25i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E-20000000000000000000001+3.24i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.cE-20000000000000000000001+3.25i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0E-20000000000000000000001+3.24i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-20000000000000000000001+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-6.0E+18+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.cE+18+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-5.cE+18+1.928i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-6.0E+18+1.92i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.cE+18+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "5.cE+18+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "6.0E+18+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "5.cE+18+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "6.0E+18+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "5.cE+18+3.24i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.0E-10000000000000000000000-4.feE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.2E-10000000000000000000000-5.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "3.2E-10000000000000000000000-4.feE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20+1.0E-20i",
        Floor,
        Ceiling,
        "f.8E-21+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+1.0E-20i",
        Ceiling,
        Floor,
        "1.0E-20+f.fcE-21i",
        Greater,
        Less,
    );
    test(
        "1.0E-20+1.0E-20i",
        Down,
        Up,
        "f.8E-21+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+1.0E-20i",
        Up,
        Down,
        "1.0E-20+f.fcE-21i",
        Greater,
        Less,
    );
    test(
        "1.0E-20+1.0E-20i",
        Nearest,
        Nearest,
        "1.0E-20+1.0E-20i",
        Greater,
        Greater,
    );
    test(
        "-1.8+0.a0000001i",
        Floor,
        Ceiling,
        "-0.3a+2.3fi",
        Less,
        Greater,
    );
    test(
        "-1.8+0.a0000001i",
        Ceiling,
        Floor,
        "-0.38+2.3ei",
        Greater,
        Less,
    );
    test(
        "-1.8+0.a0000001i",
        Down,
        Up,
        "-0.38+2.3fi",
        Greater,
        Greater,
    );
    test("-1.8+0.a0000001i", Up, Down, "-0.3a+2.3ei", Less, Less);
    test(
        "-1.8+0.a0000001i",
        Nearest,
        Nearest,
        "-0.38+2.3fi",
        Greater,
        Greater,
    );
    // - the argument is so close to a number with few bits that it is not clear at first which is
    //   greater
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Floor,
        Ceiling,
        "8.0E-51+1.0E-25i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Ceiling,
        Floor,
        "8.8E-51+f.fcE-26i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Down,
        Up,
        "8.0E-51+1.0E-25i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Up,
        Down,
        "8.8E-51+f.fcE-26i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000555555555555555555E-25i",
        Nearest,
        Nearest,
        "8.0E-51+1.0E-25i",
        Less,
        Greater,
    );
    // - the same, but the argument itself is then computed
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Floor,
        Ceiling,
        "8.0E-21+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Ceiling,
        Floor,
        "8.8E-21+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Down,
        Up,
        "8.0E-21+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Up,
        Down,
        "8.8E-21+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.00000000000000000000555555555555555554E-10i",
        Nearest,
        Nearest,
        "8.0E-21+1.0E-10i",
        Less,
        Greater,
    );
}

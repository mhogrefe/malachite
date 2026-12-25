// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3,
    complex_big_exponent_float_gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_mul_gaussian_rational_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .mul_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .mul_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.mul_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.mul_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.mul_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let mut z = x;
        assert_eq!(
            z.mul_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Floor,
        Ceiling,
        "8.0+0.141525i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Ceiling,
        Down,
        "16.0+0.14152503i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Down,
        Up,
        "8.0+0.141525i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Up,
        Nearest,
        "16.0+0.14152503i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Nearest,
        Floor,
        "8.0+0.14152503i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Floor,
        Ceiling,
        "8.6406+0.16i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Ceiling,
        Down,
        "8.656+0.12i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Down,
        Up,
        "8.6406+0.16i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Up,
        Nearest,
        "8.656+0.16i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Nearest,
        Floor,
        "8.656+0.12i",
        Greater,
        Less,
    );
    test(
        "1.5-2.0i",
        "1/2+3i",
        5,
        3,
        Exact,
        Exact,
        "6.75+3.5i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "1/3+i",
        1,
        1,
        Exact,
        Exact,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "3/2-2i", 1, 1, Floor, Floor, "0.0", Equal, Equal);
    test(
        "1.0+1.0i", "1/3-i/3", 10, 1, Nearest, Floor, "0.66699", Greater, Equal,
    );
    test(
        "3.0",
        "1/3+i/7",
        1,
        10,
        Exact,
        Nearest,
        "1.0+0.4287i",
        Equal,
        Greater,
    );
    test(
        "3.0i",
        "1/3+i/7",
        10,
        1,
        Nearest,
        Exact,
        "-0.4287+1.0i",
        Less,
        Equal,
    );
    // - the multiplier is real
    test(
        "1.0+2.0i", "3", 5, 5, Exact, Exact, "3.0+6.0i", Equal, Equal,
    );
    test(
        "1.0+2.0i",
        "1/3",
        5,
        10,
        Floor,
        Up,
        "0.328+0.66699i",
        Less,
        Greater,
    );
    // - real.is_nan() && !imaginary.is_nan()
    test(
        "Infinity+Infinity*i",
        "1+i",
        5,
        5,
        Nearest,
        Nearest,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    // - real.is_nan() && imaginary.is_nan() && !abs_is_infinite(a, b)
    test(
        "NaN+1.0i",
        "1+i",
        5,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_mul_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone()
                    .mul_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.mul_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.mul_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            let mut z = x;
            assert_eq!(
                z.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        "8.0+0.14152503i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        "8.656+0.16i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        100,
        1,
        "8.6542824982177643548874627976184+0.12i",
        Less,
        Less,
    );
    test("1.5-2.0i", "1/2+3i", 5, 3, "6.75+3.5i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "1/3+i",
        1,
        1,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "3/2-2i", 1, 1, "0.0", Equal, Equal);
    test("1.0+1.0i", "1/3-i/3", 10, 1, "0.66699", Greater, Equal);
    test("3.0", "1/3+i/7", 1, 10, "1.0+0.4287i", Equal, Greater);
    test("3.0i", "1/3+i/7", 10, 1, "-0.4287+1.0i", Less, Equal);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
    );
}

fn mul_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.mul_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) =
        x.clone()
            .mul_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) =
        x.mul_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);

    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
            &p * &y,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn mul_gaussian_rational_prec_round_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3()
        .test_properties(mul_gaussian_rational_prec_round_helper);

    // - large values, which use a different algorithm
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_3()
        .test_properties_with_config(&large_config(), mul_gaussian_rational_prec_round_helper);
}

fn mul_gaussian_rational_prec_helper(
    (x, y, prec_re, prec_im): (ComplexBigExponentFloat, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_prec(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.mul_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);

    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec(&p * &y, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn mul_gaussian_rational_prec_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_gen()
        .test_properties(mul_gaussian_rational_prec_helper);

    // - large values, which use a different algorithm
    complex_big_exponent_float_gaussian_rational_part_precs_gen()
        .test_properties_with_config(&large_config(), mul_gaussian_rational_prec_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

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
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5,
    complex_big_exponent_float_gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_gaussian_rational_div_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::gaussian_rational_div_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::gaussian_rational_div_prec_round_val_ref(
                x.clone(),
                &y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_val(
                &x,
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
    };
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Floor,
        Ceiling,
        "-2.0+0.2604895i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Down,
        "-1.0+0.26048899i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "-1.0+0.2604895i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Nearest,
        "-2.0+0.2604895i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Floor,
        "-1.0+0.26048899i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Floor,
        Ceiling,
        "-1.12+0.31i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Ceiling,
        Down,
        "-1.1230+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Down,
        Up,
        "-1.1230+0.31i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Up,
        Nearest,
        "-1.12+0.25i",
        Less,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Nearest,
        Floor,
        "-1.12+0.25i",
        Less,
        Less,
    );
    test(
        "1/2+i/2", "1.0-1.0i", 1, 1, Exact, Exact, "0.50i", Equal, Equal,
    );
    test(
        "1/3",
        "Infinity+NaN*i",
        1,
        1,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    test("0", "1.5-2.0i", 1, 1, Floor, Floor, "0.0", Equal, Equal);
    test(
        "1/3+i/3", "1.0+1.0i", 10, 1, Nearest, Floor, "0.33350", Greater, Equal,
    );
    test("3", "0.75", 10, 10, Exact, Exact, "4.0", Equal, Equal);
    test(
        "1/3-i/7",
        "0.0",
        1,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1/3", "NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    // - *n != 1u32
    // - o != Equal: the denominator is inexact before it is multiplied by n
    test(
        "1/3+i/7",
        "1.00000000000000001+3.00000000000000001i",
        10,
        20,
        Floor,
        Nearest,
        "0.0762-0.0857143i",
        Less,
        Less,
    );
    test(
        "1/3+i/7",
        "1.00000000000000001+3.00000000000000001i",
        20,
        10,
        Ceiling,
        Up,
        "0.076190591-0.085815i",
        Greater,
        Less,
    );
}

#[test]
fn test_gaussian_rational_div_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let y = ComplexBigExponentFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::gaussian_rational_div_prec(
                    x.clone(),
                    y.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::gaussian_rational_div_prec_val_ref(
                    x.clone(),
                    &y,
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::gaussian_rational_div_prec_ref_val(
                    &x,
                    y.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::gaussian_rational_div_prec_ref_ref(
                    &x, &y, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
        };
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        "-1.0+0.2604895i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        "-1.12+0.25i",
        Less,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        100,
        1,
        "-1.1242496583241189452850644554094+0.25i",
        Greater,
        Less,
    );
    test("1/2+i/2", "1.0-1.0i", 1, 1, "0.50i", Equal, Equal);
    test("1/3", "Infinity+NaN*i", 1, 1, "0.0", Equal, Equal);
    test("0", "1.5-2.0i", 1, 1, "0.0", Equal, Equal);
    test("1/3+i/3", "1.0+1.0i", 10, 1, "0.33350", Greater, Equal);
    test("3", "0.75", 10, 10, "4.0", Equal, Equal);
    test("1/3-i/7", "0.0", 1, 1, "NaN+NaN*i", Equal, Equal);
    test("1/3", "NaN", 1, 1, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round(x, y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round(x, y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round(x, y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round(x, y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec(x, y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_val_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_val_ref(x, &y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_val_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_ref_val(&x, y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_ref_ref(&x, &y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec(x, y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_val_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_val_ref(x, &y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_val_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_ref_val(&x, y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::gaussian_rational_div_prec_ref_ref(&x, &y, 5, 0);
}

fn gaussian_rational_div_prec_round_helper(
    (y, x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_ref(
        &x, &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_round(
        x.clone(),
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_round_val_ref(
        x.clone(),
        &y,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_round_ref_val(
        &x,
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // The exact values are only computed for small exponents.
    if ![&y.real, &y.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(q) = GaussianRational::try_from(&y)
        && q != 0u32
    {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
            &x / q,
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
fn gaussian_rational_div_prec_round_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5()
        .test_properties(gaussian_rational_div_prec_round_helper);

    // - large values
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_5()
        .test_properties_with_config(&large_config(), gaussian_rational_div_prec_round_helper);
}

fn gaussian_rational_div_prec_helper(
    (y, x, prec_re, prec_im): (ComplexBigExponentFloat, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) =
        ComplexBigExponentFloat::gaussian_rational_div_prec(x.clone(), y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_val_ref(
        x.clone(),
        &y,
        prec_re,
        prec_im,
    );
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_ref_val(
        &x,
        y.clone(),
        prec_re,
        prec_im,
    );
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    // The exact values are only computed for small exponents.
    if ![&y.real, &y.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(q) = GaussianRational::try_from(&y)
        && q != 0u32
    {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec(&x / q, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn gaussian_rational_div_prec_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_gen()
        .test_properties(gaussian_rational_div_prec_helper);

    // - large values
    complex_big_exponent_float_gaussian_rational_part_precs_gen()
        .test_properties_with_config(&large_config(), gaussian_rational_div_prec_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

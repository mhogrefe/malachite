// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2,
    complex_big_exponent_float_gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sub_gaussian_rational_prec_round() {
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
                .sub_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .sub_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.sub_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.sub_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.sub_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let mut z = x;
        assert_eq!(
            z.sub_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        "-7.5e-9-5.8611374i",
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
        "-3.7e-9-5.8611374i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Down,
        Up,
        "-3.7e-9-5.861145i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Up,
        Nearest,
        "-7.5e-9-5.8611374i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Nearest,
        Floor,
        "-3.7e-9-5.861145i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Floor,
        Ceiling,
        "-4.9695e-9-5.0i",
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
        "-4.962e-9-5.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Down,
        Up,
        "-4.962e-9-6.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Up,
        Nearest,
        "-4.9695e-9-6.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Nearest,
        Floor,
        "-4.9695e-9-6.0i",
        Less,
        Less,
    );
    test(
        "1.5-2.0i", "1/2+3i", 2, 3, Exact, Exact, "1.0-5.0i", Equal, Equal,
    );
    test(
        "Infinity+1.0i",
        "1/3+i",
        5,
        1,
        Exact,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "1/3+i/7",
        10,
        20,
        Nearest,
        Nearest,
        "-0.33350-0.1428571i",
        Less,
        Greater,
    );
}

#[test]
fn test_sub_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone()
                    .sub_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .sub_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.sub_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.sub_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.sub_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            let mut z = x;
            assert_eq!(
                z.sub_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im),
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
        "-3.7e-9-5.8611374i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        "-4.9695e-9-6.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        100,
        1,
        "-4.9670537312825520833333333333353e-9-4.0i",
        Less,
        Greater,
    );
    test(
        "Infinity+1.0i",
        "1/3+i/3",
        5,
        1,
        "Infinity+0.50i",
        Equal,
        Less,
    );
    test("NaN", "1/3+i/3", 5, 10, "NaN-0.33350i", Equal, Less);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
    );
}

#[test]
fn sub_gaussian_rational_prec_round_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_and_rms_gen_var_2().test_properties(
        |(x, y, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) =
                x.sub_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            let (w, p_re, p_im) = x.clone().sub_gaussian_rational_prec_round(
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
            let (w, p_re, p_im) = x
                .clone()
                .sub_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x.sub_gaussian_rational_prec_round_ref_val(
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
            let mut w = x.clone();
            let os = w.sub_gaussian_rational_prec_round_assign(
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
            assert_eq!((o_re, o_im), os);
            let mut w = x.clone();
            let os =
                w.sub_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the parts
            let (real, p_re) = x
                .real
                .sub_rational_prec_round_ref_val(y.real(), prec_re, rm_re);
            let (imaginary, p_im) =
                x.imaginary
                    .sub_rational_prec_round_ref_val(y.imaginary(), prec_im, rm_im);
            let w = ComplexBigExponentFloat { real, imaginary };
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - x - y = x + (-y)
            let (w, p_re, p_im) =
                x.add_gaussian_rational_prec_round_ref_val(-&y, prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            if rm_re == Nearest && rm_im == Nearest {
                let (w, p_re, p_im) = x.sub_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(&z),
                    ComparableComplexBigExponentFloatRef(&w)
                );
                assert_eq!((o_re, o_im), (p_re, p_im));
            }
            // - if y can be converted exactly, that gives the same result, except that a zero part
            //   may have
            // a different sign
            if let Ok(q) = ComplexBigExponentFloat::try_from(&y) {
                let (w, p_re, p_im) = x.sub_prec_round_ref_val(q, prec_re, prec_im, rm_re, rm_im);
                assert_eq!((o_re, o_im), (p_re, p_im));
                assert!(z == w || w.real.is_nan() || w.imaginary.is_nan());
            }
            // The exact values are only computed for small exponents.
            if !big_exponent_float_exponent_is_small(&x.real)
                || !big_exponent_float_exponent_is_small(&x.imaginary)
            {
                return;
            }
            // - the difference of two finite values, computed exactly and then rounded, except that
            //   a zero part may
            // have a different sign
            if let Ok(p) = GaussianRational::try_from(&x) {
                let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                    p - &y,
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
        },
    );
}

#[test]
fn sub_gaussian_rational_prec_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_gen().test_properties(
        |(x, y, prec_re, prec_im)| {
            let (z, o_re, o_im) = x.sub_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
            assert!(z.is_valid());
            let (w, p_re, p_im) = x
                .clone()
                .sub_gaussian_rational_prec(y.clone(), prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x
                .clone()
                .sub_gaussian_rational_prec_val_ref(&y, prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x.sub_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            let mut w = x.clone();
            let os = w.sub_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), os);
            let mut w = x.clone();
            let os = w.sub_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the parts
            let (real, p_re) = x.real.sub_rational_prec_ref_val(y.real(), prec_re);
            let (imaginary, p_im) = x
                .imaginary
                .sub_rational_prec_ref_val(y.imaginary(), prec_im);
            let w = ComplexBigExponentFloat { real, imaginary };
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - x - y = x + (-y)
            let (w, p_re, p_im) = x.add_gaussian_rational_prec_ref_val(-&y, prec_re, prec_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z),
                ComparableComplexBigExponentFloatRef(&w)
            );
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - if y can be converted exactly, that gives the same result, except that a zero part
            //   may have
            // a different sign
            if let Ok(q) = ComplexBigExponentFloat::try_from(&y) {
                let (w, p_re, p_im) = x.sub_prec_ref_val(q, prec_re, prec_im);
                assert_eq!((o_re, o_im), (p_re, p_im));
                assert!(z == w || w.real.is_nan() || w.imaginary.is_nan());
            }
            // The exact values are only computed for small exponents.
            if !big_exponent_float_exponent_is_small(&x.real)
                || !big_exponent_float_exponent_is_small(&x.imaginary)
            {
                return;
            }
            // - the difference of two finite values, computed exactly and then rounded, except that
            //   a zero part may
            // have a different sign
            if let Ok(p) = GaussianRational::try_from(&x) {
                let (w, p_re, p_im) =
                    ComplexBigExponentFloat::from_gaussian_rational_prec(p - &y, prec_re, prec_im);
                assert_eq!((o_re, o_im), (p_re, p_im));
                assert_eq!(z, w);
                assert_eq!(z.real.get_prec(), w.real.get_prec());
                assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
            }
        },
    );
}

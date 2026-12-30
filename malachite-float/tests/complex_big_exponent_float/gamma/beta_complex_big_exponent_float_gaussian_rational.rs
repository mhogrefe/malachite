// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gaussian_rational_beta_part_precs_and_rms_gen,
    complex_big_exponent_float_gaussian_rational_beta_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_gaussian_rational_beta_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_beta_complex_big_exponent_float_gaussian_rational_prec_round() {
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
        let (z, o_re, o_im) = x
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            );
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref({}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            x,
            y,
            z
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            );
        for (z, o_re, o_im) in [
            x.clone()
                .beta_complex_big_exponent_float_gaussian_rational_prec_round(
                    y.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
                    &y, prec_re, prec_im, rm_re, rm_im,
                ),
            x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - general arguments
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        Floor,
        Ceiling,
        "-0.031+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        Ceiling,
        Floor,
        "-0.016+0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        Down,
        Up,
        "-0.016+0.12i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        Up,
        Down,
        "-0.031+0.062i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        Nearest,
        Nearest,
        "-0.016+0.12i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.01727+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-0.017242+0.121i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        Down,
        Up,
        "-0.017242+0.12i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        Up,
        Down,
        "-0.01727+0.121i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.01727+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        Floor,
        Ceiling,
        "-0.017270412530202076+0.1241696025243442971514081i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        Ceiling,
        Floor,
        "-0.017270412530202072+0.12416960252434429715140796i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        Down,
        Up,
        "-0.017270412530202072+0.1241696025243442971514081i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        Up,
        Down,
        "-0.017270412530202076+0.12416960252434429715140796i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        Nearest,
        Nearest,
        "-0.017270412530202076+0.12416960252434429715140796i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0+0.016i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "-0.50+0.0078i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Down,
        Up,
        "-0.50+0.016i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Up,
        Down,
        "-1.0+0.0078i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "-0.50+0.016i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Floor,
        Ceiling,
        "-0.59082+0.0132i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Ceiling,
        Floor,
        "-0.5898+0.0127i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Down,
        Up,
        "-0.5898+0.0132i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Up,
        Down,
        "-0.59082+0.0127i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Nearest,
        Nearest,
        "-0.5898+0.0127i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Floor,
        Ceiling,
        "-0.58995724530978422+0.01276508707027444142010133i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Ceiling,
        Floor,
        "-0.58995724530978411+0.012765087070274441420101317i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Down,
        Up,
        "-0.58995724530978411+0.01276508707027444142010133i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Up,
        Down,
        "-0.58995724530978422+0.012765087070274441420101317i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Nearest,
        Nearest,
        "-0.58995724530978422+0.01276508707027444142010133i",
        Less,
        Greater,
    );
    // - a or b is a pole
    test(
        "0.0",
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.5+0.5i",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - a and b are real
    test("1.5", "2/3", 10, 5, Nearest, Floor, "1.109", Greater, Equal);
    test(
        "1.5+0.0i", "2/3", 10, 5, Nearest, Floor, "1.109", Greater, Equal,
    );
    test("0.5", "1", 10, 5, Exact, Exact, "2.0", Equal, Equal);
    // - b is dyadic
    test(
        "1.0+1.0i",
        "1",
        10,
        5,
        Exact,
        Exact,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "1.5+0.5i", "-3/2-i/2", 10, 5, Exact, Exact, "0.0", Equal, Equal,
    );
    test(
        "0.75+1.0i",
        "5/4",
        20,
        20,
        Nearest,
        Floor,
        "0.2981634-0.5598240i",
        Less,
        Less,
    );
    // - a is an integer
    test(
        "2.0",
        "1/3+i/3",
        20,
        20,
        Nearest,
        Floor,
        "0.79411793-1.3235302i",
        Greater,
        Less,
    );
    test(
        "2.0",
        "-1/2+i/3",
        20,
        20,
        Nearest,
        Exact,
        "-2.7692299",
        Greater,
        Equal,
    );
    test(
        "65.0",
        "-32+i/3",
        20,
        20,
        Exact,
        Nearest,
        "-4.624001e18i",
        Equal,
        Less,
    );
    // - a is close to an integer, or large
    test(
        "1.0+1.0e-10000i",
        "1/3+i",
        20,
        20,
        Nearest,
        Floor,
        "0.3000002-0.90000057i",
        Greater,
        Less,
    );
    test(
        "1.0e-10000i",
        "1/3",
        20,
        20,
        Nearest,
        Floor,
        "2.554817-1.0033381e10000i",
        Less,
        Less,
    );
    test(
        "1.0e1000+1.0i",
        "1/3+i",
        20,
        20,
        Nearest,
        Floor,
        "-1.2513635e-334+2.088194e-334i",
        Greater,
        Less,
    );
}

// A part of the result is 0 only because of a rational factor. The rows are not recorded for
// Azurite, which returns NaN for them.
#[test]
fn test_beta_complex_big_exponent_float_gaussian_rational_zero_part() {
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
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            );
        for (z, o_re, o_im) in [
            x.clone()
                .beta_complex_big_exponent_float_gaussian_rational_prec_round(
                    y.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
                    &y, prec_re, prec_im, rm_re, rm_im,
                ),
            x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - a + b is an integer, and a part is 0 only because of the rational factor
    test(
        "1.0i",
        "4-i",
        20,
        20,
        Nearest,
        Exact,
        "-0.4533815",
        Greater,
        Equal,
    );
}

#[test]
fn test_beta_complex_big_exponent_float_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1
                .beta_complex_big_exponent_float_gaussian_rational_prec_assign(
                    y.clone(),
                    prec_re,
                    prec_im,
                );
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) = z_2
                .beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(
                    &y, prec_re, prec_im,
                );
            for (z, o_re, o_im) in [
                x.clone()
                    .beta_complex_big_exponent_float_gaussian_rational_prec(
                        y.clone(),
                        prec_re,
                        prec_im,
                    ),
                x.clone()
                    .beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(
                        &y, prec_re, prec_im,
                    ),
                x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(
                    y.clone(),
                    prec_re,
                    prec_im,
                ),
                x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                    &y, prec_re, prec_im,
                ),
                (z_1, o_re_1, o_im_1),
                (z_2, o_re_2, o_im_2),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        "-0.016+0.12i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        "-0.01727+0.12i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        "-0.017270412530202076+0.12416960252434429715140796i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        "-0.50+0.016i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        "-0.5898+0.0127i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        "-0.58995724530978422+0.01276508707027444142010133i",
        Less,
        Greater,
    );
    test("0.0", "1/3+i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5+0.5i", "-2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5", "2/3", 10, 5, "1.109", Greater, Equal);
    test("1.5+0.0i", "2/3", 10, 5, "1.109", Greater, Equal);
    test("0.5", "1", 10, 5, "2.0", Equal, Equal);
    test("1.0+1.0i", "1", 10, 5, "0.50-0.50i", Equal, Equal);
    test("1.5+0.5i", "-3/2-i/2", 10, 5, "0.0", Equal, Equal);
    test("1.0i", "4-i", 20, 20, "-0.4533815", Greater, Equal);
    test(
        "0.75+1.0i",
        "5/4",
        20,
        20,
        "0.2981634-0.5598240i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
        &y, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
        &y, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
        &y, 10, 10, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
        &y, 10, 10, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
        &y, 10, 10, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
        &y, 10, 10, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
        &y, 10, 10, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
        &y, 10, 10, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(&y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
        &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.beta_complex_big_exponent_float_gaussian_rational_prec_round_assign(
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2
        .beta_complex_big_exponent_float_gaussian_rational_prec_round_assign_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .beta_complex_big_exponent_float_gaussian_rational_prec_round(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
        x.clone()
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
        x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_val(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        x.beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        ),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.real.is_nan() {
        // - B(conj(x), conj(y)) = conj(B(x, y))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .beta_complex_big_exponent_float_gaussian_rational_prec_round(
                (&y).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.real.is_nan() && x.imaginary == 0u32 && y.imaginary() == 0u32 {
        // - agrees with the real function
        let (w, o) =
            x.real
                .clone()
                .beta_big_exponent_float_rational_prec_round(y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn beta_complex_big_exponent_float_gaussian_rational_prec_round_properties() {
    complex_big_exponent_float_gaussian_rational_beta_part_precs_and_rms_gen()
        .test_properties(beta_complex_big_exponent_float_gaussian_rational_prec_round_helper);
    complex_big_exponent_float_gaussian_rational_beta_part_precs_and_rms_gen_var_1()
        .test_properties(beta_complex_big_exponent_float_gaussian_rational_prec_round_helper);
}

#[test]
fn beta_complex_big_exponent_float_gaussian_rational_prec_properties() {
    complex_big_exponent_float_gaussian_rational_beta_part_precs_gen().test_properties(
        |(x, y, prec_re, prec_im)| {
            let (z, o_re, o_im) = x
                .beta_complex_big_exponent_float_gaussian_rational_prec_round_ref_ref(
                    &y, prec_re, prec_im, Nearest, Nearest,
                );
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1
                .beta_complex_big_exponent_float_gaussian_rational_prec_assign(
                    y.clone(),
                    prec_re,
                    prec_im,
                );
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) = z_2
                .beta_complex_big_exponent_float_gaussian_rational_prec_assign_ref(
                    &y, prec_re, prec_im,
                );
            for (z_alt, o_re_alt, o_im_alt) in [
                x.clone()
                    .beta_complex_big_exponent_float_gaussian_rational_prec(
                        y.clone(),
                        prec_re,
                        prec_im,
                    ),
                x.clone()
                    .beta_complex_big_exponent_float_gaussian_rational_prec_val_ref(
                        &y, prec_re, prec_im,
                    ),
                x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_val(
                    y.clone(),
                    prec_re,
                    prec_im,
                ),
                x.beta_complex_big_exponent_float_gaussian_rational_prec_ref_ref(
                    &y, prec_re, prec_im,
                ),
                (z_1, o_re_1, o_im_1),
                (z_2, o_re_2, o_im_2),
            ] {
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(&z_alt),
                    ComparableComplexBigExponentFloatRef(&z)
                );
                assert_eq!(o_re_alt, o_re);
                assert_eq!(o_im_alt, o_im);
            }
        },
    );
}

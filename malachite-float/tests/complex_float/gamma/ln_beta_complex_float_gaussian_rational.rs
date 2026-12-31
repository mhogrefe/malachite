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
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_ln_beta_part_precs_and_rms_gen,
    complex_float_gaussian_rational_ln_beta_rms_gen,
    complex_float_gaussian_rational_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_beta_complex_float_gaussian_rational_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let (z, o_re, o_im) = x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).ln_beta_complex_float_gaussian_rational_prec_round_ref_ref({}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            y,
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_beta_complex_float_gaussian_rational_prec_round_assign(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
        for (z, o_re, o_im) in [
            x.clone()
                .ln_beta_complex_float_gaussian_rational_prec_round(
                    y.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .ln_beta_complex_float_gaussian_rational_prec_round_val_ref(
                    &y, prec_re, prec_im, rm_re, rm_im,
                ),
            x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "-4.0#1+2.0#1i",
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
        "-2.0#1+1.0#1i",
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
        "-2.0#1+2.0#1i",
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
        "-4.0#1+1.0#1i",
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
        "-2.0#1+2.0#1i",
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
        "-2.0781#10+1.75#5i",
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
        "-2.0742#10+1.69#5i",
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
        "-2.0742#10+1.75#5i",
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
        "-2.0781#10+1.69#5i",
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
        "-2.0781#10+1.69#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        Floor,
        Ceiling,
        "-2.0765266201027930#53+1.7089969837623964336932870#80i",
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
        "-2.0765266201027925#53+1.7089969837623964336932854#80i",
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
        "-2.0765266201027925#53+1.7089969837623964336932870#80i",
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
        "-2.0765266201027930#53+1.7089969837623964336932854#80i",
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
        "-2.0765266201027930#53+1.7089969837623964336932854#80i",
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
        "-1.0#1-8.0#1i",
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
        "-0.50#1-16.0#1i",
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
        "-0.50#1-16.0#1i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Up,
        Down,
        "-1.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "-0.50#1-16.0#1i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Floor,
        Ceiling,
        "-0.52832#10-15.5#5i",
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
        "-0.52734#10-16.0#5i",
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
        "-0.52734#10-16.0#5i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Up,
        Down,
        "-0.52832#10-15.5#5i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        Nearest,
        Nearest,
        "-0.52734#10-15.5#5i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Floor,
        Ceiling,
        "-0.52747117849906311#53-15.729597200985442758195635#80i",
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
        "-0.52747117849906300#53-15.729597200985442758195648#80i",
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
        "-0.52747117849906300#53-15.729597200985442758195648#80i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Up,
        Down,
        "-0.52747117849906311#53-15.729597200985442758195635#80i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        Nearest,
        Nearest,
        "-0.52747117849906300#53-15.729597200985442758195635#80i",
        Greater,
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
    test(
        "1.5",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.10327#10",
        Greater,
        Equal,
    );
    test(
        "1.5-0.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.10327#10",
        Greater,
        Equal,
    );
    // - b is dyadic
    test(
        "1.5+0.5i",
        "-3/2-i/2",
        10,
        5,
        Exact,
        Exact,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.75+1.0i",
        "5/4",
        20,
        20,
        Nearest,
        Floor,
        "-0.45527315#20-1.0814095#20i",
        Greater,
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
        "0.43404436#20-1.0303783#20i",
        Greater,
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
        "-0.052680254#20-1.2490463#20i",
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
        "23025.844#20-1.5707970#20i",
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
        "-768.17383#20-2303.8203#20i",
        Less,
        Less,
    );
}

// A part of B(a, b) is 0 only because of a rational factor, so that the imaginary part is a multiple
// of pi / 2. If it is 0, Azurite returns NaN, so the rows are not recorded.
#[test]
fn test_ln_beta_complex_float_gaussian_rational_zero_part() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_beta_complex_float_gaussian_rational_prec_round_assign(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
        for (z, o_re, o_im) in [
            x.clone()
                .ln_beta_complex_float_gaussian_rational_prec_round(
                    y.clone(),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                ),
            x.clone()
                .ln_beta_complex_float_gaussian_rational_prec_round_val_ref(
                    &y, prec_re, prec_im, rm_re, rm_im,
                ),
            x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        Nearest,
        "-0.79102039#20-3.1415939#20i",
        Greater,
        Less,
    );
}

#[test]
fn test_ln_beta_complex_float_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.ln_beta_complex_float_gaussian_rational_prec_assign(
                y.clone(),
                prec_re,
                prec_im,
            );
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) =
                z_2.ln_beta_complex_float_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone()
                    .ln_beta_complex_float_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .ln_beta_complex_float_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.ln_beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.ln_beta_complex_float_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
                (z_2, o_re_2, o_im_2),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        1,
        1,
        "-2.0#1+2.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        "-2.0781#10+1.69#5i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        "-2.0765266201027930#53+1.7089969837623964336932854#80i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        "-0.50#1-16.0#1i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        "-0.52734#10-15.5#5i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        "-0.52747117849906300#53-15.729597200985442758195635#80i",
        Greater,
        Greater,
    );
    test("0.0", "1/3+i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5+0.5i", "-2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5", "2/3", 10, 5, "0.10327#10", Greater, Equal);
    test("1.5-0.0i", "2/3", 10, 5, "0.10327#10", Greater, Equal);
    test("0.5", "1", 10, 5, "0.69336#10", Greater, Equal);
    test(
        "1.0+1.0i",
        "1",
        10,
        5,
        "-0.34668#10-0.781#5i",
        Less,
        Greater,
    );
    test(
        "1.5+0.5i",
        "-3/2-i/2",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        "4-i",
        20,
        20,
        "-0.79102039#20-3.1415939#20i",
        Greater,
        Less,
    );
    test(
        "0.75+1.0i",
        "5/4",
        20,
        20,
        "-0.45527315#20-1.0814075#20i",
        Greater,
        Greater,
    );
}

#[test]
fn test_ln_beta_complex_float_gaussian_rational_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.ln_beta_complex_float_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.ln_beta_complex_float_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .ln_beta_complex_float_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .ln_beta_complex_float_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.ln_beta_complex_float_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.ln_beta_complex_float_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Floor,
        Ceiling,
        "-2.076526642#27+1.708996996#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Ceiling,
        Floor,
        "-2.076526612#27+1.708996981#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Down,
        Up,
        "-2.076526612#27+1.708996996#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Up,
        Down,
        "-2.076526642#27+1.708996981#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Nearest,
        Nearest,
        "-2.076526612#27+1.708996981#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Floor,
        Ceiling,
        "-0.5274711847#27-15.72959709#27i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Ceiling,
        Floor,
        "-0.5274711773#27-15.72959721#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Down,
        Up,
        "-0.5274711773#27-15.72959721#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Up,
        Down,
        "-0.5274711847#27-15.72959709#27i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Nearest,
        Nearest,
        "-0.5274711773#27-15.72959721#27i",
        Greater,
        Less,
    );
    test("0.5", "1", Floor, Ceiling, "0.50#1", Less, Equal);
    test("0.5", "1", Ceiling, Floor, "1.0#1", Greater, Equal);
    test("0.5", "1", Down, Up, "0.50#1", Less, Equal);
    test("0.5", "1", Up, Down, "1.0#1", Greater, Equal);
    test("0.5", "1", Nearest, Nearest, "0.50#1", Less, Equal);
    test("0.0", "3/2", Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_prec_assign_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_complex_float_gaussian_rational_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.ln_beta_complex_float_gaussian_rational_round_assign_ref(&y, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_complex_float_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
        &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.ln_beta_complex_float_gaussian_rational_prec_round_assign(
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.ln_beta_complex_float_gaussian_rational_prec_round_assign_ref(
        &y, prec_re, prec_im, rm_re, rm_im,
    );
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .ln_beta_complex_float_gaussian_rational_prec_round(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
        x.clone()
            .ln_beta_complex_float_gaussian_rational_prec_round_val_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
        x.ln_beta_complex_float_gaussian_rational_prec_round_ref_val(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        ),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.real.is_nan()
        && !z.imaginary.is_nan()
        && x.imaginary != 0u32
        && y.imaginary() != 0u32
        && x.imaginary != -y.imaginary()
    {
        // - ln B(conj(x), conj(y)) = conj(ln B(x, y)), except on the branch cuts
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .ln_beta_complex_float_gaussian_rational_prec_round(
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
        let (w, _, o) =
            x.real
                .clone()
                .ln_abs_beta_float_rational_prec_round(y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
    }
    // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .ln_beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            );
        for (w, w_alt, o, o_alt) in
            [(&z.real, z_alt.real, o_re, o_re_alt), (&z.imaginary, z_alt.imaginary, o_im, o_im_alt)]
        {
            if w.is_nan() {
                assert!(w_alt.is_nan());
            } else if w_alt
                .get_exponent()
                .is_none_or(|e| *e >= Float::MIN_EXPONENT && *e <= Float::MAX_EXPONENT)
            {
                assert_eq!(w_alt, BigExponentFloat::from(w));
                assert_eq!(o_alt, o);
            } else {
                // The part overflows or underflows.
                assert!(
                    o != Equal
                        && (w.is_infinite()
                            || *w == 0u32
                            || w.get_exponent().unwrap().unsigned_abs()
                                == Float::MAX_EXPONENT.unsigned_abs())
                );
            }
        }
    }
}

#[test]
fn ln_beta_complex_float_gaussian_rational_prec_round_properties() {
    complex_float_gaussian_rational_ln_beta_part_precs_and_rms_gen()
        .test_properties(ln_beta_complex_float_gaussian_rational_prec_round_helper);
}

#[test]
fn ln_beta_complex_float_gaussian_rational_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
            &y, prec_re, prec_im, Nearest, Nearest,
        );
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.ln_beta_complex_float_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.ln_beta_complex_float_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone()
                .ln_beta_complex_float_gaussian_rational_prec(y.clone(), prec_re, prec_im),
            x.clone()
                .ln_beta_complex_float_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
            x.ln_beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
            x.ln_beta_complex_float_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}

#[test]
fn ln_beta_complex_float_gaussian_rational_round_properties() {
    complex_float_gaussian_rational_ln_beta_rms_gen().test_properties(|(x, y, rm_re, rm_im)| {
        let prec = max(
            max(
                x.real.get_prec().unwrap_or(1),
                x.imaginary.get_prec().unwrap_or(1),
            ),
            1,
        );
        let (z, o_re, o_im) = x.ln_beta_complex_float_gaussian_rational_prec_round_ref_ref(
            &y, prec, prec, rm_re, rm_im,
        );
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.ln_beta_complex_float_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.ln_beta_complex_float_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone()
                .ln_beta_complex_float_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .ln_beta_complex_float_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.ln_beta_complex_float_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.ln_beta_complex_float_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}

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
    complex_float_gaussian_rational_beta_part_precs_and_rms_gen,
    complex_float_gaussian_rational_beta_rms_gen, complex_float_gaussian_rational_part_precs_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_beta_complex_float_gaussian_rational_prec_round() {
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
        let (z, o_re, o_im) = x.beta_complex_float_gaussian_rational_prec_round_ref_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).beta_complex_float_gaussian_rational_prec_round_ref_ref({}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            y,
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.beta_complex_float_gaussian_rational_prec_round_assign(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_complex_float_gaussian_rational_prec_round_assign_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
        for (z, o_re, o_im) in [
            x.clone().beta_complex_float_gaussian_rational_prec_round(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone()
                .beta_complex_float_gaussian_rational_prec_round_val_ref(
                    &y, prec_re, prec_im, rm_re, rm_im,
                ),
            x.beta_complex_float_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.beta_complex_float_gaussian_rational_prec_round_ref_ref(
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
        "-0.031#1+0.12#1i",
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
        "-0.016#1+0.062#1i",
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
        "-0.016#1+0.12#1i",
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
        "-0.031#1+0.062#1i",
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
        "-0.016#1+0.12#1i",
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
        "-0.017273#10+0.125#5i",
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
        "-0.017242#10+0.121#5i",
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
        "-0.017242#10+0.125#5i",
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
        "-0.017273#10+0.121#5i",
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
        "-0.017273#10+0.125#5i",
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
        "-0.017270412530202076#53+0.12416960252434429715140806#80i",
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
        "-0.017270412530202072#53+0.12416960252434429715140796#80i",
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
        "-0.017270412530202072#53+0.12416960252434429715140806#80i",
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
        "-0.017270412530202076#53+0.12416960252434429715140796#80i",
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
        "-0.017270412530202076#53+0.12416960252434429715140796#80i",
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
        "-1.0#1+0.016#1i",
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
        "-0.50#1+0.0078#1i",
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
        "-0.50#1+0.016#1i",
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
        "-1.0#1+0.0078#1i",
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
        "-0.50#1+0.016#1i",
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
        "-0.59082#10+0.0132#5i",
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
        "-0.58984#10+0.0127#5i",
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
        "-0.58984#10+0.0132#5i",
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
        "-0.59082#10+0.0127#5i",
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
        "-0.58984#10+0.0127#5i",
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
        "-0.58995724530978422#53+0.012765087070274441420101330#80i",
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
        "-0.58995724530978411#53+0.012765087070274441420101317#80i",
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
        "-0.58995724530978411#53+0.012765087070274441420101330#80i",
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
        "-0.58995724530978422#53+0.012765087070274441420101317#80i",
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
        "-0.58995724530978422#53+0.012765087070274441420101330#80i",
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
    test(
        "1.5",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "1.1094#10",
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
        "1.1094#10",
        Greater,
        Equal,
    );
    test("0.5", "1", 10, 5, Exact, Exact, "2.0000#10", Equal, Equal);
    // - b is dyadic
    test(
        "1.0+1.0i",
        "1",
        10,
        5,
        Exact,
        Exact,
        "0.50000#10-0.500#5i",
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
        "0.29816341#20-0.55982399#20i",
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
        "0.79411793#20-1.3235302#20i",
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
        "-2.7692299#20",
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
        "-4.6240005e18#20i",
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
        "0.30000019#20-0.90000057#20i",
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
        "2.5548172#20-1.0033381e10000#20i",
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
        "-1.2513635e-334#20+2.0881944e-334#20i",
        Greater,
        Less,
    );
}

// A part of the result is 0 only because of a rational factor. The rows are not recorded for Azurite,
// which returns NaN for them.
#[test]
fn test_beta_complex_float_gaussian_rational_zero_part() {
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
        let (o_re_1, o_im_1) = z_1.beta_complex_float_gaussian_rational_prec_round_assign(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.beta_complex_float_gaussian_rational_prec_round_assign_ref(
            &y, prec_re, prec_im, rm_re, rm_im,
        );
        for (z, o_re, o_im) in [
            x.clone().beta_complex_float_gaussian_rational_prec_round(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.clone()
                .beta_complex_float_gaussian_rational_prec_round_val_ref(
                    &y, prec_re, prec_im, rm_re, rm_im,
                ),
            x.beta_complex_float_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            x.beta_complex_float_gaussian_rational_prec_round_ref_ref(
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
        Exact,
        "-0.45338154#20",
        Greater,
        Equal,
    );
}

#[test]
fn test_beta_complex_float_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) =
                z_1.beta_complex_float_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) =
                z_2.beta_complex_float_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone()
                    .beta_complex_float_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .beta_complex_float_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.beta_complex_float_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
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
        "-0.016#1+0.12#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        10,
        5,
        "-0.017273#10+0.125#5i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        53,
        80,
        "-0.017270412530202076#53+0.12416960252434429715140796#80i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        1,
        1,
        "-0.50#1+0.016#1i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        10,
        5,
        "-0.58984#10+0.0127#5i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        53,
        80,
        "-0.58995724530978422#53+0.012765087070274441420101330#80i",
        Less,
        Greater,
    );
    test("0.0", "1/3+i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5+0.5i", "-2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.5", "2/3", 10, 5, "1.1094#10", Greater, Equal);
    test("1.5-0.0i", "2/3", 10, 5, "1.1094#10", Greater, Equal);
    test("0.5", "1", 10, 5, "2.0000#10", Equal, Equal);
    test("1.0+1.0i", "1", 10, 5, "0.50000#10-0.500#5i", Equal, Equal);
    test("1.5+0.5i", "-3/2-i/2", 10, 5, "0.0", Equal, Equal);
    test("1.0i", "4-i", 20, 20, "-0.45338154#20", Greater, Equal);
    test(
        "0.75+1.0i",
        "5/4",
        20,
        20,
        "0.29816341#20-0.55982399#20i",
        Less,
        Less,
    );
}

#[test]
fn test_beta_complex_float_gaussian_rational_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.beta_complex_float_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.beta_complex_float_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .beta_complex_float_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .beta_complex_float_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.beta_complex_float_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.beta_complex_float_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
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
        "-0.01727041276#27+0.1241696030#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Ceiling,
        Floor,
        "-0.01727041253#27+0.1241696021#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Down,
        Up,
        "-0.01727041253#27+0.1241696030#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Up,
        Down,
        "-0.01727041276#27+0.1241696021#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "3/2+i/3",
        Nearest,
        Nearest,
        "-0.01727041253#27+0.1241696021#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Floor,
        Ceiling,
        "-0.5899572521#27+0.01276508707#27i",
        Less,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Ceiling,
        Floor,
        "-0.5899572447#27+0.01276508695#27i",
        Greater,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Down,
        Up,
        "-0.5899572447#27+0.01276508707#27i",
        Greater,
        Greater,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Up,
        Down,
        "-0.5899572521#27+0.01276508695#27i",
        Less,
        Less,
    );
    test(
        "-3.1415927+0.1i",
        "5/2-4i/7",
        Nearest,
        Nearest,
        "-0.5899572447#27+0.01276508707#27i",
        Greater,
        Greater,
    );
    test("0.5", "1", Floor, Ceiling, "2.0#1", Equal, Equal);
    test("0.5", "1", Ceiling, Floor, "2.0#1", Equal, Equal);
    test("0.5", "1", Down, Up, "2.0#1", Equal, Equal);
    test("0.5", "1", Up, Down, "2.0#1", Equal, Equal);
    test("0.5", "1", Nearest, Nearest, "2.0#1", Equal, Equal);
    test("0.0", "3/2", Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0.0", "3/2", Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign(y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_val_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_val(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign(y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_round_assign_ref(&y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_prec_assign_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn beta_complex_float_gaussian_rational_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("3/2+i/3").unwrap();
    x.beta_complex_float_gaussian_rational_round_assign_ref(&y, Floor, Exact);
}

// The beta function of `ComplexBigExponentFloat`s takes much time and memory if they are so large
// that its logarithm is large, too.
fn has_small_exponents(x: &ComplexFloat) -> bool {
    [&x.real, &x.imaginary]
        .into_iter()
        .all(|x| x.get_exponent().is_none_or(|e| e <= 1000))
}

#[allow(clippy::needless_pass_by_value)]
fn beta_complex_float_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.beta_complex_float_gaussian_rational_prec_round_ref_ref(
        &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.beta_complex_float_gaussian_rational_prec_round_assign(
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.beta_complex_float_gaussian_rational_prec_round_assign_ref(
        &y, prec_re, prec_im, rm_re, rm_im,
    );
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone().beta_complex_float_gaussian_rational_prec_round(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        x.clone()
            .beta_complex_float_gaussian_rational_prec_round_val_ref(
                &y, prec_re, prec_im, rm_re, rm_im,
            ),
        x.beta_complex_float_gaussian_rational_prec_round_ref_val(
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        x.beta_complex_float_gaussian_rational_prec_round_ref_ref(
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
    if !z.real.is_nan() {
        // - B(conj(x), conj(y)) = conj(B(x, y))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .beta_complex_float_gaussian_rational_prec_round(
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
        let (w, o) = x
            .real
            .clone()
            .beta_float_rational_prec_round(y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    // - agrees with `ComplexBigExponentFloat`, which never overflows or underflows
    if has_small_exponents(&x) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .beta_complex_big_exponent_float_gaussian_rational_prec_round_val_ref(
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
fn beta_complex_float_gaussian_rational_prec_round_properties() {
    complex_float_gaussian_rational_beta_part_precs_and_rms_gen()
        .test_properties(beta_complex_float_gaussian_rational_prec_round_helper);
}

#[test]
fn beta_complex_float_gaussian_rational_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.beta_complex_float_gaussian_rational_prec_round_ref_ref(
            &y, prec_re, prec_im, Nearest, Nearest,
        );
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.beta_complex_float_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.beta_complex_float_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone()
                .beta_complex_float_gaussian_rational_prec(y.clone(), prec_re, prec_im),
            x.clone()
                .beta_complex_float_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
            x.beta_complex_float_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
            x.beta_complex_float_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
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
fn beta_complex_float_gaussian_rational_round_properties() {
    complex_float_gaussian_rational_beta_rms_gen().test_properties(|(x, y, rm_re, rm_im)| {
        let prec = max(
            max(
                x.real.get_prec().unwrap_or(1),
                x.imaginary.get_prec().unwrap_or(1),
            ),
            1,
        );
        let (z, o_re, o_im) =
            x.beta_complex_float_gaussian_rational_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.beta_complex_float_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.beta_complex_float_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        for (z_alt, o_re_alt, o_im_alt) in [
            x.clone()
                .beta_complex_float_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .beta_complex_float_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.beta_complex_float_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.beta_complex_float_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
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

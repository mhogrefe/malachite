// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_root_s_part_precs_and_rms_gen, gaussian_rational_signed_part_precs_gen,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_root_s_gaussian_rational_prec_round() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(
                x.clone(),
                n,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(
                &x, n, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50+0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Ceiling,
        Floor,
        "1.0+0.25i",
        Greater,
        Less,
    );
    test("1/3-19i/7", -3, 1, 1, Down, Up, "0.50+0.50i", Less, Greater);
    test("1/3-19i/7", -3, 1, 1, Up, Down, "1.0+0.25i", Greater, Less);
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50+0.25i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50+0.332033849271906670155780284886i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0+0.33203384927190667015578028488548i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Down,
        Up,
        "0.50+0.332033849271906670155780284886i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Up,
        Down,
        "1.0+0.33203384927190667015578028488548i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50+0.33203384927190667015578028488548i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Floor,
        Ceiling,
        "0.63333761655033230907917834572331+0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Ceiling,
        Floor,
        "0.6333376165503323090791783457241+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Down,
        Up,
        "0.63333761655033230907917834572331+0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Up,
        Down,
        "0.6333376165503323090791783457241+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Nearest,
        Nearest,
        "0.6333376165503323090791783457241+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Floor,
        Ceiling,
        "0.6333370+0.33203384927190671i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Ceiling,
        Floor,
        "0.63333797+0.33203384927190666i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Down,
        Up,
        "0.6333370+0.33203384927190671i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Up,
        Down,
        "0.63333797+0.33203384927190666i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Nearest,
        Nearest,
        "0.63333797+0.33203384927190666i",
        Greater,
        Less,
    );
    test("0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", -2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", -1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", -2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", -3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 10, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1", 2, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1", 3, 10, 5, Nearest, Floor, "0.50+0.844i", Equal, Less);
    test("-1", -1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1", -2, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-1", -3, 10, 5, Nearest, Floor, "0.50-0.88i", Equal, Less);
    test(
        "-1",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.9512+0.297i",
        Greater,
        Less,
    );
    test("-1+i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 1, 10, 5, Nearest, Floor, "-1.0+1.0i", Equal, Equal);
    test("-1+i", 2, 10, 5, Nearest, Floor, "0.4551+1.06i", Less, Less);
    test(
        "-1+i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.79395+0.781i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "-1+i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.32178-0.781i",
        Less,
        Less,
    );
    test(
        "-1+i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988-0.656i",
        Less,
        Less,
    );
    test(
        "-1+i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0059+0.234i",
        Less,
        Less,
    );
    test("3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3", 1, 10, 5, Nearest, Floor, "3.0", Equal, Equal);
    test("3", 2, 10, 5, Nearest, Floor, "1.7324", Greater, Equal);
    test("3", 3, 10, 5, Nearest, Floor, "1.441", Less, Equal);
    test("3", -1, 10, 5, Nearest, Floor, "0.33350", Greater, Equal);
    test("3", -2, 10, 5, Nearest, Floor, "0.57715", Less, Equal);
    test("3", -3, 10, 5, Nearest, Floor, "0.6934", Less, Equal);
    test("3", 10, 10, 5, Nearest, Floor, "1.1152", Less, Equal);
    test("-3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-3", 1, 10, 5, Nearest, Floor, "-3.0", Equal, Equal);
    test("-3", 2, 10, 5, Nearest, Floor, "1.69i", Equal, Less);
    test("-3", 3, 10, 5, Nearest, Floor, "0.7207+1.19i", Less, Less);
    test("-3", -1, 10, 5, Nearest, Floor, "-0.33350", Less, Equal);
    test("-3", -2, 10, 5, Nearest, Floor, "-0.594i", Equal, Less);
    test("-3", -3, 10, 5, Nearest, Floor, "0.3467-0.62i", Less, Less);
    test("-3", 10, 10, 5, Nearest, Floor, "1.0605+0.344i", Less, Less);
    test("-8", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8", 1, 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test("-8", 2, 10, 5, Nearest, Floor, "2.75i", Equal, Less);
    test("-8", 3, 10, 5, Nearest, Floor, "1.0+1.69i", Equal, Less);
    test("-8", -1, 10, 5, Nearest, Floor, "-0.12", Equal, Equal);
    test("-8", -2, 10, 5, Nearest, Floor, "-0.359i", Equal, Less);
    test("-8", -3, 10, 5, Nearest, Floor, "0.25-0.44i", Equal, Less);
    test("-8", 10, 10, 5, Nearest, Floor, "1.1699+0.38i", Less, Less);
    test("8/27", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8/27", 1, 10, 5, Nearest, Floor, "0.29639", Greater, Equal);
    test("8/27", 2, 10, 5, Nearest, Floor, "0.54395", Less, Equal);
    test("8/27", 3, 10, 5, Nearest, Floor, "0.66699", Greater, Equal);
    test("8/27", -1, 10, 5, Nearest, Floor, "3.38", Equal, Equal);
    test("8/27", -2, 10, 5, Nearest, Floor, "1.8379", Greater, Equal);
    test("8/27", -3, 10, 5, Nearest, Floor, "1.5", Equal, Equal);
    test("8/27", 10, 10, 5, Nearest, Floor, "0.88574", Greater, Equal);
    test("-8/27", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8/27", 1, 10, 5, Nearest, Floor, "-0.29639", Less, Equal);
    test("-8/27", 2, 10, 5, Nearest, Floor, "0.531i", Equal, Less);
    test(
        "-8/27",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.33350+0.562i",
        Greater,
        Less,
    );
    test("-8/27", -1, 10, 5, Nearest, Floor, "-3.38", Equal, Equal);
    test("-8/27", -2, 10, 5, Nearest, Floor, "-1.88i", Equal, Less);
    test(
        "-8/27",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.75-1.31i",
        Equal,
        Less,
    );
    test(
        "-8/27",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.8418+0.266i",
        Less,
        Less,
    );
    test("i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("i", 2, 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test(
        "i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test("i", -1, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("i", -2, 10, 5, Nearest, Floor, "0.7070-0.719i", Less, Less);
    test(
        "i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621-0.50i",
        Greater,
        Equal,
    );
    test("i", 10, 10, 5, Nearest, Floor, "0.98730+0.16i", Less, Less);
    test("-8i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8i", 1, 10, 5, Nearest, Floor, "-8.0i", Equal, Equal);
    test("-8i", 2, 10, 5, Nearest, Floor, "2.0-2.0i", Equal, Equal);
    test(
        "-8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.7324-1.0i",
        Greater,
        Equal,
    );
    test("-8i", -1, 10, 5, Nearest, Floor, "0.12i", Equal, Equal);
    test("-8i", -2, 10, 5, Nearest, Floor, "0.25+0.25i", Equal, Equal);
    test(
        "-8i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.43311+0.25i",
        Greater,
        Equal,
    );
    test(
        "-8i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.2168-0.195i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/2+i/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.328i",
        Equal,
        Less,
    );
    test(
        "1/2+i/3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.7422+0.22i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.828+0.164i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.3848-0.938i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.234-0.38i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.1621-0.234i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.94824+0.055i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-7/5-i/9",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.4004-0.113i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.046936-1.19i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.58496-0.969i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.70996+0.055i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.033386+0.812i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.4668+0.75i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.9863-0.31i",
        Less,
        Less,
    );
    test("-2+2i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2+2i", 1, 10, 5, Nearest, Floor, "-2.0+2.0i", Equal, Equal);
    test(
        "-2+2i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.64355+1.5i",
        Less,
        Less,
    );
    test("-2+2i", 3, 10, 5, Nearest, Floor, "1.0+1.0i", Equal, Equal);
    test(
        "-2+2i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.25-0.25i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.2275-0.562i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.078+0.25i",
        Less,
        Less,
    );
    test("3/4-i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3/4-i", 1, 10, 5, Nearest, Floor, "0.75-1.0i", Equal, Equal);
    test("3/4-i", 2, 10, 5, Nearest, Floor, "1.0-0.50i", Equal, Equal);
    test(
        "3/4-i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0254-0.328i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.47998+0.62i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.79980+0.391i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.8848+0.281i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0176-0.0977i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/1000003+i/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0002e-6+0.141i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.26709+0.266i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.45264+0.25i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.00004900-7.0i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.871-1.88i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.66-0.969i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.81348+0.12i",
        Greater,
        Less,
    );
    test("-3+4i", 2, 20, 20, Exact, Exact, "1.0+2.0i", Equal, Equal);
    test("-1/4", -2, 20, 20, Exact, Exact, "-2.0i", Equal, Equal);
    test("i", -1, 20, 20, Exact, Exact, "-1.0i", Equal, Equal);
}

#[test]
fn test_root_s_gaussian_rational_prec() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::root_s_gaussian_rational_prec(x.clone(), n, prec_re, prec_im),
            ComplexBigExponentFloat::root_s_gaussian_rational_prec_ref(&x, n, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", -3, 1, 1, "0.50+0.25i", Less, Less);
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        "0.50+0.33203384927190667015578028488548i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        "0.6333376165503323090791783457241+0.25i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        "0.63333797+0.33203384927190666i",
        Greater,
        Less,
    );
    test("0", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", -2, 10, 5, "1.0", Equal, Equal);
    test("1", -3, 10, 5, "1.0", Equal, Equal);
    test("-1", -2, 10, 5, "-1.0i", Equal, Equal);
    test("-1", -3, 10, 5, "0.50-0.88i", Equal, Less);
    test("-1+i", -2, 10, 5, "0.32178-0.781i", Less, Less);
    test("-1+i", -3, 10, 5, "0.62988-0.62i", Less, Greater);
    test("3", -2, 10, 5, "0.57715", Less, Equal);
    test("3", -3, 10, 5, "0.6934", Less, Equal);
    test("-3", -2, 10, 5, "-0.562i", Equal, Greater);
    test("-3", -3, 10, 5, "0.3467-0.594i", Less, Greater);
    test("-8", -2, 10, 5, "-0.359i", Equal, Less);
    test("-8", -3, 10, 5, "0.25-0.44i", Equal, Less);
    test("8/27", -2, 10, 5, "1.8379", Greater, Equal);
    test("8/27", -3, 10, 5, "1.5", Equal, Equal);
    test("-8/27", -2, 10, 5, "-1.81i", Equal, Greater);
    test("-8/27", -3, 10, 5, "0.75-1.31i", Equal, Less);
    test("i", -2, 10, 5, "0.7070-0.719i", Less, Less);
    test("i", -3, 10, 5, "0.86621-0.50i", Greater, Equal);
    test("-8i", -2, 10, 5, "0.25+0.25i", Equal, Equal);
    test("-8i", -3, 10, 5, "0.43311+0.25i", Greater, Equal);
    test("1/2+i/3", -2, 10, 5, "1.234-0.38i", Less, Less);
    test("1/2+i/3", -3, 10, 5, "1.1621-0.234i", Less, Less);
    test("-7/5-i/9", -2, 10, 5, "0.033386+0.844i", Less, Greater);
    test("-7/5-i/9", -3, 10, 5, "0.4668+0.75i", Greater, Less);
    test("-2+2i", -2, 10, 5, "0.2275-0.562i", Less, Less);
    test("-2+2i", -3, 10, 5, "0.50-0.50i", Equal, Equal);
    test("3/4-i", -2, 10, 5, "0.79980+0.406i", Less, Greater);
    test("3/4-i", -3, 10, 5, "0.8848+0.281i", Greater, Less);
    test("1/1000003+i/7", -2, 10, 5, "1.871-1.88i", Greater, Less);
    test("1/1000003+i/7", -3, 10, 5, "1.66-0.969i", Less, Less);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec(x, 3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_ref(&x, 3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec(x, 3, 10, 0);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::root_s_gaussian_rational_prec_ref(&x, 3, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_gaussian_rational_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(
        &x, n, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(
        x.clone(),
        n,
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
    if n == 0 {
        // - the 0th root is NaN
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
        assert_eq!(o_re, Equal);
        assert_eq!(o_im, Equal);
        return;
    }
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
            &x,
            &GaussianRational::from(Rational::from_signeds(1, n)),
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
    if o_re == Equal
        && o_im == Equal
        && z.real.is_finite()
        && z.imaginary.is_finite()
        && n > 0
        && n < 30
    {
        // - an exact root can be raised to the power of n
        assert_eq!(GaussianRational::try_from(&z).unwrap().pow(n), x);
    }
    if z.imaginary != 0u32 && !z.imaginary.is_nan() && !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::root_s_gaussian_rational_prec_round(
                (&x).conjugate(),
                n,
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt.real.is_nan(), z.real.is_nan());
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, z);
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn root_s_gaussian_rational_prec_round_properties() {
    gaussian_rational_root_s_part_precs_and_rms_gen()
        .test_properties(root_s_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_gaussian_rational_prec_helper(
    (x, n, prec_re, prec_im): (GaussianRational, i64, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::root_s_gaussian_rational_prec_ref(&x, n, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::root_s_gaussian_rational_prec(x.clone(), n, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::root_s_gaussian_rational_prec_round_ref(
            &x, n, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn root_s_gaussian_rational_prec_properties() {
    gaussian_rational_signed_part_precs_gen().test_properties(root_s_gaussian_rational_prec_helper);
}

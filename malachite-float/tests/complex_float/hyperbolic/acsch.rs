// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::hyperbolic::traits::{Acsch, AcschAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_acsch_part_precs_and_rms_gen, complex_float_acsch_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_acsch_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.acsch_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().acsch_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.acsch_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "0.031#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.031#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.031#1+0.37043212068316156444830567331344#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062#1+0.37043212068316156444830567331304#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031#1+0.37043212068316156444830567331344#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062#1+0.37043212068316156444830567331304#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.062#1+0.37043212068316156444830567331344#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.047659317226577546156259729927737#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.047659317226577546156259729927787#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.047659317226577546156259729927737#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.047659317226577546156259729927787#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.047659317226577546156259729927737#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.047659278#20+0.37043212068316161#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.047659338#20+0.37043212068316156#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.047659278#20+0.37043212068316161#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.047659338#20+0.37043212068316156#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.047659338#20+0.37043212068316156#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "-0.0i",
        Equal,
        Equal,
    );
    test("NaN-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.88184#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184#10",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.88184#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.88184#10",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-1.62#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "1.56#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.53027#10-0.453#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.53027#10+0.438#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.48145#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.48145#10",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.32764#10",
        Less,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.39648#10-0.188#5i",
        Greater,
        Less,
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.48145#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0605#10+0.656#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "69.375#10+0.781#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-1.4434#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.12122#10-0.164#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.69727#10-0.688#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.71777#10-0.906#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.25488#10+0.242#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.34424#10+0.312#5i",
        Greater,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "-0.422#5i", Equal, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+0.328#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "-0.133#5i", Equal, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.531#5i",
        Equal,
        Less,
    );
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.48145#10",
        Greater,
        Equal,
    );
    test("0.5", 10, 5, Nearest, Floor, "1.4434#10-0.0i", Less, Equal);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4434#10",
        Greater,
        Equal,
    );
    test(
        "0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.3164#10-1.62#5i",
        Less,
        Less,
    );
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3164#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.58301#10-0.312#5i",
        Less,
        Less,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+1.56#5i",
        Equal,
        Less,
    );
    test("0.0", 20, 20, Exact, Exact, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 20, 20, Exact, Exact, "-Infinity-0.0i", Equal, Equal);
    test("Infinity*i", 20, 20, Exact, Exact, "-0.0i", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN-0.0i", Equal, Equal);
}

#[test]
fn test_acsch_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.acsch_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().acsch_prec(prec_re, prec_im),
                x.acsch_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.062#1+0.37043212068316156444830567331344#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.047659317226577546156259729927737#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.047659338#20+0.37043212068316156#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-0.0", Equal, Equal);
    test("0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("1.0", 10, 5, "0.88184#10-0.0i", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.88184#10", Greater, Equal);
    test("-1.0", 10, 5, "-0.88184#10-0.0i", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.88184#10", Less, Equal);
    test("1.0i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-1.0i", 10, 5, "1.56#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.53027#10-0.453#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.53027#10+0.453#5i", Greater, Greater);
    test("-2.0", 10, 5, "-0.48145#10-0.0i", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-0.48145#10", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-0.32764#10", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.39648#10-0.188#5i", Greater, Less);
    test("2.0", 10, 5, "0.48145#10-0.0i", Greater, Equal);
    test("0.5-0.5i", 10, 5, "1.0605#10+0.656#5i", Less, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "69.375#10+0.781#5i", Less, Less);
    test("-0.5", 10, 5, "-1.4434#10-0.0i", Greater, Equal);
    test("3.0+4.0i", 10, 5, "0.12122#10-0.156#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.69727#10-0.656#5i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.71777#10-0.875#5i", Less, Greater);
    test("2.0-2.0i", 10, 5, "0.25488#10+0.242#5i", Less, Less);
    test("-1.5-1.5i", 10, 5, "-0.34424#10+0.312#5i", Greater, Less);
    test("2.5i", 10, 5, "-0.406#5i", Equal, Greater);
    test("-0.0-3.0i", 10, 5, "-0.0+0.344#5i", Equal, Greater);
    test("Infinity+1.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "-0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-0.0", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("8.0i", 10, 5, "-0.125#5i", Equal, Greater);
    test("-0.0+2.0i", 10, 5, "-0.0-0.531#5i", Equal, Less);
    test("2.0-0.0i", 10, 5, "0.48145#10", Greater, Equal);
    test("0.5", 10, 5, "1.4434#10-0.0i", Less, Equal);
    test("-0.5-0.0i", 10, 5, "-1.4434#10", Greater, Equal);
    test("0.5i", 10, 5, "1.3164#10-1.56#5i", Less, Greater);
    test("-0.0-0.5i", 10, 5, "-1.3164#10+1.56#5i", Greater, Less);
    test("1.25+0.75i", 10, 5, "0.58301#10-0.312#5i", Less, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "-0.0+1.56#5i", Equal, Less);
}

#[test]
fn test_acsch_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.acsch_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().acsch_round(rm_re, rm_im),
            x.acsch_round_ref(rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "0.04765931703#27+0.3704321235#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.04765931750#27+0.3704321198#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.04765931703#27+0.3704321235#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.04765931750#27+0.3704321198#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.04765931703#27+0.3704321198#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "-0.0", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("-Infinity-Infinity*i", Nearest, Floor, "-0.0", Equal, Equal);
    test("0.0", Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", Nearest, Floor, "-Infinity-0.0i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-Infinity", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1-0.0i", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1", Greater, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1", Less, Equal);
    test("1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test(
        "-1.0+1.0i",
        Nearest,
        Floor,
        "-0.50#1-0.50#1i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        Nearest,
        Floor,
        "-0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test("-2.0", Nearest, Floor, "-0.50#1-0.0i", Less, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-0.50#1", Less, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-0.38#2", Less, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-0.50#1-0.25#1i", Less, Less);
    test("2.0", Nearest, Floor, "0.50#1-0.0i", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "69.00#7+0.7812#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "0.12#2-0.19#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "0.688#4-0.688#4i", Less, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.688#4-0.938#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", Nearest, Floor, "0.25#1+0.12#1i", Less, Less);
    test("-1.5-1.5i", Nearest, Floor, "-0.38#2+0.25#2i", Less, Less);
    test("2.5i", Nearest, Floor, "-0.44#3i", Equal, Less);
    test("-0.0-3.0i", Nearest, Floor, "-0.0+0.25#2i", Equal, Less);
    test("Infinity+1.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity-1.0i", Nearest, Floor, "-0.0", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "-0.0", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("8.0i", Nearest, Floor, "-0.25#1i", Equal, Less);
    test("-0.0+2.0i", Nearest, Floor, "-0.0-1.0#1i", Equal, Less);
    test("2.0-0.0i", Nearest, Floor, "0.50#1", Greater, Equal);
    test("0.5", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("-0.5-0.0i", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("0.5i", Nearest, Floor, "1.0#1-2.0#1i", Less, Less);
    test("-0.0-0.5i", Nearest, Floor, "-1.0#1+1.0#1i", Greater, Less);
    test(
        "1.25+0.75i",
        Nearest,
        Floor,
        "0.62#3-0.31#3i",
        Greater,
        Less,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity+NaN*i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("-0.0-1.0i", Nearest, Floor, "-0.0+1.0#1i", Equal, Less);
}

#[test]
#[should_panic]
fn acsch_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec(0, 10);
}

#[test]
#[should_panic]
fn acsch_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn acsch_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn acsch_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec(10, 0);
}

#[test]
#[should_panic]
fn acsch_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn acsch_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn acsch_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_round(Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_round(Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsch_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn acsch_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.acsch_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acsch_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acsch_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .acsch_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).acsch_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x != 0u32 {
        // - f(x) = iacsc(ix)
        let ix = ComplexFloat {
            real: -&x.imaginary,
            imaginary: x.real.clone(),
        };
        let (y, o_im_alt, o_re_alt) = ix.acsc_prec_round_ref(prec_im, prec_re, rm_im, -rm_re);
        let z_alt = ComplexFloat {
            real: -y.imaginary,
            imaginary: y.real,
        };
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the function of a `Float` on the real axis
    if x.imaginary == 0u32 && !x.real.is_nan() && x.real != 0u32 {
        let (y, o) = x.real.acsch_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if !(x.real == 0u32 && x.real.is_sign_negative()
        || x.imaginary == 0u32 && x.imaginary.is_sign_negative())
        && !x.real.is_nan()
        && !x.imaginary.is_nan()
        && x != 0u32
    {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).acsch_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn acsch_prec_round_properties() {
    complex_float_acsch_part_precs_and_rms_gen().test_properties(acsch_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acsch_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.acsch_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acsch_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acsch_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.acsch_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn acsch_prec_properties() {
    complex_float_part_precs_gen().test_properties(acsch_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acsch_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.acsch_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acsch_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [x.clone().acsch_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.acsch_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn acsch_round_properties() {
    complex_float_acsch_rms_gen().test_properties(acsch_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn acsch_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acsch_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).acsch_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E+7-1.928i",
        Greater,
        Less,
    );
    test("1.0E-100000000i", Down, Up, "1.0E+7-1.928i", Less, Less);
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "1.1E+7-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.1E+7-1.920i",
        Greater,
        Greater,
    );
    test("1.0E-100000000", Floor, Ceiling, "1.0E+7-0.0i", Less, Equal);
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.1E+7-0.0i",
        Greater,
        Equal,
    );
    test("1.0E-100000000", Down, Up, "1.0E+7-0.0i", Less, Equal);
    test("1.0E-100000000", Up, Down, "1.1E+7-0.0i", Greater, Equal);
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.1E+7-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E+7-0.c90i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E+7-0.c94i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.0E+7-0.c94i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.1E+7-0.c90i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.1E+7-0.c90i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E+7-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "1.0E+7-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.1E+7-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.1E+7-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "1.0E+7-f.fcE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.1E+7-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "1.0E+7-1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.1E+7-f.fcE-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.1E+7-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-5.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "-1.1E+7-0.8a4i",
        Less,
        Greater,
    );
    test(
        "-5.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "-1.0E+7-0.8a8i",
        Greater,
        Less,
    );
    test(
        "-5.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "-1.0E+7-0.8a8i",
        Greater,
        Less,
    );
    test(
        "-5.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "-1.1E+7-0.8a4i",
        Less,
        Greater,
    );
    test(
        "-5.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "-1.1E+7-0.8a4i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-50000001-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-50000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "f.8E-50000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "1.0E-50000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-50000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "f.8E-50000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "1.0E-50000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0i",
        Down,
        Up,
        "f.8E-50000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Up,
        Down,
        "1.0E-50000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "1.0E-50000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-100000001-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-100000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Down,
        Up,
        "f.8E-100000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Up,
        Down,
        "1.0E-100000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.e0-b.50E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.e8-b.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.e0-b.54E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.e8-b.50E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.e0-b.50E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "-0.e8+b.54E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.e0+b.50E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Down,
        Up,
        "-0.e0+b.54E-100000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Up,
        Down,
        "-0.e8+b.50E-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "-0.e0+b.50E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Floor,
        Ceiling,
        "0.e0-b.50E-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Ceiling,
        Floor,
        "0.e8-b.54E-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Down,
        Up,
        "0.e0-b.54E-200000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Up,
        Down,
        "0.e8-b.50E-200000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Nearest,
        Nearest,
        "0.e0-b.50E-200000001i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+1.4i",
        Floor,
        Ceiling,
        "3.2E-100000000-0.ed4i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+1.4i",
        Ceiling,
        Floor,
        "3.4E-100000000-0.ed8i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+1.4i",
        Down,
        Up,
        "3.2E-100000000-0.ed8i",
        Less,
        Less,
    );
    test(
        "3.0E-100000000+1.4i",
        Up,
        Down,
        "3.4E-100000000-0.ed4i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+1.4i",
        Nearest,
        Nearest,
        "3.4E-100000000-0.ed8i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000-1.4i",
        Floor,
        Ceiling,
        "3.2E-100000000+0.ed8i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000-1.4i",
        Ceiling,
        Floor,
        "3.4E-100000000+0.ed4i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000-1.4i",
        Down,
        Up,
        "3.2E-100000000+0.ed8i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000-1.4i",
        Up,
        Down,
        "3.4E-100000000+0.ed4i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000-1.4i",
        Nearest,
        Nearest,
        "3.4E-100000000+0.ed8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Floor,
        Ceiling,
        "4.8E-100000001-0.860i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Ceiling,
        Floor,
        "4.cE-100000001-0.864i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Down,
        Up,
        "4.8E-100000001-0.864i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Up,
        Down,
        "4.cE-100000001-0.860i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Nearest,
        Nearest,
        "4.8E-100000001-0.860i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.78-3.93E-100000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.7c-3.94E-100000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
        Down,
        Up,
        "0.78-3.94E-100000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
        Up,
        Down,
        "0.7c-3.93E-100000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.7c-3.94E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+0.8i",
        Floor,
        Ceiling,
        "1.5-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Ceiling,
        Floor,
        "1.6-1.928i",
        Greater,
        Less,
    );
    test("1.0E-100000000+0.8i", Down, Up, "1.5-1.928i", Less, Less);
    test(
        "1.0E-100000000+0.8i",
        Up,
        Down,
        "1.6-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Nearest,
        Nearest,
        "1.5-1.920i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.7-1.c98E-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.8-1.ca0E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Down,
        Up,
        "1.7-1.ca0E-100000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Up,
        Down,
        "1.8-1.c98E-100000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.7-1.ca0E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000i",
        Floor,
        Ceiling,
        "-1.000E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E+100000000i",
        Ceiling,
        Floor,
        "-1.008E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E+100000000i",
        Down,
        Up,
        "-1.008E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E+100000000i",
        Up,
        Down,
        "-1.000E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E+100000000i",
        Nearest,
        Nearest,
        "-1.000E-100000000i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+100000000",
        Floor,
        Ceiling,
        "-1.0E-100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E+100000000",
        Ceiling,
        Floor,
        "-f.8E-100000001-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0E+100000000",
        Down,
        Up,
        "-f.8E-100000001-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0E+100000000",
        Up,
        Down,
        "-1.0E-100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E+100000000",
        Nearest,
        Nearest,
        "-1.0E-100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0+1.0E+100000000i",
        Floor,
        Ceiling,
        "f.8E-200000001-f.fcE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-200000000-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+100000000i",
        Down,
        Up,
        "f.8E-200000001-1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+100000000i",
        Up,
        Down,
        "1.0E-200000000-f.fcE-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+100000000i",
        Nearest,
        Nearest,
        "1.0E-200000000-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "-1.0E-100000000-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "-f.8E-100000001-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000+1.0i",
        Down,
        Up,
        "-f.8E-100000001-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000+1.0i",
        Up,
        Down,
        "-1.0E-100000000-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "-1.0E-100000000-1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "8.0E-100000001-7.feE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Ceiling,
        Floor,
        "8.8E-100000001-8.00E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Down,
        Up,
        "8.0E-100000001-8.00E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Up,
        Down,
        "8.8E-100000001-7.feE-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Nearest,
        Nearest,
        "8.0E-100000001-8.00E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "-1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.008E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Down,
        Up,
        "-1.008E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Up,
        Down,
        "1.0E-268435456-1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Nearest,
        Nearest,
        "-1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Down,
        Up,
        "f.8E-100000001-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0E-100000000-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-0.0i",
        Greater,
        Greater,
    );
    test(
        "-5.0E+100000000+3.0E+100000000i",
        Floor,
        Ceiling,
        "-2.6E-100000001-1.690E-100000001i",
        Less,
        Greater,
    );
    test(
        "-5.0E+100000000+3.0E+100000000i",
        Ceiling,
        Floor,
        "-2.4E-100000001-1.698E-100000001i",
        Greater,
        Less,
    );
    test(
        "-5.0E+100000000+3.0E+100000000i",
        Down,
        Up,
        "-2.4E-100000001-1.698E-100000001i",
        Greater,
        Less,
    );
    test(
        "-5.0E+100000000+3.0E+100000000i",
        Up,
        Down,
        "-2.6E-100000001-1.690E-100000001i",
        Less,
        Greater,
    );
    test(
        "-5.0E+100000000+3.0E+100000000i",
        Nearest,
        Nearest,
        "-2.6E-100000001-1.698E-100000001i",
        Less,
        Less,
    );
    test("0.c+1.4i", Floor, Ceiling, "0.68-0.928i", Less, Greater);
    test("0.c+1.4i", Ceiling, Floor, "0.6c-0.92ci", Greater, Less);
    test("0.c+1.4i", Down, Up, "0.68-0.92ci", Less, Less);
    test("0.c+1.4i", Up, Down, "0.6c-0.928i", Greater, Greater);
    test("0.c+1.4i", Nearest, Nearest, "0.68-0.92ci", Less, Less);
    test("1.e-2.2i", Floor, Ceiling, "0.3c+0.42ai", Less, Greater);
    test("1.e-2.2i", Ceiling, Floor, "0.3e+0.428i", Greater, Less);
    test("1.e-2.2i", Down, Up, "0.3c+0.42ai", Less, Greater);
    test("1.e-2.2i", Up, Down, "0.3e+0.428i", Greater, Less);
    test(
        "1.e-2.2i",
        Nearest,
        Nearest,
        "0.3e+0.42ai",
        Greater,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Floor,
        Ceiling,
        "1.0E-6-1.920i",
        Less,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Ceiling,
        Floor,
        "1.1E-6-1.928i",
        Greater,
        Less,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Down,
        Up,
        "1.0E-6-1.928i",
        Less,
        Less,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Up,
        Down,
        "1.1E-6-1.920i",
        Greater,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Nearest,
        Nearest,
        "1.0E-6-1.920i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.c0-0.924i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.c8-0.928i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.c0-0.928i",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.c8-0.924i",
        Greater,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.c0-0.928i",
        Less,
        Less,
    );
}

#[test]
fn test_acsch() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.acsch_assign();
        for z in [x.clone().acsch(), (&x).acsch(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.04765931703#27+0.3704321198#27i");
    test("NaN", "NaN-0.0i");
    test("NaN-0.0i", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-0.0i");
    test("NaN-Infinity*i", "0.0");
    test("Infinity", "-0.0i");
    test("Infinity-0.0i", "0.0");
    test("Infinity-2.0i", "0.0");
    test("Infinity+Infinity*i", "-0.0i");
    test("Infinity+NaN*i", "-0.0i");
    test("-Infinity", "-0.0-0.0i");
    test("-Infinity-0.0i", "-0.0");
    test("-Infinity+1.0i", "-0.0-0.0i");
    test("-Infinity-Infinity*i", "-0.0");
    test("0.0", "Infinity-0.0i");
    test("-0.0", "-Infinity-0.0i");
    test("-0.0i", "Infinity");
    test("-0.0-0.0i", "-Infinity");
    test("1.0", "1.0#1-0.0i");
    test("1.0-0.0i", "1.0#1");
    test("-1.0", "-1.0#1-0.0i");
    test("-1.0-0.0i", "-1.0#1");
    test("1.0i", "-2.0#1i");
    test("-1.0i", "2.0#1i");
    test("-1.0+1.0i", "-0.50#1-0.50#1i");
    test("-1.0-1.0i", "-0.50#1+0.50#1i");
    test("-2.0", "-0.50#1-0.0i");
    test("-2.0-0.0i", "-0.50#1");
    test("-3.0-0.0i", "-0.38#2");
    test("-2.0+1.0i", "-0.50#1-0.12#1i");
    test("2.0", "0.50#1-0.0i");
    test("0.5-0.5i", "1.0#1+0.50#1i");
    test("-0.5", "-1.0#1-0.0i");
    test("3.0+4.0i", "0.12#2-0.19#2i");
    test("0.6+0.8i", "0.688#4-0.688#4i");
    test("-0.4+0.8i", "-0.688#4-0.875#4i");
    test("2.0-2.0i", "0.25#1+0.25#1i");
    test("-1.5-1.5i", "-0.38#2+0.38#2i");
    test("2.5i", "-0.44#3i");
    test("-0.0-3.0i", "-0.0+0.38#2i");
    test("Infinity+1.0i", "-0.0i");
    test("-Infinity-1.0i", "-0.0");
    test("2.0+Infinity*i", "-0.0i");
    test("-2.0-Infinity*i", "-0.0");
    test("-Infinity+Infinity*i", "-0.0-0.0i");
    test("8.0i", "-0.12#1i");
    test("-0.0+2.0i", "-0.0-0.50#1i");
    test("2.0-0.0i", "0.50#1");
    test("0.5", "1.0#1-0.0i");
    test("-0.5-0.0i", "-1.0#1");
    test("0.5i", "1.0#1-2.0#1i");
    test("-0.0-0.5i", "-1.0#1+2.0#1i");
    test("1.25+0.75i", "0.62#3-0.31#3i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN-0.0i");
    test("-0.0+NaN*i", "NaN+NaN*i");
    test("NaN+Infinity*i", "-0.0i");
    test("-Infinity+NaN*i", "-0.0-0.0i");
    test("-0.0-1.0i", "-0.0+2.0#1i");
}

#[allow(clippy::needless_pass_by_value)]
fn acsch_helper(x: ComplexFloat) {
    let z = (&x).acsch();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.acsch_assign();
    for z_alt in [x.clone().acsch(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.acsch_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn acsch_properties() {
    complex_float_gen().test_properties(acsch_helper);
}

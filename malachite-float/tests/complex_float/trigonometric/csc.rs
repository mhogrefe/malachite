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
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::{Csc, CscAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen, complex_float_tanh_part_precs_and_rms_gen,
    complex_float_tanh_rms_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_csc_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.csc_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.csc_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.csc_prec_round(prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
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
        "0.031#1+0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.062#1+0.12#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.031#1+0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.062#1+0.12#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.031#1+0.12#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.031#1+0.12502196226781958871195792623920#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062#1+0.12502196226781958871195792623900#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031#1+0.12502196226781958871195792623920#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062#1+0.12502196226781958871195792623900#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031#1+0.12502196226781958871195792623900#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.043667945960102242763967031883059#100+0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.043667945960102242763967031883109#100+0.12#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.043667945960102242763967031883059#100+0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.043667945960102242763967031883109#100+0.12#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.043667945960102242763967031883059#100+0.12#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.043667912#20+0.12502196226781961#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.043667972#20+0.12502196226781959#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.043667912#20+0.12502196226781961#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.043667972#20+0.12502196226781959#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.043667972#20+0.12502196226781959#53i",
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
    test("Infinity", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
    test("0.0", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.1875#10-0.0i", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.1875#10", Less, Equal);
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.1875#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1875#10",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-0.875#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.844#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.62109#10-0.312#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.62109#10+0.297#5i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.0996#10", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0996#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.0859#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.63574#10+0.219#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0996#10", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0781#10+0.906#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-2.0859#10-0.0i",
        Less,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0051727#10+0.0352#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.67969#10-0.656#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.54688#10-0.875#5i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("0.0-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.281#5i",
        Equal,
        Less,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "0.266#5i", Equal, Less);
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
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6836#10-0.781#5i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "Infinity+NaN*i", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN-0.0i", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    test("-Infinity*i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("1.0+Infinity*i", 10, 1, Exact, Exact, "-0.0i", Equal, Equal);
    test("NaN+2.0i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "-0.50#1i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "1.0996#10", Less, Equal);
}

#[test]
fn test_csc_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.csc_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.csc_prec_ref(prec_re, prec_im),
                x.csc_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.031#1+0.12#1i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.031#1+0.12502196226781958871195792623900#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.043667945960102242763967031883059#100+0.12#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.043667972#20+0.12502196226781959#53i",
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
    test("Infinity", 10, 5, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-0.0", Equal, Equal);
    test("0.0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "1.1875#10-0.0i", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.1875#10", Less, Equal);
    test("-1.0", 10, 5, "-1.1875#10-0.0i", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.1875#10", Greater, Equal);
    test("1.0i", 10, 5, "-0.844#5i", Equal, Greater);
    test("-1.0i", 10, 5, "0.844#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.62109#10-0.297#5i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "-0.62109#10+0.297#5i", Greater, Less);
    test("-2.0", 10, 5, "-1.0996#10", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-1.0996#10-0.0i", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-7.0859#10-0.0i", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-0.63574#10+0.219#5i", Less, Less);
    test("2.0", 10, 5, "1.0996#10", Less, Equal);
    test("0.5-0.5i", 10, 5, "1.0781#10+0.906#5i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, "-2.0859#10-0.0i", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.0051727#10+0.0371#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.67969#10-0.625#5i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "-0.54688#10-0.844#5i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "-0.0", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-0.0-0.281#5i", Equal, Less);
    test("0.0-2.0i", 10, 5, "0.281#5i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-1.6836#10-0.750#5i", Greater, Greater);
}

#[test]
fn test_csc_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.csc_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in
            [x.csc_round_ref(rm_re, rm_im), x.csc_round(rm_re, rm_im), (z_alt, o_re_alt, o_im_alt)]
        {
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
        "0.04366794555#27+0.1250219624#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.04366794601#27+0.1250219606#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.04366794555#27+0.1250219624#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.04366794601#27+0.1250219606#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.04366794601#27+0.1250219624#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", Nearest, Floor, "-0.0", Equal, Equal);
    test("0.0", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.0", Nearest, Floor, "-Infinity+NaN*i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-Infinity+NaN*i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1", Less, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("1.0i", Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "0.50#1i", Equal, Less);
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
    test("-2.0", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-8.0#2-0.0i", Less, Equal);
    test(
        "-2.0+1.0i",
        Nearest,
        Floor,
        "-0.50#1+0.12#1i",
        Greater,
        Less,
    );
    test("2.0", Nearest, Floor, "1.0#1", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "5.001e29#7+5.001e29#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-2.0#1-0.0i", Greater, Equal);
    test(
        "3.0+4.0i",
        Nearest,
        Floor,
        "0.0059#2+0.031#2i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.688#4-0.688#4i",
        Greater,
        Less,
    );
    test("-0.4+0.8i", Nearest, Floor, "-0.562#4-0.875#4i", Less, Less);
    test("-0.0+Infinity*i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("0.0-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "-0.0+NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0+2.0i", Nearest, Floor, "-0.0-0.50#1i", Equal, Less);
    test("0.0-2.0i", Nearest, Floor, "0.25#1i", Equal, Less);
    test("NaN+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity+2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("-0.5+0.25i", Nearest, Floor, "-2.0#1-1.0#1i", Less, Less);
}

#[test]
#[should_panic]
fn csc_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn csc_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn csc_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn csc_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn csc_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec(0, 10);
}

#[test]
#[should_panic]
fn csc_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn csc_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn csc_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec(10, 0);
}

#[test]
#[should_panic]
fn csc_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn csc_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn csc_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_round(Exact, Floor);
}

#[test]
#[should_panic]
fn csc_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn csc_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn csc_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_round(Floor, Exact);
}

#[test]
#[should_panic]
fn csc_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn csc_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csc_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn csc_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.csc_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().csc_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.csc_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .csc_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).csc_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.real != 0u32 || x.imaginary != 0u32 {
        // - csc(x) = i csch(ix), except at the pole
        let ix = ComplexFloat {
            real: -&x.imaginary,
            imaginary: x.real.clone(),
        };
        let (y, o_re_alt, o_im_alt) = ix.csch_prec_round(prec_im, prec_re, rm_im, -rm_re);
        let z_alt = ComplexFloat {
            real: -y.imaginary,
            imaginary: y.real,
        };
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_im_alt.reverse(), o_re);
        assert_eq!(o_re_alt, o_im);
    }
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 && x.real != 0u32 {
        let (y, o) = x.real.csc_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 && x.imaginary != 0u32 {
        let (y, o) = x.imaginary.csch_prec_round_ref(prec_im, -rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&-y));
        assert_eq!(o_im, o.reverse());
    }
    if x.real.is_finite() && x.imaginary.is_finite() && (x.real != 0u32 || x.imaginary != 0u32) {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::csc_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.imaginary.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).csc_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn csc_prec_round_properties() {
    complex_float_tanh_part_precs_and_rms_gen().test_properties(csc_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn csc_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.csc_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().csc_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.csc_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.csc_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn csc_prec_properties() {
    complex_float_part_precs_gen().test_properties(csc_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn csc_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.csc_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().csc_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.csc_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.csc_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn csc_round_properties() {
    complex_float_tanh_rms_gen().test_properties(csc_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn csc_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.csc_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).csc_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "8.0E+99999999-7.feE+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.8E+99999999-8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "8.0E+99999999-8.00E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "8.8E+99999999-7.feE+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E+99999999-8.00E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.2E+99999999-6.66E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "3.4E+99999999-6.68E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "3.2E+99999999-6.68E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "3.4E+99999999-6.66E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.4E+99999999-6.66E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "6.4E+99999999-3.33E+99999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "6.8E+99999999-3.34E+99999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "6.4E+99999999-3.34E+99999999i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "6.8E+99999999-3.33E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "6.8E+99999999-3.33E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "2.6E+99999999-3.b1E+99999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "2.8E+99999999-3.b2E+99999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "2.6E+99999999-3.b2E+99999999i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "2.8E+99999999-3.b1E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "2.8E+99999999-3.b1E+99999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.aE+99999999-2.76E+99999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "3.cE+99999999-2.77E+99999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "3.aE+99999999-2.77E+99999999i",
        Less,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "3.cE+99999999-2.76E+99999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.cE+99999999-2.76E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Floor,
        Ceiling,
        "8.0E+99999999+8.00E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Ceiling,
        Floor,
        "8.8E+99999999+7.feE+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Down,
        Up,
        "8.0E+99999999+8.00E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Up,
        Down,
        "8.8E+99999999+7.feE+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E+99999999+8.00E+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.0-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.f8-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "-0.f8-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "-1.0-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.0-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E+99999999-0.ffci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0E+100000000-1.000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "f.8E+99999999-1.000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.0E+100000000-0.ffci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E+100000000-1.000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.3-c.34E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.4-c.38E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "1.3-c.38E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.4-c.34E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.3-c.34E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "1.1E-100000000-0.d9ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "1.2E-100000000-0.da0i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "1.1E-100000000-0.da0i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "1.2E-100000000-0.d9ci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "1.2E-100000000-0.d9ci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "1.0E+100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.1E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        Down,
        Up,
        "1.0E+100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Up,
        Down,
        "1.1E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E+100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "-f.fcE+99999999i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.000E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "-1.000E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "-f.fcE+99999999i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.000E+100000000i",
        Equal,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Floor,
        Ceiling,
        "-4.4E-100000000+1.eb8i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Ceiling,
        Floor,
        "-4.0E-100000000+1.eb0i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Down,
        Up,
        "-4.0E-100000000+1.eb8i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Up,
        Down,
        "-4.4E-100000000+1.eb0i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Nearest,
        Nearest,
        "-4.4E-100000000+1.eb8i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.00E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "8.0E+4-8.00E+4i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "7.cE+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "8.0E+4-8.00E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "7.cE+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "8.0E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "8.8E+4-8.00E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-2.6E+9-1.690E+9i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "-2.4E+9-1.698E+9i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "-2.4E+9-1.698E+9i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "-2.6E+9-1.690E+9i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-2.6E+9-1.698E+9i",
        Less,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "6.4E+4-3.33E+4i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "6.8E+4-3.34E+4i",
        Greater,
        Less,
    );
    test("0.00002+0.00001i", Down, Up, "6.4E+4-3.34E+4i", Less, Less);
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "6.8E+4-3.33E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "6.8E+4-3.33E+4i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.98-0.4dci", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.a0-0.4dei", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.98-0.4dei", Less, Less);
    test("1.0+1.0i", Up, Down, "0.a0-0.4dci", Greater, Greater);
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "0.a0-0.4dci",
        Greater,
        Greater,
    );
    test("1.0", Floor, Ceiling, "1.3-0.0i", Less, Equal);
    test("1.0", Ceiling, Floor, "1.4-0.0i", Greater, Equal);
    test("1.0", Down, Up, "1.3-0.0i", Less, Equal);
    test("1.0", Up, Down, "1.4-0.0i", Greater, Equal);
    test("1.0", Nearest, Nearest, "1.3-0.0i", Less, Equal);
    test("1.8i", Floor, Ceiling, "-0.782i", Equal, Greater);
    test("1.8i", Ceiling, Floor, "-0.784i", Equal, Less);
    test("1.8i", Down, Up, "-0.784i", Equal, Less);
    test("1.8i", Up, Down, "-0.782i", Equal, Greater);
    test("1.8i", Nearest, Nearest, "-0.784i", Equal, Less);
    test("3.0+4.0i", Floor, Ceiling, "0.015+0.094ci", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "0.016+0.0948i", Greater, Less);
    test("3.0+4.0i", Down, Up, "0.015+0.094ci", Less, Greater);
    test("3.0+4.0i", Up, Down, "0.016+0.0948i", Greater, Less);
    test("3.0+4.0i", Nearest, Nearest, "0.015+0.0948i", Less, Less);
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "5.4E-6051102-3.74E-6051102i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "5.8E-6051102-3.75E-6051102i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "5.4E-6051102-3.75E-6051102i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "5.8E-6051102-3.74E-6051102i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "5.8E-6051102-3.74E-6051102i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Floor,
        Ceiling,
        "4.4E-268435456-2.ceE-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Ceiling,
        Floor,
        "4.8E-268435456-2.cfE-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Down,
        Up,
        "4.4E-268435456-2.cfE-268435456i",
        Less,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Up,
        Down,
        "4.8E-268435456-2.ceE-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Nearest,
        Nearest,
        "4.4E-268435456-2.cfE-268435456i",
        Less,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Floor,
        Ceiling,
        "1.9E-268435456-1.080E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Ceiling,
        Floor,
        "1.aE-268435456-1.088E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Down,
        Up,
        "1.9E-268435456-1.088E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Up,
        Down,
        "1.aE-268435456-1.080E-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Nearest,
        Nearest,
        "1.aE-268435456-1.088E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0-2c5c8600.0i", Up, Down, "1.0E-268435456", Greater, Less);
    test("1.0-2c5c8600.0i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "1.0E-100000000+2c5c8600.0i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Floor,
        Ceiling,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Ceiling,
        Floor,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Down,
        Up,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Up,
        Down,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "-1.6+1.248E-268435456i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "-1.5+1.240E-268435456i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Down,
        Up,
        "-1.5+1.248E-268435456i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Up,
        Down,
        "-1.6+1.240E-268435456i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "-1.5+1.240E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "8.0E+149999999-7.feE+149999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "8.8E+149999999-8.00E+149999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "8.0E+149999999-8.00E+149999999i",
        Less,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "8.8E+149999999-7.feE+149999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "8.0E+149999999-8.00E+149999999i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Up,
        Down,
        "-1.0E-268435456",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Floor,
        Ceiling,
        "-4.4E-100000000-1.eb0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Ceiling,
        Floor,
        "-4.0E-100000000-1.eb8i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Down,
        Up,
        "-4.0E-100000000-1.eb8i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Up,
        Down,
        "-4.4E-100000000-1.eb0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Nearest,
        Nearest,
        "-4.4E-100000000-1.eb8i",
        Less,
        Less,
    );
    test(
        "1.0+100.0i",
        Floor,
        Ceiling,
        "a.8E-93-6.e0E-93i",
        Less,
        Greater,
    );
    test(
        "1.0+100.0i",
        Ceiling,
        Floor,
        "b.0E-93-6.e2E-93i",
        Greater,
        Less,
    );
    test("1.0+100.0i", Down, Up, "a.8E-93-6.e2E-93i", Less, Less);
    test(
        "1.0+100.0i",
        Up,
        Down,
        "b.0E-93-6.e0E-93i",
        Greater,
        Greater,
    );
    test(
        "1.0+100.0i",
        Nearest,
        Nearest,
        "a.8E-93-6.e0E-93i",
        Less,
        Greater,
    );
    test(
        "0.8+100.0i",
        Floor,
        Ceiling,
        "6.0E-93-b.28E-93i",
        Less,
        Greater,
    );
    test(
        "0.8+100.0i",
        Ceiling,
        Floor,
        "6.4E-93-b.2cE-93i",
        Greater,
        Less,
    );
    test("0.8+100.0i", Down, Up, "6.0E-93-b.2cE-93i", Less, Less);
    test(
        "0.8+100.0i",
        Up,
        Down,
        "6.4E-93-b.28E-93i",
        Greater,
        Greater,
    );
    test(
        "0.8+100.0i",
        Nearest,
        Nearest,
        "6.0E-93-b.2cE-93i",
        Less,
        Less,
    );
    test(
        "2.0+100.0i",
        Floor,
        Ceiling,
        "b.8E-93+5.4eE-93i",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Ceiling,
        Floor,
        "c.0E-93+5.4cE-93i",
        Greater,
        Less,
    );
    test("2.0+100.0i", Down, Up, "b.8E-93+5.4eE-93i", Less, Greater);
    test("2.0+100.0i", Up, Down, "c.0E-93+5.4cE-93i", Greater, Less);
    test(
        "2.0+100.0i",
        Nearest,
        Nearest,
        "b.8E-93+5.4cE-93i",
        Less,
        Less,
    );
    test(
        "3.0+100.0i",
        Floor,
        Ceiling,
        "1.cE-93+c.9cE-93i",
        Less,
        Greater,
    );
    test(
        "3.0+100.0i",
        Ceiling,
        Floor,
        "1.dE-93+c.98E-93i",
        Greater,
        Less,
    );
    test("3.0+100.0i", Down, Up, "1.cE-93+c.9cE-93i", Less, Greater);
    test("3.0+100.0i", Up, Down, "1.dE-93+c.98E-93i", Greater, Less);
    test(
        "3.0+100.0i",
        Nearest,
        Nearest,
        "1.dE-93+c.9cE-93i",
        Greater,
        Greater,
    );
    test(
        "1.0-100.0i",
        Floor,
        Ceiling,
        "a.8E-93+6.e2E-93i",
        Less,
        Greater,
    );
    test(
        "1.0-100.0i",
        Ceiling,
        Floor,
        "b.0E-93+6.e0E-93i",
        Greater,
        Less,
    );
    test("1.0-100.0i", Down, Up, "a.8E-93+6.e2E-93i", Less, Greater);
    test("1.0-100.0i", Up, Down, "b.0E-93+6.e0E-93i", Greater, Less);
    test(
        "1.0-100.0i",
        Nearest,
        Nearest,
        "a.8E-93+6.e0E-93i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Floor,
        Ceiling,
        "-1.2E-101-c.b8E-93i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Ceiling,
        Floor,
        "-1.1E-101-c.bcE-93i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Down,
        Up,
        "-1.1E-101-c.bcE-93i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Up,
        Down,
        "-1.2E-101-c.b8E-93i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Nearest,
        Nearest,
        "-1.2E-101-c.bcE-93i",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Floor,
        Ceiling,
        "0.a0-d.94E-27i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Ceiling,
        Floor,
        "0.a8-d.98E-27i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Down,
        Up,
        "0.a0-d.98E-27i",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Up,
        Down,
        "0.a8-d.94E-27i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Nearest,
        Nearest,
        "0.a8-d.94E-27i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Floor,
        Ceiling,
        "0.f8-1.b80E-28i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Ceiling,
        Floor,
        "1.0-1.b88E-28i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Down,
        Up,
        "0.f8-1.b88E-28i",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Up,
        Down,
        "1.0-1.b80E-28i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Nearest,
        Nearest,
        "1.0-1.b80E-28i",
        Greater,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Floor,
        Ceiling,
        "-1.0-1.b80E-36i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Ceiling,
        Floor,
        "-0.f8-1.b88E-36i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Down,
        Up,
        "-0.f8-1.b88E-36i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Up,
        Down,
        "-1.0-1.b80E-36i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Nearest,
        Nearest,
        "-1.0-1.b80E-36i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Floor,
        Ceiling,
        "-e.0E-6-f.fcE+9i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Ceiling,
        Floor,
        "-d.8E-6-1.000E+10i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Down,
        Up,
        "-d.8E-6-1.000E+10i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Up,
        Down,
        "-e.0E-6-f.fcE+9i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Nearest,
        Nearest,
        "-e.0E-6-1.000E+10i",
        Less,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.68-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.6c-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.68-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Up,
        Down,
        "0.6c-f.fcE+99999999i",
        Greater,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.68-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.68-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.6c-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.68-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Up,
        Down,
        "0.6c-f.fcE+99999999i",
        Greater,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.68-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Floor,
        Ceiling,
        "f.8E+99999999-0.92ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Ceiling,
        Floor,
        "1.0E+100000000-0.930i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Down,
        Up,
        "f.8E+99999999-0.930i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Up,
        Down,
        "1.0E+100000000-0.92ci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000-0.930i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Floor,
        Ceiling,
        "f.8E+99999999-0.93ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Ceiling,
        Floor,
        "1.0E+100000000-0.940i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Down,
        Up,
        "f.8E+99999999-0.940i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Up,
        Down,
        "1.0E+100000000-0.93ci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000-0.940i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "-0.6c-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.68-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Down,
        Up,
        "-0.68-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Up,
        Down,
        "-0.6c-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "-0.68-1.000E+100000000i",
        Greater,
        Less,
    );
    test("0.0", Floor, Ceiling, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Ceiling, Floor, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Down, Up, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Up, Down, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Nearest, Nearest, "Infinity+NaN*i", Equal, Equal);
}

#[test]
fn test_csc() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.csc_assign();
        for z in [(&x).csc(), x.csc(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.04366794601#27+0.1250219624#27i");
    test("NaN", "NaN-0.0i");
    test("NaN-0.0i", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-0.0i");
    test("NaN-Infinity*i", "0.0");
    test("Infinity", "NaN-0.0i");
    test("Infinity-0.0i", "NaN");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "-0.0i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN-0.0i");
    test("-Infinity-0.0i", "NaN");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "-0.0");
    test("0.0", "Infinity+NaN*i");
    test("-0.0", "-Infinity+NaN*i");
    test("-0.0i", "Infinity+NaN*i");
    test("-0.0-0.0i", "-Infinity+NaN*i");
    test("1.0", "1.0#1-0.0i");
    test("1.0-0.0i", "1.0#1");
    test("-1.0", "-1.0#1-0.0i");
    test("-1.0-0.0i", "-1.0#1");
    test("1.0i", "-1.0#1i");
    test("-1.0i", "1.0#1i");
    test("-1.0+1.0i", "-0.50#1-0.25#1i");
    test("-1.0-1.0i", "-0.50#1+0.25#1i");
    test("-2.0", "-1.0#1");
    test("-2.0-0.0i", "-1.0#1-0.0i");
    test("-3.0-0.0i", "-8.0#2-0.0i");
    test("-2.0+1.0i", "-0.50#1+0.25#1i");
    test("2.0", "1.0#1");
    test("0.5-0.5i", "1.0#1+1.0#1i");
    test("1.0e-30-1.0e-30i", "5.001e29#7+5.001e29#7i");
    test("-0.5", "-2.0#1-0.0i");
    test("3.0+4.0i", "0.0059#2+0.031#2i");
    test("0.6+0.8i", "0.688#4-0.625#4i");
    test("-0.4+0.8i", "-0.562#4-0.875#4i");
}

#[test]
fn csc_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).csc();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().csc()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.csc_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.csc_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

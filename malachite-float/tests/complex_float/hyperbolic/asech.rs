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
use malachite_base::num::hyperbolic::traits::{Asech, AsechAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_asech_part_precs_and_rms_gen, complex_float_asech_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_asech_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.asech_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asech_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.asech_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.25#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.25#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25#1+1.5290045660058548392398603559511#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50#1+1.5290045660058548392398603559496#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25#1+1.5290045660058548392398603559511#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50#1+1.5290045660058548392398603559496#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.25#1+1.5290045660058548392398603559511#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.35522809214877623394010257366061#100+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.35522809214877623394010257366100#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.35522809214877623394010257366061#100+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.35522809214877623394010257366100#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.35522809214877623394010257366061#100+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.35522795#20+1.5290045660058549#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.35522842#20+1.5290045660058547#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.35522795#20+1.5290045660058549#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.35522842#20+1.5290045660058547#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.35522795#20+1.5290045660058549#53i",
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
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test("Infinity", 10, 5, Nearest, Floor, "-1.62#5i", Equal, Less);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "-1.62#5i", Equal, Less);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.25#5i",
        Equal,
        Less,
    );
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12#5i",
        Equal,
        Less,
    );
    test("1.0", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-3.25#5i", Equal, Less);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "3.12#5i", Equal, Less);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.53027#10-2.12#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.53027#10+2.00#5i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-2.12#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "2.00#5i", Equal, Less);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "1.88#5i", Equal, Less);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.21558#10-2.00#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "-1.06#5i", Equal, Less);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0605#10+0.875#5i",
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
        "1.3164#10-3.25#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.16040#10-1.50#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.78320#10-1.12#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.91406#10-1.94#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.25488#10+1.31#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.34424#10+1.88#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.39014#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.32764#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "8.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.12463#10-1.62#5i",
        Less,
        Less,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.48145#10-1.62#5i",
        Greater,
        Less,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.00#5i", Equal, Less);
    test("0.5", 10, 5, Nearest, Floor, "1.3164#10-0.0i", Less, Equal);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3164#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.4434#10-1.62#5i",
        Less,
        Less,
    );
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.4434#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.40869#10-1.00#5i",
        Greater,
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
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-1.62#5i",
        Equal,
        Less,
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184#10+1.56#5i",
        Greater,
        Less,
    );
    test("1.0", 20, 20, Exact, Exact, "-0.0i", Equal, Equal);
    test("0.0", 20, 20, Exact, Exact, "Infinity-0.0i", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_asech_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.asech_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().asech_prec(prec_re, prec_im),
                x.asech_prec_ref(prec_re, prec_im),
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
        "0.25#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.25#1+1.5290045660058548392398603559511#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.35522809214877623394010257366061#100+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.35522795#20+1.5290045660058549#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("NaN-Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("Infinity", 10, 5, "-1.56#5i", Equal, Greater);
    test("Infinity-0.0i", 10, 5, "1.56#5i", Equal, Less);
    test("Infinity-2.0i", 10, 5, "1.56#5i", Equal, Less);
    test("Infinity+Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("Infinity+NaN*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-Infinity", 10, 5, "-1.56#5i", Equal, Greater);
    test("-Infinity-0.0i", 10, 5, "1.56#5i", Equal, Less);
    test("-Infinity+1.0i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-Infinity-Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 10, 5, "Infinity-3.12#5i", Equal, Greater);
    test("-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "Infinity+3.12#5i", Equal, Less);
    test("1.0", 10, 5, "-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "-3.12#5i", Equal, Greater);
    test("-1.0-0.0i", 10, 5, "3.12#5i", Equal, Less);
    test("1.0i", 10, 5, "0.88184#10-1.56#5i", Greater, Greater);
    test("-1.0i", 10, 5, "0.88184#10+1.56#5i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "0.53027#10-2.00#5i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "0.53027#10+2.00#5i", Less, Less);
    test("-2.0", 10, 5, "-2.12#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "2.12#5i", Equal, Greater);
    test("-3.0-0.0i", 10, 5, "1.94#5i", Equal, Greater);
    test("-2.0+1.0i", 10, 5, "0.21558#10-2.00#5i", Less, Less);
    test("2.0", 10, 5, "-1.06#5i", Equal, Less);
    test("0.5-0.5i", 10, 5, "1.0605#10+0.906#5i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "69.375#10+0.781#5i", Less, Less);
    test("-0.5", 10, 5, "1.3164#10-3.12#5i", Less, Greater);
    test("3.0+4.0i", 10, 5, "0.16040#10-1.44#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.78320#10-1.12#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "0.91406#10-1.94#5i", Less, Less);
    test("2.0-2.0i", 10, 5, "0.25488#10+1.31#5i", Less, Less);
    test("-1.5-1.5i", 10, 5, "0.34424#10+1.88#5i", Less, Less);
    test("2.5i", 10, 5, "0.39014#10-1.56#5i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "0.32764#10+1.56#5i", Greater, Less);
    test("Infinity+1.0i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-Infinity-1.0i", 10, 5, "1.56#5i", Equal, Less);
    test("2.0+Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-2.0-Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("-Infinity+Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("8.0i", 10, 5, "0.12463#10-1.56#5i", Less, Greater);
    test("-0.0+2.0i", 10, 5, "0.48145#10-1.56#5i", Greater, Greater);
    test("2.0-0.0i", 10, 5, "1.06#5i", Equal, Greater);
    test("0.5", 10, 5, "1.3164#10-0.0i", Less, Equal);
    test("-0.5-0.0i", 10, 5, "1.3164#10+3.12#5i", Less, Less);
    test("0.5i", 10, 5, "1.4434#10-1.56#5i", Less, Greater);
    test("-0.0-0.5i", 10, 5, "1.4434#10+1.56#5i", Less, Less);
    test("1.25+0.75i", 10, 5, "0.40869#10-1.00#5i", Greater, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN-1.56#5i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-Infinity+NaN*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-0.0-1.0i", 10, 5, "0.88184#10+1.56#5i", Greater, Less);
}

#[test]
fn test_asech_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.asech_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asech_round(rm_re, rm_im),
            x.asech_round_ref(rm_re, rm_im),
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
        "0.3552280888#27+1.529004574#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.3552280925#27+1.529004559#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.3552280888#27+1.529004574#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.3552280925#27+1.529004559#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.3552280925#27+1.529004559#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("NaN-Infinity*i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("Infinity", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("Infinity-0.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("Infinity-2.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "-2.0#1i",
        Equal,
        Less,
    );
    test("Infinity+NaN*i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-Infinity", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-Infinity-0.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-Infinity+1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "1.0#1i",
        Equal,
        Less,
    );
    test("0.0", Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", Nearest, Floor, "Infinity-4.0#1i", Equal, Less);
    test("-0.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "Infinity+2.0#1i", Equal, Less);
    test("1.0", Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", Nearest, Floor, "-4.0#1i", Equal, Less);
    test("-1.0-0.0i", Nearest, Floor, "2.0#1i", Equal, Less);
    test("1.0i", Nearest, Floor, "1.0#1-2.0#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "1.0#1+1.0#1i", Greater, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.50#1-4.0#1i", Less, Less);
    test("-1.0-1.0i", Nearest, Floor, "0.50#1+2.0#1i", Less, Less);
    test("-2.0", Nearest, Floor, "-4.0#1i", Equal, Less);
    test("-2.0-0.0i", Nearest, Floor, "2.0#1i", Equal, Less);
    test("-3.0-0.0i", Nearest, Floor, "1.5#2i", Equal, Less);
    test("-2.0+1.0i", Nearest, Floor, "0.25#1-2.0#1i", Greater, Less);
    test("2.0", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "69.00#7+0.7812#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "1.0#1-4.0#1i", Less, Less);
    test("3.0+4.0i", Nearest, Floor, "0.19#2-1.5#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "0.812#4-1.12#4i", Greater, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "0.938#4-2.00#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", Nearest, Floor, "0.25#1+1.0#1i", Less, Less);
    test("-1.5-1.5i", Nearest, Floor, "0.38#2+1.5#2i", Greater, Less);
    test("2.5i", Nearest, Floor, "0.38#3-1.8#3i", Less, Less);
    test("-0.0-3.0i", Nearest, Floor, "0.38#2+1.5#2i", Greater, Less);
    test("Infinity+1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-Infinity-1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("2.0+Infinity*i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-2.0-Infinity*i", Nearest, Floor, "1.0#1i", Equal, Less);
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "-2.0#1i",
        Equal,
        Less,
    );
    test("8.0i", Nearest, Floor, "0.12#1-2.0#1i", Greater, Less);
    test("-0.0+2.0i", Nearest, Floor, "0.50#1-2.0#1i", Greater, Less);
    test("2.0-0.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("0.5", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("-0.5-0.0i", Nearest, Floor, "1.0#1+2.0#1i", Less, Less);
    test("0.5i", Nearest, Floor, "1.0#1-2.0#1i", Less, Less);
    test("-0.0-0.5i", Nearest, Floor, "1.0#1+1.0#1i", Less, Less);
    test("1.25+0.75i", Nearest, Floor, "0.44#3-1.0#3i", Greater, Less);
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "NaN-2.0#1i", Equal, Less);
    test("NaN+Infinity*i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-Infinity+NaN*i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-0.0-1.0i", Nearest, Floor, "1.0#1+1.0#1i", Greater, Less);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec(0, 10);
}

#[test]
#[should_panic]
fn asech_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn asech_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn asech_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec(10, 0);
}

#[test]
#[should_panic]
fn asech_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn asech_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn asech_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_round(Exact, Floor);
}

#[test]
#[should_panic]
fn asech_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn asech_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn asech_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_round(Floor, Exact);
}

#[test]
#[should_panic]
fn asech_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn asech_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asech_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.asech_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asech_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asech_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .asech_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - f(x) is i or -i times the inverse secant of x
    let (z_alt, o_re_alt, o_im_alt) = if x.imaginary.is_sign_negative() {
        let (y, o_re_alt, o_im_alt) = x.asec_prec_round_ref(prec_im, prec_re, rm_im, -rm_re);
        (
            ComplexFloat {
                real: -y.imaginary,
                imaginary: y.real,
            },
            o_im_alt.reverse(),
            o_re_alt,
        )
    } else {
        let (y, o_re_alt, o_im_alt) = x.asec_prec_round_ref(prec_im, prec_re, -rm_im, rm_re);
        (
            ComplexFloat {
                real: y.imaginary,
                imaginary: -y.real,
            },
            o_im_alt,
            o_re_alt.reverse(),
        )
    };
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the function of a `Float` on the real axis
    if x.imaginary == 0u32 && x.real > 0u32 && x.real <= 1u32 {
        let (y, o) = x.real.asech_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if !(x.real == 0u32 && x.real.is_sign_negative()
        || x.imaginary == 0u32 && x.imaginary.is_sign_negative())
        && !x.real.is_nan()
        && !x.imaginary.is_nan()
    {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).asech_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn asech_prec_round_properties() {
    complex_float_asech_part_precs_and_rms_gen().test_properties(asech_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.asech_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asech_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asech_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.asech_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asech_prec_properties() {
    complex_float_part_precs_gen().test_properties(asech_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.asech_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asech_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [x.clone().asech_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.asech_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asech_round_properties() {
    complex_float_asech_rms_gen().test_properties(asech_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn asech_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asech_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).asech_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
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
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "1.0E+7-1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.1E+7-1.008E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "1.0E+7-1.008E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.1E+7-1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.1E+7-1.000E-100000000i",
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
        "3.0E-100000000-5.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E+7+1.080i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E+7+1.078i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Down,
        Up,
        "1.0E+7+1.080i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Up,
        Down,
        "1.1E+7+1.078i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000-5.0E-100000000i",
        Nearest,
        Nearest,
        "1.1E+7+1.080i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-50000001-1.000E-50000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-50000000-1.008E-50000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "f.8E-50000001-1.008E-50000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.0E-50000000-1.000E-50000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-50000000-1.000E-50000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-50000001-3.24i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-50000000-3.25i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "f.8E-50000001-3.25i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "1.0E-50000000-3.24i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-50000000-3.24i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E-100000001-1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0E-100000000-1.008E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Down,
        Up,
        "f.8E-100000001-1.008E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-200000000i",
        Up,
        Down,
        "1.0E-100000000-1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.e0-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.e8-1.928i",
        Greater,
        Less,
    );
    test("1.0E-100000000+1.0i", Down, Up, "0.e0-1.928i", Less, Less);
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.e8-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.e0-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "0.e0+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "0.e8+1.920i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-1.0i",
        Down,
        Up,
        "0.e0+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Up,
        Down,
        "0.e8+1.920i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "0.e0+1.920i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0i",
        Floor,
        Ceiling,
        "0.e0-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0i",
        Ceiling,
        Floor,
        "0.e8-1.928i",
        Greater,
        Less,
    );
    test("1.0E-200000000+1.0i", Down, Up, "0.e0-1.928i", Less, Less);
    test(
        "1.0E-200000000+1.0i",
        Up,
        Down,
        "0.e8-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0i",
        Nearest,
        Nearest,
        "0.e0-1.920i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-100000000i",
        Floor,
        Ceiling,
        "3.2E-100000000-0.a48i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-100000000i",
        Ceiling,
        Floor,
        "3.4E-100000000-0.a4ci",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-100000000i",
        Down,
        Up,
        "3.2E-100000000-0.a4ci",
        Less,
        Less,
    );
    test(
        "1.4+3.0E-100000000i",
        Up,
        Down,
        "3.4E-100000000-0.a48i",
        Greater,
        Greater,
    );
    test(
        "1.4+3.0E-100000000i",
        Nearest,
        Nearest,
        "3.4E-100000000-0.a4ci",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-100000000i",
        Floor,
        Ceiling,
        "3.2E-100000000-2.7fi",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-100000000i",
        Ceiling,
        Floor,
        "3.4E-100000000-2.80i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-100000000i",
        Down,
        Up,
        "3.2E-100000000-2.80i",
        Less,
        Less,
    );
    test(
        "-1.4+3.0E-100000000i",
        Up,
        Down,
        "3.4E-100000000-2.7fi",
        Greater,
        Greater,
    );
    test(
        "-1.4+3.0E-100000000i",
        Nearest,
        Nearest,
        "3.4E-100000000-2.80i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "4.8E-100000001-1.0c0i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "4.cE-100000001-1.0c8i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
        Down,
        Up,
        "4.8E-100000001-1.0c8i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-100000000i",
        Up,
        Down,
        "4.cE-100000001-1.0c0i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "4.8E-100000001-1.0c0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Floor,
        Ceiling,
        "0.78-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Ceiling,
        Floor,
        "0.7c-1.928i",
        Greater,
        Less,
    );
    test("1.0E-100000000+2.0i", Down, Up, "0.78-1.928i", Less, Less);
    test(
        "1.0E-100000000+2.0i",
        Up,
        Down,
        "0.7c-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Nearest,
        Nearest,
        "0.7c-1.920i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.5-2.4fE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.6-2.50E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Down,
        Up,
        "1.5-2.50E-100000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Up,
        Down,
        "1.6-2.4fE-100000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.5-2.4fE-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Floor,
        Ceiling,
        "1.7-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Ceiling,
        Floor,
        "1.8-1.928i",
        Greater,
        Less,
    );
    test("1.0E-100000000+0.8i", Down, Up, "1.7-1.928i", Less, Less);
    test(
        "1.0E-100000000+0.8i",
        Up,
        Down,
        "1.8-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+0.8i",
        Nearest,
        Nearest,
        "1.7-1.920i",
        Less,
        Greater,
    );
    test("1.0E+100000000", Floor, Ceiling, "-1.920i", Equal, Greater);
    test("1.0E+100000000", Ceiling, Floor, "-1.928i", Equal, Less);
    test("1.0E+100000000", Down, Up, "-1.928i", Equal, Less);
    test("1.0E+100000000", Up, Down, "-1.920i", Equal, Greater);
    test(
        "1.0E+100000000",
        Nearest,
        Nearest,
        "-1.920i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000+1.920i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000i",
        Down,
        Up,
        "f.8E-100000001+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        Up,
        Down,
        "1.0E-100000000+1.920i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-200000001-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-200000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "f.8E-200000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Up,
        Down,
        "1.0E-200000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-200000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+100000000i",
        Down,
        Up,
        "f.8E-100000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+100000000i",
        Up,
        Down,
        "1.0E-100000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.920i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "8.0E-100000001-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Ceiling,
        Floor,
        "8.8E-100000001-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Down,
        Up,
        "8.0E-100000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Up,
        Down,
        "8.8E-100000001-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+100000000i",
        Nearest,
        Nearest,
        "8.0E-100000001-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Down,
        Up,
        "-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0E-268435456-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-100000000-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Down,
        Up,
        "f.8E-100000001-1.928i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Up,
        Down,
        "1.0E-100000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E+100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.920i",
        Greater,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Floor,
        Ceiling,
        "2.4E-100000001+1.928i",
        Less,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Ceiling,
        Floor,
        "2.6E-100000001+1.920i",
        Greater,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Down,
        Up,
        "2.4E-100000001+1.928i",
        Less,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Up,
        Down,
        "2.6E-100000001+1.920i",
        Greater,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        Nearest,
        Nearest,
        "2.6E-100000001+1.920i",
        Greater,
        Less,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.68-0.ff4i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "0.6c-0.ff8i", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.68-0.ff8i", Less, Less);
    test("1.4+0.ci", Up, Down, "0.6c-0.ff4i", Greater, Greater);
    test("1.4+0.ci", Nearest, Nearest, "0.68-0.ff8i", Less, Less);
    test("-2.2+1.ei", Floor, Ceiling, "0.3c-1.d48i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "0.3e-1.d50i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "0.3c-1.d50i", Less, Less);
    test("-2.2+1.ei", Up, Down, "0.3e-1.d48i", Greater, Greater);
    test(
        "-2.2+1.ei",
        Nearest,
        Nearest,
        "0.3e-1.d48i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "1.0E-6-f.fcE-7i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.1E-6-1.000E-6i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "1.0E-6-1.000E-6i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.1E-6-f.fcE-7i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.0E-6-1.000E-6i",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.c0-0.ff8i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.c8-0.ffci",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.c0-0.ffci",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.c8-0.ff8i",
        Greater,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.c0-0.ffci",
        Less,
        Less,
    );
}

#[test]
fn test_asech() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.asech_assign();
        for z in [x.clone().asech(), (&x).asech(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.3552280925#27+1.529004559#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-2.0#1i");
    test("NaN-Infinity*i", "2.0#1i");
    test("Infinity", "-2.0#1i");
    test("Infinity-0.0i", "2.0#1i");
    test("Infinity-2.0i", "2.0#1i");
    test("Infinity+Infinity*i", "-2.0#1i");
    test("Infinity+NaN*i", "-2.0#1i");
    test("-Infinity", "-2.0#1i");
    test("-Infinity-0.0i", "2.0#1i");
    test("-Infinity+1.0i", "-2.0#1i");
    test("-Infinity-Infinity*i", "2.0#1i");
    test("0.0", "Infinity-0.0i");
    test("-0.0", "Infinity-4.0#1i");
    test("-0.0i", "Infinity");
    test("-0.0-0.0i", "Infinity+4.0#1i");
    test("1.0", "-0.0i");
    test("1.0-0.0i", "0.0");
    test("-1.0", "-4.0#1i");
    test("-1.0-0.0i", "4.0#1i");
    test("1.0i", "1.0#1-2.0#1i");
    test("-1.0i", "1.0#1+2.0#1i");
    test("-1.0+1.0i", "0.50#1-2.0#1i");
    test("-1.0-1.0i", "0.50#1+2.0#1i");
    test("-2.0", "-2.0#1i");
    test("-2.0-0.0i", "2.0#1i");
    test("-3.0-0.0i", "2.0#2i");
    test("-2.0+1.0i", "0.25#1-2.0#1i");
    test("2.0", "-1.0#1i");
    test("0.5-0.5i", "1.0#1+1.0#1i");
    test("-0.5", "1.0#1-4.0#1i");
    test("3.0+4.0i", "0.19#2-1.5#2i");
    test("0.6+0.8i", "0.812#4-1.12#4i");
    test("-0.4+0.8i", "0.938#4-1.88#4i");
    test("2.0-2.0i", "0.25#1+1.0#1i");
    test("-1.5-1.5i", "0.38#2+2.0#2i");
    test("2.5i", "0.38#3-1.5#3i");
    test("-0.0-3.0i", "0.38#2+1.5#2i");
    test("Infinity+1.0i", "-2.0#1i");
    test("-Infinity-1.0i", "2.0#1i");
    test("2.0+Infinity*i", "-2.0#1i");
    test("-2.0-Infinity*i", "2.0#1i");
    test("-Infinity+Infinity*i", "-2.0#1i");
    test("8.0i", "0.12#1-2.0#1i");
    test("-0.0+2.0i", "0.50#1-2.0#1i");
    test("2.0-0.0i", "1.0#1i");
    test("0.5", "1.0#1-0.0i");
    test("-0.5-0.0i", "1.0#1+4.0#1i");
    test("0.5i", "1.0#1-2.0#1i");
    test("-0.0-0.5i", "1.0#1+2.0#1i");
    test("1.25+0.75i", "0.44#3-1.0#3i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
    test("-0.0+NaN*i", "NaN-2.0#1i");
    test("NaN+Infinity*i", "-2.0#1i");
    test("-Infinity+NaN*i", "-2.0#1i");
    test("-0.0-1.0i", "1.0#1+2.0#1i");
}

#[allow(clippy::needless_pass_by_value)]
fn asech_helper(x: ComplexFloat) {
    let z = (&x).asech();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.asech_assign();
    for z_alt in [x.clone().asech(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.asech_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn asech_properties() {
    complex_float_gen().test_properties(asech_helper);
}

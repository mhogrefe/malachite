// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    Abs, Conjugate, DivI, MulI, Sqrt, SqrtAssign, Square,
};
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_6, complex_float_part_precs_gen,
    complex_float_rms_gen_var_5, float_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_sqrt_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sqrt_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.0966562733712193108850758793029#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.0966562733712193108850758793045#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0#1-1.0966562733712193108850758793045#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0#1-1.0966562733712193108850758793029#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.0966562733712193108850758793045#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.2393499547305958985562385997499#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.2393499547305958985562385997515#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.2393499547305958985562385997499#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.2393499547305958985562385997515#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.2393499547305958985562385997499#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.2393494#20-1.0966562733712193#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.2393513#20-1.0966562733712195#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.2393494#20-1.0966562733712195#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.2393513#20-1.0966562733712193#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.2393494#20-1.0966562733712193#53i",
        Less,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.2393499547305958985562385997499#100i",
        Less,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.0966562733712193108850758793045#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.0966568#20-1.2393499547305959#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("4.0", 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "4.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-4.0", 10, 5, Nearest, Floor, "2.00#5i", Equal, Equal);
    test("-4.0-0.0i", 10, 5, Nearest, Floor, "-2.00#5i", Equal, Equal);
    test("2.0", 10, 5, Nearest, Floor, "1.4141#10", Less, Equal);
    test("-2.0", 10, 5, Nearest, Floor, "1.38#5i", Equal, Less);
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-2.00#5i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0996#10+0.453#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.45508#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "-3.0+4.0i",
        1,
        1,
        Exact,
        Exact,
        "1.0#1+2.0#1i",
        Equal,
        Equal,
    );
    test("-4.0", 1, 1, Exact, Exact, "2.0#1i", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("2.0i", 1, 1, Exact, Exact, "1.0#1+1.0#1i", Equal, Equal);
    test(
        "21.0+20.0i",
        2,
        2,
        Floor,
        Ceiling,
        "4.0#2+2.0#2i",
        Less,
        Equal,
    );
    test(
        "21.0+20.0i",
        2,
        2,
        Ceiling,
        Floor,
        "6.0#2+2.0#2i",
        Greater,
        Equal,
    );
    test("21.0+20.0i", 2, 2, Down, Up, "4.0#2+2.0#2i", Less, Equal);
    test("21.0+20.0i", 2, 2, Up, Down, "6.0#2+2.0#2i", Greater, Equal);
    test(
        "21.0+20.0i",
        2,
        2,
        Nearest,
        Nearest,
        "4.0#2+2.0#2i",
        Less,
        Equal,
    );
    test(
        "-21.0-20.0i",
        2,
        2,
        Floor,
        Ceiling,
        "2.0#2-4.0#2i",
        Equal,
        Greater,
    );
    test(
        "-21.0-20.0i",
        2,
        2,
        Ceiling,
        Floor,
        "2.0#2-6.0#2i",
        Equal,
        Less,
    );
    test("-21.0-20.0i", 2, 2, Down, Up, "2.0#2-6.0#2i", Equal, Less);
    test(
        "-21.0-20.0i",
        2,
        2,
        Up,
        Down,
        "2.0#2-4.0#2i",
        Equal,
        Greater,
    );
    test(
        "-21.0-20.0i",
        2,
        2,
        Nearest,
        Nearest,
        "2.0#2-4.0#2i",
        Equal,
        Greater,
    );
    test(
        "32.0+126.0i",
        2,
        2,
        Floor,
        Ceiling,
        "8.0#2+8.0#2i",
        Less,
        Greater,
    );
    test(
        "32.0+126.0i",
        2,
        2,
        Ceiling,
        Floor,
        "12.0#2+6.0#2i",
        Greater,
        Less,
    );
    test("32.0+126.0i", 2, 2, Down, Up, "8.0#2+8.0#2i", Less, Greater);
    test(
        "32.0+126.0i",
        2,
        2,
        Up,
        Down,
        "12.0#2+6.0#2i",
        Greater,
        Less,
    );
    test(
        "32.0+126.0i",
        2,
        2,
        Nearest,
        Nearest,
        "8.0#2+8.0#2i",
        Less,
        Greater,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Floor,
        Ceiling,
        "8.0#2+8.0#2i",
        Less,
        Greater,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Ceiling,
        Floor,
        "12.0#2+6.0#2i",
        Greater,
        Less,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Down,
        Up,
        "8.0#2+8.0#2i",
        Less,
        Greater,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Up,
        Down,
        "12.0#2+6.0#2i",
        Greater,
        Less,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Nearest,
        Nearest,
        "8.0#2+6.0#2i",
        Less,
        Less,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Floor,
        Ceiling,
        "8.0#2-6.0#2i",
        Less,
        Greater,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Ceiling,
        Floor,
        "12.0#2-8.0#2i",
        Greater,
        Less,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Down,
        Up,
        "8.0#2-8.0#2i",
        Less,
        Less,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Up,
        Down,
        "12.0#2-6.0#2i",
        Greater,
        Greater,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Nearest,
        Nearest,
        "8.0#2-8.0#2i",
        Less,
        Less,
    );
}

#[test]
fn test_sqrt_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sqrt_prec_ref(prec_re, prec_im),
                x.sqrt_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0#1-1.0#1i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0#1-1.0966562733712193108850758793045#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.2393499547305958985562385997499#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.2393494#20-1.0966562733712193#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-1.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("4.0", 10, 5, "2.0000#10", Equal, Equal);
    test("4.0-0.0i", 10, 5, "2.0000#10-0.0i", Equal, Equal);
    test("-4.0", 10, 5, "2.00#5i", Equal, Equal);
    test("-4.0-0.0i", 10, 5, "-2.00#5i", Equal, Equal);
    test("2.0", 10, 5, "1.4141#10", Less, Equal);
    test("-2.0", 10, 5, "1.44#5i", Equal, Greater);
    test("2.0i", 10, 5, "1.0000#10+1.00#5i", Equal, Equal);
    test("-2.0i", 10, 5, "1.0000#10-1.00#5i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "1.0000#10+1.00#5i", Equal, Equal);
    test("1.0i", 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("-3.0+4.0i", 10, 5, "1.0000#10+2.00#5i", Equal, Equal);
    test("-3.0-4.0i", 10, 5, "1.0000#10-2.00#5i", Equal, Equal);
    test("3.0+4.0i", 10, 5, "2.0000#10+1.00#5i", Equal, Equal);
    test("3.0-4.0i", 10, 5, "2.0000#10-1.00#5i", Equal, Equal);
    test("1.0+1.0i", 10, 5, "1.0996#10+0.453#5i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "0.45508#10+1.12#5i", Less, Greater);
}

#[test]
fn test_sqrt_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.sqrt_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sqrt_round_ref(rm_re, rm_im),
            x.sqrt_round(rm_re, rm_im),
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
        Floor,
        Ceiling,
        "1.239349946#27-1.096656263#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.239349961#27-1.096656278#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "1.239349946#27-1.096656278#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.239349961#27-1.096656263#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "1.239349961#27-1.096656278#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity", Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity+1.0i", Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "-Infinity-1.0i",
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("4.0", Nearest, Floor, "2.0#1", Equal, Equal);
    test("4.0-0.0i", Nearest, Floor, "2.0#1-0.0i", Equal, Equal);
    test("-4.0", Nearest, Floor, "2.0#1i", Equal, Equal);
    test("-4.0-0.0i", Nearest, Floor, "-2.0#1i", Equal, Equal);
    test("2.0", Nearest, Floor, "1.0#1", Less, Equal);
    test("-2.0", Nearest, Floor, "1.0#1i", Equal, Less);
    test("2.0i", Nearest, Floor, "1.0#1+1.0#1i", Equal, Equal);
    test("-2.0i", Nearest, Floor, "1.0#1-1.0#1i", Equal, Equal);
    test("-0.0+2.0i", Nearest, Floor, "1.0#1+1.0#1i", Equal, Equal);
    test("1.0i", Nearest, Floor, "0.50#1+0.50#1i", Less, Less);
    test("-3.0+4.0i", Nearest, Floor, "1.0#2+2.0#2i", Equal, Equal);
    test("-3.0-4.0i", Nearest, Floor, "1.0#2-2.0#2i", Equal, Equal);
    test("3.0+4.0i", Nearest, Floor, "2.0#2+1.0#2i", Equal, Equal);
    test("3.0-4.0i", Nearest, Floor, "2.0#2-1.0#2i", Equal, Equal);
    test("1.0+1.0i", Nearest, Floor, "1.0#1+0.25#1i", Less, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.50#1+1.0#1i", Greater, Less);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec(0, 10);
}

#[test]
#[should_panic]
fn sqrt_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sqrt_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sqrt_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec(10, 0);
}

#[test]
#[should_panic]
fn sqrt_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sqrt_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn sqrt_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_round(Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_round(Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the square root of the conjugate is the conjugate of the square root
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .sqrt_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the square root of the opposite is a quarter turn away
    if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 {
        let (r_1, r_2) = (rm_re, rm_im);
        let (p_1, p_2) = (prec_re, prec_im);
        if x.imaginary > 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, r_2, -r_1);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&(&z).div_i())
            );
            assert_eq!(o_re_alt, o_im);
            assert_eq!(o_im_alt, o_re.reverse());
        } else {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, -r_2, r_1);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&(&z).mul_i())
            );
            assert_eq!(o_re_alt, o_im.reverse());
            assert_eq!(o_im_alt, o_re);
        }
    }
    // - the real part is never negative
    assert!(!z.real.is_sign_negative());
    // - agrees with `ComplexBigExponentFloat`, except for the branch cut and the signs of zeros
    if !(x.real < 0u32 && x.imaginary == 0u32 && x.imaginary.is_sign_negative()) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the square of an exact square root
    if let Ok(q) = GaussianRational::try_from(&x)
        && o_re == Equal
        && o_im == Equal
    {
        assert_eq!(GaussianRational::exact_from(&z).square(), q);
    }
}

#[test]
fn sqrt_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_6().test_properties(sqrt_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sqrt_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sqrt_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sqrt_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the square root of the conjugate is the conjugate of the square root
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().sqrt_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the square root of the opposite is a quarter turn away
    if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 {
        let (r_1, r_2) = (Nearest, Nearest);
        let (p_1, p_2) = (prec_re, prec_im);
        if x.imaginary > 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, r_2, -r_1);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&(&z).div_i())
            );
            assert_eq!(o_re_alt, o_im);
            assert_eq!(o_im_alt, o_re.reverse());
        } else {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, -r_2, r_1);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&(&z).mul_i())
            );
            assert_eq!(o_re_alt, o_im.reverse());
            assert_eq!(o_im_alt, o_re);
        }
    }
    // - the real part is never negative
    assert!(!z.real.is_sign_negative());
    // - agrees with `ComplexBigExponentFloat`, except for the branch cut and the signs of zeros
    if !(x.real < 0u32 && x.imaginary == 0u32 && x.imaginary.is_sign_negative()) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).sqrt_prec_round(prec_re, prec_im, Nearest, Nearest);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the square of an exact square root
    if let Ok(q) = GaussianRational::try_from(&x)
        && o_re == Equal
        && o_im == Equal
    {
        assert_eq!(GaussianRational::exact_from(&z).square(), q);
    }
}

#[test]
fn sqrt_prec_properties() {
    complex_float_part_precs_gen().test_properties(sqrt_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.sqrt_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sqrt_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sqrt_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.sqrt_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the square root of the conjugate is the conjugate of the square root
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().sqrt_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the square root of the opposite is a quarter turn away
    if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 {
        let (r_1, r_2) = (rm_re, rm_im);
        let (p_1, p_2) = (prec, prec);
        if x.imaginary > 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, r_2, -r_1);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&(&z).div_i())
            );
            assert_eq!(o_re_alt, o_im);
            assert_eq!(o_im_alt, o_re.reverse());
        } else {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, -r_2, r_1);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&(&z).mul_i())
            );
            assert_eq!(o_re_alt, o_im.reverse());
            assert_eq!(o_im_alt, o_re);
        }
    }
    // - the real part is never negative
    assert!(!z.real.is_sign_negative());
    // - agrees with `ComplexBigExponentFloat`, except for the branch cut and the signs of zeros
    if !(x.real < 0u32 && x.imaginary == 0u32 && x.imaginary.is_sign_negative()) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).sqrt_prec_round(prec, prec, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the square of an exact square root
    if let Ok(q) = GaussianRational::try_from(&x)
        && o_re == Equal
        && o_im == Equal
    {
        assert_eq!(GaussianRational::exact_from(&z).square(), q);
    }
}

#[test]
fn sqrt_round_properties() {
    complex_float_rms_gen_var_5().test_properties(sqrt_round_helper);
}

// The square roots of squares, which are exact.
#[test]
fn sqrt_square_properties() {
    complex_float_gen().test_properties(|x| {
        if !x.real.is_finite()
            || !x.imaginary.is_finite()
            || x.real < 0u32
            || x.real == 0u32 && x.imaginary < 0u32
        {
            return;
        }
        let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
        let square = ComplexBigExponentFloat::from(&x).square();
        let (z, o_re, o_im) = square.sqrt_prec_round(prec, prec, Exact, Exact);
        assert_eq!(z, ComplexBigExponentFloat::from(&x));
        assert_eq!(o_re, Equal);
        assert_eq!(o_im, Equal);
    });
}

#[test]
fn sqrt_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sqrt_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).sqrt_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "4.0E+134217727+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "4.4E+134217727",
        Greater,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "4.0E+134217727+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "4.4E+134217727",
        Greater,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "4.0E+134217727",
        Less,
        Less,
    );
    test(
        "-1.0E+268435454-1.0E-268435456i",
        Floor,
        Ceiling,
        "-1.000E+134217727i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435454-1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.008E+134217727i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435454-1.0E-268435456i",
        Down,
        Up,
        "-1.008E+134217727i",
        Less,
        Less,
    );
    test(
        "-1.0E+268435454-1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456-1.000E+134217727i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+268435454-1.0E-268435456i",
        Nearest,
        Nearest,
        "-1.000E+134217727i",
        Less,
        Greater,
    );
    test(
        "1.0E+200+1.0E-200i",
        Floor,
        Ceiling,
        "1.0E+100+8.00E-301i",
        Less,
        Greater,
    );
    test(
        "1.0E+200+1.0E-200i",
        Ceiling,
        Floor,
        "1.1E+100+7.feE-301i",
        Greater,
        Less,
    );
    test(
        "1.0E+200+1.0E-200i",
        Down,
        Up,
        "1.0E+100+8.00E-301i",
        Less,
        Greater,
    );
    test(
        "1.0E+200+1.0E-200i",
        Up,
        Down,
        "1.1E+100+7.feE-301i",
        Greater,
        Less,
    );
    test(
        "1.0E+200+1.0E-200i",
        Nearest,
        Nearest,
        "1.0E+100+8.00E-301i",
        Less,
        Greater,
    );
    test(
        "-4.0E+200+3.0E-200i",
        Floor,
        Ceiling,
        "b.8E-301+2.01E+100i",
        Less,
        Greater,
    );
    test(
        "-4.0E+200+3.0E-200i",
        Ceiling,
        Floor,
        "c.0E-301+2.00E+100i",
        Greater,
        Less,
    );
    test(
        "-4.0E+200+3.0E-200i",
        Down,
        Up,
        "b.8E-301+2.01E+100i",
        Less,
        Greater,
    );
    test(
        "-4.0E+200+3.0E-200i",
        Up,
        Down,
        "c.0E-301+2.00E+100i",
        Greater,
        Less,
    );
    test(
        "-4.0E+200+3.0E-200i",
        Nearest,
        Nearest,
        "c.0E-301+2.00E+100i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "b.0E-134217729+b.54E-134217729i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "b.8E-134217729+b.50E-134217729i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "b.0E-134217729+b.54E-134217729i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Up,
        Down,
        "b.8E-134217729+b.50E-134217729i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "b.8E-134217729+b.50E-134217729i",
        Greater,
        Less,
    );
    test(
        "-3.0E-268435456i",
        Floor,
        Ceiling,
        "1.3E-134217728-1.398E-134217728i",
        Less,
        Greater,
    );
    test(
        "-3.0E-268435456i",
        Ceiling,
        Floor,
        "1.4E-134217728-1.3a0E-134217728i",
        Greater,
        Less,
    );
    test(
        "-3.0E-268435456i",
        Down,
        Up,
        "1.3E-134217728-1.3a0E-134217728i",
        Less,
        Less,
    );
    test(
        "-3.0E-268435456i",
        Up,
        Down,
        "1.4E-134217728-1.398E-134217728i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-268435456i",
        Nearest,
        Nearest,
        "1.4E-134217728-1.398E-134217728i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Floor,
        Ceiling,
        "b.8E+134217727+4.d2E+134217727i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Ceiling,
        Floor,
        "c.0E+134217727+4.d0E+134217727i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Down,
        Up,
        "b.8E+134217727+4.d2E+134217727i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Up,
        Down,
        "c.0E+134217727+4.d0E+134217727i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+7.0E+268435455i",
        Nearest,
        Nearest,
        "b.8E+134217727+4.d0E+134217727i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.1E-134217728+7.4aE-134217729i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.2E-134217728+7.48E-134217729i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.1E-134217728+7.4aE-134217729i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.2E-134217728+7.48E-134217729i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.2E-134217728+7.48E-134217729i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456-7.0E+268435455i",
        Floor,
        Ceiling,
        "7.4E+134217727-7.7aE+134217727i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456-7.0E+268435455i",
        Ceiling,
        Floor,
        "7.8E+134217727-7.7cE+134217727i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456-7.0E+268435455i",
        Down,
        Up,
        "7.4E+134217727-7.7cE+134217727i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456-7.0E+268435455i",
        Up,
        Down,
        "7.8E+134217727-7.7aE+134217727i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456-7.0E+268435455i",
        Nearest,
        Nearest,
        "7.8E+134217727-7.7cE+134217727i",
        Greater,
        Less,
    );
}

#[test]
fn test_sqrt() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.sqrt_assign();
        for z in [(&x).sqrt(), x.sqrt(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "1.239349961#27-1.096656278#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("NaN+Infinity*i", "Infinity+Infinity*i");
    test("NaN-Infinity*i", "Infinity-Infinity*i");
    test("1.0+Infinity*i", "Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "Infinity-Infinity*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-1.0i", "Infinity-0.0i");
    test("-Infinity", "Infinity*i");
    test("-Infinity-0.0i", "-Infinity*i");
    test("-Infinity+1.0i", "Infinity*i");
    test("-Infinity-1.0i", "-Infinity*i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity+NaN*i", "NaN+Infinity*i");
    test("0.0", "0.0");
    test("-0.0", "0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0i");
    test("4.0", "2.0#1");
    test("4.0-0.0i", "2.0#1-0.0i");
    test("-4.0", "2.0#1i");
    test("-4.0-0.0i", "-2.0#1i");
    test("2.0", "1.0#1");
    test("-2.0", "1.0#1i");
    test("2.0i", "1.0#1+1.0#1i");
    test("-2.0i", "1.0#1-1.0#1i");
    test("-0.0+2.0i", "1.0#1+1.0#1i");
    test("1.0i", "0.50#1+0.50#1i");
    test("-3.0+4.0i", "1.0#2+2.0#2i");
    test("-3.0-4.0i", "1.0#2-2.0#2i");
    test("3.0+4.0i", "2.0#2+1.0#2i");
    test("3.0-4.0i", "2.0#2-1.0#2i");
    test("1.0+1.0i", "1.0#1+0.50#1i");
    test("-1.0+1.0i", "0.50#1+1.0#1i");
}

#[test]
fn sqrt_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).sqrt();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sqrt()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.sqrt_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.sqrt_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });

    // - agrees with the square root of a nonnegative `Float`
    float_gen().test_properties(|x| {
        if x >= 0u32 {
            let z = ComplexFloat::from(&x).sqrt();
            assert_eq!(
                ComparableFloatRef(&z.real),
                ComparableFloatRef(&(&x).abs().sqrt())
            );
            assert_eq!(z.imaginary, 0u32);
        }
    });
}

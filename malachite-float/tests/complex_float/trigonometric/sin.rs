// Copyright © 2026 Mikhail Hogrefe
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
use malachite_base::num::trigonometric::traits::{Sin, SinAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen, complex_float_sinh_part_precs_and_rms_gen,
    complex_float_sinh_rms_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_sin_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sin_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "2.0#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0#1-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0#1-4.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0#1-7.1288846065242572768543191910621#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0#1-7.1288846065242572768543191910684#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0#1-7.1288846065242572768543191910684#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0#1-7.1288846065242572768543191910621#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-7.1288846065242572768543191910684#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.4899924949717013812485298156481#100-4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.4899924949717013812485298156512#100-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.4899924949717013812485298156481#100-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.4899924949717013812485298156512#100-4.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.4899924949717013812485298156481#100-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.4899902#20-7.1288846065242568#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.4899940#20-7.1288846065242577#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.4899902#20-7.1288846065242577#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.4899940#20-7.1288846065242568#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.4899940#20-7.1288846065242577#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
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
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
        Equal,
        Equal,
    );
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
        "NaN+Infinity*i",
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
    test("-Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
        Equal,
        Equal,
    );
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
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "0.84180#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.84180#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-0.84180#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.84180#10-0.0i",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "1.12#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-1.19#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988#10-0.656#5i",
        Less,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918#10",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.14111#10",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4023#10-0.500#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.90918#10-0.0i", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.54102#10-0.469#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.9840e-31#10-1.04e-30#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.47949#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.8555#10-28.0#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.78906#10+0.719#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.53320#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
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
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+3.62#5i",
        Equal,
        Less,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-3.75#5i", Equal, Less);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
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
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-0.49463#10+0.219#5i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "2.0#1i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "0.90918#10-0.0i", Less, Equal);
}

#[test]
fn test_sin_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sin_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sin_prec_ref(prec_re, prec_im),
                x.sin_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0#1-8.0#1i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0#1-7.1288846065242572768543191910684#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.4899924949717013812485298156481#100-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.4899940#20-7.1288846065242577#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "0.84180#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.84180#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-0.84180#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.84180#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "1.19#5i", Equal, Greater);
    test("-1.0i", 10, 5, "-1.19#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-1.2988#10+0.625#5i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-1.2988#10-0.625#5i", Less, Greater);
    test("-2.0", 10, 5, "-0.90918#10-0.0i", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.90918#10", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.14111#10", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-1.4023#10-0.484#5i", Greater, Greater);
    test("2.0", 10, 5, "0.90918#10-0.0i", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.54102#10-0.453#5i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.47949#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "3.8555#10-27.0#5i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.78906#10+0.719#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.53320#10+0.844#5i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "-0.0+Infinity*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "-Infinity*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, "-0.0+3.62#5i", Equal, Less);
    test("0.0-2.0i", 10, 5, "-3.62#5i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-0.5+0.25i", 10, 5, "-0.49463#10+0.219#5i", Less, Less);
}

#[test]
fn test_sin_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.sin_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in
            [x.sin_round_ref(rm_re, rm_im), x.sin_round(rm_re, rm_im), (z_alt, o_re_alt, o_im_alt)]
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
        "2.489992470#27-7.128884554#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "2.489992499#27-7.128884614#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "2.489992470#27-7.128884614#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "2.489992499#27-7.128884554#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "2.489992499#27-7.128884614#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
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
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-1.0#1+0.50#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1-1.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-0.12#2", Greater, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-1.0#1-0.50#1i", Greater, Less);
    test("2.0", Nearest, Floor, "1.0#1-0.0i", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-9.984e-31#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Less, Equal);
    test("3.0+4.0i", Nearest, Floor, "4.0#2-32.0#2i", Greater, Less);
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.812#4+0.688#4i",
        Greater,
        Less,
    );
    test("-0.4+0.8i", Nearest, Floor, "-0.562#4+0.812#4i", Less, Less);
    test(
        "-0.0+Infinity*i",
        Nearest,
        Floor,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+NaN*i", Nearest, Floor, "-0.0+NaN*i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", Nearest, Floor, "-0.0+2.0#1i", Equal, Less);
    test("0.0-2.0i", Nearest, Floor, "-4.0#1i", Equal, Less);
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-0.5+0.25i", Nearest, Floor, "-0.50#1+0.12#1i", Less, Less);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec(0, 10);
}

#[test]
#[should_panic]
fn sin_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sin_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sin_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec(10, 0);
}

#[test]
#[should_panic]
fn sin_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sin_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn sin_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_round(Exact, Floor);
}

#[test]
#[should_panic]
fn sin_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn sin_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn sin_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_round(Floor, Exact);
}

#[test]
#[should_panic]
fn sin_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn sin_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sin_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .sin_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).sin_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - sin(x) = -i sinh(ix)
    let ix = ComplexFloat {
        real: -&x.imaginary,
        imaginary: x.real.clone(),
    };
    let (y, o_re_alt, o_im_alt) = ix.sinh_prec_round(prec_im, prec_re, -rm_im, rm_re);
    let z_alt = ComplexFloat {
        real: y.imaginary,
        imaginary: -y.real,
    };
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_im_alt, o_re);
    assert_eq!(o_re_alt.reverse(), o_im);
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.sin_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.sinh_prec_round_ref(prec_im, rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&y));
        assert_eq!(o_im, o);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::sin_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.imaginary.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).sin_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn sin_prec_round_properties() {
    complex_float_sinh_part_precs_and_rms_gen().test_properties(sin_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sin_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sin_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sin_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sin_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sin_prec_properties() {
    complex_float_part_precs_gen().test_properties(sin_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.sin_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sin_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sin_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.sin_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sin_round_properties() {
    complex_float_sinh_rms_gen().test_properties(sin_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sin_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sin_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).sin_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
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
        "1.0E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.0E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.1E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-100000000+2.01E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E-100000000+2.00E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "1.0E-100000000+2.01E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "1.1E-100000000+2.00E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+2.00E-100000000i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.fE-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.fE-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "2.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "2.0E-100000000+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "2.2E-100000000+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "2.0E-100000000+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "2.2E-100000000+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.0E-100000000+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "3.2E-100000000+1.ff8E-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "3.0E-100000000+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "3.2E-100000000+1.ff8E-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.0E-100000000+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-100000000-f.fcE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E-100000000-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Down,
        Up,
        "1.0E-100000000-1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Up,
        Down,
        "1.1E-100000000-f.fcE-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.1E-200000000+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.0E-200000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "-1.0E-200000000+1.008E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "-1.1E-200000000+1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.0E-200000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.000E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0E-100000000+f.fcE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "f.8E-100000001+1.000E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.0E-100000000+f.fcE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-200000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.d0+8.a8E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.d8+8.a4E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.d0+8.a8E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.d8+8.a4E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.d8+8.a4E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "1.8E-100000000+1.2d0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "1.9E-100000000+1.2c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "1.8E-100000000+1.2d0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "1.9E-100000000+1.2c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "1.9E-100000000+1.2d0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "f.8E-100000001",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.0E-100000000",
        Greater,
        Equal,
    );
    test("1.0E-100000000", Down, Up, "f.8E-100000001", Less, Equal);
    test("1.0E-100000000", Up, Down, "1.0E-100000000", Greater, Equal);
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E-100000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "1.008E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "1.000E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "1.008E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "1.000E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.000E-100000000i",
        Equal,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Floor,
        Ceiling,
        "-1.3E-100000000-0.854i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Ceiling,
        Floor,
        "-1.2E-100000000-0.858i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Down,
        Up,
        "-1.2E-100000000-0.858i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Up,
        Down,
        "-1.3E-100000000-0.854i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Nearest,
        Nearest,
        "-1.2E-100000000-0.858i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "0.000010+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "0.000011+0.00001000i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "0.000010+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "0.000011+0.00001000i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        Less,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-5.4E-10+3.00E-10i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "-5.0E-10+2.ffE-10i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "-5.0E-10+3.00E-10i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "-5.4E-10+2.ffE-10i",
        Less,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-5.0E-10+3.00E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.00001f+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "0.000020+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Down,
        Up,
        "0.00001f+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "0.000020+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "0.000020+0.00001000i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "1.4+0.a2ci", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.5+0.a28i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.4+0.a2ci", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.5+0.a28i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.5+0.a28i", Greater, Less);
    test("1.0", Floor, Ceiling, "0.d0", Less, Equal);
    test("1.0", Ceiling, Floor, "0.d8", Greater, Equal);
    test("1.0", Down, Up, "0.d0", Less, Equal);
    test("1.0", Up, Down, "0.d8", Greater, Equal);
    test("1.0", Nearest, Nearest, "0.d8", Greater, Equal);
    test("1.8i", Floor, Ceiling, "2.22i", Equal, Greater);
    test("1.8i", Ceiling, Floor, "2.21i", Equal, Less);
    test("1.8i", Down, Up, "2.22i", Equal, Greater);
    test("1.8i", Up, Down, "2.21i", Equal, Less);
    test("1.8i", Nearest, Nearest, "2.21i", Equal, Less);
    test("3.0+4.0i", Floor, Ceiling, "3.c-1b.00i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "3.e-1b.08i", Greater, Less);
    test("3.0+4.0i", Down, Up, "3.c-1b.08i", Less, Less);
    test("3.0+4.0i", Up, Down, "3.e-1b.00i", Greater, Greater);
    test("3.0+4.0i", Nearest, Nearest, "3.e-1b.08i", Greater, Less);
    test("1.0E+20+1.0i", Floor, Ceiling, "-1.6+0.9a8i", Less, Greater);
    test("1.0E+20+1.0i", Ceiling, Floor, "-1.5+0.9a4i", Greater, Less);
    test("1.0E+20+1.0i", Down, Up, "-1.5+0.9a8i", Greater, Greater);
    test("1.0E+20+1.0i", Up, Down, "-1.6+0.9a4i", Less, Less);
    test(
        "1.0E+20+1.0i",
        Nearest,
        Nearest,
        "-1.5+0.9a8i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "2.0E+6051101+1.5a8E+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "2.2E+6051101+1.5a0E+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "2.0E+6051101+1.5a8E+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "2.2E+6051101+1.5a0E+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "2.2E+6051101+1.5a0E+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Floor,
        Ceiling,
        "2.8E+268435455+1.aa0E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Ceiling,
        Floor,
        "2.aE+268435455+1.a98E+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Down,
        Up,
        "2.8E+268435455+1.aa0E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Up,
        Down,
        "2.aE+268435455+1.a98E+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Nearest,
        Nearest,
        "2.aE+268435455+1.aa0E+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Floor,
        Ceiling,
        "7.0E+268435455+4.86E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Ceiling,
        Floor,
        "7.4E+268435455+4.84E+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Down,
        Up,
        "7.0E+268435455+4.86E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Up,
        Down,
        "7.4E+268435455+4.84E+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Nearest,
        Nearest,
        "7.0E+268435455+4.86E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Floor,
        Ceiling,
        "3.cE+168435456+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Ceiling,
        Floor,
        "3.eE+168435456+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Down,
        Up,
        "3.cE+168435456+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Up,
        Down,
        "3.eE+168435456+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Nearest,
        Nearest,
        "3.eE+168435456+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.1E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.1E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "-0.c8-0.0i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "-0.c0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Down,
        Up,
        "-0.c0-1.000E-268435456i",
        Greater,
        Less,
    );
    test("4.0+1.0E-268435456i", Up, Down, "-0.c8-0.0i", Less, Greater);
    test(
        "4.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "-0.c0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "1.0E-150000000+1.000E-150000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "1.1E-150000000+f.fcE-150000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "1.0E-150000000+1.000E-150000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "1.1E-150000000+f.fcE-150000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "1.0E-150000000+1.000E-150000000i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
}

#[test]
fn test_sin() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.sin_assign();
        for z in [(&x).sin(), x.sin(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "2.489992499#27-7.128884614#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity+Infinity*i");
    test("NaN-Infinity*i", "NaN-Infinity*i");
    test("Infinity", "NaN");
    test("Infinity-0.0i", "NaN-0.0i");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "NaN+Infinity*i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN");
    test("-Infinity-0.0i", "NaN-0.0i");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "NaN-Infinity*i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "-1.0#1");
    test("-1.0-0.0i", "-1.0#1-0.0i");
    test("1.0i", "1.0#1i");
    test("-1.0i", "-1.0#1i");
    test("-1.0+1.0i", "-1.0#1+0.50#1i");
    test("-1.0-1.0i", "-1.0#1-0.50#1i");
    test("-2.0", "-1.0#1-0.0i");
    test("-2.0-0.0i", "-1.0#1");
    test("-3.0-0.0i", "-0.12#2");
    test("-2.0+1.0i", "-1.0#1-0.50#1i");
    test("2.0", "1.0#1-0.0i");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("1.0e-30-1.0e-30i", "9.984e-31#7-9.984e-31#7i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "4.0#2-24.0#2i");
    test("0.6+0.8i", "0.812#4+0.750#4i");
    test("-0.4+0.8i", "-0.562#4+0.812#4i");
}

#[test]
fn sin_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).sin();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sin()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.sin_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.sin_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

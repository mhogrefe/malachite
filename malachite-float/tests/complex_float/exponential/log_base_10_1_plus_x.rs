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
use malachite_base::num::exponential::traits::{LogBase10Of1PlusX, LogBase10Of1PlusXAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_11, complex_float_part_precs_gen,
    complex_float_rms_gen_var_10,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_log_base_10_1_plus_x_prec_round() {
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
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_10_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_10_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.25#1-0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50#1-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25#1-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25#1-0.48413966906730632578999774517050#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50#1-0.48413966906730632578999774517089#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25#1-0.48413966906730632578999774517089#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50#1-0.48413966906730632578999774517050#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1-0.48413966906730632578999774517089#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.48110967725419075029455411032659#100-0.25#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.48110967725419075029455411032698#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.48110967725419075029455411032659#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.48110967725419075029455411032698#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.48110967725419075029455411032659#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.48110962#20-0.48413966906730632#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.48111010#20-0.48413966906730638#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.48110962#20-0.48413966906730638#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.48111010#20-0.48413966906730632#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.48110962#20-0.48413966906730632#53i",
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
        "Infinity+0.656#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.328#5i",
        Equal,
        Less,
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
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.31#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.38#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.31#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.06#5i",
        Equal,
        Less,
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
    test("1.0", 10, 5, Nearest, Floor, "0.30127#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.30127#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15063#10+0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15063#10-0.344#5i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", 10, 5, Nearest, Floor, "0.656#5i", Equal, Less);
    test("-1.0-1.0i", 10, 5, Nearest, Floor, "-0.688#5i", Equal, Less);
    test("-2.0", 10, 5, Nearest, Floor, "1.31#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-1.38#5i", Equal, Less);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.30127#10-1.38#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15063#10+1.00#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.47705#10", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.19897#10-0.141#5i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "30.000#10-4.44e-31#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "4.3372e-31#10-4.44e-31#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.30127#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.75293#10+0.328#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.25928#10+0.195#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.0027390#10+0.406#5i",
        Less,
        Less,
    );
    test(
        "2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.133#5i",
        Equal,
        Less,
    );
    test("99.0", 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "5.0+8.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.391#5i",
        Equal,
        Less,
    );
    test(
        "-2.0+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.812#5i",
        Equal,
        Less,
    );
    test(
        "17.0+26.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5000#10+0.406#5i",
        Equal,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("999.0", 2, 1, Exact, Exact, "3.0#2", Equal, Equal);
}

#[test]
fn test_log_base_10_1_plus_x_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.log_base_10_1_plus_x_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_10_1_plus_x_prec_ref(prec_re, prec_im),
                x.log_base_10_1_plus_x_prec(prec_re, prec_im),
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
        "0.50#1-0.50#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.50#1-0.48413966906730632578999774517089#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.48110967725419075029455411032659#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.48110962#20-0.48413966906730632#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+0.688#5i", Equal, Greater);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+0.344#5i",
        Equal,
        Greater,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+1.38#5i", Equal, Greater);
    test("-Infinity-0.0i", 10, 5, "Infinity-1.38#5i", Equal, Less);
    test("-Infinity+1.0i", 10, 5, "Infinity+1.38#5i", Equal, Greater);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-1.00#5i",
        Equal,
        Greater,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "0.30127#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.30127#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", 10, 5, "0.15063#10+0.344#5i", Greater, Greater);
    test("-1.0i", 10, 5, "0.15063#10-0.344#5i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "0.688#5i", Equal, Greater);
    test("-1.0-1.0i", 10, 5, "-0.688#5i", Equal, Less);
    test("-2.0", 10, 5, "1.38#5i", Equal, Greater);
    test("-2.0-0.0i", 10, 5, "-1.38#5i", Equal, Less);
    test("-3.0-0.0i", 10, 5, "0.30127#10-1.38#5i", Greater, Less);
    test("-2.0+1.0i", 10, 5, "0.15063#10+1.00#5i", Greater, Less);
    test("2.0", 10, 5, "0.47705#10", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.19897#10-0.141#5i", Greater, Less);
    test("1.0e30-1.0i", 10, 5, "30.000#10-4.44e-31#5i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "4.3372e-31#10-4.44e-31#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, "-0.30127#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.75293#10+0.344#5i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.25928#10+0.203#5i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "0.0027390#10+0.406#5i", Less, Less);
    test("2.0+1.0i", 10, 5, "0.50000#10+0.141#5i", Equal, Greater);
    test("99.0", 10, 5, "2.0000#10", Equal, Equal);
    test("5.0+8.0i", 10, 5, "1.0000#10+0.406#5i", Equal, Greater);
    test("-2.0+3.0i", 10, 5, "0.50000#10+0.812#5i", Equal, Less);
    test("17.0+26.0i", 10, 5, "1.5000#10+0.422#5i", Equal, Greater);
}

#[test]
fn test_log_base_10_1_plus_x_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_10_1_plus_x_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_10_1_plus_x_round_ref(rm_re, rm_im),
            x.log_base_10_1_plus_x_round(rm_re, rm_im),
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
        "0.4811096750#27-0.4841396660#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.4811096787#27-0.4841396697#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.4811096750#27-0.4841396697#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.4811096787#27-0.4841396660#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.4811096787#27-0.4841396697#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+0.50#1i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
        "Infinity-2.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+0.25#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", Nearest, Floor, "Infinity+1.0#1i", Equal, Less);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Less,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "0.25#1", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test("-1.0", Nearest, Floor, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", Nearest, Floor, "0.12#1+0.25#1i", Less, Less);
    test("-1.0i", Nearest, Floor, "0.12#1-0.50#1i", Less, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.50#1i", Equal, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-2.0", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-2.0-0.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-3.0-0.0i", Nearest, Floor, "0.25#2-1.5#2i", Less, Less);
    test("-2.0+1.0i", Nearest, Floor, "0.12#1+1.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "0.50#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.25#1-0.25#1i", Greater, Less);
    test(
        "1.0e30-1.0i",
        Nearest,
        Floor,
        "30.00#7-4.376e-31#7i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "4.314e-31#7-4.376e-31#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.25#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "0.75#2+0.25#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "0.250#4+0.188#4i", Less, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "0.00269#4+0.406#4i",
        Less,
        Less,
    );
    test("2.0+1.0i", Nearest, Floor, "0.50#1+0.12#1i", Equal, Less);
    test("99.0", Nearest, Floor, "2.000#7", Equal, Equal);
    test("5.0+8.0i", Nearest, Floor, "1.0#3+0.38#3i", Equal, Less);
    test("-2.0+3.0i", Nearest, Floor, "0.50#2+0.75#2i", Equal, Less);
    test("17.0+26.0i", Nearest, Floor, "1.50#5+0.406#5i", Equal, Less);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec(0, 10);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec(10, 0);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_round(Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_round(Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_10_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_1_plus_x_prec_round_ref(10, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x.real.log_base_10_1_plus_x_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        if x.imaginary != 0u32 || q.real() >= -1i32 {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with `ComplexBigExponentFloat`
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn log_base_10_1_plus_x_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_11()
        .test_properties(log_base_10_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_10_1_plus_x_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_10_1_plus_x_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_10_1_plus_x_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate().log_base_10_1_plus_x_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_10_1_plus_x_prec_properties() {
    complex_float_part_precs_gen().test_properties(log_base_10_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_round_helper(
    (x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_10_1_plus_x_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_10_1_plus_x_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_10_1_plus_x_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_10_1_plus_x_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate().log_base_10_1_plus_x_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_10_1_plus_x_round_properties() {
    complex_float_rms_gen_var_10().test_properties(log_base_10_1_plus_x_round_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_10_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "9.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+b.20E-100000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+b.1cE-100000002i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        Down,
        Up,
        "1.0+b.20E-100000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        Up,
        Down,
        "1.1+b.1cE-100000002i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+b.20E-100000002i",
        Less,
        Greater,
    );
    test(
        "-b.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0-1.5d0i",
        Less,
        Greater,
    );
    test(
        "-b.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1-1.5d8i",
        Greater,
        Less,
    );
    test("-b.0-1.0E-100000000i", Down, Up, "1.0-1.5d8i", Less, Less);
    test(
        "-b.0-1.0E-100000000i",
        Up,
        Down,
        "1.1-1.5d0i",
        Greater,
        Greater,
    );
    test(
        "-b.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-1.5d8i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "6.cE-100000001+6.f4E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "7.0E-100000001+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "6.cE-100000001+6.f4E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "7.0E-100000001+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "7.0E-100000001+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "3.6E-200000001+6.f4E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "3.8E-200000001+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "3.6E-200000001+6.f4E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "3.8E-200000001+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "3.8E-200000001+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "6.f4E-100000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Down,
        Up,
        "6.f4E-100000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0E-268435456+6.f2E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "6.f2E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.4c+3.7aE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.50+3.79E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.4c+3.7aE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.50+3.79E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.4c+3.79E-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "-7.4E+6+0.aeci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "-7.0E+6+0.ae8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "-7.0E+6+0.aeci",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "-7.4E+6+0.ae8i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "-7.4E+6+0.aeci",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "3.6E-200000001+1.5d8i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "3.8E-200000001+1.5d0i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Down,
        Up,
        "3.6E-200000001+1.5d8i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Up,
        Down,
        "3.8E-200000001+1.5d0i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "3.8E-200000001+1.5d8i",
        Greater,
        Greater,
    );
    test("-1.0+a.0i", Floor, Ceiling, "1.0+0.aeci", Equal, Greater);
    test("-1.0+a.0i", Ceiling, Floor, "1.0+0.ae8i", Equal, Less);
    test("-1.0+a.0i", Down, Up, "1.0+0.aeci", Equal, Greater);
    test("-1.0+a.0i", Up, Down, "1.0+0.ae8i", Equal, Less);
    test("-1.0+a.0i", Nearest, Nearest, "1.0+0.aeci", Equal, Greater);
    test("2.0+1.0i", Floor, Ceiling, "0.80+0.23di", Equal, Greater);
    test("2.0+1.0i", Ceiling, Floor, "0.80+0.23ci", Equal, Less);
    test("2.0+1.0i", Down, Up, "0.80+0.23di", Equal, Greater);
    test("2.0+1.0i", Up, Down, "0.80+0.23ci", Equal, Less);
    test("2.0+1.0i", Nearest, Nearest, "0.80+0.23ci", Equal, Less);
    test("1.0+1.0i", Floor, Ceiling, "0.58+0.339i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.5c+0.338i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.58+0.339i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.5c+0.338i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.58+0.339i", Less, Greater);
    test(
        "1.0E-100000000+3.0i",
        Floor,
        Ceiling,
        "0.80+0.8b0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+3.0i",
        Ceiling,
        Floor,
        "0.88+0.8aci",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+3.0i",
        Down,
        Up,
        "0.80+0.8b0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+3.0i",
        Up,
        Down,
        "0.88+0.8aci",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+3.0i",
        Nearest,
        Nearest,
        "0.80+0.8aci",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000-3.0i",
        Floor,
        Ceiling,
        "0.7c-0.8aci",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-3.0i",
        Ceiling,
        Floor,
        "0.80-0.8b0i",
        Greater,
        Less,
    );
    test("-1.0E-100000000-3.0i", Down, Up, "0.7c-0.8b0i", Less, Less);
    test(
        "-1.0E-100000000-3.0i",
        Up,
        Down,
        "0.80-0.8aci",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-3.0i",
        Nearest,
        Nearest,
        "0.80-0.8aci",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456i", Up, Down, "1.0E-268435456", Greater, Less);
    test("1.0E-268435456i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        Ceiling,
        "1.3E+7-0.574i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        Floor,
        "1.4E+7-0.576i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        Up,
        "1.3E+7-0.576i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Up,
        Down,
        "1.4E+7-0.574i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        Nearest,
        "1.3E+7-0.576i",
        Less,
        Less,
    );
}

#[test]
fn test_log_base_10_1_plus_x() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_10_1_plus_x_assign();
        for z in [(&x).log_base_10_1_plus_x(), x.log_base_10_1_plus_x(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.4811096787#27-0.4841396697#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity+0.50#1i");
    test("NaN-Infinity*i", "Infinity+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-0.0i");
    test("Infinity+Infinity*i", "Infinity+0.25#1i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "Infinity+1.0#1i");
    test("-Infinity-0.0i", "Infinity-1.0#1i");
    test("-Infinity+1.0i", "Infinity+1.0#1i");
    test("-Infinity-Infinity*i", "Infinity-1.0#1i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "0.25#1");
    test("1.0-0.0i", "0.25#1-0.0i");
    test("-1.0", "-Infinity");
    test("-1.0-0.0i", "-Infinity-0.0i");
    test("1.0i", "0.12#1+0.25#1i");
    test("-1.0i", "0.12#1-0.25#1i");
    test("-1.0+1.0i", "0.50#1i");
    test("-1.0-1.0i", "-0.50#1i");
    test("-2.0", "1.0#1i");
    test("-2.0-0.0i", "-1.0#1i");
    test("-3.0-0.0i", "0.25#2-1.5#2i");
    test("-2.0+1.0i", "0.12#1+1.0#1i");
    test("2.0", "0.50#1");
    test("0.5-0.5i", "0.25#1-0.12#1i");
    test("1.0e30-1.0i", "30.00#7-4.314e-31#7i");
    test("1.0e-30-1.0e-30i", "4.314e-31#7-4.314e-31#7i");
    test("-0.5", "-0.25#1");
    test("3.0+4.0i", "0.75#2+0.38#2i");
    test("0.6+0.8i", "0.250#4+0.203#4i");
    test("-0.4+0.8i", "0.00269#4+0.406#4i");
}

#[test]
fn log_base_10_1_plus_x_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).log_base_10_1_plus_x();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().log_base_10_1_plus_x()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.log_base_10_1_plus_x_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.log_base_10_1_plus_x_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

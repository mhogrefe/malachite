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
use malachite_base::num::exponential::traits::{LogBase2Of1PlusX, LogBase2Of1PlusXAssign};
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
fn test_log_base_2_1_plus_x_prec_round() {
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
            z_alt.log_base_2_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_2_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.log_base_2_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "2.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.6082771685241549739864346566750#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.6082771685241549739864346566766#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0#1-1.6082771685241549739864346566766#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0#1-1.6082771685241549739864346566750#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-1.6082771685241549739864346566766#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.5982117535928876454298283938934#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.5982117535928876454298283938950#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.5982117535928876454298283938934#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.5982117535928876454298283938950#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.5982117535928876454298283938934#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.5982113#20-1.6082771685241548#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.5982132#20-1.6082771685241550#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.5982113#20-1.6082771685241550#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.5982132#20-1.6082771685241548#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.5982113#20-1.6082771685241550#53i",
        Less,
        Less,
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
        "Infinity+2.25#5i",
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
        "Infinity+1.12#5i",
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
        "Infinity+4.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-4.75#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+4.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.50#5i",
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
    test("1.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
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
        "0.50000#10+1.12#5i",
        Equal,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-1.19#5i",
        Equal,
        Less,
    );
    test("-1.0+1.0i", 10, 5, Nearest, Floor, "2.25#5i", Equal, Less);
    test("-1.0-1.0i", 10, 5, Nearest, Floor, "-2.38#5i", Equal, Less);
    test("-2.0", 10, 5, Nearest, Floor, "4.50#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-4.75#5i", Equal, Less);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-4.75#5i",
        Equal,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+3.38#5i",
        Equal,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.5859#10", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.66113#10-0.469#5i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "99.625#10-1.48e-30#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.4406e-30#10-1.48e-30#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.5000#10+1.12#5i",
        Equal,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.86133#10+0.656#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.0090942#10+1.31#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+1.12#5i",
        Equal,
        Less,
    );
    test(
        "-1.0+8.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.0000#10+2.25#5i",
        Equal,
        Less,
    );
    test("31.0", 10, 5, Nearest, Floor, "5.0000#10", Equal, Equal);
    test(
        "-5.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.5000#10-3.50#5i",
        Equal,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("7.0", 2, 1, Exact, Exact, "3.0#2", Equal, Equal);
}

#[test]
fn test_log_base_2_1_plus_x_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.log_base_2_1_plus_x_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_2_1_plus_x_prec_ref(prec_re, prec_im),
                x.log_base_2_1_plus_x_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0#1-2.0#1i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0#1-1.6082771685241549739864346566766#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.5982117535928876454298283938934#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.5982113#20-1.6082771685241550#53i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+2.25#5i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+1.12#5i",
        Equal,
        Less,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+4.50#5i", Equal, Less);
    test("-Infinity-0.0i", 10, 5, "Infinity-4.50#5i", Equal, Greater);
    test("-Infinity+1.0i", 10, 5, "Infinity+4.50#5i", Equal, Less);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-3.38#5i",
        Equal,
        Greater,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", 10, 5, "0.50000#10+1.12#5i", Equal, Less);
    test("-1.0i", 10, 5, "0.50000#10-1.12#5i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "2.25#5i", Equal, Less);
    test("-1.0-1.0i", 10, 5, "-2.25#5i", Equal, Greater);
    test("-2.0", 10, 5, "4.50#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "-4.50#5i", Equal, Greater);
    test("-3.0-0.0i", 10, 5, "1.0000#10-4.50#5i", Equal, Greater);
    test("-2.0+1.0i", 10, 5, "0.50000#10+3.38#5i", Equal, Less);
    test("2.0", 10, 5, "1.5859#10", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.66113#10-0.469#5i", Greater, Less);
    test("1.0e30-1.0i", 10, 5, "99.625#10-1.43e-30#5i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "1.4406e-30#10-1.43e-30#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-1.0000#10", Equal, Equal);
    test("3.0+4.0i", 10, 5, "2.5000#10+1.12#5i", Equal, Less);
    test("0.6+0.8i", 10, 5, "0.86133#10+0.656#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "0.0090942#10+1.38#5i", Less, Greater);
    test("0.0+1.0i", 10, 5, "0.50000#10+1.12#5i", Equal, Less);
    test("-1.0+8.0i", 10, 5, "3.0000#10+2.25#5i", Equal, Less);
    test("31.0", 10, 5, "5.0000#10", Equal, Equal);
    test("-5.0-4.0i", 10, 5, "2.5000#10-3.38#5i", Equal, Greater);
}

#[test]
fn test_log_base_2_1_plus_x_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_2_1_plus_x_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_2_1_plus_x_round_ref(rm_re, rm_im),
            x.log_base_2_1_plus_x_round(rm_re, rm_im),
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
        "1.598211750#27-1.608277157#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.598211765#27-1.608277172#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "1.598211750#27-1.608277172#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.598211765#27-1.608277157#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "1.598211750#27-1.608277172#27i",
        Less,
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
        "Infinity+2.0#1i",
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
        "Infinity+1.0#1i",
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
    test("-Infinity", Nearest, Floor, "Infinity+4.0#1i", Equal, Less);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-8.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+4.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity-4.0#1i",
        Equal,
        Less,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0", Nearest, Floor, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", Nearest, Floor, "0.50#1+1.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "0.50#1-2.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "2.0#1i", Equal, Less);
    test("-1.0-1.0i", Nearest, Floor, "-4.0#1i", Equal, Less);
    test("-2.0", Nearest, Floor, "4.0#1i", Equal, Less);
    test("-2.0-0.0i", Nearest, Floor, "-8.0#1i", Equal, Less);
    test("-3.0-0.0i", Nearest, Floor, "1.0#2-6.0#2i", Equal, Less);
    test("-2.0+1.0i", Nearest, Floor, "0.50#1+2.0#1i", Equal, Less);
    test("2.0", Nearest, Floor, "2.0#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-0.50#1i", Less, Less);
    test(
        "1.0e30-1.0i",
        Nearest,
        Floor,
        "100.0#7-1.454e-30#7i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "1.442e-30#7-1.442e-30#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "-1.0#1", Equal, Equal);
    test("3.0+4.0i", Nearest, Floor, "2.0#2+1.0#2i", Less, Less);
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.875#4+0.625#4i",
        Greater,
        Less,
    );
    test("-0.4+0.8i", Nearest, Floor, "0.00879#4+1.25#4i", Less, Less);
    test("0.0+1.0i", Nearest, Floor, "0.50#1+1.0#1i", Equal, Less);
    test("-1.0+8.0i", Nearest, Floor, "4.0#1+2.0#1i", Greater, Less);
    test("31.0", Nearest, Floor, "5.00#5", Equal, Equal);
    test("-5.0-4.0i", Nearest, Floor, "2.5#3-3.5#3i", Equal, Less);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec(0, 10);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec(10, 0);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_round(Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_round(Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_2_1_plus_x_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_2_1_plus_x_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_2_1_plus_x_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_2_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_2_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_2_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .log_base_2_1_plus_x_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_1_plus_x_prec_round_ref(2, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with `log_base_power_of_2_1_plus_x`
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(1, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x.real.log_base_2_1_plus_x_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        if x.imaginary != 0u32 || q.real() >= -1i32 {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexFloat::log_base_2_1_plus_x_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with `ComplexBigExponentFloat`
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .log_base_2_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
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
fn log_base_2_1_plus_x_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_11()
        .test_properties(log_base_2_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_2_1_plus_x_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.log_base_2_1_plus_x_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_2_1_plus_x_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_2_1_plus_x_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_2_1_plus_x_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate().log_base_2_1_plus_x_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_2_1_plus_x_prec_properties() {
    complex_float_part_precs_gen().test_properties(log_base_2_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_2_1_plus_x_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.log_base_2_1_plus_x_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_2_1_plus_x_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_2_1_plus_x_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_2_1_plus_x_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().log_base_2_1_plus_x_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_2_1_plus_x_round_properties() {
    complex_float_rms_gen_var_10().test_properties(log_base_2_1_plus_x_round_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_2_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_2_1_plus_x_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "7.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "3.0+2.e3E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "3.2+2.e2E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        Down,
        Up,
        "3.0+2.e3E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        Up,
        Down,
        "3.2+2.e2E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "3.0+2.e3E-100000001i",
        Less,
        Greater,
    );
    test(
        "-9.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "3.0-4.88i",
        Less,
        Greater,
    );
    test(
        "-9.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "3.2-4.8ai",
        Greater,
        Less,
    );
    test("-9.0-1.0E-100000000i", Down, Up, "3.0-4.8ai", Less, Less);
    test(
        "-9.0-1.0E-100000000i",
        Up,
        Down,
        "3.2-4.88i",
        Greater,
        Greater,
    );
    test(
        "-9.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "3.0-4.88i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.7E-100000000+1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.8E-100000000+1.710E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.7E-100000000+1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.8E-100000000+1.710E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.7E-100000000+1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "b.8E-200000001+1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "c.0E-200000001+1.710E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "b.8E-200000001+1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "c.0E-200000001+1.710E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "b.8E-200000001+1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+1.710E-100000000i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Down,
        Up,
        "1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0E-268435456+1.710E-100000000i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.718E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+b.8cE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+b.88E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "1.0+b.8cE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.1+b.88E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+b.8cE-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.8E+7+2.45i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.7E+7+2.44i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "-1.7E+7+2.45i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "-1.8E+7+2.44i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.8E+7+2.44i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "b.8E-200000001+4.8ai",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "c.0E-200000001+4.88i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Down,
        Up,
        "b.8E-200000001+4.8ai",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Up,
        Down,
        "c.0E-200000001+4.88i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "b.8E-200000001+4.88i",
        Less,
        Less,
    );
    test("-1.0+8.0i", Floor, Ceiling, "3.0+2.45i", Equal, Greater);
    test("-1.0+8.0i", Ceiling, Floor, "3.0+2.44i", Equal, Less);
    test("-1.0+8.0i", Down, Up, "3.0+2.45i", Equal, Greater);
    test("-1.0+8.0i", Up, Down, "3.0+2.44i", Equal, Less);
    test("-1.0+8.0i", Nearest, Nearest, "3.0+2.44i", Equal, Less);
    test("2.0+1.0i", Floor, Ceiling, "1.a+0.76ei", Less, Greater);
    test("2.0+1.0i", Ceiling, Floor, "1.b+0.76ci", Greater, Less);
    test("2.0+1.0i", Down, Up, "1.a+0.76ei", Less, Greater);
    test("2.0+1.0i", Up, Down, "1.b+0.76ci", Greater, Less);
    test("2.0+1.0i", Nearest, Nearest, "1.b+0.76ei", Greater, Greater);
    test("1.0+1.0i", Floor, Ceiling, "1.2+0.ab4i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.3+0.ab0i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.2+0.ab4i", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.3+0.ab0i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.3+0.ab4i", Greater, Greater);
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.80+1.228i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.88+1.220i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "0.80+1.228i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.88+1.220i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.80+1.220i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "0.7c-1.220i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "0.80-1.228i",
        Greater,
        Less,
    );
    test("-1.0E-100000000-1.0i", Down, Up, "0.7c-1.228i", Less, Less);
    test(
        "-1.0E-100000000-1.0i",
        Up,
        Down,
        "0.80-1.220i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "0.80-1.220i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "1.718E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456+1.710E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "1.718E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456+1.710E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "1.718E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.7E-268435456+1.718E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.8E-268435456+1.710E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.7E-268435456+1.718E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.8E-268435456+1.710E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.7E-268435456+1.718E-268435456i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        Ceiling,
        "3.eE+7-1.220i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        Floor,
        "4.0E+7-1.228i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        Up,
        "3.eE+7-1.228i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Up,
        Down,
        "4.0E+7-1.220i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        Nearest,
        "4.0E+7-1.220i",
        Greater,
        Greater,
    );
}

#[test]
fn test_log_base_2_1_plus_x() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_2_1_plus_x_assign();
        for z in [(&x).log_base_2_1_plus_x(), x.log_base_2_1_plus_x(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "1.598211750#27-1.608277172#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity+2.0#1i");
    test("NaN-Infinity*i", "Infinity+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-0.0i");
    test("Infinity+Infinity*i", "Infinity+1.0#1i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "Infinity+4.0#1i");
    test("-Infinity-0.0i", "Infinity-4.0#1i");
    test("-Infinity+1.0i", "Infinity+4.0#1i");
    test("-Infinity-Infinity*i", "Infinity-4.0#1i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "-Infinity");
    test("-1.0-0.0i", "-Infinity-0.0i");
    test("1.0i", "0.50#1+1.0#1i");
    test("-1.0i", "0.50#1-1.0#1i");
    test("-1.0+1.0i", "2.0#1i");
    test("-1.0-1.0i", "-2.0#1i");
    test("-2.0", "4.0#1i");
    test("-2.0-0.0i", "-4.0#1i");
    test("-3.0-0.0i", "1.0#2-4.0#2i");
    test("-2.0+1.0i", "0.50#1+4.0#1i");
    test("2.0", "2.0#1");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("1.0e30-1.0i", "100.0#7-1.442e-30#7i");
    test("1.0e-30-1.0e-30i", "1.442e-30#7-1.442e-30#7i");
    test("-0.5", "-1.0#1");
    test("3.0+4.0i", "2.0#2+1.0#2i");
    test("0.6+0.8i", "0.875#4+0.688#4i");
    test("-0.4+0.8i", "0.00879#4+1.38#4i");
}

#[test]
fn log_base_2_1_plus_x_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).log_base_2_1_plus_x();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().log_base_2_1_plus_x()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.log_base_2_1_plus_x_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.log_base_2_1_plus_x_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

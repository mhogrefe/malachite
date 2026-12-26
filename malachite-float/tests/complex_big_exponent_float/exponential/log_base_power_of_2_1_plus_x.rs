// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2,
    complex_big_exponent_float_pow_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_power_of_2_1_plus_x_prec_round() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt
            .log_base_power_of_2_1_plus_x_prec_round_assign(pow, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, rm_re, rm_im),
            x.log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "1.0-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Down,
        Up,
        "0.50-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Up,
        Down,
        "1.0-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.53609238950805165799547821889195i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.5360923895080516579954782188927i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Down,
        Up,
        "0.50-0.5360923895080516579954782188927i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Up,
        Down,
        "1.0-0.53609238950805165799547821889195i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.53609238950805165799547821889195i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "0.5327372511976292151432761312973-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "0.53273725119762921514327613129808-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Down,
        Up,
        "0.5327372511976292151432761312973-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Up,
        Down,
        "0.53273725119762921514327613129808-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "0.53273725119762921514327613129808-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "0.53273678-0.53609238950805160i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Ceiling,
        Floor,
        "0.5327377-0.53609238950805171i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Down,
        Up,
        "0.53273678-0.53609238950805171i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Up,
        Down,
        "0.5327377-0.53609238950805160i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "0.53273678-0.53609238950805160i",
        Less,
        Greater,
    );
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.75i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", 3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.38i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.19i",
        Equal,
        Less,
    );
    test("0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 3, 10, 5, Nearest, Floor, "0.33350", Greater, Equal);
    test(
        "1.0-0.0i", 3, 10, 5, Nearest, Floor, "0.33350", Greater, Equal,
    );
    test("-1.0", 3, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675+0.38i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675-0.391i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", 3, 10, 5, Nearest, Floor, "0.75i", Equal, Less);
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.781i",
        Equal,
        Less,
    );
    test("-2.0", 3, 10, 5, Nearest, Floor, "1.5i", Equal, Less);
    test("-2.0-0.0i", 3, 10, 5, Nearest, Floor, "1.5i", Equal, Less);
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.33350+1.5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675+1.12i",
        Greater,
        Less,
    );
    test("2.0", 3, 10, 5, Nearest, Floor, "0.52832", Less, Equal);
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.2202-0.16i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "33.25-4.9e-31i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "4.7994e-31-4.9e-31i",
        Less,
        Less,
    );
    test("-0.5", 3, 10, 5, Nearest, Floor, "-0.33350", Less, Equal);
    test(
        "3.0+4.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.83301+0.38i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.2871+0.22i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.0030327+0.44i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675+0.38i",
        Greater,
        Less,
    );
    test(
        "-1.0+8.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.75i",
        Equal,
        Less,
    );
    test("31.0", 3, 10, 5, Nearest, Floor, "1.6660", Less, Equal);
    test(
        "1.0-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.391i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.598-1.62i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50+1.12i",
        Equal,
        Less,
    );
    test("4.0", 1, 10, 5, Nearest, Floor, "2.320", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.7988-0.812i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.25+0.562i",
        Equal,
        Less,
    );
    test("4.0", 2, 10, 5, Nearest, Floor, "1.160", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.598+1.56i",
        Greater,
        Less,
    );
    test(
        "0.0+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50-1.19i",
        Equal,
        Less,
    );
    test("4.0", -1, 10, 5, Nearest, Floor, "-2.320", Greater, Equal);
    test(
        "Infinity",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("0.0", -1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", -1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.5332+0.531i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.16675-0.391i",
        Less,
        Less,
    );
    test("4.0", -3, 10, 5, Nearest, Floor, "-0.77441", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        64,
        10,
        5,
        Nearest,
        Floor,
        "0.02496-0.0254i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        64,
        10,
        5,
        Nearest,
        Floor,
        "0.0078+0.0176i",
        Equal,
        Less,
    );
    test("4.0", 64, 10, 5, Nearest, Floor, "0.03625", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "-1.732e-19+1.69e-19i",
        Greater,
        Less,
    );
    test(
        "0.0+1.0i",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "-5.4e-20-1.29e-19i",
        Equal,
        Less,
    );
    test(
        "4.0",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "-2.516e-19",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "1.732e-19-1.76e-19i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "5.4e-20+1.22e-19i",
        Less,
        Less,
    );
    test(
        "4.0",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "2.516e-19",
        Less,
        Equal,
    );
    test("0.0", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 3, 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 3, 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("63.0", 3, 2, 1, Exact, Exact, "2.0", Equal, Equal);
}

#[test]
fn test_log_base_power_of_2_1_plus_x_prec() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im),
            x.log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        "0.50-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        "0.50-0.53609238950805165799547821889195i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        "0.53273725119762921514327613129808-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        "0.53273678-0.53609238950805160i",
        Less,
        Greater,
    );
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 3, 10, 5, "Infinity+0.75i", Equal, Less);
    test("NaN-Infinity*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 3, 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        "Infinity+0.38i",
        Equal,
        Less,
    );
    test("Infinity+NaN*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "Infinity+1.5i", Equal, Less);
    test("-Infinity-0.0i", 3, 10, 5, "Infinity+1.5i", Equal, Less);
    test("-Infinity+1.0i", 3, 10, 5, "Infinity+1.5i", Equal, Less);
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        "Infinity-1.12i",
        Equal,
        Greater,
    );
    test("0.0", 3, 10, 5, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, "0.0", Equal, Equal);
    test("1.0", 3, 10, 5, "0.33350", Greater, Equal);
    test("1.0-0.0i", 3, 10, 5, "0.33350", Greater, Equal);
    test("-1.0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 3, 10, 5, "-Infinity", Equal, Equal);
    test("1.0i", 3, 10, 5, "0.16675+0.38i", Greater, Less);
    test("-1.0i", 3, 10, 5, "0.16675-0.38i", Greater, Greater);
    test("-1.0+1.0i", 3, 10, 5, "0.75i", Equal, Less);
    test("-1.0-1.0i", 3, 10, 5, "-0.75i", Equal, Greater);
    test("-2.0", 3, 10, 5, "1.5i", Equal, Less);
    test("-2.0-0.0i", 3, 10, 5, "1.5i", Equal, Less);
    test("-3.0-0.0i", 3, 10, 5, "0.33350+1.5i", Greater, Less);
    test("-2.0+1.0i", 3, 10, 5, "0.16675+1.12i", Greater, Less);
    test("2.0", 3, 10, 5, "0.52832", Less, Equal);
    test("0.5-0.5i", 3, 10, 5, "0.2202-0.16i", Less, Less);
    test("1.0e30-1.0i", 3, 10, 5, "33.25-4.9e-31i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        "4.7994e-31-4.68e-31i",
        Less,
        Greater,
    );
    test("-0.5", 3, 10, 5, "-0.33350", Less, Equal);
    test("3.0+4.0i", 3, 10, 5, "0.83301+0.38i", Less, Less);
    test("0.6+0.8i", 3, 10, 5, "0.2871+0.227i", Less, Greater);
    test("-0.4+0.8i", 3, 10, 5, "0.0030327+0.453i", Less, Greater);
    test("0.0+1.0i", 3, 10, 5, "0.16675+0.38i", Greater, Less);
    test("-1.0+8.0i", 3, 10, 5, "1.0+0.75i", Equal, Less);
    test("31.0", 3, 10, 5, "1.6660", Less, Equal);
    test("1.0-2.0i", 3, 10, 5, "0.50-0.38i", Equal, Greater);
    test("0.33333333-2.7182818i", 1, 10, 5, "1.598-1.62i", Less, Less);
    test("0.0+1.0i", 1, 10, 5, "0.50+1.12i", Equal, Less);
    test("4.0", 1, 10, 5, "2.320", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        "0.7988-0.812i",
        Less,
        Less,
    );
    test("0.0+1.0i", 2, 10, 5, "0.25+0.562i", Equal, Less);
    test("4.0", 2, 10, 5, "1.160", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -1,
        10,
        5,
        "-1.598+1.62i",
        Greater,
        Greater,
    );
    test("0.0+1.0i", -1, 10, 5, "-0.50-1.12i", Equal, Greater);
    test("4.0", -1, 10, 5, "-2.320", Greater, Equal);
    test("Infinity", -1, 10, 5, "-Infinity", Equal, Equal);
    test("0.0", -1, 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", -1, 10, 5, "0.0", Equal, Equal);
    test("-1.0", -1, 10, 5, "Infinity", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        5,
        "-0.5332+0.531i",
        Less,
        Less,
    );
    test("0.0+1.0i", -3, 10, 5, "-0.16675-0.38i", Less, Greater);
    test("4.0", -3, 10, 5, "-0.77441", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        64,
        10,
        5,
        "0.02496-0.0254i",
        Less,
        Less,
    );
    test("0.0+1.0i", 64, 10, 5, "0.0078+0.0176i", Equal, Less);
    test("4.0", 64, 10, 5, "0.03625", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -9223372036854775808,
        10,
        5,
        "-1.732e-19+1.76e-19i",
        Greater,
        Greater,
    );
    test(
        "0.0+1.0i",
        -9223372036854775808,
        10,
        5,
        "-5.4e-20-1.22e-19i",
        Equal,
        Greater,
    );
    test(
        "4.0",
        -9223372036854775808,
        10,
        5,
        "-2.516e-19",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        9223372036854775807,
        10,
        5,
        "1.732e-19-1.76e-19i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        9223372036854775807,
        10,
        5,
        "5.4e-20+1.22e-19i",
        Less,
        Less,
    );
    test("4.0", 9223372036854775807, 10, 5, "2.516e-19", Less, Equal);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_assign(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_5() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_5() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_5() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_ref(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_assign(0, 10, 10);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_1_plus_x_prec_round_helper(
    (x, pow, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_power_of_2_1_plus_x_prec_round_assign(pow, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the logarithm to the base 1/b is the negative of the logarithm to the base b
    if pow != i64::MIN && !z.real.is_nan() && !z.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            x.log_base_power_of_2_1_plus_x_prec_round_ref(-pow, prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(-z_alt, z);
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt.reverse(), o_im);
    }
    // - agrees with the logarithm of a `BigExponentFloat`, if the input is real and has a real
    //   logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::log_base_power_of_2_1_plus_x_gaussian_rational_prec_round(
                    q, pow, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with the logarithm of 1 + x
        let (z_alt, o_re_alt, o_im_alt) = (&x + ComplexBigExponentFloat::ONE)
            .log_base_power_of_2_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_power_of_2_1_plus_x_prec_round_properties() {
    complex_big_exponent_float_pow_part_precs_and_rms_gen_var_2()
        .test_properties(log_base_power_of_2_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_1_plus_x_prec_helper(
    (x, pow, prec_re, prec_im): (ComplexBigExponentFloat, i64, u64, u64),
) {
    let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_power_of_2_1_plus_x_prec_properties() {
    complex_big_exponent_float_pow_part_precs_gen()
        .test_properties(log_base_power_of_2_1_plus_x_prec_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_power_of_2_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_round(3, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "3f.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0+1.ec8E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "3f.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2+1.ecE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "3f.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0+1.ec8E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "3f.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2+1.ecE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "3f.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0+1.ec8E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "-41.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0-1.828i",
        Less,
        Greater,
    );
    test(
        "-41.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2-1.83i",
        Greater,
        Less,
    );
    test(
        "-41.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0-1.83i",
        Less,
        Less,
    );
    test(
        "-41.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2-1.828i",
        Greater,
        Greater,
    );
    test(
        "-41.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0-1.83i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.8E-10000000000000000000001+7.b2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.cE-10000000000000000000001+7.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.8E-10000000000000000000001+7.b2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "7.cE-10000000000000000000001+7.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.cE-10000000000000000000001+7.b2E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.cE-20000000000000000000001+7.b2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.eE-20000000000000000000001+7.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.cE-20000000000000000000001+7.b2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.eE-20000000000000000000001+7.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.eE-20000000000000000000001+7.b2E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.0E-40000000000000000000002+7.b2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "f.8E-40000000000000000000002+7.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.0E-40000000000000000000002+7.b2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "f.8E-40000000000000000000002+7.bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "f.8E-40000000000000000000002+7.b2E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.54+3.d9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.58+3.d8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.54+3.d9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.58+3.d8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.54+3.d9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-2.eE+18+0.c18i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-2.cE+18+0.c14i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-2.cE+18+0.c18i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-2.eE+18+0.c14i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-2.eE+18+0.c18i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.cE-20000000000000000000001+1.83i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.eE-20000000000000000000001+1.828i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.cE-20000000000000000000001+1.83i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.eE-20000000000000000000001+1.828i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.eE-20000000000000000000001+1.83i",
        Greater,
        Greater,
    );
    test("-1.0+40.0i", Floor, Ceiling, "2.0+0.c18i", Equal, Greater);
    test("-1.0+40.0i", Ceiling, Floor, "2.0+0.c14i", Equal, Less);
    test("-1.0+40.0i", Down, Up, "2.0+0.c18i", Equal, Greater);
    test("-1.0+40.0i", Up, Down, "2.0+0.c14i", Equal, Less);
    test("-1.0+40.0i", Nearest, Nearest, "2.0+0.c18i", Equal, Greater);
    test("2.0+1.0i", Floor, Ceiling, "0.88+0.27ai", Less, Greater);
    test("2.0+1.0i", Ceiling, Floor, "0.9+0.279i", Greater, Less);
    test("2.0+1.0i", Down, Up, "0.88+0.27ai", Less, Greater);
    test("2.0+1.0i", Up, Down, "0.9+0.279i", Greater, Less);
    test("2.0+1.0i", Nearest, Nearest, "0.9+0.27ai", Greater, Greater);
    test("1.0+1.0i", Floor, Ceiling, "0.6+0.392i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.64+0.391i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.6+0.392i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.64+0.391i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.64+0.391i", Greater, Less);
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.2a+0.60ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.2c+0.60ai",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.2a+0.60ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.2c+0.60ai",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.2a+0.60ci",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "0.2a-0.60ai",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "0.2c-0.60ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "0.2a-0.60ci",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "0.2c-0.60ai",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "0.2a-0.60ci",
        Less,
        Less,
    );
}

// Inputs that reach each branch of the computation of the real part.
#[test]
fn log_base_power_of_2_1_plus_x_branches() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            x.log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the first approximation of the real part is not decisive
    test(
        "7.0+1.0E-300i",
        9223372036854775807,
        1,
        1,
        Up,
        Floor,
        "8.0E-16+4.0E-317i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-300i",
        9223372036854775807,
        1,
        1,
        Down,
        Down,
        "2.0E-16+1.0E-316i",
        Less,
        Less,
    );
    // - the rounded |w|^2 is a rational power of b, but its logarithm has too many bits
    test(
        "7.0+1.0E-40i",
        60,
        64,
        64,
        Up,
        Up,
        "0.0cccccccccccccccd+c.4f9d8b4a67fefb8E-43i",
        Greater,
        Greater,
    );
    test(
        "f.0+1.0E-40i",
        3,
        1,
        1,
        Down,
        Down,
        "1.0+4.0E-42i",
        Less,
        Less,
    );
    // - the rounded |w|^2 is a rational power of b, but the working precision is too low at first
    test(
        "7.0+1.0E-40i",
        -9223372036854775808,
        24,
        53,
        Down,
        Floor,
        "-6.0E-16-5.c551d94ae0bfcE-57i",
        Greater,
        Less,
    );
    test(
        "1.0E-40+1.0i",
        -9223372036854775808,
        24,
        53,
        Down,
        Floor,
        "-1.0E-16-2.4424608b6bbd8E-16i",
        Greater,
        Less,
    );
    // - the real part is slightly greater than a number with few bits
    test(
        "f.0+1.0E-300i",
        2,
        24,
        53,
        Up,
        Up,
        "2.000004+b.8aa3b295c17f8E-302i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-300i",
        2,
        2,
        3,
        Up,
        Floor,
        "2.0-1.8E-301i",
        Greater,
        Less,
    );
    // - the real part is slightly less than a number with few bits
    test(
        "-1.0E-300+1.0i",
        2,
        5,
        10,
        Nearest,
        Nearest,
        "0.4+0.91i",
        Greater,
        Less,
    );
    // - the real part is slightly less than a number with few bits, and b < 1
    test(
        "1.0+1.0E-300i",
        -2,
        64,
        64,
        Up,
        Up,
        "-0.8000000000000001-5.c551d94ae0bf85eE-301i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-40i",
        -2,
        2,
        3,
        Floor,
        Down,
        "-2.0+1.4E-41i",
        Less,
        Less,
    );
    // - the real part is slightly greater than a number with few bits, and b < 1
    test(
        "-1.0E-300+1.0i",
        -1,
        2,
        3,
        Nearest,
        Nearest,
        "-0.8-1.4i",
        Less,
        Less,
    );
    test(
        "-1.0E-300+1.0i",
        -1,
        64,
        64,
        Nearest,
        Floor,
        "-0.8-1.22123045b5deb9c6i",
        Less,
        Less,
    );
}

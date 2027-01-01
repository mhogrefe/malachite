// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_big_exponent_float_base_part_precs_gen,
    complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
};
use malachite_float::{
    BigExponentFloat, ComplexBigExponentFloat as Complex, ComplexBigExponentFloat,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_big_exponent_float_base_1_plus_x_prec_round() {
    let test = |s,
                base,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let base = BigExponentFloat::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt
            .log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
                &base, prec_re, prec_im, rm_re, rm_im,
            );
        for (z, o_re, o_im) in [
            x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
                &base, prec_re, prec_im, rm_re, rm_im,
            ),
            x.log_base_big_exponent_float_base_1_plus_x_prec_round(
                &base, prec_re, prec_im, rm_re, rm_im,
            ),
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
        "2.5",
        1,
        1,
        Floor,
        Ceiling,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        1,
        Down,
        Up,
        "1.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        1,
        Up,
        Down,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.216614712059048566252912010684i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Down,
        Up,
        "1.0-1.216614712059048566252912010684i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Up,
        Down,
        "2.0-1.2166147120590485662529120106825i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Floor,
        Ceiling,
        "1.2090005196001728258760970784293-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Ceiling,
        Floor,
        "1.20900051960017282587609707843-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Down,
        Up,
        "1.2090005196001728258760970784293-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Up,
        Down,
        "1.20900051960017282587609707843-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Nearest,
        Nearest,
        "1.2090005196001728258760970784293-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.2090-1.21661i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Ceiling,
        Floor,
        "1.211-1.2166157i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Down,
        Up,
        "1.2090-1.2166157i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Up,
        Down,
        "1.211-1.21661i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.2090-1.21661i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Floor,
        Ceiling,
        "1.2090005196001728258760970784293-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Ceiling,
        Floor,
        "1.20900051960017282587609707843-1.216614712059048566252912010684i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Down,
        Up,
        "1.2090005196001728258760970784293-1.216614712059048566252912010684i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Up,
        Down,
        "1.20900051960017282587609707843-1.2166147120590485662529120106825i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Nearest,
        Nearest,
        "1.2090005196001728258760970784293-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        10,
        20,
        Floor,
        Ceiling,
        "1.008-1.01471i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        10,
        20,
        Nearest,
        Nearest,
        "1.008-1.01471i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        10,
        20,
        Floor,
        Ceiling,
        "1.598-1.60828i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        10,
        20,
        Nearest,
        Nearest,
        "1.598-1.60828i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.5996+1.6082783i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.598+1.60828i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        10,
        20,
        Floor,
        Ceiling,
        "-3.852+3.8750191i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        10,
        20,
        Nearest,
        Nearest,
        "-3.852+3.875015i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.48096-0.4841394i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.48096-0.4841394i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        10,
        20,
        Floor,
        Ceiling,
        "0.016022-0.016137928i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        10,
        20,
        Nearest,
        Nearest,
        "0.016022-0.016137928i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        10,
        20,
        Floor,
        Ceiling,
        "-0.01605+0.016137630i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        10,
        20,
        Nearest,
        Nearest,
        "-0.016022+0.016137630i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        10,
        20,
        Floor,
        Ceiling,
        "1.1612e6-1168924.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        10,
        20,
        Nearest,
        Nearest,
        "1.1612e6-1168924.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("5.25", "2.5", 10, 20, Floor, Ceiling, "2.0", Equal, Equal);
    test("5.25", "2.5", 10, 20, Nearest, Nearest, "2.0", Equal, Equal);
    test(
        "5.25", "0.5", 10, 20, Floor, Ceiling, "-2.6445", Less, Equal,
    );
    test(
        "5.25", "0.5", 10, 20, Nearest, Nearest, "-2.6445", Less, Equal,
    );
    test(
        "-0.5", "2.5", 10, 20, Floor, Ceiling, "-0.75684", Less, Equal,
    );
    test(
        "-0.5", "2.5", 10, 20, Nearest, Nearest, "-0.75684", Less, Equal,
    );
    test("7.0", "0.5", 10, 20, Floor, Ceiling, "-3.0", Equal, Equal);
    test("7.0", "0.5", 10, 20, Nearest, Nearest, "-3.0", Equal, Equal);
    test("7.0", "4.0", 10, 20, Floor, Ceiling, "1.5", Equal, Equal);
    test("7.0", "4.0", 10, 20, Nearest, Nearest, "1.5", Equal, Equal);
    test(
        "2.0+4.0i",
        "0.2",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0098-0.58176517i",
        Less,
        Greater,
    );
    test(
        "2.0+4.0i",
        "0.2",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0098-0.58176517i",
        Less,
        Greater,
    );
    test("0.0", "2.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "2.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "0.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "0.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "2.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0", "2.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0-0.0i", "2.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "2.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "0.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "0.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("1.0", "2.5", 10, 20, Floor, Ceiling, "0.7559", Less, Equal);
    test(
        "1.0", "2.5", 10, 20, Nearest, Nearest, "0.75684", Greater, Equal,
    );
    test("1.0", "0.5", 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("1.0", "0.5", 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test(
        "-1.0",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0", "0.5", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "-1.0", "0.5", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-1.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i", "2.5", 10, 20, Floor, Ceiling, "0.7559", Less, Equal,
    );
    test(
        "1.0-0.0i", "2.5", 10, 20, Nearest, Nearest, "0.75684", Greater, Equal,
    );
    test(
        "1.0-0.0i", "0.5", 10, 20, Floor, Ceiling, "-1.0", Equal, Equal,
    );
    test(
        "1.0-0.0i", "0.5", 10, 20, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test(
        "1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.3779+0.85715008i",
        Less,
        Greater,
    );
    test(
        "1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842+0.8571491i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50-1.1330891i",
        Equal,
        Greater,
    );
    test(
        "1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50-1.133091i",
        Equal,
        Less,
    );
    test(
        "-1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.3779-0.8571491i",
        Less,
        Greater,
    );
    test(
        "-1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842-0.8571491i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50+1.133091i",
        Equal,
        Greater,
    );
    test(
        "-1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50+1.133091i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.7143002i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.714298i",
        Equal,
        Less,
    );
    test(
        "-1.0+1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-2.2661781i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-2.266182i",
        Equal,
        Less,
    );
    test(
        "-2.0",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "3.4286003i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "3.428596i",
        Equal,
        Less,
    );
    test(
        "-2.0",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-4.5323563i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-4.532364i",
        Equal,
        Less,
    );
    test(
        "-2.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "3.4286003i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "3.428596i",
        Equal,
        Less,
    );
    test(
        "-2.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-4.5323563i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-4.532364i",
        Equal,
        Less,
    );
    test(
        "NaN",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "2.5", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "2.5", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+3.4286003i",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+3.428596i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-4.5323563i",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-4.532364i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+2.571449i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+2.571449i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-3.399269i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-3.399269i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity-1.714298i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-1.714298i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+2.266182i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+2.266182i",
        Equal,
        Greater,
    );
    test(
        "0.6+0.8i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.65137+0.50600529i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.65137+0.50600529i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.86230-0.6689014i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.8613-0.66890240i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.50-0.35114431i",
        Equal,
        Greater,
    );
    test(
        "0.5-0.5i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.50-0.3511448i",
        Equal,
        Less,
    );
    test(
        "0.5-0.5i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.66113+0.46418810i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.66113+0.46418810i",
        Less,
        Greater,
    );
    test("2.5", "2.5", 10, 20, Floor, Ceiling, "1.367", Less, Equal);
    test("2.5", "2.5", 10, 20, Nearest, Nearest, "1.367", Less, Equal);
    test("2.5", "0.5", 10, 20, Floor, Ceiling, "-1.809", Less, Equal);
    test(
        "2.5", "0.5", 10, 20, Nearest, Nearest, "-1.8066", Greater, Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.0893e-30-1.0896114e-30i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.0893e-30-1.089613e-30i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.4406e-30+1.440391e-30i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.4406e-30+1.4403895e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "75.375-1.0910769e-30i",
        Less,
        Greater,
    );
    test(
        "1.0e30-1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "75.375-1.091078e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-99.75+1.4423274e-30i",
        Less,
        Greater,
    );
    test(
        "1.0e30-1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-99.625+1.442326e-30i",
        Greater,
        Less,
    );
    test("0.0", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("1.0", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1.0", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "1.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("0.5", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.5", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.5", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.5", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("2.0", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2.0", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "2.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "2.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.5-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("-0.5", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.5", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.5", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-0.5", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("-1.5", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1.5", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-1.5", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-1.5", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-1.5-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("0.5i", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.5i", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.5i", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.5i", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-2.0-3.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-3.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-3.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-3.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("1.0i", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1.0i", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1.0i", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "1.0i", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "NaN",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 10, 20, Floor, Ceiling, "NaN", Equal, Equal,
    );
    test(
        "Infinity", "0.0", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "Infinity", "Infinity", 10, 20, Floor, Ceiling, "NaN", Equal, Equal,
    );
    test(
        "Infinity", "Infinity", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "-Infinity-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1.0", "0.0", 10, 20, Floor, Ceiling, "NaN", Equal, Equal);
    test("-1.0", "0.0", 10, 20, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "-1.0", "Infinity", 10, 20, Floor, Ceiling, "NaN", Equal, Equal,
    );
    test(
        "-1.0", "Infinity", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test("-0.0", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("5.25", "2.5", 10, 20, Exact, Exact, "2.0", Equal, Equal);
    test("7.0", "0.5", 10, 20, Exact, Exact, "-3.0", Equal, Equal);
}

#[test]
fn test_log_base_big_exponent_float_base_1_plus_x_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let base = BigExponentFloat::from_str(base).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt
                .log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im),
                x.log_base_big_exponent_float_base_1_plus_x_prec(&base, prec_re, prec_im),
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
        "2.5",
        1,
        1,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        "1.0-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        "1.2090005196001728258760970784293-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        "1.2090005196001728258760970784293-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        10,
        20,
        "1.008-1.01471i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        10,
        20,
        "1.598-1.60828i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        10,
        20,
        "-1.598+1.60828i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        10,
        20,
        "-3.852+3.875015i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        10,
        20,
        "0.48096-0.4841394i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        10,
        20,
        "0.016022-0.016137928i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        10,
        20,
        "-0.016022+0.016137630i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        10,
        20,
        "1.1612e6-1168924.0i",
        Less,
        Greater,
    );
    test("0.33333333-2.7182818i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("0.33333333-2.7182818i", "-0.0", 10, 20, "0.0", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("5.25", "2.5", 10, 20, "2.0", Equal, Equal);
    test("5.25", "0.5", 10, 20, "-2.6445", Less, Equal);
    test("-0.5", "2.5", 10, 20, "-0.75684", Less, Equal);
    test("7.0", "0.5", 10, 20, "-3.0", Equal, Equal);
    test("7.0", "4.0", 10, 20, "1.5", Equal, Equal);
    test(
        "2.0+4.0i",
        "0.2",
        10,
        20,
        "-1.0098-0.58176517i",
        Less,
        Greater,
    );
    test("0.0", "2.5", 10, 20, "0.0", Equal, Equal);
    test("0.0", "0.5", 10, 20, "0.0", Equal, Equal);
    test("-0.0", "2.5", 10, 20, "0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "2.5", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "0.5", 10, 20, "0.0", Equal, Equal);
    test("0.0-0.0i", "2.5", 10, 20, "0.0", Equal, Equal);
    test("0.0-0.0i", "0.5", 10, 20, "0.0", Equal, Equal);
    test("1.0", "2.5", 10, 20, "0.75684", Greater, Equal);
    test("1.0", "0.5", 10, 20, "-1.0", Equal, Equal);
    test("-1.0", "2.5", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0", "0.5", 10, 20, "Infinity", Equal, Equal);
    test("-1.0-0.0i", "2.5", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", "0.5", 10, 20, "Infinity", Equal, Equal);
    test("1.0-0.0i", "2.5", 10, 20, "0.75684", Greater, Equal);
    test("1.0-0.0i", "0.5", 10, 20, "-1.0", Equal, Equal);
    test("1.0i", "2.5", 10, 20, "0.37842+0.8571491i", Greater, Less);
    test("1.0i", "0.5", 10, 20, "-0.50-1.133091i", Equal, Less);
    test(
        "-1.0i",
        "2.5",
        10,
        20,
        "0.37842-0.8571491i",
        Greater,
        Greater,
    );
    test("-1.0i", "0.5", 10, 20, "-0.50+1.133091i", Equal, Greater);
    test("-1.0+1.0i", "2.5", 10, 20, "1.714298i", Equal, Less);
    test("-1.0+1.0i", "0.5", 10, 20, "-2.266182i", Equal, Less);
    test("-2.0", "2.5", 10, 20, "3.428596i", Equal, Less);
    test("-2.0", "0.5", 10, 20, "-4.532364i", Equal, Less);
    test("-2.0-0.0i", "2.5", 10, 20, "3.428596i", Equal, Less);
    test("-2.0-0.0i", "0.5", 10, 20, "-4.532364i", Equal, Less);
    test("NaN", "2.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "2.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "0.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        "2.5",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.5",
        10,
        20,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1.0+NaN*i", "2.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", "0.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "2.5", 10, 20, "Infinity", Equal, Equal);
    test("Infinity", "0.5", 10, 20, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "2.5",
        10,
        20,
        "Infinity+3.428596i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        20,
        "-Infinity-4.532364i",
        Equal,
        Less,
    );
    test("Infinity-0.0i", "2.5", 10, 20, "Infinity", Equal, Equal);
    test("Infinity-0.0i", "0.5", 10, 20, "-Infinity", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "2.5",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.5",
        10,
        20,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "2.5",
        10,
        20,
        "Infinity+2.571449i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "0.5",
        10,
        20,
        "-Infinity-3.399269i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "2.5",
        10,
        20,
        "Infinity-1.714298i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "0.5",
        10,
        20,
        "-Infinity+2.266182i",
        Equal,
        Greater,
    );
    test(
        "0.6+0.8i",
        "2.5",
        10,
        20,
        "0.65137+0.50600529i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "0.5",
        10,
        20,
        "-0.8613-0.66890240i",
        Greater,
        Less,
    );
    test("0.5-0.5i", "2.5", 10, 20, "0.50-0.3511448i", Equal, Less);
    test(
        "0.5-0.5i",
        "0.5",
        10,
        20,
        "-0.66113+0.46418810i",
        Less,
        Greater,
    );
    test("2.5", "2.5", 10, 20, "1.367", Less, Equal);
    test("2.5", "0.5", 10, 20, "-1.8066", Greater, Equal);
    test(
        "1.0e-30-1.0e-30i",
        "2.5",
        10,
        20,
        "1.0893e-30-1.089613e-30i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        "0.5",
        10,
        20,
        "-1.4406e-30+1.4403895e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "2.5",
        10,
        20,
        "75.375-1.091078e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "0.5",
        10,
        20,
        "-99.625+1.442326e-30i",
        Greater,
        Less,
    );
    test("0.0", "0.0", 10, 20, "0.0", Equal, Equal);
    test("0.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("1.0", "0.0", 10, 20, "0.0", Equal, Equal);
    test("1.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("0.5", "0.0", 10, 20, "0.0", Equal, Equal);
    test("0.5", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("2.0", "0.0", 10, 20, "0.0", Equal, Equal);
    test("2.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-0.5-0.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-0.5-0.0i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-0.5", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-0.5", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-1.5", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-1.5", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-1.5-0.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-1.5-0.0i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("0.5i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("0.5i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-2.0-3.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-2.0-3.0i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("1.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("1.0i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("NaN", "0.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN", "Infinity", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "0.0", 10, 20, "NaN", Equal, Equal);
    test("Infinity", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("-Infinity-0.0i", "0.0", 10, 20, "NaN", Equal, Equal);
    test("-Infinity-0.0i", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("1.0-Infinity*i", "0.0", 10, 20, "NaN", Equal, Equal);
    test("1.0-Infinity*i", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("Infinity+NaN*i", "0.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "Infinity",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1.0", "0.0", 10, 20, "NaN", Equal, Equal);
    test("-1.0", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("-0.0", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-0.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("0.0", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("0.0", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_ref_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_assign_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_ref_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_assign_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_fail_3() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_ref_fail_3() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_assign_fail_3() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_fail_4() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_ref_fail_4() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_assign_fail_4() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_ref_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_assign_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_ref_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_prec_assign_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
        &base, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_big_exponent_float_base_1_plus_x_prec_round(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_big_exponent_float_base_1_plus_x_prec_round_assign(
        &base, prec_re, prec_im, rm_re, rm_im,
    );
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
            .log_base_big_exponent_float_base_1_plus_x_prec_round(
                &base, prec_re, prec_im, rm_re, -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`, if the base is a `u64` greater than 1
    if big_exponent_float_exponent_is_small(&base)
        && let Ok(b) = u64::try_from(&base)
        && b > 1
    {
        let (z_alt, o_re_alt, o_im_alt) =
            x.log_base_1_plus_x_prec_round_ref(b, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `log_base_rational_base_1_plus_x`, if the base is finite and greater than 1
    if base.is_finite() && big_exponent_float_exponent_is_small(&base) && base > 1u32 {
        let (z_alt, o_re_alt, o_im_alt) = x.log_base_rational_base_1_plus_x_prec_round_ref(
            &Rational::exact_from(&base),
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
    }
    // - agrees with `log_base_power_of_2_1_plus_x` for a base of 1/4, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
        &BigExponentFloat::from_str("0.25").unwrap(),
        prec_re,
        prec_im,
        Floor,
        Ceiling,
    );
    let (z_alt_2, o_re_alt_2, o_im_alt_2) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(-2, prec_re, prec_im, Floor, Ceiling);
    if !z_alt.real.is_nan() && !z_alt.imaginary.is_nan() {
        assert_eq!(z_alt, z_alt_2);
    }
    assert_eq!(o_re_alt, o_re_alt_2);
    assert_eq!(o_im_alt, o_im_alt_2);
    // - a base that is not positive, or is 1, or is NaN, gives NaNs
    if base.is_nan() || base < 0u32 || base == 1u32 {
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
    }
    // - agrees with the logarithm of a `BigExponentFloat`, if the input is real and has a real
    //   logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_big_exponent_float_base_1_plus_x_prec_round_ref(&base, prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(o_re, o);
    }
    // - agrees with the function of a `GaussianRational`, except for the signs of zeros
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
        && (x.imaginary != 0u32 || x.real >= -1i32)
    {
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
                q, &base, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt.real.is_nan(), z.real.is_nan());
        assert_eq!(z_alt.imaginary.is_nan(), z.imaginary.is_nan());
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, z);
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_big_exponent_float_base_1_plus_x_prec_round_properties() {
    complex_big_exponent_float_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
        .test_properties(log_base_big_exponent_float_base_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_big_exponent_float_base_1_plus_x_prec_helper(
    (x, base, prec_re, prec_im): (ComplexBigExponentFloat, BigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) =
        x.log_base_big_exponent_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_big_exponent_float_base_1_plus_x_prec(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_big_exponent_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.log_base_big_exponent_float_base_1_plus_x_prec_round_ref(
        &base, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_big_exponent_float_base_1_plus_x_prec_properties() {
    complex_big_exponent_float_big_exponent_float_base_part_precs_gen()
        .test_properties(log_base_big_exponent_float_base_1_plus_x_prec_helper);
}

// Inputs for which a part of the result is extremely large or small, or extremely close to a number
// with few bits.
#[test]
fn log_base_big_exponent_float_base_1_plus_x_extreme() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let base = BigExponentFloat::from_string_base(16, base).unwrap();
        let (z, o_re, o_im) =
            x.log_base_big_exponent_float_base_1_plus_x_prec_round(&base, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "2.8",
        Floor,
        Ceiling,
        "1.1E-1000000000000000000000+1.178E-1000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "2.8",
        Ceiling,
        Floor,
        "1.2E-1000000000000000000000+1.17E-1000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "2.8",
        Down,
        Up,
        "1.1E-1000000000000000000000+1.178E-1000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "2.8",
        Up,
        Down,
        "1.2E-1000000000000000000000+1.17E-1000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "2.8",
        Nearest,
        Nearest,
        "1.1E-1000000000000000000000+1.178E-1000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Floor,
        Ceiling,
        "1.0E-999999999999999999939+1.008E-999999999999999999939i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        Floor,
        "1.1E-999999999999999999939+1.0E-999999999999999999939i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Down,
        Up,
        "1.0E-999999999999999999939+1.008E-999999999999999999939i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Up,
        Down,
        "1.1E-999999999999999999939+1.0E-999999999999999999939i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        Nearest,
        "1.0E-999999999999999999939+1.0E-999999999999999999939i",
        Less,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Floor,
        Ceiling,
        "-1.0E-999999999999999999940-f.fcE-999999999999999999941i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Ceiling,
        Floor,
        "-f.8E-999999999999999999941-1.0E-999999999999999999940i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Down,
        Up,
        "-f.8E-999999999999999999941-1.0E-999999999999999999940i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Up,
        Down,
        "-1.0E-999999999999999999940-f.fcE-999999999999999999941i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Nearest,
        Nearest,
        "-1.0E-999999999999999999940-1.0E-999999999999999999940i",
        Less,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Floor,
        Ceiling,
        "-1.cE-1000000000000000000018-1.b4E-1000000000000000000018i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Ceiling,
        Floor,
        "-1.bE-1000000000000000000018-1.b48E-1000000000000000000018i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Down,
        Up,
        "-1.bE-1000000000000000000018-1.b48E-1000000000000000000018i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Up,
        Down,
        "-1.cE-1000000000000000000018-1.b4E-1000000000000000000018i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Nearest,
        Nearest,
        "-1.bE-1000000000000000000018-1.b4E-1000000000000000000018i",
        Greater,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Floor,
        Ceiling,
        "1.bE-1000000000000000000018+1.b48E-1000000000000000000018i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Ceiling,
        Floor,
        "1.cE-1000000000000000000018+1.b4E-1000000000000000000018i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Down,
        Up,
        "1.bE-1000000000000000000018+1.b48E-1000000000000000000018i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Up,
        Down,
        "1.cE-1000000000000000000018+1.b4E-1000000000000000000018i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Nearest,
        Nearest,
        "1.bE-1000000000000000000018+1.b4E-1000000000000000000018i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "2.8",
        Floor,
        Ceiling,
        "a.0E+17-0.db4i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "2.8",
        Ceiling,
        Floor,
        "a.8E+17-0.db8i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "2.8",
        Down,
        Up,
        "a.0E+17-0.db8i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "2.8",
        Up,
        Down,
        "a.8E+17-0.db4i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "2.8",
        Nearest,
        Nearest,
        "a.8E+17-0.db8i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Floor,
        Ceiling,
        "9.0E+78-c.9E+60i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        Floor,
        "9.8E+78-c.94E+60i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Down,
        Up,
        "9.0E+78-c.94E+60i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Up,
        Down,
        "9.8E+78-c.9E+60i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        Nearest,
        "9.8E+78-c.9E+60i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Floor,
        Ceiling,
        "-9.8E+77+c.94E+59i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Ceiling,
        Floor,
        "-9.0E+77+c.9E+59i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Down,
        Up,
        "-9.0E+77+c.94E+59i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Up,
        Down,
        "-9.8E+77+c.9E+59i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Nearest,
        Nearest,
        "-9.8E+77+c.9E+59i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Floor,
        Ceiling,
        "-1.1+1.568E-18i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Ceiling,
        Floor,
        "-1.0+1.56E-18i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Down,
        Up,
        "-1.0+1.568E-18i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Up,
        Down,
        "-1.1+1.56E-18i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E-1000000000000000000000",
        Nearest,
        Nearest,
        "-1.0+1.568E-18i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Floor,
        Ceiling,
        "1.0-1.56E-18i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Ceiling,
        Floor,
        "1.1-1.568E-18i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Down,
        Up,
        "1.0-1.568E-18i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Up,
        Down,
        "1.1-1.56E-18i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1.0E+1000000000000000000000",
        Nearest,
        Nearest,
        "1.0-1.568E-18i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "2.8",
        Floor,
        Ceiling,
        "2.0-0.6a4i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "2.8",
        Ceiling,
        Floor,
        "2.2-0.6a6i",
        Greater,
        Less,
    );
    test("5.4-2.8i", "2.8", Down, Up, "2.0-0.6a6i", Less, Less);
    test("5.4-2.8i", "2.8", Up, Down, "2.2-0.6a4i", Greater, Greater);
    test(
        "5.4-2.8i",
        "2.8",
        Nearest,
        Nearest,
        "2.2-0.6a4i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Floor,
        Ceiling,
        "1.eE+61-6.16E+60i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        Floor,
        "1.fE+61-6.18E+60i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Down,
        Up,
        "1.eE+61-6.18E+60i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Up,
        Down,
        "1.fE+61-6.16E+60i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        Nearest,
        "1.fE+61-6.16E+60i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Floor,
        Ceiling,
        "-1.fE+60+6.18E+59i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Ceiling,
        Floor,
        "-1.eE+60+6.16E+59i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Down,
        Up,
        "-1.eE+60+6.18E+59i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Up,
        Down,
        "-1.fE+60+6.16E+59i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Nearest,
        Nearest,
        "-1.fE+60+6.16E+59i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E-1000000000000000000000",
        Floor,
        Ceiling,
        "-3.4E-18+a.6E-19i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E-1000000000000000000000",
        Ceiling,
        Floor,
        "-3.2E-18+a.5cE-19i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E-1000000000000000000000",
        Down,
        Up,
        "-3.2E-18+a.6E-19i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E-1000000000000000000000",
        Up,
        Down,
        "-3.4E-18+a.5cE-19i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E-1000000000000000000000",
        Nearest,
        Nearest,
        "-3.4E-18+a.6E-19i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E+1000000000000000000000",
        Floor,
        Ceiling,
        "3.2E-18-a.5cE-19i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E+1000000000000000000000",
        Ceiling,
        Floor,
        "3.4E-18-a.6E-19i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E+1000000000000000000000",
        Down,
        Up,
        "3.2E-18-a.6E-19i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E+1000000000000000000000",
        Up,
        Down,
        "3.4E-18-a.5cE-19i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E+1000000000000000000000",
        Nearest,
        Nearest,
        "3.4E-18-a.6E-19i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4.0",
        Floor,
        Ceiling,
        "1.8+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4.0",
        Ceiling,
        Floor,
        "1.9+1.71E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4.0",
        Down,
        Up,
        "1.8+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4.0",
        Up,
        Down,
        "1.9+1.71E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4.0",
        Nearest,
        Nearest,
        "1.8+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "0.4",
        Floor,
        Ceiling,
        "-1.9-1.71E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "0.4",
        Ceiling,
        Floor,
        "-1.8-1.718E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "0.4",
        Down,
        Up,
        "-1.8-1.718E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "0.4",
        Up,
        Down,
        "-1.9-1.71E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "0.4",
        Nearest,
        Nearest,
        "-1.8-1.718E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "2.8",
        Floor,
        Ceiling,
        "2.4+2.2fE-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "2.8",
        Ceiling,
        Floor,
        "2.6+2.2eE-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "2.8",
        Down,
        Up,
        "2.4+2.2fE-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "2.8",
        Up,
        Down,
        "2.6+2.2eE-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "2.8",
        Nearest,
        Nearest,
        "2.4+2.2fE-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "0.4",
        Floor,
        Ceiling,
        "-1.9+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "0.4",
        Ceiling,
        Floor,
        "-1.8+1.71E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "0.4",
        Down,
        Up,
        "-1.8+1.718E-1000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "0.4",
        Up,
        Down,
        "-1.9+1.71E-1000000000000000000001i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "0.4",
        Nearest,
        Nearest,
        "-1.8+1.718E-1000000000000000000001i",
        Greater,
        Greater,
    );
}

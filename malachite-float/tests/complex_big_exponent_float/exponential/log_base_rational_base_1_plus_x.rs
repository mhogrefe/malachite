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
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
    complex_big_exponent_float_rational_base_part_precs_gen,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_rational_base_1_plus_x_prec_round() {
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
        let base = Rational::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_rational_base_1_plus_x_prec_round_assign(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        for (z, o_re, o_im) in [
            x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im),
            x.log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im),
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "3",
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
        "3",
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
        "2",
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
        "2",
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
        "10",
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
        "10",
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
        "1000001/1000000",
        10,
        20,
        Floor,
        Ceiling,
        "1.106e6-1114772.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        10,
        20,
        Nearest,
        Nearest,
        "1.1080e6-1114774.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        Floor,
        Ceiling,
        "0.015961-0.016083i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        Nearest,
        Nearest,
        "0.01599-0.016083i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "3.8477-3.875015i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "3.852-3.875015i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        Floor,
        Ceiling,
        "0.016266-0.01639879i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        Nearest,
        Nearest,
        "0.01630-0.01639879i",
        Greater,
        Greater,
    );
    test("5.25", "5/2", 10, 20, Floor, Ceiling, "2.0", Equal, Equal);
    test("5.25", "5/2", 10, 20, Nearest, Nearest, "2.0", Equal, Equal);
    test("7.0", "4", 10, 20, Floor, Ceiling, "1.5", Equal, Equal);
    test("7.0", "4", 10, 20, Nearest, Nearest, "1.5", Equal, Equal);
    test(
        "2.0+4.0i",
        "25",
        10,
        20,
        Floor,
        Ceiling,
        "0.50+0.28808069i",
        Equal,
        Greater,
    );
    test(
        "2.0+4.0i",
        "25",
        10,
        20,
        Nearest,
        Nearest,
        "0.50+0.28808069i",
        Equal,
        Greater,
    );
    test(
        "2.0+4.0i",
        "125",
        10,
        20,
        Floor,
        Ceiling,
        "0.3330+0.1920538i",
        Less,
        Greater,
    );
    test(
        "2.0+4.0i",
        "125",
        10,
        20,
        Nearest,
        Nearest,
        "0.33350+0.19205356i",
        Greater,
        Less,
    );
    test("0.0", "5/2", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "5/2", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "4/3", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "4/3", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "5/2", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0", "5/2", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "4/3", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0", "4/3", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0-0.0i", "5/2", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "5/2", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "4/3", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "4/3", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("1.0", "5/2", 10, 20, Floor, Ceiling, "0.7559", Less, Equal);
    test(
        "1.0", "5/2", 10, 20, Nearest, Nearest, "0.75684", Greater, Equal,
    );
    test("1.0", "4/3", 10, 20, Floor, Ceiling, "2.406", Less, Equal);
    test(
        "1.0", "4/3", 10, 20, Nearest, Nearest, "2.4102", Greater, Equal,
    );
    test(
        "-1.0",
        "5/2",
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
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "4/3",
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
        "4/3",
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
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i", "5/2", 10, 20, Floor, Ceiling, "0.7559", Less, Equal,
    );
    test(
        "1.0-0.0i", "5/2", 10, 20, Nearest, Nearest, "0.75684", Greater, Equal,
    );
    test(
        "1.0-0.0i", "4/3", 10, 20, Floor, Ceiling, "2.406", Less, Equal,
    );
    test(
        "1.0-0.0i", "4/3", 10, 20, Nearest, Nearest, "2.4102", Greater, Equal,
    );
    test(
        "1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.203+2.7300911i",
        Less,
        Greater,
    );
    test(
        "1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051+2.7300911i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.203-2.730087i",
        Less,
        Greater,
    );
    test(
        "-1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051-2.7300911i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "5.4601822i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "5.4601822i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "10.920364i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "10.920364i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "10.920364i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "10.920364i",
        Equal,
        Greater,
    );
    test(
        "NaN",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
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
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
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
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "5/2", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "5/2", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "4/3", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "4/3", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-Infinity",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+10.920364i",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+10.920364i",
        Equal,
        Greater,
    );
    test(
        "Infinity-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+8.190277i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+8.190277i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity-5.460175i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-5.4601822i",
        Equal,
        Less,
    );
    test(
        "0.6+0.8i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.0742+1.611668i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.0742+1.6116657i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.5918-1.118423i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.5918-1.118423i",
        Less,
        Greater,
    );
    test("2.5", "5/2", 10, 20, Floor, Ceiling, "1.367", Less, Equal);
    test("2.5", "5/2", 10, 20, Nearest, Nearest, "1.367", Less, Equal);
    test("2.5", "4/3", 10, 20, Floor, Ceiling, "4.3516", Less, Equal);
    test(
        "2.5", "4/3", 10, 20, Nearest, Nearest, "4.3516", Less, Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "3.4698e-30-3.470502e-30i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "3.4698e-30-3.4705077e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "240.0-3.4751660e-30i",
        Less,
        Greater,
    );
    test(
        "1.0e30-1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "240.0-3.475172e-30i",
        Less,
        Less,
    );
    test("5.25", "5/2", 10, 20, Exact, Exact, "2.0", Equal, Equal);
    test("7.0", "4", 10, 20, Exact, Exact, "1.5", Equal, Equal);
}

#[test]
fn test_log_base_rational_base_1_plus_x_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let base = Rational::from_str(base).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.log_base_rational_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_rational_base_1_plus_x_prec_ref(&base, prec_re, prec_im),
                x.log_base_rational_base_1_plus_x_prec(&base, prec_re, prec_im),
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
        "5/2",
        1,
        1,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        1,
        100,
        "1.0-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        1,
        "1.2090005196001728258760970784293-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        100,
        "1.2090005196001728258760970784293-1.2166147120590485662529120106825i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        10,
        20,
        "1.008-1.01471i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        10,
        20,
        "1.598-1.60828i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        10,
        20,
        "0.48096-0.4841394i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        10,
        20,
        "1.1080e6-1114774.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        "0.01599-0.016083i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        "3.852-3.875015i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        "0.01630-0.01639879i",
        Greater,
        Greater,
    );
    test("5.25", "5/2", 10, 20, "2.0", Equal, Equal);
    test("7.0", "4", 10, 20, "1.5", Equal, Equal);
    test("2.0+4.0i", "25", 10, 20, "0.50+0.28808069i", Equal, Greater);
    test(
        "2.0+4.0i",
        "125",
        10,
        20,
        "0.33350+0.19205356i",
        Greater,
        Less,
    );
    test("0.0", "5/2", 10, 20, "0.0", Equal, Equal);
    test("0.0", "4/3", 10, 20, "0.0", Equal, Equal);
    test("-0.0", "5/2", 10, 20, "0.0", Equal, Equal);
    test("-0.0", "4/3", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "5/2", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "4/3", 10, 20, "0.0", Equal, Equal);
    test("0.0-0.0i", "5/2", 10, 20, "0.0", Equal, Equal);
    test("0.0-0.0i", "4/3", 10, 20, "0.0", Equal, Equal);
    test("1.0", "5/2", 10, 20, "0.75684", Greater, Equal);
    test("1.0", "4/3", 10, 20, "2.4102", Greater, Equal);
    test("-1.0", "5/2", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0", "4/3", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", "5/2", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", "4/3", 10, 20, "-Infinity", Equal, Equal);
    test("1.0-0.0i", "5/2", 10, 20, "0.75684", Greater, Equal);
    test("1.0-0.0i", "4/3", 10, 20, "2.4102", Greater, Equal);
    test("1.0i", "5/2", 10, 20, "0.37842+0.8571491i", Greater, Less);
    test("1.0i", "4/3", 10, 20, "1.2051+2.7300911i", Greater, Greater);
    test(
        "-1.0i",
        "5/2",
        10,
        20,
        "0.37842-0.8571491i",
        Greater,
        Greater,
    );
    test("-1.0i", "4/3", 10, 20, "1.2051-2.7300911i", Greater, Less);
    test("-1.0+1.0i", "5/2", 10, 20, "1.714298i", Equal, Less);
    test("-1.0+1.0i", "4/3", 10, 20, "5.4601822i", Equal, Greater);
    test("-2.0", "5/2", 10, 20, "3.428596i", Equal, Less);
    test("-2.0", "4/3", 10, 20, "10.920364i", Equal, Greater);
    test("-2.0-0.0i", "5/2", 10, 20, "3.428596i", Equal, Less);
    test("-2.0-0.0i", "4/3", 10, 20, "10.920364i", Equal, Greater);
    test("NaN", "5/2", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN", "4/3", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "5/2", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "4/3", 10, 20, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        "5/2",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "4/3",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1.0+NaN*i", "5/2", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", "4/3", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "5/2", 10, 20, "Infinity", Equal, Equal);
    test("Infinity", "4/3", 10, 20, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "5/2",
        10,
        20,
        "Infinity+3.428596i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        "4/3",
        10,
        20,
        "Infinity+10.920364i",
        Equal,
        Greater,
    );
    test("Infinity-0.0i", "5/2", 10, 20, "Infinity", Equal, Equal);
    test("Infinity-0.0i", "4/3", 10, 20, "Infinity", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "5/2",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "4/3",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "5/2",
        10,
        20,
        "Infinity+2.571449i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "4/3",
        10,
        20,
        "Infinity+8.190277i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "5/2",
        10,
        20,
        "Infinity-1.714298i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "4/3",
        10,
        20,
        "Infinity-5.4601822i",
        Equal,
        Less,
    );
    test(
        "0.6+0.8i",
        "5/2",
        10,
        20,
        "0.65137+0.50600529i",
        Less,
        Greater,
    );
    test("0.6+0.8i", "4/3", 10, 20, "2.0742+1.6116657i", Less, Less);
    test("0.5-0.5i", "5/2", 10, 20, "0.50-0.3511448i", Equal, Less);
    test("0.5-0.5i", "4/3", 10, 20, "1.5918-1.118423i", Less, Greater);
    test("2.5", "5/2", 10, 20, "1.367", Less, Equal);
    test("2.5", "4/3", 10, 20, "4.3516", Less, Equal);
    test(
        "1.0e-30-1.0e-30i",
        "5/2",
        10,
        20,
        "1.0893e-30-1.089613e-30i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        "4/3",
        10,
        20,
        "3.4698e-30-3.4705077e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "5/2",
        10,
        20,
        "75.375-1.091078e-30i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "4/3",
        10,
        20,
        "240.0-3.475172e-30i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt
        .log_base_rational_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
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
            .log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`, if the base is a `u64` greater than 1
    if let Ok(b) = u64::try_from(&base)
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
    // - agrees with the logarithm of a `BigExponentFloat`, if the input is real and has a real
    //   logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, rm_re);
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
            ComplexBigExponentFloat::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_rational_base_1_plus_x_prec_round_properties() {
    complex_big_exponent_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
        .test_properties(log_base_rational_base_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_prec_helper(
    (x, base, prec_re, prec_im): (ComplexBigExponentFloat, Rational, u64, u64),
) {
    let (z, o_re, o_im) = x.log_base_rational_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_1_plus_x_prec(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_rational_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_rational_base_1_plus_x_prec_properties() {
    complex_big_exponent_float_rational_base_part_precs_gen()
        .test_properties(log_base_rational_base_1_plus_x_prec_helper);
}

// Inputs for which a part of the result is extremely large or small, or extremely close to a number
// with few bits.
#[test]
fn log_base_rational_base_1_plus_x_extreme() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let (z, o_re, o_im) =
            x.log_base_rational_base_1_plus_x_prec_round(&base, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "5/2",
        Floor,
        Ceiling,
        "1.1E-1000000000000000000000+1.178E-1000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "5/2",
        Ceiling,
        Floor,
        "1.2E-1000000000000000000000+1.17E-1000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "5/2",
        Down,
        Up,
        "1.1E-1000000000000000000000+1.178E-1000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "5/2",
        Up,
        Down,
        "1.2E-1000000000000000000000+1.17E-1000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "5/2",
        Nearest,
        Nearest,
        "1.1E-1000000000000000000000+1.178E-1000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "4.0E-999999999999999999973+4.02E-999999999999999999973i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "4.4E-999999999999999999973+4.0E-999999999999999999973i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "4.0E-999999999999999999973+4.02E-999999999999999999973i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "4.4E-999999999999999999973+4.0E-999999999999999999973i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "4.0E-999999999999999999973+4.0E-999999999999999999973i",
        Less,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "1.dE-1000000000000000000002+1.d9E-1000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "1.eE-1000000000000000000002+1.d88E-1000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "1.dE-1000000000000000000002+1.d9E-1000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "1.eE-1000000000000000000002+1.d88E-1000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "1.0E-1000000000000000000000+1.0E-1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "1.eE-1000000000000000000002+1.d88E-1000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "5/2",
        Floor,
        Ceiling,
        "a.0E+17-0.db4i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "5/2",
        Ceiling,
        Floor,
        "a.8E+17-0.db8i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "5/2",
        Down,
        Up,
        "a.0E+17-0.db8i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "5/2",
        Up,
        Down,
        "a.8E+17-0.db4i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "5/2",
        Nearest,
        Nearest,
        "a.8E+17-0.db8i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "2.4E+45-3.24E+27i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "2.6E+45-3.25E+27i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "2.4E+45-3.25E+27i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "2.6E+45-3.24E+27i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "2.6E+45-3.24E+27i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "1.1E+16-0.0173i",
        Less,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "1.2E+16-0.01738i",
        Greater,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "1.1E+16-0.01738i",
        Less,
        Less,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "1.2E+16-0.0173i",
        Greater,
        Greater,
    );
    test(
        "1.0E+1000000000000000000000-1.0E+1000000000000000000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "1.1E+16-0.01738i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "5/2",
        Floor,
        Ceiling,
        "2.0-0.6a4i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "5/2",
        Ceiling,
        Floor,
        "2.2-0.6a6i",
        Greater,
        Less,
    );
    test("5.4-2.8i", "5/2", Down, Up, "2.0-0.6a6i", Less, Less);
    test("5.4-2.8i", "5/2", Up, Down, "2.2-0.6a4i", Greater, Greater);
    test(
        "5.4-2.8i",
        "5/2",
        Nearest,
        Nearest,
        "2.2-0.6a4i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "7.8E+27-1.858E+27i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "7.cE+27-1.86E+27i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "7.8E+27-1.86E+27i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "7.cE+27-1.858E+27i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "7.cE+27-1.858E+27i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "0.038-0.00b3ci",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "0.03a-0.00b4i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "0.038-0.00b4i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "0.03a-0.00b3ci",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "0.038-0.00b4i",
        Less,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4",
        Floor,
        Ceiling,
        "1.8+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4",
        Ceiling,
        Floor,
        "1.9+1.71E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4",
        Down,
        Up,
        "1.8+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4",
        Up,
        Down,
        "1.9+1.71E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "4",
        Nearest,
        Nearest,
        "1.8+1.718E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "5/2",
        Floor,
        Ceiling,
        "2.4+2.2fE-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "5/2",
        Ceiling,
        Floor,
        "2.6+2.2eE-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "5/2",
        Down,
        Up,
        "2.4+2.2fE-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "5/2",
        Up,
        Down,
        "2.6+2.2eE-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-1000000000000000000000i",
        "5/2",
        Nearest,
        Nearest,
        "2.4+2.2fE-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "4",
        Floor,
        Ceiling,
        "1.8-1.71E-1000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "4",
        Ceiling,
        Floor,
        "1.9-1.718E-1000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "4",
        Down,
        Up,
        "1.8-1.718E-1000000000000000000001i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "4",
        Up,
        Down,
        "1.9-1.71E-1000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-1000000000000000000000i",
        "4",
        Nearest,
        Nearest,
        "1.8-1.718E-1000000000000000000001i",
        Less,
        Less,
    );
}

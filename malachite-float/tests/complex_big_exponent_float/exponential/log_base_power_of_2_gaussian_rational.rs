// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pow_part_precs_and_rms_gen_var_1, gaussian_rational_pow_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_power_of_2_gaussian_rational_prec_round() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
                &x, pow, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
                x, pow, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Floor,
        Ceiling,
        "-0.12-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "-0.062-0.50i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 3, 1, 1, Down, Up, "-0.062-0.50i", Greater, Less);
    test("3/5-4i/7", 3, 1, 1, Up, Down, "-0.12-0.25i", Less, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "-0.062-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "-0.12-0.36596977552442305977355904622857i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "-0.062-0.365969775524423059773559046229i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Down,
        Up,
        "-0.062-0.365969775524423059773559046229i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Up,
        Down,
        "-0.12-0.36596977552442305977355904622857i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "-0.062-0.365969775524423059773559046229i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "-0.09043400727246477819750514069780-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "-0.090434007272464778197505140697705-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Down,
        Up,
        "-0.090434007272464778197505140697705-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Up,
        Down,
        "-0.09043400727246477819750514069780-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "-0.090434007272464778197505140697705-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "-0.09043407-0.36596977552442306i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Ceiling,
        Floor,
        "-0.090433955-0.3659697755244231i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Down,
        Up,
        "-0.090433955-0.3659697755244231i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Up,
        Down,
        "-0.09043407-0.36596977552442306i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "-0.090433955-0.36596977552442306i",
        Greater,
        Greater,
    );
    test("0", 3, 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("0", 3, 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("1", 3, 10, 5, Down, Up, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Up, Down, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, Down, Up, "1.56i", Equal, Greater);
    test("-1", 3, 10, 5, Up, Down, "1.5i", Equal, Less);
    test("-1", 3, 10, 5, Nearest, Nearest, "1.5i", Equal, Less);
    test("i", 3, 10, 5, Down, Up, "0.781i", Equal, Greater);
    test("i", 3, 10, 5, Up, Down, "0.75i", Equal, Less);
    test("i", 3, 10, 5, Nearest, Nearest, "0.75i", Equal, Less);
    test("-1+i", 3, 10, 5, Down, Up, "0.1665+1.19i", Less, Greater);
    test("-1+i", 3, 10, 5, Up, Down, "0.16675+1.12i", Greater, Less);
    test(
        "-1+i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.16675+1.12i",
        Greater,
        Less,
    );
    test("-1-i", 3, 10, 5, Down, Up, "0.1665-1.19i", Less, Less);
    test(
        "-1-i",
        3,
        10,
        5,
        Up,
        Down,
        "0.16675-1.12i",
        Greater,
        Greater,
    );
    test(
        "-1-i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.16675-1.12i",
        Greater,
        Greater,
    );
    test("-2", 3, 10, 5, Down, Up, "0.3330+1.56i", Less, Greater);
    test("-2", 3, 10, 5, Up, Down, "0.33350+1.5i", Greater, Less);
    test(
        "-2",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.33350+1.5i",
        Greater,
        Less,
    );
    test("2", 3, 10, 5, Down, Up, "0.3330", Less, Equal);
    test("2", 3, 10, 5, Up, Down, "0.33350", Greater, Equal);
    test("2", 3, 10, 5, Nearest, Nearest, "0.33350", Greater, Equal);
    test("3/5+4i/5", 3, 10, 5, Down, Up, "0.453i", Equal, Greater);
    test("3/5+4i/5", 3, 10, 5, Up, Down, "0.44i", Equal, Less);
    test(
        "3/5+4i/5", 3, 10, 5, Nearest, Nearest, "0.453i", Equal, Greater,
    );
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        Down,
        Up,
        "-0.053650+1.0i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        Up,
        Down,
        "-0.0537+0.969i",
        Less,
        Less,
    );
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.053650+0.969i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 3, 10, 5, Down, Up, "0.2793-1.31i", Less, Less);
    test(
        "-8/5-4i/5",
        3,
        10,
        5,
        Up,
        Down,
        "0.27979-1.2i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.27979-1.31i",
        Greater,
        Less,
    );
    test("1/3", 3, 10, 5, Down, Up, "-0.52832", Greater, Equal);
    test("1/3", 3, 10, 5, Up, Down, "-0.5293", Less, Equal);
    test(
        "1/3", 3, 10, 5, Nearest, Nearest, "-0.52832", Greater, Equal,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Down,
        Up,
        "-0.52832+1.56i",
        Greater,
        Greater,
    );
    test("-1/3", 3, 10, 5, Up, Down, "-0.5293+1.5i", Less, Less);
    test(
        "-1/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.52832+1.5i",
        Greater,
        Less,
    );
    test("-4/3", 3, 10, 5, Down, Up, "0.1382+1.56i", Less, Greater);
    test("-4/3", 3, 10, 5, Up, Down, "0.13843+1.5i", Greater, Less);
    test(
        "-4/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.13843+1.5i",
        Greater,
        Less,
    );
    test("22/7-i/3", 3, 10, 5, Down, Up, "0.5527-0.0527i", Less, Less);
    test(
        "22/7-i/3",
        3,
        10,
        5,
        Up,
        Down,
        "0.55371-0.0508i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.55371-0.0508i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Down,
        Up,
        "-11.06+0.781i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Up,
        Down,
        "-11.078+0.75i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-11.078+0.75i",
        Less,
        Less,
    );
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        Down,
        Up,
        "2.402e-21+4.91e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        Up,
        Down,
        "2.4054e-21+4.73e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "2.4054e-21+4.73e-11i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "-33.312-0.781i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        Up,
        Down,
        "-33.38-0.75i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-33.312-0.75i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "1.495e-61+3.82e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        Up,
        Down,
        "1.4965e-61+3.70e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "1.4965e-61+3.82e-31i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "-33.312+1.56i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        Up,
        Down,
        "-33.38+1.5i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-33.312+1.5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        Down,
        Up,
        "33.188-1.66e-31i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        Up,
        Down,
        "33.25-1.60e-31i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "33.25-1.60e-31i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        Down,
        Up,
        "33.188+1.56i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        Up,
        Down,
        "33.25+1.5i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "33.25+1.5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        Down,
        Up,
        "6.730e-10+0.453i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        Up,
        Down,
        "6.7394e-10+0.44i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "6.730e-10+0.453i",
        Less,
        Greater,
    );
    test("1+i", 3, 10, 5, Down, Up, "0.1665+0.391i", Less, Greater);
    test("1+i", 3, 10, 5, Up, Down, "0.16675+0.38i", Greater, Less);
    test(
        "1+i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.16675+0.38i",
        Greater,
        Less,
    );
    test("1/4", 3, 10, 5, Down, Up, "-0.6660", Greater, Equal);
    test("1/4", 3, 10, 5, Up, Down, "-0.66699", Less, Equal);
    test("1/4", 3, 10, 5, Nearest, Nearest, "-0.66699", Less, Equal);
    test(
        "-1/8+i/8",
        3,
        10,
        5,
        Down,
        Up,
        "-0.83301+1.19i",
        Greater,
        Greater,
    );
    test("-1/8+i/8", 3, 10, 5, Up, Down, "-0.8340+1.12i", Less, Less);
    test(
        "-1/8+i/8",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.83301+1.12i",
        Greater,
        Less,
    );
    test("0", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("1", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.2715-1.12i",
        Less,
        Less,
    );
    test("1+i", 1, 10, 5, Nearest, Floor, "0.50+1.12i", Equal, Less);
    test("0", 1, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-2", 1, 10, 5, Nearest, Floor, "1.0+4.50i", Equal, Less);
    test(
        "3/5-4i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.1357-0.562i",
        Less,
        Less,
    );
    test("1+i", 2, 10, 5, Nearest, Floor, "0.25+0.562i", Equal, Less);
    test("0", 2, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-2", 2, 10, 5, Nearest, Floor, "0.50+2.25i", Equal, Less);
    test(
        "3/5-4i/7",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.2715+1.06i",
        Greater,
        Less,
    );
    test("1+i", -1, 10, 5, Nearest, Floor, "-0.50-1.19i", Equal, Less);
    test("0", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-2", -1, 10, 5, Nearest, Floor, "-1.0-4.75i", Equal, Less);
    test(
        "3/5-4i/7",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.090454+0.359i",
        Greater,
        Less,
    );
    test(
        "1+i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.16675-0.391i",
        Less,
        Less,
    );
    test("0", -3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-2",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350-1.56i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        64,
        10,
        5,
        Nearest,
        Floor,
        "-0.004242-0.0176i",
        Less,
        Less,
    );
    test(
        "1+i",
        64,
        10,
        5,
        Nearest,
        Floor,
        "0.0078+0.0176i",
        Equal,
        Less,
    );
    test("0", 64, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        64,
        10,
        5,
        Nearest,
        Floor,
        "0.016+0.0703i",
        Equal,
        Less,
    );
    test(
        "3/5-4i/7",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "2.943e-20+1.15e-19i",
        Greater,
        Less,
    );
    test(
        "1+i",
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
        "0",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-2",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "-1.1e-19-5.15e-19i",
        Equal,
        Less,
    );
    test(
        "3/5-4i/7",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "-2.943e-20-1.22e-19i",
        Less,
        Less,
    );
    test(
        "1+i",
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
        "0",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-2",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "1.1e-19+4.88e-19i",
        Less,
        Less,
    );
}

#[test]
fn test_log_base_power_of_2_gaussian_rational_prec() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_ref(
                &x, pow, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec(
                x, pow, prec_re, prec_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "-0.062-0.25i", Greater, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "-0.062-0.365969775524423059773559046229i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "-0.090434007272464778197505140697705-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        "-0.090433955-0.36596977552442306i",
        Greater,
        Greater,
    );
    test("0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("1", 3, 10, 5, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, "1.5i", Equal, Less);
    test("i", 3, 10, 5, "0.75i", Equal, Less);
    test("-1+i", 3, 10, 5, "0.16675+1.12i", Greater, Less);
    test("-1-i", 3, 10, 5, "0.16675-1.12i", Greater, Greater);
    test("-2", 3, 10, 5, "0.33350+1.5i", Greater, Less);
    test("2", 3, 10, 5, "0.33350", Greater, Equal);
    test("3/5+4i/5", 3, 10, 5, "0.453i", Equal, Greater);
    test("-2/5+4i/5", 3, 10, 5, "-0.053650+0.969i", Greater, Less);
    test("-8/5-4i/5", 3, 10, 5, "0.27979-1.31i", Greater, Less);
    test("1/3", 3, 10, 5, "-0.52832", Greater, Equal);
    test("-1/3", 3, 10, 5, "-0.52832+1.5i", Greater, Less);
    test("-4/3", 3, 10, 5, "0.13843+1.5i", Greater, Less);
    test("22/7-i/3", 3, 10, 5, "0.55371-0.0508i", Greater, Greater);
    test("i/10000000000", 3, 10, 5, "-11.078+0.75i", Less, Less);
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        "2.4054e-21+4.73e-11i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        "-33.312-0.75i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        "1.4965e-61+3.82e-31i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        "-33.312+1.5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        "33.25-1.60e-31i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        "33.25+1.5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        "6.730e-10+0.453i",
        Less,
        Greater,
    );
    test("1+i", 3, 10, 5, "0.16675+0.38i", Greater, Less);
    test("1/4", 3, 10, 5, "-0.66699", Less, Equal);
    test("-1/8+i/8", 3, 10, 5, "-0.83301+1.12i", Greater, Less);
    test("3/5-4i/7", 1, 10, 5, "-0.2715-1.12i", Less, Less);
    test("1+i", 1, 10, 5, "0.50+1.12i", Equal, Less);
    test("0", 1, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 1, 10, 5, "1.0+4.50i", Equal, Less);
    test("3/5-4i/7", 2, 10, 5, "-0.1357-0.562i", Less, Less);
    test("1+i", 2, 10, 5, "0.25+0.562i", Equal, Less);
    test("0", 2, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 2, 10, 5, "0.50+2.25i", Equal, Less);
    test("3/5-4i/7", -1, 10, 5, "0.2715+1.12i", Greater, Greater);
    test("1+i", -1, 10, 5, "-0.50-1.12i", Equal, Greater);
    test("0", -1, 10, 5, "Infinity", Equal, Equal);
    test("-2", -1, 10, 5, "-1.0-4.50i", Equal, Greater);
    test("3/5-4i/7", -3, 10, 5, "0.090454+0.359i", Greater, Less);
    test("1+i", -3, 10, 5, "-0.16675-0.38i", Less, Greater);
    test("0", -3, 10, 5, "Infinity", Equal, Equal);
    test("-2", -3, 10, 5, "-0.33350-1.5i", Less, Greater);
    test("3/5-4i/7", 64, 10, 5, "-0.004242-0.0176i", Less, Less);
    test("1+i", 64, 10, 5, "0.0078+0.0176i", Equal, Less);
    test("0", 64, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 64, 10, 5, "0.016+0.0703i", Equal, Less);
    test(
        "3/5-4i/7",
        -9223372036854775808,
        10,
        5,
        "2.943e-20+1.22e-19i",
        Greater,
        Greater,
    );
    test(
        "1+i",
        -9223372036854775808,
        10,
        5,
        "-5.4e-20-1.22e-19i",
        Equal,
        Greater,
    );
    test("0", -9223372036854775808, 10, 5, "Infinity", Equal, Equal);
    test(
        "-2",
        -9223372036854775808,
        10,
        5,
        "-1.1e-19-4.88e-19i",
        Equal,
        Greater,
    );
    test(
        "3/5-4i/7",
        9223372036854775807,
        10,
        5,
        "-2.943e-20-1.22e-19i",
        Less,
        Less,
    );
    test(
        "1+i",
        9223372036854775807,
        10,
        5,
        "5.4e-20+1.22e-19i",
        Less,
        Less,
    );
    test("0", 9223372036854775807, 10, 5, "-Infinity", Equal, Equal);
    test(
        "-2",
        9223372036854775807,
        10,
        5,
        "1.1e-19+4.88e-19i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_5() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_ref_fail_5() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_fail_3() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_ref_fail_3() {
    ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_gaussian_rational_prec_round_helper(
    (x, pow, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
            &x, pow, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
            x.clone(),
            pow,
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
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round(
                (&x).conjugate(),
                pow,
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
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
            ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
                &x, -pow, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(-z_alt, z);
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt.reverse(), o_im);
    }
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_power_of_2_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_power_of_2_gaussian_rational_prec_round_properties() {
    gaussian_rational_pow_part_precs_and_rms_gen_var_1()
        .test_properties(log_base_power_of_2_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_gaussian_rational_prec_helper(
    (x, pow, prec_re, prec_im): (GaussianRational, i64, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        &x, pow, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec(
            x.clone(),
            pow,
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
            &x, pow, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_power_of_2_gaussian_rational_prec_properties() {
    gaussian_rational_pow_part_precs_gen()
        .test_properties(log_base_power_of_2_gaussian_rational_prec_helper);
}

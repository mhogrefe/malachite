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
    gaussian_rational_part_precs_and_rms_gen_var_5, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_gaussian_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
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
        1,
        1,
        Floor,
        Ceiling,
        "-0.25-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "-0.12-1.0i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "-0.12-1.0i", Greater, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "-0.25-0.50i", Less, Greater);
    test("3/5-4i/7", 1, 1, Nearest, Nearest, "-0.25-1.0i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "-0.25-0.76101275422472977260717583362052i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "-0.12-0.7610127542247297726071758336213i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "-0.12-0.7610127542247297726071758336213i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "-0.25-0.76101275422472977260717583362052i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "-0.25-0.76101275422472977260717583362052i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "-0.1880522315029396525228400443075-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "-0.18805223150293965252284004430731-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "-0.18805223150293965252284004430731-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "-0.1880522315029396525228400443075-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "-0.1880522315029396525228400443075-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "-0.18805242-0.76101275422472969i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "-0.1880522-0.7610127542247298i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "-0.1880522-0.7610127542247298i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "-0.18805242-0.76101275422472969i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "-0.1880522-0.7610127542247298i",
        Greater,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "-Infinity", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "-Infinity", Equal, Equal);
    test("0", 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("0", 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("1", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "3.25i", Equal, Greater);
    test("-1", 10, 5, Ceiling, Floor, "3.12i", Equal, Less);
    test("-1", 10, 5, Down, Up, "3.25i", Equal, Greater);
    test("-1", 10, 5, Up, Down, "3.12i", Equal, Less);
    test("-1", 10, 5, Nearest, Nearest, "3.12i", Equal, Less);
    test("i", 10, 5, Floor, Ceiling, "1.62i", Equal, Greater);
    test("i", 10, 5, Ceiling, Floor, "1.56i", Equal, Less);
    test("i", 10, 5, Down, Up, "1.62i", Equal, Greater);
    test("i", 10, 5, Up, Down, "1.56i", Equal, Less);
    test("i", 10, 5, Nearest, Nearest, "1.56i", Equal, Less);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "0.34619+2.38i",
        Less,
        Greater,
    );
    test("-1+i", 10, 5, Ceiling, Floor, "0.3467+2.25i", Greater, Less);
    test("-1+i", 10, 5, Down, Up, "0.34619+2.38i", Less, Greater);
    test("-1+i", 10, 5, Up, Down, "0.3467+2.25i", Greater, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.3467+2.38i",
        Greater,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "0.34619-2.25i",
        Less,
        Greater,
    );
    test("-1-i", 10, 5, Ceiling, Floor, "0.3467-2.38i", Greater, Less);
    test("-1-i", 10, 5, Down, Up, "0.34619-2.38i", Less, Less);
    test("-1-i", 10, 5, Up, Down, "0.3467-2.25i", Greater, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "0.3467-2.38i",
        Greater,
        Less,
    );
    test("-2", 10, 5, Floor, Ceiling, "0.69238+3.25i", Less, Greater);
    test("-2", 10, 5, Ceiling, Floor, "0.6934+3.12i", Greater, Less);
    test("-2", 10, 5, Down, Up, "0.69238+3.25i", Less, Greater);
    test("-2", 10, 5, Up, Down, "0.6934+3.12i", Greater, Less);
    test("-2", 10, 5, Nearest, Nearest, "0.6934+3.12i", Greater, Less);
    test("2", 10, 5, Floor, Ceiling, "0.69238", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "0.6934", Greater, Equal);
    test("2", 10, 5, Down, Up, "0.69238", Less, Equal);
    test("2", 10, 5, Up, Down, "0.6934", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "0.6934", Greater, Equal);
    test("3/5+4i/5", 10, 5, Floor, Ceiling, "0.938i", Equal, Greater);
    test("3/5+4i/5", 10, 5, Ceiling, Floor, "0.906i", Equal, Less);
    test("3/5+4i/5", 10, 5, Down, Up, "0.938i", Equal, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "0.906i", Equal, Less);
    test(
        "3/5+4i/5", 10, 5, Nearest, Nearest, "0.938i", Equal, Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.1116+2.12i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.11145+2.0i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.11145+2.12i",
        Greater,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Up, Down, "-0.1116+2.0i", Less, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.1116+2.0i",
        Less,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.58105-2.62i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.5820-2.75i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Down, Up, "0.58105-2.75i", Less, Less);
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "0.5820-2.62i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.5820-2.62i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "-1.0996", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "-1.098", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "-1.098", Greater, Equal);
    test("1/3", 10, 5, Up, Down, "-1.0996", Less, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "-1.098", Greater, Equal);
    test(
        "-1/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0996+3.25i",
        Less,
        Greater,
    );
    test("-1/3", 10, 5, Ceiling, Floor, "-1.098+3.12i", Greater, Less);
    test("-1/3", 10, 5, Down, Up, "-1.098+3.25i", Greater, Greater);
    test("-1/3", 10, 5, Up, Down, "-1.0996+3.12i", Less, Less);
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.098+3.12i",
        Greater,
        Less,
    );
    test(
        "-4/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.28760+3.25i",
        Less,
        Greater,
    );
    test("-4/3", 10, 5, Ceiling, Floor, "0.2881+3.12i", Greater, Less);
    test("-4/3", 10, 5, Down, Up, "0.28760+3.25i", Less, Greater);
    test("-4/3", 10, 5, Up, Down, "0.2881+3.12i", Greater, Less);
    test("-4/3", 10, 5, Nearest, Nearest, "0.28760+3.12i", Less, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.1504-0.105i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.152-0.11i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "1.1504-0.11i", Less, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "1.152-0.105i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.1504-0.105i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-23.031+1.62i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-23.0+1.56i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-23.0+1.62i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-23.031+1.56i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-23.031+1.56i",
        Less,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "4.9962e-21+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "5.003e-21+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "4.9962e-21+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "5.003e-21+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "5.003e-21+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-69.375-1.56i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-69.25-1.62i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-69.25-1.62i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-69.375-1.56i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-69.375-1.56i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "3.1085e-61+7.9e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "3.1e-61+7.64e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "3.1085e-61+7.9e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "3.1e-61+7.64e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "3.1e-61+7.9e-31i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-69.375+3.25i",
        Less,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-69.25+3.12i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-69.25+3.25i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-69.375+3.12i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-69.375+3.12i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "69.00-3.33e-31i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "69.125-3.5e-31i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "69.00-3.5e-31i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "69.125-3.33e-31i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "69.125-3.33e-31i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "69.00+3.25i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "69.125+3.12i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "69.00+3.25i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "69.125+3.12i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "69.125+3.12i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.3988e-9+0.938i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.401e-9+0.906i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "1.3988e-9+0.938i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "1.401e-9+0.906i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.401e-9+0.938i",
        Greater,
        Greater,
    );
    test("0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("1", 1, 1, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_ln_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::ln_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::ln_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "-0.25-1.0i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "-0.25-0.76101275422472977260717583362052i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "-0.1880522315029396525228400443075-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "-0.1880522-0.7610127542247298i",
        Greater,
        Less,
    );
    test("0", 10, 5, "-Infinity", Equal, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "3.12i", Equal, Less);
    test("i", 10, 5, "1.56i", Equal, Less);
    test("-1+i", 10, 5, "0.3467+2.38i", Greater, Greater);
    test("-1-i", 10, 5, "0.3467-2.38i", Greater, Less);
    test("-2", 10, 5, "0.6934+3.12i", Greater, Less);
    test("2", 10, 5, "0.6934", Greater, Equal);
    test("3/5+4i/5", 10, 5, "0.938i", Equal, Greater);
    test("-2/5+4i/5", 10, 5, "-0.1116+2.0i", Less, Less);
    test("-8/5-4i/5", 10, 5, "0.5820-2.62i", Greater, Greater);
    test("1/3", 10, 5, "-1.098", Greater, Equal);
    test("-1/3", 10, 5, "-1.098+3.12i", Greater, Less);
    test("-4/3", 10, 5, "0.28760+3.12i", Less, Less);
    test("22/7-i/3", 10, 5, "1.1504-0.105i", Less, Greater);
    test("i/10000000000", 10, 5, "-23.031+1.56i", Less, Less);
    test(
        "1+i/10000000000",
        10,
        5,
        "5.003e-21+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-69.375-1.56i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "3.1e-61+7.9e-31i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-69.375+3.12i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "69.125-3.33e-31i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "69.125+3.12i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "1.401e-9+0.938i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::ln_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
        x.clone(),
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::ln_gaussian_rational_prec_round(
            (&x).conjugate(),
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
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) = y.ln_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn ln_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_5()
        .test_properties(ln_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::ln_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::ln_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn ln_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(ln_gaussian_rational_prec_helper);
}

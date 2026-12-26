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
    gaussian_rational_part_precs_and_rms_gen_var_4, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_power_of_2_x_minus_1_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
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
        "0.25-0.50i",
        Less,
        Greater,
    );
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "0.50-1.0i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "0.25-1.0i", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "0.50-0.50i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.25-0.584776465289310741489782131276i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.50-0.58477646528931074148978213127677i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.25-0.58477646528931074148978213127677i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "0.50-0.584776465289310741489782131276i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.584776465289310741489782131276i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.3983680472743252592528852255211-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.39836804727432525925288522552153-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.3983680472743252592528852255211-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.39836804727432525925288522552153-0.50i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.3983680472743252592528852255211-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.3983679-0.58477646528931071i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.39836836-0.5847764652893108i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.3983679-0.5847764652893108i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.39836836-0.58477646528931071i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.3983679-0.58477646528931071i",
        Less,
        Greater,
    );
    test("0", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "1.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "1.0", Equal, Equal);
    test("1", 10, 5, Down, Up, "1.0", Equal, Equal);
    test("1", 10, 5, Up, Down, "1.0", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-0.50", Equal, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-0.50", Equal, Equal);
    test("-1", 10, 5, Down, Up, "-0.50", Equal, Equal);
    test("-1", 10, 5, Up, Down, "-0.50", Equal, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-0.50", Equal, Equal);
    test("i", 10, 5, Floor, Ceiling, "-0.2310+0.656i", Less, Greater);
    test("i", 10, 5, Ceiling, Floor, "-0.23071+0.62i", Greater, Less);
    test("i", 10, 5, Down, Up, "-0.23071+0.656i", Greater, Greater);
    test("i", 10, 5, Up, Down, "-0.2310+0.62i", Less, Less);
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.23071+0.62i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.61621+0.328i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.6152+0.31i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "-0.6152+0.328i", Greater, Greater);
    test("-1+i", 10, 5, Up, Down, "-0.61621+0.31i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.6152+0.31i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.61621-0.31i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.6152-0.328i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "-0.6152-0.328i", Greater, Less);
    test("-1-i", 10, 5, Up, Down, "-0.61621-0.31i", Less, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.6152-0.31i",
        Greater,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.75", Equal, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-0.75", Equal, Equal);
    test("-2", 10, 5, Down, Up, "-0.75", Equal, Equal);
    test("-2", 10, 5, Up, Down, "-0.75", Equal, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-0.75", Equal, Equal);
    test("2", 10, 5, Floor, Ceiling, "3.0", Equal, Equal);
    test("2", 10, 5, Ceiling, Floor, "3.0", Equal, Equal);
    test("2", 10, 5, Down, Up, "3.0", Equal, Equal);
    test("2", 10, 5, Up, Down, "3.0", Equal, Equal);
    test("2", 10, 5, Nearest, Nearest, "3.0", Equal, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.28857+0.812i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.289+0.781i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "0.28857+0.812i", Less, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "0.289+0.781i", Greater, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.28857+0.812i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.35596+0.406i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.3555+0.391i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.3555+0.406i",
        Greater,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Up, Down, "-0.35596+0.391i", Less, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.3555+0.406i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.71973-0.172i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.719-0.180i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Down, Up, "-0.719-0.180i", Greater, Less);
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "-0.71973-0.172i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.71973-0.172i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "0.2598", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "0.26025", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "0.2598", Less, Equal);
    test("1/3", 10, 5, Up, Down, "0.26025", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "0.2598", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-0.2065", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-0.20630", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.20630", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.2065", Less, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "-0.20630", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "-0.6035", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-0.60254", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-0.60254", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-0.6035", Less, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "-0.6035", Less, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "7.594-2.0i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "7.6016-2.12i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "7.594-2.12i", Less, Less);
    test("22/7-i/3", 10, 5, Up, Down, "7.6016-2.0i", Greater, Greater);
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "7.6016-2.0i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.4054e-21+7.3e-11i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.402e-21+6.91e-11i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-2.402e-21+7.3e-11i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-2.4054e-21+6.91e-11i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.402e-21+6.91e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+1.5e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+1.38e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.99902+1.5e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.0+1.38e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+1.38e-10i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.495e-61-5.42e-31i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.4935e-61-5.67e-31i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.4935e-61-5.67e-31i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.495e-61-5.42e-31i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.495e-61-5.42e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+1.13e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902+1.13e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-5.470e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-5.4619e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-5.4619e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-5.470e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-5.470e-31",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "3.027e301029995663981195213738894724-7.05e301029995663981195213738894723i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "3.0299e301029995663981195213738894724-7.29e301029995663981195213738894723i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "3.027e301029995663981195213738894724-7.29e301029995663981195213738894723i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "3.0299e301029995663981195213738894724-7.05e301029995663981195213738894723i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "3.0299e301029995663981195213738894724-7.05e301029995663981195213738894723i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0+7.53e-301029995663981195213738894726i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902+7.28e-301029995663981195213738894726i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-0.99902+7.53e-301029995663981195213738894726i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-1.0+7.28e-301029995663981195213738894726i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0+7.28e-301029995663981195213738894726i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.28857+0.812i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.289+0.781i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.28857+0.812i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.289+0.781i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.28857+0.812i",
        Less,
        Greater,
    );
    test("5", 10, 5, Floor, Ceiling, "31.0", Equal, Equal);
    test("5", 10, 5, Ceiling, Floor, "31.0", Equal, Equal);
    test("5", 10, 5, Down, Up, "31.0", Equal, Equal);
    test("5", 10, 5, Up, Down, "31.0", Equal, Equal);
    test("5", 10, 5, Nearest, Nearest, "31.0", Equal, Equal);
    test("-3", 10, 5, Floor, Ceiling, "-0.88", Equal, Equal);
    test("-3", 10, 5, Ceiling, Floor, "-0.88", Equal, Equal);
    test("-3", 10, 5, Down, Up, "-0.88", Equal, Equal);
    test("-3", 10, 5, Up, Down, "-0.88", Equal, Equal);
    test("-3", 10, 5, Nearest, Nearest, "-0.88", Equal, Equal);
    test("1/2", 10, 5, Floor, Ceiling, "0.414", Less, Equal);
    test("1/2", 10, 5, Ceiling, Floor, "0.41455", Greater, Equal);
    test("1/2", 10, 5, Down, Up, "0.414", Less, Equal);
    test("1/2", 10, 5, Up, Down, "0.41455", Greater, Equal);
    test("1/2", 10, 5, Nearest, Nearest, "0.414", Less, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "6.9922+4.54e-30i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "7.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "6.9922+4.54e-30i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "7.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-0.50098+1.17e-31i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-0.50+1.11e-31i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "-0.50+1.17e-31i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "-0.50098+1.11e-31i",
        Less,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-0.50+1.17e-31i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-9.1843e-33+6.94e-16i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-9.172e-33+6.7e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-9.172e-33+6.94e-16i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-9.1843e-33+6.7e-16i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-9.172e-33+6.94e-16i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.40e-31+6.94e-16i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.3997e-31+6.7e-16i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-2.3997e-31+6.94e-16i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-2.40e-31+6.7e-16i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.40e-31+6.94e-16i",
        Less,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("3", 10, 1, Exact, Exact, "7.0", Equal, Equal);
}

#[test]
fn test_power_of_2_x_minus_1_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec(
                    x, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.50-0.50i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50-0.584776465289310741489782131276i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.3983680472743252592528852255211-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.3983679-0.58477646528931071i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("-1", 10, 5, "-0.50", Equal, Equal);
    test("i", 10, 5, "-0.23071+0.62i", Greater, Less);
    test("-1+i", 10, 5, "-0.6152+0.31i", Greater, Less);
    test("-1-i", 10, 5, "-0.6152-0.31i", Greater, Greater);
    test("-2", 10, 5, "-0.75", Equal, Equal);
    test("2", 10, 5, "3.0", Equal, Equal);
    test("3/5+4i/5", 10, 5, "0.28857+0.812i", Less, Greater);
    test("-2/5+4i/5", 10, 5, "-0.3555+0.406i", Greater, Greater);
    test("-8/5-4i/5", 10, 5, "-0.71973-0.172i", Less, Greater);
    test("1/3", 10, 5, "0.2598", Less, Equal);
    test("-1/3", 10, 5, "-0.20630", Greater, Equal);
    test("-4/3", 10, 5, "-0.6035", Less, Equal);
    test("22/7-i/3", 10, 5, "7.6016-2.0i", Greater, Greater);
    test(
        "i/10000000000",
        10,
        5,
        "-2.402e-21+6.91e-11i",
        Greater,
        Less,
    );
    test("1+i/10000000000", 10, 5, "1.0+1.38e-10i", Greater, Less);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-1.495e-61-5.42e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-5.470e-31",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "3.0299e301029995663981195213738894724-7.05e301029995663981195213738894723i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.0+7.28e-301029995663981195213738894726i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.28857+0.812i",
        Less,
        Greater,
    );
    test("5", 10, 5, "31.0", Equal, Equal);
    test("-3", 10, 5, "-0.88", Equal, Equal);
    test("1/2", 10, 5, "0.414", Less, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "7.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        "-0.50+1.17e-31i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-9.172e-33+6.94e-16i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-2.40e-31+6.94e-16i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) =
            y.power_of_2_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(power_of_2_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_x_minus_1_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(
        &x, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec(
            x.clone(),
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
        ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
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
fn power_of_2_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(power_of_2_x_minus_1_gaussian_rational_prec_helper);
}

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
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_4, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_power_of_2_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 1, 1, Floor, Ceiling, "1.0-0.50i", Less, Greater);
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "2.0-1.0i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "1.0-1.0i", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "2.0-0.50i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.584776465289310741489782131276i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.58477646528931074148978213127677i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "1.0-0.58477646528931074148978213127677i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "2.0-0.584776465289310741489782131276i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-0.584776465289310741489782131276i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.3983680472743252592528852255211-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.39836804727432525925288522552-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "1.3983680472743252592528852255211-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "1.39836804727432525925288522552-0.50i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.3983680472743252592528852255211-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.3983669-0.58477646528931071i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.398369-0.5847764652893108i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "1.3983669-0.5847764652893108i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "1.398369-0.58477646528931071i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.398369-0.58477646528931071i",
        Greater,
        Greater,
    );
    test("0", 10, 5, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "1.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "1.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "1.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "2.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "2.0", Equal, Equal);
    test("1", 10, 5, Down, Up, "2.0", Equal, Equal);
    test("1", 10, 5, Up, Down, "2.0", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "2.0", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "0.50", Equal, Equal);
    test("-1", 10, 5, Ceiling, Floor, "0.50", Equal, Equal);
    test("-1", 10, 5, Down, Up, "0.50", Equal, Equal);
    test("-1", 10, 5, Up, Down, "0.50", Equal, Equal);
    test("-1", 10, 5, Nearest, Nearest, "0.50", Equal, Equal);
    test("i", 10, 5, Floor, Ceiling, "0.76855+0.656i", Less, Greater);
    test("i", 10, 5, Ceiling, Floor, "0.7695+0.62i", Greater, Less);
    test("i", 10, 5, Down, Up, "0.76855+0.656i", Less, Greater);
    test("i", 10, 5, Up, Down, "0.7695+0.62i", Greater, Less);
    test("i", 10, 5, Nearest, Nearest, "0.7695+0.62i", Greater, Less);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "0.38428+0.328i",
        Less,
        Greater,
    );
    test("-1+i", 10, 5, Ceiling, Floor, "0.3848+0.31i", Greater, Less);
    test("-1+i", 10, 5, Down, Up, "0.38428+0.328i", Less, Greater);
    test("-1+i", 10, 5, Up, Down, "0.3848+0.31i", Greater, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.3848+0.31i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "0.38428-0.31i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "0.3848-0.328i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "0.38428-0.328i", Less, Less);
    test("-1-i", 10, 5, Up, Down, "0.3848-0.31i", Greater, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "0.3848-0.31i",
        Greater,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "0.25", Equal, Equal);
    test("-2", 10, 5, Ceiling, Floor, "0.25", Equal, Equal);
    test("-2", 10, 5, Down, Up, "0.25", Equal, Equal);
    test("-2", 10, 5, Up, Down, "0.25", Equal, Equal);
    test("-2", 10, 5, Nearest, Nearest, "0.25", Equal, Equal);
    test("2", 10, 5, Floor, Ceiling, "4.0", Equal, Equal);
    test("2", 10, 5, Ceiling, Floor, "4.0", Equal, Equal);
    test("2", 10, 5, Down, Up, "4.0", Equal, Equal);
    test("2", 10, 5, Up, Down, "4.0", Equal, Equal);
    test("2", 10, 5, Nearest, Nearest, "4.0", Equal, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "1.2871+0.812i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "1.289+0.781i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "1.2871+0.812i", Less, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "1.289+0.781i", Greater, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "1.289+0.812i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.64355+0.406i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.6445+0.391i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "0.64355+0.406i",
        Less,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Up, Down, "0.6445+0.391i", Greater, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.6445+0.406i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.2803-0.172i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.28076-0.180i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Down, Up, "0.2803-0.180i", Less, Less);
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "0.28076-0.172i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.2803-0.172i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "1.2598", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "1.262", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "1.2598", Less, Equal);
    test("1/3", 10, 5, Up, Down, "1.262", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "1.2598", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "0.7930", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "0.79395", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "0.7930", Less, Equal);
    test("-1/3", 10, 5, Up, Down, "0.79395", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "0.79395", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "0.3965", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "0.39697", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "0.3965", Less, Equal);
    test("-4/3", 10, 5, Up, Down, "0.39697", Greater, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "0.39697", Greater, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "8.594-2.0i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "8.6094-2.12i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "8.594-2.12i", Less, Less);
    test("22/7-i/3", 10, 5, Up, Down, "8.6094-2.0i", Greater, Greater);
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "8.594-2.0i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+7.3e-11i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+6.91e-11i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.99902+7.3e-11i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.0+6.91e-11i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+6.91e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.9980+1.5e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "2.0+1.38e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "1.9980+1.5e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "2.0+1.38e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "2.0+1.38e-10i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-5.42e-31i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-5.67e-31i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902-5.67e-31i",
        Less,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0-5.42e-31i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-5.42e-31i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.9980+1.13e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "2.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.9980+1.13e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "2.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "2.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0",
        Greater,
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
        "3.126e-301029995663981195213738894725+7.53e-301029995663981195213738894726i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "3.1287e-301029995663981195213738894725+7.28e-301029995663981195213738894726i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "3.126e-301029995663981195213738894725+7.53e-301029995663981195213738894726i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "3.1287e-301029995663981195213738894725+7.28e-301029995663981195213738894726i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "3.1287e-301029995663981195213738894725+7.28e-301029995663981195213738894726i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.2871+0.812i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.289+0.781i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "1.2871+0.812i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "1.289+0.781i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.289+0.812i",
        Greater,
        Greater,
    );
    test("5", 10, 5, Floor, Ceiling, "32.0", Equal, Equal);
    test("5", 10, 5, Ceiling, Floor, "32.0", Equal, Equal);
    test("5", 10, 5, Down, Up, "32.0", Equal, Equal);
    test("5", 10, 5, Up, Down, "32.0", Equal, Equal);
    test("5", 10, 5, Nearest, Nearest, "32.0", Equal, Equal);
    test("-3", 10, 5, Floor, Ceiling, "0.12", Equal, Equal);
    test("-3", 10, 5, Ceiling, Floor, "0.12", Equal, Equal);
    test("-3", 10, 5, Down, Up, "0.12", Equal, Equal);
    test("-3", 10, 5, Up, Down, "0.12", Equal, Equal);
    test("-3", 10, 5, Nearest, Nearest, "0.12", Equal, Equal);
    test("1/2", 10, 5, Floor, Ceiling, "1.414", Less, Equal);
    test("1/2", 10, 5, Ceiling, Floor, "1.4160", Greater, Equal);
    test("1/2", 10, 5, Down, Up, "1.414", Less, Equal);
    test("1/2", 10, 5, Up, Down, "1.4160", Greater, Equal);
    test("1/2", 10, 5, Nearest, Nearest, "1.414", Less, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.9922+4.54e-30i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "8.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "7.9922+4.54e-30i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "8.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "8.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.49951+1.17e-31i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.50+1.11e-31i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "0.49951+1.17e-31i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "0.50+1.11e-31i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.50+1.17e-31i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+6.94e-16i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+6.7e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "0.99902+6.94e-16i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0+6.7e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+6.94e-16i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+6.94e-16i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+6.7e-16i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "0.99902+6.94e-16i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0+6.7e-16i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+6.94e-16i",
        Greater,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("3", 10, 1, Exact, Exact, "8.0", Equal, Equal);
}

#[test]
fn test_power_of_2_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexBigExponentFloat::power_of_2_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "1.0-0.50i", Less, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0-0.584776465289310741489782131276i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "1.3983680472743252592528852255211-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "1.398369-0.58477646528931071i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "1.0", Equal, Equal);
    test("1", 10, 5, "2.0", Equal, Equal);
    test("-1", 10, 5, "0.50", Equal, Equal);
    test("i", 10, 5, "0.7695+0.62i", Greater, Less);
    test("-1+i", 10, 5, "0.3848+0.31i", Greater, Less);
    test("-1-i", 10, 5, "0.3848-0.31i", Greater, Greater);
    test("-2", 10, 5, "0.25", Equal, Equal);
    test("2", 10, 5, "4.0", Equal, Equal);
    test("3/5+4i/5", 10, 5, "1.289+0.812i", Greater, Greater);
    test("-2/5+4i/5", 10, 5, "0.6445+0.406i", Greater, Greater);
    test("-8/5-4i/5", 10, 5, "0.2803-0.172i", Less, Greater);
    test("1/3", 10, 5, "1.2598", Less, Equal);
    test("-1/3", 10, 5, "0.79395", Greater, Equal);
    test("-4/3", 10, 5, "0.39697", Greater, Equal);
    test("22/7-i/3", 10, 5, "8.594-2.0i", Less, Greater);
    test("i/10000000000", 10, 5, "1.0+6.91e-11i", Greater, Less);
    test("1+i/10000000000", 10, 5, "2.0+1.38e-10i", Greater, Less);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "1.0-5.42e-31i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "2.0+1.08e-30i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "1.0",
        Greater,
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
        "3.1287e-301029995663981195213738894725+7.28e-301029995663981195213738894726i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "1.289+0.812i",
        Greater,
        Greater,
    );
    test("5", 10, 5, "32.0", Equal, Equal);
    test("-3", 10, 5, "0.12", Equal, Equal);
    test("1/2", 10, 5, "1.414", Less, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "8.0+4.34e-30i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        "0.50+1.17e-31i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "1.0+6.94e-16i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "1.0+6.94e-16i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn power_of_2_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                y, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - adding 1 to the input multiplies the result by 2
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
            x + GaussianRational::ONE,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(z_alt, z << 1u32);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn power_of_2_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(power_of_2_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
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
fn power_of_2_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(power_of_2_gaussian_rational_prec_helper);
}

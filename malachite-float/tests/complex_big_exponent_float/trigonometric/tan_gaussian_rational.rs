// Copyright © 2027 Mikhail Hogrefe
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
    gaussian_rational_part_precs_gen, gaussian_rational_tanh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_tan_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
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
        "0.25-0.6739844910631138015872399610525i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.50-0.67398449106311380158723996105327i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.25-0.67398449106311380158723996105327i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "0.50-0.6739844910631138015872399610525i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.6739844910631138015872399610525i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.4460224786434912880817685757561-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.44602247864349128808176857575653-1.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.4460224786434912880817685757561-1.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.44602247864349128808176857575653-0.50i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.4460224786434912880817685757561-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.446022-0.67398449106311376i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.44602251-0.67398449106311387i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.446022-0.67398449106311387i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.44602251-0.67398449106311376i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.44602251-0.67398449106311376i",
        Greater,
        Greater,
    );
    test("0", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "1.5566", Less, Equal);
    test("1", 10, 5, Ceiling, Floor, "1.559", Greater, Equal);
    test("1", 10, 5, Down, Up, "1.5566", Less, Equal);
    test("1", 10, 5, Up, Down, "1.559", Greater, Equal);
    test("1", 10, 5, Nearest, Nearest, "1.5566", Less, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-1.559", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-1.5566", Greater, Equal);
    test("-1", 10, 5, Down, Up, "-1.5566", Greater, Equal);
    test("-1", 10, 5, Up, Down, "-1.559", Less, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-1.5566", Greater, Equal);
    test("i", 10, 5, Floor, Ceiling, "0.781i", Equal, Greater);
    test("i", 10, 5, Ceiling, Floor, "0.75i", Equal, Less);
    test("i", 10, 5, Down, Up, "0.781i", Equal, Greater);
    test("i", 10, 5, Up, Down, "0.75i", Equal, Less);
    test("i", 10, 5, Nearest, Nearest, "0.75i", Equal, Less);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.27197+1.12i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.2715+1.06i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "-0.2715+1.12i", Greater, Greater);
    test("-1+i", 10, 5, Up, Down, "-0.27197+1.06i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.27197+1.06i",
        Less,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.27197-1.06i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.2715-1.12i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "-0.2715-1.12i", Greater, Less);
    test("-1-i", 10, 5, Up, Down, "-0.27197-1.06i", Less, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.27197-1.06i",
        Less,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "2.1836", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "2.19", Greater, Equal);
    test("-2", 10, 5, Down, Up, "2.1836", Less, Equal);
    test("-2", 10, 5, Up, Down, "2.19", Greater, Equal);
    test("-2", 10, 5, Nearest, Nearest, "2.1836", Less, Equal);
    test("2", 10, 5, Floor, Ceiling, "-2.19", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "-2.1836", Greater, Equal);
    test("2", 10, 5, Down, Up, "-2.1836", Greater, Equal);
    test("2", 10, 5, Up, Down, "-2.19", Less, Equal);
    test("2", 10, 5, Nearest, Nearest, "-2.1836", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.31689+0.812i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.3174+0.781i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "0.31689+0.812i", Less, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "0.3174+0.781i", Greater, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.31689+0.812i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.2192+0.75i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.21899+0.719i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.21899+0.75i",
        Greater,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Up, Down, "-0.2192+0.719i", Less, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.21899+0.719i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.036926-1.5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.03699-1.56i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Down, Up, "0.036926-1.56i", Less, Less);
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "0.03699-1.5i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.03699-1.5i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "0.34619", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "0.3467", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "0.34619", Less, Equal);
    test("1/3", 10, 5, Up, Down, "0.3467", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "0.34619", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-0.3467", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-0.34619", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.34619", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.3467", Less, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "-0.34619", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "-4.1328", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-4.12", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-4.12", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-4.1328", Less, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "-4.1328", Less, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.001133-0.31i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "0.0011349-0.328i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "0.001133-0.328i", Less, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "0.0011349-0.31i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.001133-0.328i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.0e-10i",
        Equal,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "9.82e-11i",
        Equal,
        Less,
    );
    test("i/10000000000", 10, 5, Down, Up, "1.0e-10i", Equal, Greater);
    test("i/10000000000", 10, 5, Up, Down, "9.82e-11i", Equal, Less);
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.82e-11i",
        Equal,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.5566+3.5e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.559+3.35e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "1.5566+3.5e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.559+3.35e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.5566+3.5e-10i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.64e-31i",
        Equal,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-7.9e-31i",
        Equal,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-7.9e-31i",
        Equal,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-7.64e-31i",
        Equal,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.5566+2.8e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.559+2.66e-30i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.5566+2.8e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.559+2.66e-30i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.5566+2.66e-30i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9040e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-7.9e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-7.9e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-7.9040e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.08105-0.31i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "0.081177-0.328i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "0.08105-0.328i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "0.081177-0.31i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.08105-0.328i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.081177+0.328i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-0.08105+0.31i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-0.08105+0.328i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-0.081177+0.31i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.08105+0.328i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.31689+0.812i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.3174+0.781i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.31689+0.812i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.3174+0.781i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.31689+0.812i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-0.1426+8.38e-31i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-0.14233+7.9e-31i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-0.14233+8.38e-31i",
        Greater,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-0.1426+7.9e-31i",
        Less,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-0.1426+7.9e-31i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.3319e-31+1.05e-15i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "3.336e-31+9.99e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "3.3319e-31+1.05e-15i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "3.336e-31+9.99e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.3319e-31+9.99e-16i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "9.9994e-31+1.04e-30i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.001e-30+9.9e-31i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "9.9994e-31+1.04e-30i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "1.001e-30+9.9e-31i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.9994e-31+9.9e-31i",
        Less,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.5e-31i",
        Equal,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "3.5e-31i",
        Equal,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.8809e-31+2.4e-30i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "7.9e-31+2.27e-30i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "7.8809e-31+2.4e-30i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "7.9e-31+2.27e-30i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.9e-31+2.4e-30i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5274e-7+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "9.5e-7+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Down,
        Up,
        "9.5274e-7+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Up,
        Down,
        "9.5e-7+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        Greater,
        Less,
    );
    test("3/4", 10, 5, Floor, Ceiling, "0.93066", Less, Equal);
    test("3/4", 10, 5, Ceiling, Floor, "0.9316", Greater, Equal);
    test("3/4", 10, 5, Down, Up, "0.93066", Less, Equal);
    test("3/4", 10, 5, Up, Down, "0.9316", Greater, Equal);
    test("3/4", 10, 5, Nearest, Nearest, "0.9316", Greater, Equal);
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.9e-6+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.9111e-6+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Down,
        Up,
        "1.9e-6+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.9111e-6+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.9e-6+9.5e-7i",
        Less,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5e-7+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "9.5554e-7+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Down,
        Up,
        "9.5e-7+1.01e-6i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Up,
        Down,
        "9.5554e-7+9.5e-7i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.00001320+8.11e-6i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Ceiling,
        Floor,
        "0.000013217+7.6e-6i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Down,
        Up,
        "0.00001320+8.11e-6i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Up,
        Down,
        "0.000013217+7.6e-6i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "0.000013217+7.6e-6i",
        Greater,
        Less,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.2510+0.133i",
        Less,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Ceiling,
        Floor,
        "0.25146+0.12i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, Down, Up, "0.2510+0.133i", Less, Greater);
    test("1/4+i/8", 10, 5, Up, Down, "0.25146+0.12i", Greater, Less);
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.2510+0.133i",
        Less,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("1/3", 10, 1, Floor, Exact, "0.34619", Less, Equal);
}

#[test]
fn test_tan_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::tan_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::tan_gaussian_rational_prec(x, prec_re, prec_im),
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
        "0.50-0.6739844910631138015872399610525i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.4460224786434912880817685757561-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.44602251-0.67398449106311376i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.5566", Less, Equal);
    test("-1", 10, 5, "-1.5566", Greater, Equal);
    test("i", 10, 5, "0.75i", Equal, Less);
    test("-1+i", 10, 5, "-0.27197+1.06i", Less, Less);
    test("-1-i", 10, 5, "-0.27197-1.06i", Less, Greater);
    test("-2", 10, 5, "2.1836", Less, Equal);
    test("2", 10, 5, "-2.1836", Greater, Equal);
    test("3/5+4i/5", 10, 5, "0.31689+0.812i", Less, Greater);
    test("-2/5+4i/5", 10, 5, "-0.21899+0.719i", Greater, Less);
    test("-8/5-4i/5", 10, 5, "0.03699-1.5i", Greater, Greater);
    test("1/3", 10, 5, "0.34619", Less, Equal);
    test("-1/3", 10, 5, "-0.34619", Greater, Equal);
    test("-4/3", 10, 5, "-4.1328", Less, Equal);
    test("22/7-i/3", 10, 5, "0.001133-0.328i", Less, Less);
    test("i/10000000000", 10, 5, "9.82e-11i", Equal, Less);
    test("1+i/10000000000", 10, 5, "1.5566+3.5e-10i", Less, Greater);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.5566+2.66e-30i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "0.08105-0.328i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-0.08105+0.328i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.31689+0.812i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "-0.1426+7.9e-31i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "3.3319e-31+9.99e-16i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "9.9994e-31+9.9e-31i",
        Less,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "7.9e-31+2.4e-30i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        Greater,
        Less,
    );
    test("3/4", 10, 5, "0.9316", Greater, Equal);
    test("1/524288+i/1048576", 10, 5, "1.9e-6+9.5e-7i", Less, Less);
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "0.000013217+7.6e-6i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, "0.2510+0.133i", Less, Greater);
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn tan_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::tan_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn tan_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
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
    // - f(conj(x)) = conj(f(x))
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tan_gaussian_rational_prec_round(
        (&x).conjugate(),
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    assert_eq!(z_alt, (&z).conjugate());
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) = y.tan_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn tan_gaussian_rational_prec_round_properties() {
    gaussian_rational_tanh_part_precs_and_rms_gen()
        .test_properties(tan_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tan_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::tan_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::tan_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tan_gaussian_rational_prec_round_ref(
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
fn tan_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(tan_gaussian_rational_prec_helper);
}

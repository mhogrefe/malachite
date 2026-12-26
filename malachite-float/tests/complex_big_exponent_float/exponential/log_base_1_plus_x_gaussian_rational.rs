// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, IsPowerOf2};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_base_part_precs_and_rms_gen_var_2, gaussian_rational_base_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_1_plus_x_gaussian_rational_prec_round() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x, base, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
                x, base, prec_re, prec_im, rm_re, rm_im,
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
        "0.25-0.25i",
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
        "0.50-0.50i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 3, 1, 1, Down, Up, "0.25-0.50i", Less, Less);
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Up,
        Down,
        "0.50-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.25i",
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
        "0.25-0.31223384624303140728837946008237i",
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
        "0.50-0.3122338462430314072883794600828i",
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
        "0.25-0.3122338462430314072883794600828i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Up,
        Down,
        "0.50-0.31223384624303140728837946008237i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.3122338462430314072883794600828i",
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
        "0.4824519585812447403820738398664-0.25i",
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
        "0.48245195858124474038207383986681-0.50i",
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
        "0.4824519585812447403820738398664-0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Up,
        Down,
        "0.48245195858124474038207383986681-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "0.48245195858124474038207383986681-0.25i",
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
        "0.48245192-0.31223384624303135i",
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
        "0.482452-0.31223384624303141i",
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
        "0.48245192-0.31223384624303141i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Up,
        Down,
        "0.482452-0.31223384624303135i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "0.48245192-0.31223384624303141i",
        Less,
        Less,
    );
    test("0", 3, 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 3, 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Down, Up, "0.6309", Less, Equal);
    test("1", 3, 10, 5, Up, Down, "0.63184", Greater, Equal);
    test("1", 3, 10, 5, Nearest, Nearest, "0.6309", Less, Equal);
    test("-1", 3, 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("-1", 3, 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("-1", 3, 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("i", 3, 10, 5, Down, Up, "0.3154+0.719i", Less, Greater);
    test("i", 3, 10, 5, Up, Down, "0.31592+0.688i", Greater, Less);
    test(
        "i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.3154+0.719i",
        Less,
        Greater,
    );
    test("-1+i", 3, 10, 5, Down, Up, "1.44i", Equal, Greater);
    test("-1+i", 3, 10, 5, Up, Down, "1.38i", Equal, Less);
    test("-1+i", 3, 10, 5, Nearest, Nearest, "1.44i", Equal, Greater);
    test("-1-i", 3, 10, 5, Down, Up, "-1.44i", Equal, Less);
    test("-1-i", 3, 10, 5, Up, Down, "-1.38i", Equal, Greater);
    test("-1-i", 3, 10, 5, Nearest, Nearest, "-1.44i", Equal, Less);
    test("-2", 3, 10, 5, Down, Up, "2.88i", Equal, Greater);
    test("-2", 3, 10, 5, Up, Down, "2.75i", Equal, Less);
    test("-2", 3, 10, 5, Nearest, Nearest, "2.88i", Equal, Greater);
    test("2", 3, 10, 5, Down, Up, "1.0", Equal, Equal);
    test("2", 3, 10, 5, Up, Down, "1.0", Equal, Equal);
    test("2", 3, 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "3/5+4i/5",
        3,
        10,
        5,
        Down,
        Up,
        "0.5293+0.44i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        3,
        10,
        5,
        Up,
        Down,
        "0.53027+0.422i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.5293+0.422i",
        Less,
        Less,
    );
    test("-2/5+4i/5", 3, 10, 5, Down, Up, "0.88i", Equal, Greater);
    test("-2/5+4i/5", 3, 10, 5, Up, Down, "0.844i", Equal, Less);
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.844i",
        Equal,
        Less,
    );
    test("-8/5-4i/5", 3, 10, 5, Down, Up, "-2.12i", Equal, Less);
    test("-8/5-4i/5", 3, 10, 5, Up, Down, "-2.0i", Equal, Greater);
    test(
        "-8/5-4i/5",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-2.0i",
        Equal,
        Greater,
    );
    test("1/3", 3, 10, 5, Down, Up, "0.2617", Less, Equal);
    test("1/3", 3, 10, 5, Up, Down, "0.26221", Greater, Equal);
    test("1/3", 3, 10, 5, Nearest, Nearest, "0.2617", Less, Equal);
    test("-1/3", 3, 10, 5, Down, Up, "-0.36865", Greater, Equal);
    test("-1/3", 3, 10, 5, Up, Down, "-0.3691", Less, Equal);
    test("-1/3", 3, 10, 5, Nearest, Nearest, "-0.3691", Less, Equal);
    test("-4/3", 3, 10, 5, Down, Up, "-1.0+2.88i", Equal, Greater);
    test("-4/3", 3, 10, 5, Up, Down, "-1.0+2.75i", Equal, Less);
    test(
        "-4/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0+2.88i",
        Equal,
        Greater,
    );
    test("22/7-i/3", 3, 10, 5, Down, Up, "1.2949-0.0742i", Less, Less);
    test(
        "22/7-i/3",
        3,
        10,
        5,
        Up,
        Down,
        "1.297-0.0703i",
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
        "1.297-0.0742i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Down,
        Up,
        "4.5462e-21+9.46e-11i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Up,
        Down,
        "4.55e-21+9.09e-11i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "4.55e-21+9.09e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        Down,
        Up,
        "0.6309+4.73e-11i",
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
        "0.63184+4.55e-11i",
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
        "0.6309+4.55e-11i",
        Less,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "2.832e-61-7.40e-31i",
        Less,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        Up,
        Down,
        "2.8350e-61-7.15e-31i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "2.832e-61-7.15e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "0.6309+3.70e-31i",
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
        "0.63184+3.57e-31i",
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
        "0.6309+3.57e-31i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "-7.180e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        Up,
        Down,
        "-7.1876e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-7.180e-31",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        Down,
        Up,
        "62.88-3.08e-31i",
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
        "62.938-3.0e-31i",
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
        "62.88-3.08e-31i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        Down,
        Up,
        "62.88+2.88i",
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
        "62.938+2.75i",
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
        "62.88+2.88i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        Down,
        Up,
        "0.5293+0.44i",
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
        "0.53027+0.422i",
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
        "0.5293+0.422i",
        Less,
        Less,
    );
    test("-2/3", 3, 10, 5, Down, Up, "-1.0", Equal, Equal);
    test("-2/3", 3, 10, 5, Up, Down, "-1.0", Equal, Equal);
    test("-2/3", 3, 10, 5, Nearest, Nearest, "-1.0", Equal, Equal);
    test("-1+9i", 3, 10, 5, Down, Up, "2.0+1.44i", Equal, Greater);
    test("-1+9i", 3, 10, 5, Up, Down, "2.0+1.38i", Equal, Less);
    test(
        "-1+9i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "2.0+1.44i",
        Equal,
        Greater,
    );
    test("-28/27", 3, 10, 5, Down, Up, "-3.0+2.88i", Equal, Greater);
    test("-28/27", 3, 10, 5, Up, Down, "-3.0+2.75i", Equal, Less);
    test(
        "-28/27",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-3.0+2.88i",
        Equal,
        Greater,
    );
    test("0", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test(
        "3/5-4i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.76465-0.50i",
        Less,
        Less,
    );
    test("-2/3", 2, 10, 5, Nearest, Floor, "-1.586", Less, Equal);
    test("0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2", 2, 10, 5, Nearest, Floor, "4.50i", Equal, Less);
    test(
        "3/5-4i/7",
        4,
        10,
        5,
        Nearest,
        Floor,
        "0.38232-0.25i",
        Less,
        Less,
    );
    test("-2/3", 4, 10, 5, Nearest, Floor, "-0.7930", Less, Equal);
    test("0", 4, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2", 4, 10, 5, Nearest, Floor, "2.25i", Equal, Less);
    test(
        "3/5-4i/7",
        5,
        10,
        5,
        Nearest,
        Floor,
        "0.3291-0.22i",
        Less,
        Less,
    );
    test("-2/3", 5, 10, 5, Nearest, Floor, "-0.68262", Less, Equal);
    test("0", 5, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2", 5, 10, 5, Nearest, Floor, "1.94i", Equal, Less);
    test(
        "3/5-4i/7",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.23022-0.16i",
        Greater,
        Less,
    );
    test(
        "-2/3", 10, 10, 5, Nearest, Floor, "-0.47705", Greater, Equal,
    );
    test("0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2", 10, 10, 5, Nearest, Floor, "1.31i", Equal, Less);
    test(
        "3/5-4i/7",
        25,
        10,
        5,
        Nearest,
        Floor,
        "0.1646-0.11i",
        Less,
        Less,
    );
    test("-2/3", 25, 10, 5, Nearest, Floor, "-0.34131", Less, Equal);
    test("0", 25, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2", 25, 10, 5, Nearest, Floor, "0.969i", Equal, Less);
    test(
        "3/5-4i/7",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "0.076782-0.0508i",
        Greater,
        Less,
    );
    test(
        "-2/3", 1000, 10, 5, Nearest, Floor, "-0.15894", Greater, Equal,
    );
    test("0", 1000, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2", 1000, 10, 5, Nearest, Floor, "0.453i", Equal, Less);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.011948-0.0078i",
        Less,
        Less,
    );
    test(
        "-2/3",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "-0.02478",
        Less,
        Equal,
    );
    test(
        "0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.0703i",
        Equal,
        Less,
    );
}

#[test]
fn test_log_base_1_plus_x_gaussian_rational_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
                &x, base, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec(
                x, base, prec_re, prec_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "0.50-0.25i", Greater, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "0.50-0.3122338462430314072883794600828i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "0.48245195858124474038207383986681-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        "0.48245192-0.31223384624303141i",
        Less,
        Less,
    );
    test("0", 3, 10, 5, "0.0", Equal, Equal);
    test("1", 3, 10, 5, "0.6309", Less, Equal);
    test("-1", 3, 10, 5, "-Infinity", Equal, Equal);
    test("i", 3, 10, 5, "0.3154+0.719i", Less, Greater);
    test("-1+i", 3, 10, 5, "1.44i", Equal, Greater);
    test("-1-i", 3, 10, 5, "-1.44i", Equal, Less);
    test("-2", 3, 10, 5, "2.88i", Equal, Greater);
    test("2", 3, 10, 5, "1.0", Equal, Equal);
    test("3/5+4i/5", 3, 10, 5, "0.5293+0.422i", Less, Less);
    test("-2/5+4i/5", 3, 10, 5, "0.844i", Equal, Less);
    test("-8/5-4i/5", 3, 10, 5, "-2.0i", Equal, Greater);
    test("1/3", 3, 10, 5, "0.2617", Less, Equal);
    test("-1/3", 3, 10, 5, "-0.3691", Less, Equal);
    test("-4/3", 3, 10, 5, "-1.0+2.88i", Equal, Greater);
    test("22/7-i/3", 3, 10, 5, "1.297-0.0742i", Greater, Less);
    test(
        "i/10000000000",
        3,
        10,
        5,
        "4.55e-21+9.09e-11i",
        Greater,
        Less,
    );
    test("1+i/10000000000", 3, 10, 5, "0.6309+4.55e-11i", Less, Less);
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        "2.832e-61-7.15e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        "0.6309+3.57e-31i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        "-7.180e-31",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        "62.88-3.08e-31i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        "62.88+2.88i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        "0.5293+0.422i",
        Less,
        Less,
    );
    test("-2/3", 3, 10, 5, "-1.0", Equal, Equal);
    test("-1+9i", 3, 10, 5, "2.0+1.44i", Equal, Greater);
    test("-28/27", 3, 10, 5, "-3.0+2.88i", Equal, Greater);
    test("3/5-4i/7", 2, 10, 5, "0.76465-0.50i", Less, Less);
    test("-2/3", 2, 10, 5, "-1.586", Less, Equal);
    test("0", 2, 10, 5, "0.0", Equal, Equal);
    test("-2", 2, 10, 5, "4.50i", Equal, Less);
    test("3/5-4i/7", 4, 10, 5, "0.38232-0.25i", Less, Less);
    test("-2/3", 4, 10, 5, "-0.7930", Less, Equal);
    test("0", 4, 10, 5, "0.0", Equal, Equal);
    test("-2", 4, 10, 5, "2.25i", Equal, Less);
    test("3/5-4i/7", 5, 10, 5, "0.3291-0.211i", Less, Greater);
    test("-2/3", 5, 10, 5, "-0.68262", Less, Equal);
    test("0", 5, 10, 5, "0.0", Equal, Equal);
    test("-2", 5, 10, 5, "1.94i", Equal, Less);
    test("3/5-4i/7", 10, 10, 5, "0.23022-0.148i", Greater, Greater);
    test("-2/3", 10, 10, 5, "-0.47705", Greater, Equal);
    test("0", 10, 10, 5, "0.0", Equal, Equal);
    test("-2", 10, 10, 5, "1.38i", Equal, Greater);
    test("3/5-4i/7", 25, 10, 5, "0.1646-0.105i", Less, Greater);
    test("-2/3", 25, 10, 5, "-0.34131", Less, Equal);
    test("0", 25, 10, 5, "0.0", Equal, Equal);
    test("-2", 25, 10, 5, "0.969i", Equal, Less);
    test(
        "3/5-4i/7",
        1000,
        10,
        5,
        "0.076782-0.0488i",
        Greater,
        Greater,
    );
    test("-2/3", 1000, 10, 5, "-0.15894", Greater, Equal);
    test("0", 1000, 10, 5, "0.0", Equal, Equal);
    test("-2", 1000, 10, 5, "0.453i", Equal, Less);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        "0.011948-0.0078i",
        Less,
        Less,
    );
    test("-2/3", 18446744073709551615, 10, 5, "-0.02478", Less, Equal);
    test("0", 18446744073709551615, 10, 5, "0.0", Equal, Equal);
    test("-2", 18446744073709551615, 10, 5, "0.0703i", Equal, Less);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_1_plus_x_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_round_fail_5() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_1_plus_x_gaussian_rational_prec_round_ref_fail_5() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_1_plus_x_gaussian_rational_prec_fail_3() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_ref_fail_3() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_round_fail_6() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        1,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_round_ref_fail_6() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        1,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_fail_4() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        1,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_1_plus_x_gaussian_rational_prec_ref_fail_4() {
    ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        1,
        10,
        10,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_1_plus_x_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
            &x, base, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
            x.clone(),
            base,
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
            ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round(
                (&x).conjugate(),
                base,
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
    // - agrees with `log_base_power_of_2_1_plus_x`, if the base is a power of 2
    if base.is_power_of_2() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::log_base_power_of_2_1_plus_x_gaussian_rational_prec_round_ref(
                &x,
                i64::from(base.trailing_zeros()),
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
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_1_plus_x_prec_round(base, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_1_plus_x_gaussian_rational_prec_round_properties() {
    gaussian_rational_base_part_precs_and_rms_gen_var_2()
        .test_properties(log_base_1_plus_x_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_1_plus_x_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, u64, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_ref(
        &x, base, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec(
            x.clone(),
            base,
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
        ComplexBigExponentFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
            &x, base, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_1_plus_x_gaussian_rational_prec_properties() {
    gaussian_rational_base_part_precs_gen()
        .test_properties(log_base_1_plus_x_gaussian_rational_prec_helper);
}

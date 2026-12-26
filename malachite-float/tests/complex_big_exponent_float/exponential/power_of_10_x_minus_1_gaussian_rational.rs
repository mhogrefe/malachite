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
fn test_power_of_10_x_minus_1_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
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
        "0.0039-2.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.0078-4.0i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.0039-4.0i", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "0.0078-2.0i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.0039-4.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.0039-3.852303407701804164014131404289i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.0078-3.8523034077018041640141314042918i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.0039-3.8523034077018041640141314042918i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "0.0078-3.852303407701804164014131404289i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.0039-3.8523034077018041640141314042918i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.0043357902714619770236121101144638-2.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.004335790271461977023612110114470-4.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.0043357902714619770236121101144638-4.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.004335790271461977023612110114470-2.0i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.004335790271461977023612110114470-4.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.0043357834-3.852303407701804i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.004335791-3.8523034077018043i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.0043357834-3.8523034077018043i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.004335791-3.852303407701804i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.004335791-3.8523034077018043i",
        Greater,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "9.00", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "9.00", Equal, Equal);
    test("1", 10, 5, Down, Up, "9.00", Equal, Equal);
    test("1", 10, 5, Up, Down, "9.00", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "9.00", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-0.9004", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-0.89941", Greater, Equal);
    test("-1", 10, 5, Down, Up, "-0.89941", Greater, Equal);
    test("-1", 10, 5, Up, Down, "-0.9004", Less, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-0.9004", Less, Equal);
    test("i", 10, 5, Floor, Ceiling, "-1.6699+0.75i", Less, Greater);
    test("i", 10, 5, Ceiling, Floor, "-1.668+0.719i", Greater, Less);
    test("i", 10, 5, Down, Up, "-1.668+0.75i", Greater, Greater);
    test("i", 10, 5, Up, Down, "-1.6699+0.719i", Less, Less);
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.668+0.75i",
        Greater,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0684+0.078i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.066+0.0742i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "-1.066+0.078i", Greater, Greater);
    test("-1+i", 10, 5, Up, Down, "-1.0684+0.0742i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.066+0.0742i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0684-0.0742i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.066-0.078i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "-1.066-0.078i", Greater, Less);
    test("-1-i", 10, 5, Up, Down, "-1.0684-0.0742i", Less, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.066-0.0742i",
        Greater,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.9902", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-0.98926", Greater, Equal);
    test("-2", 10, 5, Down, Up, "-0.98926", Greater, Equal);
    test("-2", 10, 5, Up, Down, "-0.9902", Less, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-0.9902", Less, Equal);
    test("2", 10, 5, Floor, Ceiling, "99.00", Equal, Equal);
    test("2", 10, 5, Ceiling, Floor, "99.00", Equal, Equal);
    test("2", 10, 5, Down, Up, "99.00", Equal, Equal);
    test("2", 10, 5, Up, Down, "99.00", Equal, Equal);
    test("2", 10, 5, Nearest, Nearest, "99.00", Equal, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-2.070+3.88i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-2.0664+3.75i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-2.0664+3.88i",
        Greater,
        Greater,
    );
    test("3/5+4i/5", 10, 5, Up, Down, "-2.070+3.75i", Less, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-2.0664+3.88i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.1074+0.391i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-1.105+0.38i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-1.105+0.391i",
        Greater,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Up, Down, "-1.1074+0.38i", Less, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.1074+0.391i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.008-0.023i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0059-0.0244i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "-1.0059-0.0244i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Up, Down, "-1.008-0.023i", Less, Greater);
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0059-0.0244i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Floor, Ceiling, "1.1543", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "1.16", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "1.1543", Less, Equal);
    test("1/3", 10, 5, Up, Down, "1.16", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "1.1543", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-0.53613", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-0.5352", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.5352", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.53613", Less, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "-0.53613", Less, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "-0.95410", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-0.953", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-0.953", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-0.95410", Less, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "-0.953", Greater, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "998.0-960.0i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "999.00-992.0i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "998.0-992.0i", Less, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "999.00-960.0i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "999.00-960.0i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.652e-20+2.3e-10i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.6496e-20+2.26e-10i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-2.6496e-20+2.3e-10i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-2.652e-20+2.26e-10i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.652e-20+2.3e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "8.9844+2.3e-9i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "9.00+2.21e-9i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "8.9844+2.3e-9i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "9.00+2.21e-9i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.00+2.3e-9i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.6506e-60-1.77e-30i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.648e-60-1.87e-30i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.648e-60-1.87e-30i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.6506e-60-1.77e-30i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.6506e-60-1.77e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "8.9844+1.9e-29i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "9.00+1.81e-29i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "8.9844+1.9e-29i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "9.00+1.81e-29i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "9.00+1.81e-29i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.818e-30",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.8150e-30",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.8150e-30",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.818e-30",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.8150e-30",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "7.1907e999999999999999999999999999999-6.92e999999999999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "7.198e999999999999999999999999999999-7.15e999999999999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "7.1907e999999999999999999999999999999-7.15e999999999999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "7.198e999999999999999999999999999999-6.92e999999999999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "7.198e999999999999999999999999999999-6.92e999999999999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0+6.96e-1000000000000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902+6.6e-1000000000000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-0.99902+6.96e-1000000000000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-1.0+6.6e-1000000000000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0+6.96e-1000000000000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.070+3.88i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.0664+3.75i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "-2.0664+3.88i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "-2.070+3.75i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.0664+3.88i",
        Greater,
        Greater,
    );
    test("5", 10, 5, Floor, Ceiling, "99968.0", Less, Equal);
    test("5", 10, 5, Ceiling, Floor, "1.001e5", Greater, Equal);
    test("5", 10, 5, Down, Up, "99968.0", Less, Equal);
    test("5", 10, 5, Up, Down, "1.001e5", Greater, Equal);
    test("5", 10, 5, Nearest, Nearest, "99968.0", Less, Equal);
    test("-3", 10, 5, Floor, Ceiling, "-0.99902", Less, Equal);
    test("-3", 10, 5, Ceiling, Floor, "-0.9980", Greater, Equal);
    test("-3", 10, 5, Down, Up, "-0.9980", Greater, Equal);
    test("-3", 10, 5, Up, Down, "-0.99902", Less, Equal);
    test("-3", 10, 5, Nearest, Nearest, "-0.99902", Less, Equal);
    test("1/2", 10, 5, Floor, Ceiling, "2.1602", Less, Equal);
    test("1/2", 10, 5, Ceiling, Floor, "2.164", Greater, Equal);
    test("1/2", 10, 5, Down, Up, "2.1602", Less, Equal);
    test("1/2", 10, 5, Up, Down, "2.164", Greater, Equal);
    test("1/2", 10, 5, Nearest, Nearest, "2.164", Greater, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "998.0+1.82e-27i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "999.00+1.72e-27i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "998.0+1.82e-27i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "999.00+1.72e-27i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "999.00+1.82e-27i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-0.9004+7.70e-32i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-0.89941+7.4e-32i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "-0.89941+7.70e-32i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "-0.9004+7.4e-32i",
        Less,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-0.9004+7.70e-32i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-1.886e-30+2.33e-15i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-1.8828e-30+2.2e-15i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-1.8828e-30+2.33e-15i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-1.886e-30+2.2e-15i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-1.8828e-30+2.33e-15i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.6532e-30+2.33e-15i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.650e-30+2.2e-15i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-2.650e-30+2.33e-15i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-2.6532e-30+2.2e-15i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.650e-30+2.33e-15i",
        Greater,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("3", 10, 1, Exact, Exact, "999.00", Equal, Equal);
}

#[test]
fn test_power_of_10_x_minus_1_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec(
                    x, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.0039-4.0i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.0039-3.8523034077018041640141314042918i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.004335790271461977023612110114470-4.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.004335791-3.8523034077018043i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "9.00", Equal, Equal);
    test("-1", 10, 5, "-0.9004", Less, Equal);
    test("i", 10, 5, "-1.668+0.75i", Greater, Greater);
    test("-1+i", 10, 5, "-1.066+0.0742i", Greater, Less);
    test("-1-i", 10, 5, "-1.066-0.0742i", Greater, Greater);
    test("-2", 10, 5, "-0.9902", Less, Equal);
    test("2", 10, 5, "99.00", Equal, Equal);
    test("3/5+4i/5", 10, 5, "-2.0664+3.88i", Greater, Greater);
    test("-2/5+4i/5", 10, 5, "-1.1074+0.391i", Less, Greater);
    test("-8/5-4i/5", 10, 5, "-1.0059-0.0244i", Greater, Less);
    test("1/3", 10, 5, "1.1543", Less, Equal);
    test("-1/3", 10, 5, "-0.53613", Less, Equal);
    test("-4/3", 10, 5, "-0.953", Greater, Equal);
    test("22/7-i/3", 10, 5, "999.00-960.0i", Greater, Greater);
    test("i/10000000000", 10, 5, "-2.652e-20+2.3e-10i", Less, Greater);
    test("1+i/10000000000", 10, 5, "9.00+2.3e-9i", Greater, Greater);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-1.6506e-60-1.77e-30i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "9.00+1.81e-29i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-1.8150e-30",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "7.198e999999999999999999999999999999-6.92e999999999999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.0+6.96e-1000000000000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "-2.0664+3.88i",
        Greater,
        Greater,
    );
    test("5", 10, 5, "99968.0", Less, Equal);
    test("-3", 10, 5, "-0.99902", Less, Equal);
    test("1/2", 10, 5, "2.164", Greater, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "999.00+1.82e-27i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        "-0.9004+7.70e-32i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-1.8828e-30+2.33e-15i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-2.650e-30+2.33e-15i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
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
            y.power_of_10_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(power_of_10_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
        &x, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec(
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
        ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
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
fn power_of_10_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(power_of_10_x_minus_1_gaussian_rational_prec_helper);
}

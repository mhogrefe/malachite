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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_base_part_precs_and_rms_gen_var_1, gaussian_rational_base_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_gaussian_rational_prec_round() {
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
            ComplexFloat::log_base_gaussian_rational_prec_round_ref(
                &x, base, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::log_base_gaussian_rational_prec_round(
                x, base, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "-0.25#1-0.50#1i",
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
        "-0.12#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Down,
        Up,
        "-0.12#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Up,
        Down,
        "-0.25#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "-0.12#1-0.50#1i",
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
        "-0.25#1-0.69270366085867750964253567991363#100i",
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
        "-0.12#1-0.69270366085867750964253567991442#100i",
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
        "-0.12#1-0.69270366085867750964253567991442#100i",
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
        "-0.25#1-0.69270366085867750964253567991363#100i",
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
        "-0.12#1-0.69270366085867750964253567991363#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "-0.17117251776868677669574326672142#100-0.50#1i",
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
        "-0.17117251776868677669574326672123#100-1.0#1i",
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
        "-0.17117251776868677669574326672123#100-1.0#1i",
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
        "-0.17117251776868677669574326672142#100-0.50#1i",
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
        "-0.17117251776868677669574326672142#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "-0.17117262#20-0.69270366085867741#53i",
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
        "-0.17117238#20-0.69270366085867752#53i",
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
        "-0.17117238#20-0.69270366085867752#53i",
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
        "-0.17117262#20-0.69270366085867741#53i",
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
        "-0.17117262#20-0.69270366085867752#53i",
        Less,
        Less,
    );
    test("0", 3, 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("0", 3, 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("1", 3, 10, 5, Down, Up, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Up, Down, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, Down, Up, "2.88#5i", Equal, Greater);
    test("-1", 3, 10, 5, Up, Down, "2.75#5i", Equal, Less);
    test("-1", 3, 10, 5, Nearest, Nearest, "2.88#5i", Equal, Greater);
    test("i", 3, 10, 5, Down, Up, "1.44#5i", Equal, Greater);
    test("i", 3, 10, 5, Up, Down, "1.38#5i", Equal, Less);
    test("i", 3, 10, 5, Nearest, Nearest, "1.44#5i", Equal, Greater);
    test(
        "-1+i",
        3,
        10,
        5,
        Down,
        Up,
        "0.31543#10+2.25#5i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        3,
        10,
        5,
        Up,
        Down,
        "0.31592#10+2.12#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.31543#10+2.12#5i",
        Less,
        Less,
    );
    test("-1-i", 3, 10, 5, Down, Up, "0.31543#10-2.25#5i", Less, Less);
    test(
        "-1-i",
        3,
        10,
        5,
        Up,
        Down,
        "0.31592#10-2.12#5i",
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
        "0.31543#10-2.12#5i",
        Less,
        Greater,
    );
    test(
        "-2",
        3,
        10,
        5,
        Down,
        Up,
        "0.63086#10+2.88#5i",
        Less,
        Greater,
    );
    test(
        "-2",
        3,
        10,
        5,
        Up,
        Down,
        "0.63184#10+2.75#5i",
        Greater,
        Less,
    );
    test(
        "-2",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.63086#10+2.88#5i",
        Less,
        Greater,
    );
    test("2", 3, 10, 5, Down, Up, "0.63086#10", Less, Equal);
    test("2", 3, 10, 5, Up, Down, "0.63184#10", Greater, Equal);
    test("2", 3, 10, 5, Nearest, Nearest, "0.63086#10", Less, Equal);
    test("3/5+4i/5", 3, 10, 5, Down, Up, "0.875#5i", Equal, Greater);
    test("3/5+4i/5", 3, 10, 5, Up, Down, "0.844#5i", Equal, Less);
    test(
        "3/5+4i/5", 3, 10, 5, Nearest, Nearest, "0.844#5i", Equal, Less,
    );
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        Down,
        Up,
        "-0.10144#10+1.88#5i",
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
        "-0.10156#10+1.81#5i",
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
        "-0.10156#10+1.88#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        3,
        10,
        5,
        Down,
        Up,
        "0.52930#10-2.50#5i",
        Less,
        Less,
    );
    test(
        "-8/5-4i/5",
        3,
        10,
        5,
        Up,
        Down,
        "0.53027#10-2.38#5i",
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
        "0.52930#10-2.50#5i",
        Less,
        Less,
    );
    test("1/3", 3, 10, 5, Down, Up, "-1.0000#10", Equal, Equal);
    test("1/3", 3, 10, 5, Up, Down, "-1.0000#10", Equal, Equal);
    test(
        "1/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Down,
        Up,
        "-1.0000#10+2.88#5i",
        Equal,
        Greater,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Up,
        Down,
        "-1.0000#10+2.75#5i",
        Equal,
        Less,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10+2.88#5i",
        Equal,
        Greater,
    );
    test(
        "-4/3",
        3,
        10,
        5,
        Down,
        Up,
        "0.26172#10+2.88#5i",
        Less,
        Greater,
    );
    test(
        "-4/3",
        3,
        10,
        5,
        Up,
        Down,
        "0.26221#10+2.75#5i",
        Greater,
        Less,
    );
    test(
        "-4/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.26172#10+2.88#5i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        3,
        10,
        5,
        Down,
        Up,
        "1.0469#10-0.0977#5i",
        Less,
        Less,
    );
    test(
        "22/7-i/3",
        3,
        10,
        5,
        Up,
        Down,
        "1.0488#10-0.0938#5i",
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
        "1.0469#10-0.0977#5i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        3,
        10,
        5,
        Down,
        Up,
        "-20.938#10+1.44#5i",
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
        "-20.969#10+1.38#5i",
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
        "-20.969#10+1.44#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        Down,
        Up,
        "4.5462e-21#10+9.46e-11#5i",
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
        "4.5528e-21#10+9.09e-11#5i",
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
        "4.5528e-21#10+9.09e-11#5i",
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
        "-63.062#10-1.44#5i",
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
        "-63.125#10-1.38#5i",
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
        "-63.062#10-1.44#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        Down,
        Up,
        "2.8320e-61#10+7.40e-31#5i",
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
        "2.8350e-61#10+7.15e-31#5i",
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
        "2.8320e-61#10+7.15e-31#5i",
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
        "-63.062#10+2.88#5i",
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
        "-63.125#10+2.75#5i",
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
        "-63.062#10+2.88#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        Down,
        Up,
        "62.875#10-3.08e-31#5i",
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
        "62.938#10-2.96e-31#5i",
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
        "62.875#10-3.08e-31#5i",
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
        "62.875#10+2.88#5i",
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
        "62.938#10+2.75#5i",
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
        "62.875#10+2.88#5i",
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
        "1.2733e-9#10+0.875#5i",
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
        "1.2751e-9#10+0.844#5i",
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
        "1.2751e-9#10+0.844#5i",
        Greater,
        Less,
    );
    test("1/3", 3, 10, 5, Down, Up, "-1.0000#10", Equal, Equal);
    test("1/3", 3, 10, 5, Up, Down, "-1.0000#10", Equal, Equal);
    test(
        "1/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "9i",
        3,
        10,
        5,
        Down,
        Up,
        "2.0000#10+1.44#5i",
        Equal,
        Greater,
    );
    test("9i", 3, 10, 5, Up, Down, "2.0000#10+1.38#5i", Equal, Less);
    test(
        "9i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "2.0000#10+1.44#5i",
        Equal,
        Greater,
    );
    test(
        "-1/27",
        3,
        10,
        5,
        Down,
        Up,
        "-3.0000#10+2.88#5i",
        Equal,
        Greater,
    );
    test(
        "-1/27",
        3,
        10,
        5,
        Up,
        Down,
        "-3.0000#10+2.75#5i",
        Equal,
        Less,
    );
    test(
        "-1/27",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-3.0000#10+2.88#5i",
        Equal,
        Greater,
    );
    test("0", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("1", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test(
        "3/5-4i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.27148#10-1.12#5i",
        Less,
        Less,
    );
    test("1/3", 2, 10, 5, Nearest, Floor, "-1.5859#10", Less, Equal);
    test("0", 2, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+4.50#5i",
        Equal,
        Less,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-0.13574#10-0.562#5i",
        Less,
        Less,
    );
    test("1/3", 4, 10, 5, Nearest, Floor, "-0.79297#10", Less, Equal);
    test("0", 4, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        4,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+2.25#5i",
        Equal,
        Less,
    );
    test(
        "3/5-4i/7",
        5,
        10,
        5,
        Nearest,
        Floor,
        "-0.11682#10-0.484#5i",
        Greater,
        Less,
    );
    test("1/3", 5, 10, 5, Nearest, Floor, "-0.68262#10", Less, Equal);
    test("0", 5, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        5,
        10,
        5,
        Nearest,
        Floor,
        "0.43066#10+1.94#5i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-0.081665#10-0.344#5i",
        Greater,
        Less,
    );
    test(
        "1/3",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-0.47705#10",
        Greater,
        Equal,
    );
    test("0", 10, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.30127#10+1.31#5i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        25,
        10,
        5,
        Nearest,
        Floor,
        "-0.058411#10-0.242#5i",
        Greater,
        Less,
    );
    test("1/3", 25, 10, 5, Nearest, Floor, "-0.34131#10", Less, Equal);
    test("0", 25, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        25,
        10,
        5,
        Nearest,
        Floor,
        "0.21533#10+0.969#5i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "-0.027222#10-0.113#5i",
        Greater,
        Less,
    );
    test(
        "1/3",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "-0.15894#10",
        Greater,
        Equal,
    );
    test("0", 1000, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "0.10034#10+0.453#5i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "-0.0042419#10-0.0176#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "-0.024780#10",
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
        "-Infinity",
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
        "0.015625#10+0.0703#5i",
        Less,
        Less,
    );
}

#[test]
fn test_log_base_gaussian_rational_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::log_base_gaussian_rational_prec_ref(&x, base, prec_re, prec_im),
            ComplexFloat::log_base_gaussian_rational_prec(x, base, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "-0.12#1-0.50#1i", Greater, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "-0.12#1-0.69270366085867750964253567991363#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "-0.17117251776868677669574326672142#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        "-0.17117262#20-0.69270366085867752#53i",
        Less,
        Less,
    );
    test("0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("1", 3, 10, 5, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, "2.88#5i", Equal, Greater);
    test("i", 3, 10, 5, "1.44#5i", Equal, Greater);
    test("-1+i", 3, 10, 5, "0.31543#10+2.12#5i", Less, Less);
    test("-1-i", 3, 10, 5, "0.31543#10-2.12#5i", Less, Greater);
    test("-2", 3, 10, 5, "0.63086#10+2.88#5i", Less, Greater);
    test("2", 3, 10, 5, "0.63086#10", Less, Equal);
    test("3/5+4i/5", 3, 10, 5, "0.844#5i", Equal, Less);
    test("-2/5+4i/5", 3, 10, 5, "-0.10156#10+1.88#5i", Less, Greater);
    test("-8/5-4i/5", 3, 10, 5, "0.52930#10-2.50#5i", Less, Less);
    test("1/3", 3, 10, 5, "-1.0000#10", Equal, Equal);
    test("-1/3", 3, 10, 5, "-1.0000#10+2.88#5i", Equal, Greater);
    test("-4/3", 3, 10, 5, "0.26172#10+2.88#5i", Less, Greater);
    test("22/7-i/3", 3, 10, 5, "1.0469#10-0.0977#5i", Less, Less);
    test(
        "i/10000000000",
        3,
        10,
        5,
        "-20.969#10+1.44#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        "4.5528e-21#10+9.09e-11#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        "-63.062#10-1.44#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        "2.8320e-61#10+7.15e-31#5i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        "-63.062#10+2.88#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        "62.875#10-3.08e-31#5i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        "62.875#10+2.88#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        "1.2751e-9#10+0.844#5i",
        Greater,
        Less,
    );
    test("1/3", 3, 10, 5, "-1.0000#10", Equal, Equal);
    test("9i", 3, 10, 5, "2.0000#10+1.44#5i", Equal, Greater);
    test("-1/27", 3, 10, 5, "-3.0000#10+2.88#5i", Equal, Greater);
    test("3/5-4i/7", 2, 10, 5, "-0.27148#10-1.12#5i", Less, Less);
    test("1/3", 2, 10, 5, "-1.5859#10", Less, Equal);
    test("0", 2, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 2, 10, 5, "1.0000#10+4.50#5i", Equal, Less);
    test("3/5-4i/7", 4, 10, 5, "-0.13574#10-0.562#5i", Less, Less);
    test("1/3", 4, 10, 5, "-0.79297#10", Less, Equal);
    test("0", 4, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 4, 10, 5, "0.50000#10+2.25#5i", Equal, Less);
    test(
        "3/5-4i/7",
        5,
        10,
        5,
        "-0.11682#10-0.469#5i",
        Greater,
        Greater,
    );
    test("1/3", 5, 10, 5, "-0.68262#10", Less, Equal);
    test("0", 5, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 5, 10, 5, "0.43066#10+1.94#5i", Less, Less);
    test(
        "3/5-4i/7",
        10,
        10,
        5,
        "-0.081665#10-0.328#5i",
        Greater,
        Greater,
    );
    test("1/3", 10, 10, 5, "-0.47705#10", Greater, Equal);
    test("0", 10, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 10, 10, 5, "0.30127#10+1.38#5i", Greater, Greater);
    test(
        "3/5-4i/7",
        25,
        10,
        5,
        "-0.058411#10-0.234#5i",
        Greater,
        Greater,
    );
    test("1/3", 25, 10, 5, "-0.34131#10", Less, Equal);
    test("0", 25, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 25, 10, 5, "0.21533#10+0.969#5i", Less, Less);
    test(
        "3/5-4i/7",
        1000,
        10,
        5,
        "-0.027222#10-0.109#5i",
        Greater,
        Greater,
    );
    test("1/3", 1000, 10, 5, "-0.15894#10", Greater, Equal);
    test("0", 1000, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 1000, 10, 5, "0.10034#10+0.453#5i", Less, Less);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        5,
        "-0.0042419#10-0.0176#5i",
        Less,
        Less,
    );
    test(
        "1/3",
        18446744073709551615,
        10,
        5,
        "-0.024780#10",
        Less,
        Equal,
    );
    test("0", 18446744073709551615, 10, 5, "-Infinity", Equal, Equal);
    test(
        "-2",
        18446744073709551615,
        10,
        5,
        "0.015625#10+0.0703#5i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::log_base_gaussian_rational_prec_round(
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
fn log_base_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::log_base_gaussian_rational_prec_round_ref(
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
fn log_base_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::log_base_gaussian_rational_prec_round(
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
fn log_base_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::log_base_gaussian_rational_prec_round_ref(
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
fn log_base_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::log_base_gaussian_rational_prec_round(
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
fn log_base_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::log_base_gaussian_rational_prec_round_ref(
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
fn log_base_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::log_base_gaussian_rational_prec_round(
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
fn log_base_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::log_base_gaussian_rational_prec_round_ref(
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
fn log_base_gaussian_rational_prec_fail_1() {
    ComplexFloat::log_base_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::log_base_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_fail_2() {
    ComplexFloat::log_base_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::log_base_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_round_fail_5() {
    ComplexFloat::log_base_gaussian_rational_prec_round(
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
fn log_base_gaussian_rational_prec_round_ref_fail_5() {
    ComplexFloat::log_base_gaussian_rational_prec_round_ref(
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
fn log_base_gaussian_rational_prec_fail_3() {
    ComplexFloat::log_base_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_ref_fail_3() {
    ComplexFloat::log_base_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_round_fail_6() {
    ComplexFloat::log_base_gaussian_rational_prec_round(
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
fn log_base_gaussian_rational_prec_round_ref_fail_6() {
    ComplexFloat::log_base_gaussian_rational_prec_round_ref(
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
fn log_base_gaussian_rational_prec_fail_4() {
    ComplexFloat::log_base_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        1,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_prec_ref_fail_4() {
    ComplexFloat::log_base_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        1,
        10,
        10,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_prec_round_ref(
        &x, base, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::log_base_gaussian_rational_prec_round(
        x.clone(),
        base,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::log_base_gaussian_rational_prec_round(
            (&x).conjugate(),
            base,
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_power_of_2`, if the base is a power of 2
    if base.is_power_of_2() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
                &x,
                i64::from(base.trailing_zeros()),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the function of a `ComplexFloat`, if x can be converted to one
    if let Ok(y) = ComplexFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_prec_round(base, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_gaussian_rational_prec_round_ref(
            &x, base, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_gaussian_rational_prec_round_properties() {
    gaussian_rational_base_part_precs_and_rms_gen_var_1()
        .test_properties(log_base_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, u64, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::log_base_gaussian_rational_prec_ref(&x, base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_gaussian_rational_prec(x.clone(), base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::log_base_gaussian_rational_prec_round_ref(
        &x, base, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_gaussian_rational_prec_properties() {
    gaussian_rational_base_part_precs_gen().test_properties(log_base_gaussian_rational_prec_helper);
}

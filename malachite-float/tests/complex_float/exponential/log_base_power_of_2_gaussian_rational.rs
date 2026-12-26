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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pow_part_precs_and_rms_gen_var_1, gaussian_rational_pow_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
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
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
                &x, pow, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
                x, pow, prec_re, prec_im, rm_re, rm_im,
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
        "-0.12#1-0.25#1i",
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
        "-0.062#1-0.50#1i",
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
        "-0.062#1-0.50#1i",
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
        "-0.12#1-0.25#1i",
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
        "-0.062#1-0.25#1i",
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
        "-0.12#1-0.36596977552442305977355904622857#100i",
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
        "-0.062#1-0.36596977552442305977355904622897#100i",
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
        "-0.062#1-0.36596977552442305977355904622897#100i",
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
        "-0.12#1-0.36596977552442305977355904622857#100i",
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
        "-0.062#1-0.36596977552442305977355904622897#100i",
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
        "-0.090434007272464778197505140697804#100-0.25#1i",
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
        "-0.090434007272464778197505140697705#100-0.50#1i",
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
        "-0.090434007272464778197505140697705#100-0.50#1i",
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
        "-0.090434007272464778197505140697804#100-0.25#1i",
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
        "-0.090434007272464778197505140697705#100-0.25#1i",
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
        "-0.090434074#20-0.36596977552442306#53i",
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
        "-0.090433955#20-0.36596977552442311#53i",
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
        "-0.090433955#20-0.36596977552442311#53i",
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
        "-0.090434074#20-0.36596977552442306#53i",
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
        "-0.090433955#20-0.36596977552442306#53i",
        Greater,
        Greater,
    );
    test("0", 3, 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("0", 3, 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("1", 3, 10, 5, Down, Up, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Up, Down, "0.0", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, Down, Up, "1.56#5i", Equal, Greater);
    test("-1", 3, 10, 5, Up, Down, "1.50#5i", Equal, Less);
    test("-1", 3, 10, 5, Nearest, Nearest, "1.50#5i", Equal, Less);
    test("i", 3, 10, 5, Down, Up, "0.781#5i", Equal, Greater);
    test("i", 3, 10, 5, Up, Down, "0.750#5i", Equal, Less);
    test("i", 3, 10, 5, Nearest, Nearest, "0.750#5i", Equal, Less);
    test(
        "-1+i",
        3,
        10,
        5,
        Down,
        Up,
        "0.16650#10+1.19#5i",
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
        "0.16675#10+1.12#5i",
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
        "0.16675#10+1.12#5i",
        Greater,
        Less,
    );
    test("-1-i", 3, 10, 5, Down, Up, "0.16650#10-1.19#5i", Less, Less);
    test(
        "-1-i",
        3,
        10,
        5,
        Up,
        Down,
        "0.16675#10-1.12#5i",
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
        "0.16675#10-1.12#5i",
        Greater,
        Greater,
    );
    test(
        "-2",
        3,
        10,
        5,
        Down,
        Up,
        "0.33301#10+1.56#5i",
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
        "0.33350#10+1.50#5i",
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
        "0.33350#10+1.50#5i",
        Greater,
        Less,
    );
    test("2", 3, 10, 5, Down, Up, "0.33301#10", Less, Equal);
    test("2", 3, 10, 5, Up, Down, "0.33350#10", Greater, Equal);
    test(
        "2",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.33350#10",
        Greater,
        Equal,
    );
    test("3/5+4i/5", 3, 10, 5, Down, Up, "0.453#5i", Equal, Greater);
    test("3/5+4i/5", 3, 10, 5, Up, Down, "0.438#5i", Equal, Less);
    test(
        "3/5+4i/5", 3, 10, 5, Nearest, Nearest, "0.453#5i", Equal, Greater,
    );
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        Down,
        Up,
        "-0.053650#10+1.00#5i",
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
        "-0.053711#10+0.969#5i",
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
        "-0.053650#10+0.969#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        3,
        10,
        5,
        Down,
        Up,
        "0.27930#10-1.31#5i",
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
        "0.27979#10-1.25#5i",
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
        "0.27979#10-1.31#5i",
        Greater,
        Less,
    );
    test("1/3", 3, 10, 5, Down, Up, "-0.52832#10", Greater, Equal);
    test("1/3", 3, 10, 5, Up, Down, "-0.52930#10", Less, Equal);
    test(
        "1/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.52832#10",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Down,
        Up,
        "-0.52832#10+1.56#5i",
        Greater,
        Greater,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Up,
        Down,
        "-0.52930#10+1.50#5i",
        Less,
        Less,
    );
    test(
        "-1/3",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.52832#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "-4/3",
        3,
        10,
        5,
        Down,
        Up,
        "0.13818#10+1.56#5i",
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
        "0.13843#10+1.50#5i",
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
        "0.13843#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        3,
        10,
        5,
        Down,
        Up,
        "0.55273#10-0.0527#5i",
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
        "0.55371#10-0.0508#5i",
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
        "0.55371#10-0.0508#5i",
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
        "-11.062#10+0.781#5i",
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
        "-11.078#10+0.750#5i",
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
        "-11.078#10+0.750#5i",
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
        "2.4021e-21#10+4.91e-11#5i",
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
        "2.4054e-21#10+4.73e-11#5i",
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
        "2.4054e-21#10+4.73e-11#5i",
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
        "-33.312#10-0.781#5i",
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
        "-33.375#10-0.750#5i",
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
        "-33.312#10-0.750#5i",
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
        "1.4950e-61#10+3.82e-31#5i",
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
        "1.4965e-61#10+3.70e-31#5i",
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
        "1.4965e-61#10+3.82e-31#5i",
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
        "-33.312#10+1.56#5i",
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
        "-33.375#10+1.50#5i",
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
        "-33.312#10+1.50#5i",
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
        "33.188#10-1.66e-31#5i",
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
        "33.250#10-1.60e-31#5i",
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
        "33.250#10-1.60e-31#5i",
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
        "33.188#10+1.56#5i",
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
        "33.250#10+1.50#5i",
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
        "33.250#10+1.50#5i",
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
        "6.7303e-10#10+0.453#5i",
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
        "6.7394e-10#10+0.438#5i",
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
        "6.7303e-10#10+0.453#5i",
        Less,
        Greater,
    );
    test(
        "1+i",
        3,
        10,
        5,
        Down,
        Up,
        "0.16650#10+0.391#5i",
        Less,
        Greater,
    );
    test(
        "1+i",
        3,
        10,
        5,
        Up,
        Down,
        "0.16675#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "1+i",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "0.16675#10+0.375#5i",
        Greater,
        Less,
    );
    test("1/4", 3, 10, 5, Down, Up, "-0.66602#10", Greater, Equal);
    test("1/4", 3, 10, 5, Up, Down, "-0.66699#10", Less, Equal);
    test(
        "1/4",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.66699#10",
        Less,
        Equal,
    );
    test(
        "-1/8+i/8",
        3,
        10,
        5,
        Down,
        Up,
        "-0.83301#10+1.19#5i",
        Greater,
        Greater,
    );
    test(
        "-1/8+i/8",
        3,
        10,
        5,
        Up,
        Down,
        "-0.83398#10+1.12#5i",
        Less,
        Less,
    );
    test(
        "-1/8+i/8",
        3,
        10,
        5,
        Nearest,
        Nearest,
        "-0.83301#10+1.12#5i",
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
        "-0.27148#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "1+i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+1.12#5i",
        Equal,
        Less,
    );
    test("0", 1, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        1,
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
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.13574#10-0.562#5i",
        Less,
        Less,
    );
    test(
        "1+i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10+0.562#5i",
        Equal,
        Less,
    );
    test("0", 2, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-2",
        2,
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
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.27148#10+1.06#5i",
        Greater,
        Less,
    );
    test(
        "1+i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-1.19#5i",
        Equal,
        Less,
    );
    test("0", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-2",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-4.75#5i",
        Equal,
        Less,
    );
    test(
        "3/5-4i/7",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.090454#10+0.359#5i",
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
        "-0.16675#10-0.391#5i",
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
        "-0.33350#10-1.56#5i",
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
        "-0.0042419#10-0.0176#5i",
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
        "0.0078125#10+0.0176#5i",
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
        "0.015625#10+0.0703#5i",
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
        "2.9434e-20#10+1.15e-19#5i",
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
        "-5.4210e-20#10-1.29e-19#5i",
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
        "-1.0842e-19#10-5.15e-19#5i",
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
        "-2.9434e-20#10-1.22e-19#5i",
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
        "5.4210e-20#10+1.22e-19#5i",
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
        "1.0842e-19#10+4.88e-19#5i",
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
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec_ref(&x, pow, prec_re, prec_im),
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec(x, pow, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "-0.062#1-0.25#1i", Greater, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "-0.062#1-0.36596977552442305977355904622897#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "-0.090434007272464778197505140697705#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        20,
        53,
        "-0.090433955#20-0.36596977552442306#53i",
        Greater,
        Greater,
    );
    test("0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("1", 3, 10, 5, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, "1.50#5i", Equal, Less);
    test("i", 3, 10, 5, "0.750#5i", Equal, Less);
    test("-1+i", 3, 10, 5, "0.16675#10+1.12#5i", Greater, Less);
    test("-1-i", 3, 10, 5, "0.16675#10-1.12#5i", Greater, Greater);
    test("-2", 3, 10, 5, "0.33350#10+1.50#5i", Greater, Less);
    test("2", 3, 10, 5, "0.33350#10", Greater, Equal);
    test("3/5+4i/5", 3, 10, 5, "0.453#5i", Equal, Greater);
    test(
        "-2/5+4i/5",
        3,
        10,
        5,
        "-0.053650#10+0.969#5i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 3, 10, 5, "0.27979#10-1.31#5i", Greater, Less);
    test("1/3", 3, 10, 5, "-0.52832#10", Greater, Equal);
    test("-1/3", 3, 10, 5, "-0.52832#10+1.50#5i", Greater, Less);
    test("-4/3", 3, 10, 5, "0.13843#10+1.50#5i", Greater, Less);
    test(
        "22/7-i/3",
        3,
        10,
        5,
        "0.55371#10-0.0508#5i",
        Greater,
        Greater,
    );
    test("i/10000000000", 3, 10, 5, "-11.078#10+0.750#5i", Less, Less);
    test(
        "1+i/10000000000",
        3,
        10,
        5,
        "2.4054e-21#10+4.73e-11#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        3,
        10,
        5,
        "-33.312#10-0.750#5i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        3,
        10,
        5,
        "1.4965e-61#10+3.82e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        3,
        10,
        5,
        "-33.312#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        3,
        10,
        5,
        "33.250#10-1.60e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        3,
        10,
        5,
        "33.250#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        3,
        10,
        5,
        "6.7303e-10#10+0.453#5i",
        Less,
        Greater,
    );
    test("1+i", 3, 10, 5, "0.16675#10+0.375#5i", Greater, Less);
    test("1/4", 3, 10, 5, "-0.66699#10", Less, Equal);
    test("-1/8+i/8", 3, 10, 5, "-0.83301#10+1.12#5i", Greater, Less);
    test("3/5-4i/7", 1, 10, 5, "-0.27148#10-1.12#5i", Less, Less);
    test("1+i", 1, 10, 5, "0.50000#10+1.12#5i", Equal, Less);
    test("0", 1, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 1, 10, 5, "1.0000#10+4.50#5i", Equal, Less);
    test("3/5-4i/7", 2, 10, 5, "-0.13574#10-0.562#5i", Less, Less);
    test("1+i", 2, 10, 5, "0.25000#10+0.562#5i", Equal, Less);
    test("0", 2, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 2, 10, 5, "0.50000#10+2.25#5i", Equal, Less);
    test(
        "3/5-4i/7",
        -1,
        10,
        5,
        "0.27148#10+1.12#5i",
        Greater,
        Greater,
    );
    test("1+i", -1, 10, 5, "-0.50000#10-1.12#5i", Equal, Greater);
    test("0", -1, 10, 5, "Infinity", Equal, Equal);
    test("-2", -1, 10, 5, "-1.0000#10-4.50#5i", Equal, Greater);
    test("3/5-4i/7", -3, 10, 5, "0.090454#10+0.359#5i", Greater, Less);
    test("1+i", -3, 10, 5, "-0.16675#10-0.375#5i", Less, Greater);
    test("0", -3, 10, 5, "Infinity", Equal, Equal);
    test("-2", -3, 10, 5, "-0.33350#10-1.50#5i", Less, Greater);
    test("3/5-4i/7", 64, 10, 5, "-0.0042419#10-0.0176#5i", Less, Less);
    test("1+i", 64, 10, 5, "0.0078125#10+0.0176#5i", Equal, Less);
    test("0", 64, 10, 5, "-Infinity", Equal, Equal);
    test("-2", 64, 10, 5, "0.015625#10+0.0703#5i", Equal, Less);
    test(
        "3/5-4i/7",
        -9223372036854775808,
        10,
        5,
        "2.9434e-20#10+1.22e-19#5i",
        Greater,
        Greater,
    );
    test(
        "1+i",
        -9223372036854775808,
        10,
        5,
        "-5.4210e-20#10-1.22e-19#5i",
        Equal,
        Greater,
    );
    test("0", -9223372036854775808, 10, 5, "Infinity", Equal, Equal);
    test(
        "-2",
        -9223372036854775808,
        10,
        5,
        "-1.0842e-19#10-4.88e-19#5i",
        Equal,
        Greater,
    );
    test(
        "3/5-4i/7",
        9223372036854775807,
        10,
        5,
        "-2.9434e-20#10-1.22e-19#5i",
        Less,
        Less,
    );
    test(
        "1+i",
        9223372036854775807,
        10,
        5,
        "5.4210e-20#10+1.22e-19#5i",
        Less,
        Less,
    );
    test("0", 9223372036854775807, 10, 5, "-Infinity", Equal, Equal);
    test(
        "-2",
        9223372036854775807,
        10,
        5,
        "1.0842e-19#10+4.88e-19#5i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_fail_2() {
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        3,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_round_fail_5() {
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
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
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_power_of_2_gaussian_rational_prec_ref_fail_3() {
    ComplexFloat::log_base_power_of_2_gaussian_rational_prec_ref(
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
    let (z, o_re, o_im) = ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
        &x, pow, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
            x.clone(),
            pow,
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
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round(
                (&x).conjugate(),
                pow,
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
    // - the logarithm to the base 1/b is the negative of the logarithm to the base b
    if pow != i64::MIN && !z.real.is_nan() && !z.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
                &x, -pow, prec_re, prec_im, -rm_re, -rm_im,
            );
        assert_eq!(-z_alt, z);
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt.reverse(), o_im);
    }
    // - agrees with the function of a `ComplexFloat`, if x can be converted to one
    if let Ok(y) = ComplexFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_power_of_2_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
            &x, pow, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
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
    let (z, o_re, o_im) =
        ComplexFloat::log_base_power_of_2_gaussian_rational_prec_ref(&x, pow, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_power_of_2_gaussian_rational_prec(x.clone(), pow, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
            &x, pow, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_power_of_2_gaussian_rational_prec_properties() {
    gaussian_rational_pow_part_precs_gen()
        .test_properties(log_base_power_of_2_gaussian_rational_prec_helper);
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::exponential::traits::{
    LogBasePowerOf2Of1PlusX, LogBasePowerOf2Of1PlusXAssign,
};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_pow_pair_gen, complex_float_pow_part_precs_and_rms_gen_var_2,
    complex_float_pow_part_precs_gen, complex_float_pow_rms_gen_var_2,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_log_base_power_of_2_1_plus_x_prec_round() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt
            .log_base_power_of_2_1_plus_x_prec_round_assign(pow, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, rm_re, rm_im),
            x.log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Down,
        Up,
        "0.50#1-1.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Up,
        Down,
        "1.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-0.53609238950805165799547821889195#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-0.53609238950805165799547821889273#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Down,
        Up,
        "0.50#1-0.53609238950805165799547821889273#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Up,
        Down,
        "1.0#1-0.53609238950805165799547821889195#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1-0.53609238950805165799547821889195#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "0.53273725119762921514327613129729#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "0.53273725119762921514327613129808#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Down,
        Up,
        "0.53273725119762921514327613129729#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Up,
        Down,
        "0.53273725119762921514327613129808#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "0.53273725119762921514327613129808#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "0.53273678#20-0.53609238950805160#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Ceiling,
        Floor,
        "0.53273773#20-0.53609238950805171#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Down,
        Up,
        "0.53273678#20-0.53609238950805171#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Up,
        Down,
        "0.53273773#20-0.53609238950805160#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "0.53273678#20-0.53609238950805160#53i",
        Less,
        Greater,
    );
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.750#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", 3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.375#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.56#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.19#5i",
        Equal,
        Less,
    );
    test("0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10",
        Greater,
        Equal,
    );
    test(
        "1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 3, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675#10-0.391#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.750#5i",
        Equal,
        Less,
    );
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.781#5i",
        Equal,
        Less,
    );
    test("-2.0", 3, 10, 5, Nearest, Floor, "1.50#5i", Equal, Less);
    test(
        "-2.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-1.56#5i",
        Equal,
        Less,
    );
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10-1.56#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675#10+1.12#5i",
        Greater,
        Less,
    );
    test("2.0", 3, 10, 5, Nearest, Floor, "0.52832#10", Less, Equal);
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.22021#10-0.156#5i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "33.250#10-4.93e-31#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "4.7994e-31#10-4.93e-31#5i",
        Less,
        Less,
    );
    test("-0.5", 3, 10, 5, Nearest, Floor, "-0.33350#10", Less, Equal);
    test(
        "3.0+4.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.83301#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.28711#10+0.219#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.0030327#10+0.438#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.16675#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+8.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.750#5i",
        Equal,
        Less,
    );
    test("31.0", 3, 10, 5, Nearest, Floor, "1.6660#10", Less, Equal);
    test(
        "1.0-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.391#5i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.5977#10-1.62#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+1.12#5i",
        Equal,
        Less,
    );
    test("4.0", 1, 10, 5, Nearest, Floor, "2.3203#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.79883#10-0.812#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10+0.562#5i",
        Equal,
        Less,
    );
    test("4.0", 2, 10, 5, Nearest, Floor, "1.1602#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5977#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "0.0+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-1.19#5i",
        Equal,
        Less,
    );
    test(
        "4.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-2.3203#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "Infinity",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("0.0", -1, 10, 5, Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", -1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-1.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.53320#10+0.531#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.16675#10-0.391#5i",
        Less,
        Less,
    );
    test(
        "4.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.77441#10-0.0i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        64,
        10,
        5,
        Nearest,
        Floor,
        "0.024963#10-0.0254#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        64,
        10,
        5,
        Nearest,
        Floor,
        "0.0078125#10+0.0176#5i",
        Equal,
        Less,
    );
    test("4.0", 64, 10, 5, Nearest, Floor, "0.036255#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "-1.7322e-19#10+1.69e-19#5i",
        Greater,
        Less,
    );
    test(
        "0.0+1.0i",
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
        "4.0",
        -9223372036854775808,
        10,
        5,
        Nearest,
        Floor,
        "-2.5157e-19#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "1.7322e-19#10-1.76e-19#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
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
        "4.0",
        9223372036854775807,
        10,
        5,
        Nearest,
        Floor,
        "2.5157e-19#10",
        Less,
        Equal,
    );
    test("0.0", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 3, 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 3, 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("63.0", 3, 2, 1, Exact, Exact, "2.0#2", Equal, Equal);
}

#[test]
fn test_log_base_power_of_2_1_plus_x_prec() {
    let test = |s,
                pow: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im),
            x.log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        "0.50#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        "0.50#1-0.53609238950805165799547821889195#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        "0.53273725119762921514327613129808#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        "0.53273678#20-0.53609238950805160#53i",
        Less,
        Greater,
    );
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 3, 10, 5, "Infinity+0.750#5i", Equal, Less);
    test("NaN-Infinity*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        "Infinity+0.375#5i",
        Equal,
        Less,
    );
    test("Infinity+NaN*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "Infinity+1.50#5i", Equal, Less);
    test(
        "-Infinity-0.0i",
        3,
        10,
        5,
        "Infinity-1.50#5i",
        Equal,
        Greater,
    );
    test("-Infinity+1.0i", 3, 10, 5, "Infinity+1.50#5i", Equal, Less);
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        "Infinity-1.12#5i",
        Equal,
        Greater,
    );
    test("0.0", 3, 10, 5, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 3, 10, 5, "0.33350#10", Greater, Equal);
    test("1.0-0.0i", 3, 10, 5, "0.33350#10-0.0i", Greater, Equal);
    test("-1.0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 3, 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", 3, 10, 5, "0.16675#10+0.375#5i", Greater, Less);
    test("-1.0i", 3, 10, 5, "0.16675#10-0.375#5i", Greater, Greater);
    test("-1.0+1.0i", 3, 10, 5, "0.750#5i", Equal, Less);
    test("-1.0-1.0i", 3, 10, 5, "-0.750#5i", Equal, Greater);
    test("-2.0", 3, 10, 5, "1.50#5i", Equal, Less);
    test("-2.0-0.0i", 3, 10, 5, "-1.50#5i", Equal, Greater);
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        "0.33350#10-1.50#5i",
        Greater,
        Greater,
    );
    test("-2.0+1.0i", 3, 10, 5, "0.16675#10+1.12#5i", Greater, Less);
    test("2.0", 3, 10, 5, "0.52832#10", Less, Equal);
    test("0.5-0.5i", 3, 10, 5, "0.22021#10-0.156#5i", Less, Less);
    test(
        "1.0e30-1.0i",
        3,
        10,
        5,
        "33.250#10-4.93e-31#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        "4.7994e-31#10-4.68e-31#5i",
        Less,
        Greater,
    );
    test("-0.5", 3, 10, 5, "-0.33350#10", Less, Equal);
    test("3.0+4.0i", 3, 10, 5, "0.83301#10+0.375#5i", Less, Less);
    test("0.6+0.8i", 3, 10, 5, "0.28711#10+0.227#5i", Less, Greater);
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        "0.0030327#10+0.453#5i",
        Less,
        Greater,
    );
    test("0.0+1.0i", 3, 10, 5, "0.16675#10+0.375#5i", Greater, Less);
    test("-1.0+8.0i", 3, 10, 5, "1.0000#10+0.750#5i", Equal, Less);
    test("31.0", 3, 10, 5, "1.6660#10", Less, Equal);
    test("1.0-2.0i", 3, 10, 5, "0.50000#10-0.375#5i", Equal, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        10,
        5,
        "1.5977#10-1.62#5i",
        Less,
        Less,
    );
    test("0.0+1.0i", 1, 10, 5, "0.50000#10+1.12#5i", Equal, Less);
    test("4.0", 1, 10, 5, "2.3203#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        "0.79883#10-0.812#5i",
        Less,
        Less,
    );
    test("0.0+1.0i", 2, 10, 5, "0.25000#10+0.562#5i", Equal, Less);
    test("4.0", 2, 10, 5, "1.1602#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -1,
        10,
        5,
        "-1.5977#10+1.62#5i",
        Greater,
        Greater,
    );
    test("0.0+1.0i", -1, 10, 5, "-0.50000#10-1.12#5i", Equal, Greater);
    test("4.0", -1, 10, 5, "-2.3203#10-0.0i", Greater, Equal);
    test("Infinity", -1, 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("0.0", -1, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", -1, 10, 5, "0.0", Equal, Equal);
    test("-1.0", -1, 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        -3,
        10,
        5,
        "-0.53320#10+0.531#5i",
        Less,
        Less,
    );
    test("0.0+1.0i", -3, 10, 5, "-0.16675#10-0.375#5i", Less, Greater);
    test("4.0", -3, 10, 5, "-0.77441#10-0.0i", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        64,
        10,
        5,
        "0.024963#10-0.0254#5i",
        Less,
        Less,
    );
    test("0.0+1.0i", 64, 10, 5, "0.0078125#10+0.0176#5i", Equal, Less);
    test("4.0", 64, 10, 5, "0.036255#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        -9223372036854775808,
        10,
        5,
        "-1.7322e-19#10+1.76e-19#5i",
        Greater,
        Greater,
    );
    test(
        "0.0+1.0i",
        -9223372036854775808,
        10,
        5,
        "-5.4210e-20#10-1.22e-19#5i",
        Equal,
        Greater,
    );
    test(
        "4.0",
        -9223372036854775808,
        10,
        5,
        "-2.5157e-19#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        9223372036854775807,
        10,
        5,
        "1.7322e-19#10-1.76e-19#5i",
        Less,
        Less,
    );
    test(
        "0.0+1.0i",
        9223372036854775807,
        10,
        5,
        "5.4210e-20#10+1.22e-19#5i",
        Less,
        Less,
    );
    test(
        "4.0",
        9223372036854775807,
        10,
        5,
        "2.5157e-19#10",
        Less,
        Equal,
    );
}

#[test]
fn test_log_base_power_of_2_1_plus_x_round() {
    let test = |s, pow: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_power_of_2_1_plus_x_round_assign(pow, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_power_of_2_1_plus_x_round_ref(pow, rm_re, rm_im),
            x.log_base_power_of_2_1_plus_x_round(pow, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        Floor,
        Ceiling,
        "0.5327372476#27-0.5360923856#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Ceiling,
        Floor,
        "0.5327372551#27-0.5360923931#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Down,
        Up,
        "0.5327372476#27-0.5360923931#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Up,
        Down,
        "0.5327372551#27-0.5360923856#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Nearest,
        Nearest,
        "0.5327372476#27-0.5360923931#27i",
        Less,
        Less,
    );
    test("NaN", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+0.50#1i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 3, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        3,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+0.25#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        3,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        3,
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        3,
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Less,
    );
    test("0.0", 3, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", 3, Nearest, Floor, "0.25#1", Less, Equal);
    test("1.0-0.0i", 3, Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test("-1.0", 3, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        3,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("1.0i", 3, Nearest, Floor, "0.12#1+0.25#1i", Less, Less);
    test("-1.0i", 3, Nearest, Floor, "0.12#1-0.50#1i", Less, Less);
    test("-1.0+1.0i", 3, Nearest, Floor, "0.50#1i", Equal, Less);
    test("-1.0-1.0i", 3, Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-2.0", 3, Nearest, Floor, "1.0#1i", Equal, Less);
    test("-2.0-0.0i", 3, Nearest, Floor, "-2.0#1i", Equal, Less);
    test(
        "-3.0-0.0i",
        3,
        Nearest,
        Floor,
        "0.38#2-2.0#2i",
        Greater,
        Less,
    );
    test("-2.0+1.0i", 3, Nearest, Floor, "0.12#1+1.0#1i", Less, Less);
    test("2.0", 3, Nearest, Floor, "0.50#1", Less, Equal);
    test(
        "0.5-0.5i",
        3,
        Nearest,
        Floor,
        "0.25#1-0.25#1i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        3,
        Nearest,
        Floor,
        "33.00#7-4.869e-31#7i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        Nearest,
        Floor,
        "4.807e-31#7-4.807e-31#7i",
        Greater,
        Less,
    );
    test("-0.5", 3, Nearest, Floor, "-0.25#1", Greater, Equal);
    test("3.0+4.0i", 3, Nearest, Floor, "0.75#2+0.38#2i", Less, Less);
    test(
        "0.6+0.8i",
        3,
        Nearest,
        Floor,
        "0.281#4+0.219#4i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        Nearest,
        Floor,
        "0.00293#4+0.438#4i",
        Less,
        Less,
    );
    test("0.0+1.0i", 3, Nearest, Floor, "0.12#1+0.25#1i", Less, Less);
    test("-1.0+8.0i", 3, Nearest, Floor, "1.0#1+0.50#1i", Equal, Less);
    test("31.0", 3, Nearest, Floor, "1.69#5", Greater, Equal);
    test("1.0-2.0i", 3, Nearest, Floor, "0.50#1-0.50#1i", Equal, Less);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_assign(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round(3, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round_ref(3, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round_assign(3, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round(3, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round_ref(3, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round_assign(3, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_fail_5() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_ref_fail_5() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_ref(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_round_assign_fail_5() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_round_assign(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_ref(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_prec_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_prec_assign(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round(0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round_ref(0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_power_of_2_1_plus_x_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_power_of_2_1_plus_x_round_assign(0, Floor, Floor);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_1_plus_x_prec_round_helper(
    (x, pow, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_power_of_2_1_plus_x_prec_round_assign(pow, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, -rm_im);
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
            x.log_base_power_of_2_1_plus_x_prec_round_ref(-pow, prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(-z_alt, z);
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt.reverse(), o_im);
    }
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        if x.imaginary != 0u32 || q.real() >= -1i32 {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexFloat::log_base_power_of_2_1_plus_x_gaussian_rational_prec_round(
                    q, pow, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with `ComplexBigExponentFloat`
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .log_base_power_of_2_1_plus_x_prec_round(pow, prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn log_base_power_of_2_1_plus_x_prec_round_properties() {
    complex_float_pow_part_precs_and_rms_gen_var_2()
        .test_properties(log_base_power_of_2_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_1_plus_x_prec_helper(
    (x, pow, prec_re, prec_im): (ComplexFloat, i64, u64, u64),
) {
    let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_ref(pow, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_power_of_2_1_plus_x_prec_assign(pow, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_power_of_2_1_plus_x_prec(pow, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_power_of_2_1_plus_x_prec_properties() {
    complex_float_pow_part_precs_gen().test_properties(log_base_power_of_2_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_power_of_2_1_plus_x_round_helper(
    (x, pow, rm_re, rm_im): (ComplexFloat, i64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_round_ref(pow, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_power_of_2_1_plus_x_round(pow, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_power_of_2_1_plus_x_round_assign(pow, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(pow, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_power_of_2_1_plus_x_round(pow, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_power_of_2_1_plus_x_round_properties() {
    complex_float_pow_rms_gen_var_2().test_properties(log_base_power_of_2_1_plus_x_round_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_power_of_2_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_power_of_2_1_plus_x_prec_round(3, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "3f.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0+1.ec8E-100000002i",
        Less,
        Greater,
    );
    test(
        "3f.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.2+1.ec0E-100000002i",
        Greater,
        Less,
    );
    test(
        "3f.0+1.0E-100000000i",
        Down,
        Up,
        "2.0+1.ec8E-100000002i",
        Less,
        Greater,
    );
    test(
        "3f.0+1.0E-100000000i",
        Up,
        Down,
        "2.2+1.ec0E-100000002i",
        Greater,
        Less,
    );
    test(
        "3f.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0+1.ec8E-100000002i",
        Less,
        Greater,
    );
    test(
        "-41.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0-1.828i",
        Less,
        Greater,
    );
    test(
        "-41.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "2.2-1.830i",
        Greater,
        Less,
    );
    test("-41.0-1.0E-100000000i", Down, Up, "2.0-1.830i", Less, Less);
    test(
        "-41.0-1.0E-100000000i",
        Up,
        Down,
        "2.2-1.828i",
        Greater,
        Greater,
    );
    test(
        "-41.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0-1.830i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.8E-100000001+7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "7.cE-100000001+7.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "7.8E-100000001+7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "7.cE-100000001+7.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "7.cE-100000001+7.b2E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "3.cE-200000001+7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "3.eE-200000001+7.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "3.cE-200000001+7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "3.eE-200000001+7.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "3.eE-200000001+7.b2E-100000001i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+7.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Down,
        Up,
        "7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0E-268435456+7.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "7.b2E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.54+3.d9E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.58+3.d8E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.54+3.d9E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.58+3.d8E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.54+3.d9E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "-8.0E+6+0.c18i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "-7.cE+6+0.c14i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "-7.cE+6+0.c18i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "-8.0E+6+0.c14i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "-8.0E+6+0.c18i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "3.cE-200000001+1.830i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "3.eE-200000001+1.828i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Down,
        Up,
        "3.cE-200000001+1.830i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Up,
        Down,
        "3.eE-200000001+1.828i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "3.eE-200000001+1.830i",
        Greater,
        Greater,
    );
    test("-1.0+40.0i", Floor, Ceiling, "2.0+0.c18i", Equal, Greater);
    test("-1.0+40.0i", Ceiling, Floor, "2.0+0.c14i", Equal, Less);
    test("-1.0+40.0i", Down, Up, "2.0+0.c18i", Equal, Greater);
    test("-1.0+40.0i", Up, Down, "2.0+0.c14i", Equal, Less);
    test("-1.0+40.0i", Nearest, Nearest, "2.0+0.c18i", Equal, Greater);
    test("2.0+1.0i", Floor, Ceiling, "0.88+0.27ai", Less, Greater);
    test("2.0+1.0i", Ceiling, Floor, "0.90+0.279i", Greater, Less);
    test("2.0+1.0i", Down, Up, "0.88+0.27ai", Less, Greater);
    test("2.0+1.0i", Up, Down, "0.90+0.279i", Greater, Less);
    test(
        "2.0+1.0i",
        Nearest,
        Nearest,
        "0.90+0.27ai",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.60+0.392i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.64+0.391i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.60+0.392i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.64+0.391i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.64+0.391i", Greater, Less);
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.2a+0.60ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.2c+0.60ai",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "0.2a+0.60ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.2c+0.60ai",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.2a+0.60ci",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "0.2a-0.60ai",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "0.2c-0.60ci",
        Greater,
        Less,
    );
    test("-1.0E-100000000-1.0i", Down, Up, "0.2a-0.60ci", Less, Less);
    test(
        "-1.0E-100000000-1.0i",
        Up,
        Down,
        "0.2c-0.60ai",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "0.2a-0.60ci",
        Less,
        Less,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456i", Up, Down, "1.0E-268435456", Greater, Less);
    test("1.0E-268435456i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        Ceiling,
        "1.5E+7-0.60ai",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        Floor,
        "1.6E+7-0.60ci",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        Up,
        "1.5E+7-0.60ci",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Up,
        Down,
        "1.6E+7-0.60ai",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        Nearest,
        "1.5E+7-0.60ci",
        Less,
        Less,
    );
}

#[test]
fn test_log_base_power_of_2_1_plus_x() {
    let test = |s, pow: i64, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_power_of_2_1_plus_x_assign(pow);
        for z in
            [(&x).log_base_power_of_2_1_plus_x(pow), x.log_base_power_of_2_1_plus_x(pow), z_alt]
        {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        3,
        "0.5327372476#27-0.5360923931#27i",
    );
    test("NaN", 3, "NaN+NaN*i");
    test("NaN-0.0i", 3, "NaN+NaN*i");
    test("NaN+NaN*i", 3, "NaN+NaN*i");
    test("1.0+NaN*i", 3, "NaN+NaN*i");
    test("NaN+1.0i", 3, "NaN+NaN*i");
    test("1.0+Infinity*i", 3, "Infinity+1.0#1i");
    test("NaN-Infinity*i", 3, "Infinity+NaN*i");
    test("Infinity", 3, "Infinity");
    test("Infinity-0.0i", 3, "Infinity-0.0i");
    test("Infinity-2.0i", 3, "Infinity-0.0i");
    test("Infinity+Infinity*i", 3, "Infinity+0.50#1i");
    test("Infinity+NaN*i", 3, "Infinity+NaN*i");
    test("-Infinity", 3, "Infinity+2.0#1i");
    test("-Infinity-0.0i", 3, "Infinity-2.0#1i");
    test("-Infinity+1.0i", 3, "Infinity+2.0#1i");
    test("-Infinity-Infinity*i", 3, "Infinity-1.0#1i");
    test("0.0", 3, "0.0");
    test("-0.0", 3, "-0.0");
    test("-0.0i", 3, "-0.0i");
    test("-0.0-0.0i", 3, "-0.0-0.0i");
    test("1.0", 3, "0.25#1");
    test("1.0-0.0i", 3, "0.25#1-0.0i");
    test("-1.0", 3, "-Infinity");
    test("-1.0-0.0i", 3, "-Infinity-0.0i");
    test("1.0i", 3, "0.12#1+0.50#1i");
    test("-1.0i", 3, "0.12#1-0.50#1i");
    test("-1.0+1.0i", 3, "1.0#1i");
    test("-1.0-1.0i", 3, "-1.0#1i");
    test("-2.0", 3, "2.0#1i");
    test("-2.0-0.0i", 3, "-2.0#1i");
    test("-3.0-0.0i", 3, "0.38#2-1.5#2i");
    test("-2.0+1.0i", 3, "0.12#1+1.0#1i");
    test("2.0", 3, "0.50#1");
    test("0.5-0.5i", 3, "0.25#1-0.12#1i");
    test("1.0e30-1.0i", 3, "33.00#7-4.807e-31#7i");
    test("1.0e-30-1.0e-30i", 3, "4.807e-31#7-4.807e-31#7i");
    test("-0.5", 3, "-0.25#1");
    test("3.0+4.0i", 3, "0.75#2+0.38#2i");
    test("0.6+0.8i", 3, "0.281#4+0.219#4i");
    test("-0.4+0.8i", 3, "0.00293#4+0.438#4i");
}

#[test]
fn log_base_power_of_2_1_plus_x_properties() {
    complex_float_pow_pair_gen().test_properties(|(x, pow)| {
        let z = (&x).log_base_power_of_2_1_plus_x(pow);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().log_base_power_of_2_1_plus_x(pow)),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.log_base_power_of_2_1_plus_x_assign(pow);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &x.log_base_power_of_2_1_plus_x_round_ref(pow, Nearest, Nearest)
                    .0
            ),
            ComparableComplexFloatRef(&z)
        );
    });
}

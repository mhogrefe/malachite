// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::gamma::traits::{LnGamma, LnGammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_ln_gamma_part_precs_and_rms_gen,
    complex_float_ln_gamma_rms_gen, complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_ln_gamma_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .ln_gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.ln_gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-2.0#1+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-4.0#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-4.0#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-4.0#1+0.25151092509405954328812131804120#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-2.0#1+0.25151092509405954328812131804080#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-2.0#1+0.25151092509405954328812131804120#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-4.0#1+0.25151092509405954328812131804080#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-4.0#1+0.25151092509405954328812131804080#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-3.5167393794200714985945184479356#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-3.5167393794200714985945184479325#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-3.5167393794200714985945184479325#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-3.5167393794200714985945184479356#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-3.5167393794200714985945184479356#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-3.5167427#20+0.25151092509405959#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-3.5167389#20+0.25151092509405953#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-3.5167389#20+0.25151092509405959#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-3.5167427#20+0.25151092509405953#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-3.5167389#20+0.25151092509405953#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+NaN*i",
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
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
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.25#5i",
        Equal,
        Less,
    );
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12#5i",
        Equal,
        Less,
    );
    test("1.0", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.65137#10-1.88#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.65137#10+1.81#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99707#10-4.25#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99707#10+4.00#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.8027#10-7.00#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.11243#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "68.750#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "1.2656#10-3.25#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.7559#10+4.50#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.39502#10-0.750#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.29053#10-2.88#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0723#10-1.25#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-2.6484#10+5.00#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "-3.4648#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.3438#10+0.500#5i",
        Less,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.5703#10-1.50#5i",
        Less,
        Less,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.5703#10+1.44#5i",
        Less,
        Less,
    );
    test(
        "0.5+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.7930#10+0.297#5i",
        Greater,
        Less,
    );
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.9062#10+1.38#5i",
        Less,
        Less,
    );
    test("1.0+0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "1.4375-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.12122#10",
        Less,
        Equal,
    );
    test(
        "1.46875-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.12146#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.12146#10-0.0i",
        Less,
        Equal,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.69336#10+9.09e-11#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "23.031#10-4.75#5i",
        Greater,
        Less,
    );
    test(
        "-7.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.2656#10-3.25#5i",
        Greater,
        Less,
    );
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.2656#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-1.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.86035#10-6.50#5i",
        Greater,
        Less,
    );
    test(
        "-1.625+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.84766#10-6.50#5i",
        Greater,
        Less,
    );
    test(
        "-2.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.55566#10+9.00#5i",
        Greater,
        Less,
    );
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0044861#10-9.50#5i",
        Less,
        Less,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-27.812#10-22.0#5i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "71.000#10+13.5#5i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "-74.125#10-100.0#5i",
        Greater,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "-34.312#10+76.0#5i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "834.00#10-544.0#5i",
        Greater,
        Less,
    );
    test(
        "-Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "4.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-7.0+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-10.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-27.812#10+21.0#5i",
        Greater,
        Less,
    );
    test(
        "4.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.69336#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "20.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "39.312#10-0.0i",
        Less,
        Equal,
    );
    test("0.25-0.0i", 10, 5, Nearest, Floor, "1.2871#10", Less, Equal);
    test("1.0", 20, 20, Exact, Exact, "-0.0i", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "Infinity+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_ln_gamma_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.ln_gamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().ln_gamma_prec(prec_re, prec_im),
                x.ln_gamma_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-4.0#1+0.25#1i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-4.0#1+0.25151092509405954328812131804080#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-3.5167393794200714985945184479356#100+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-3.5167389#20+0.25151092509405953#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 10, 5, "Infinity-3.12#5i", Equal, Greater);
    test("-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "Infinity+3.12#5i", Equal, Less);
    test("1.0", 10, 5, "-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("1.0i", 10, 5, "-0.65137#10-1.88#5i", Less, Less);
    test("-1.0i", 10, 5, "-0.65137#10+1.88#5i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "-0.99707#10-4.25#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.99707#10+4.25#5i", Greater, Greater);
    test("-2.0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "-1.8027#10-7.00#5i", Less, Less);
    test("2.0", 10, 5, "0.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.11243#10+0.750#5i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "68.750#10+0.781#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, "1.2656#10-3.12#5i", Greater, Greater);
    test("3.0+4.0i", 10, 5, "-1.7559#10+4.75#5i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "-0.39502#10-0.750#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.29053#10-2.88#5i", Greater, Less);
    test("2.0-2.0i", 10, 5, "-1.0723#10-1.25#5i", Less, Less);
    test("-1.5-1.5i", 10, 5, "-2.6484#10+5.00#5i", Less, Less);
    test("2.5i", 10, 5, "-3.4648#10-1.00#5i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "-4.3438#10+0.531#5i", Less, Greater);
    test("Infinity+1.0i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-Infinity-1.0i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 5, "-2.5703#10-1.44#5i", Less, Greater);
    test("-2.0i", 10, 5, "-2.5703#10+1.44#5i", Less, Less);
    test("0.5+3.0i", 10, 5, "-3.7930#10+0.312#5i", Greater, Greater);
    test("-0.5-3.0i", 10, 5, "-4.9062#10+1.44#5i", Less, Greater);
    test("1.0+0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("1.4375-0.0i", 10, 5, "-0.12122#10", Less, Equal);
    test("1.46875-0.0i", 10, 5, "-0.12146#10-0.0i", Greater, Equal);
    test("1.453125+0.0i", 10, 5, "-0.12146#10-0.0i", Less, Equal);
    test("2.0-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        "0.69336#10+9.09e-11#5i",
        Greater,
        Less,
    );
    test("-1.0+1.0e-10i", 10, 5, "23.031#10-4.75#5i", Greater, Less);
    test("-7.0-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "1.2656#10-3.12#5i", Greater, Greater);
    test("-0.5-0.0i", 10, 5, "1.2656#10+3.12#5i", Greater, Less);
    test("-1.5+0.0i", 10, 5, "0.86035#10-6.25#5i", Greater, Greater);
    test("-1.625+0.0i", 10, 5, "0.84766#10-6.25#5i", Greater, Greater);
    test("-2.25-0.0i", 10, 5, "0.55566#10+9.50#5i", Greater, Greater);
    test("-2.75+0.0i", 10, 5, "0.0044861#10-9.50#5i", Less, Less);
    test("-10.0+5.0i", 10, 5, "-27.812#10-21.0#5i", Greater, Greater);
    test("30.0+4.0i", 10, 5, "71.000#10+13.5#5i", Greater, Less);
    test(
        "-30.25+0.125i",
        10,
        5,
        "-74.125#10-96.0#5i",
        Greater,
        Greater,
    );
    test("4.0+30.0i", 10, 5, "-34.312#10+76.0#5i", Less, Less);
    test("200.0-100.0i", 10, 5, "834.00#10-544.0#5i", Greater, Less);
    test(
        "-Infinity+4.0i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "4.0-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+4.0i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("Infinity-4.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("-2.0+0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-7.0+0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-10.0-5.0i", 10, 5, "-27.812#10+21.0#5i", Greater, Less);
    test(
        "4.0+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-4.0i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity+0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("3.0-0.0i", 10, 5, "0.69336#10-0.0i", Greater, Equal);
    test("20.0-0.0i", 10, 5, "39.312#10-0.0i", Less, Equal);
    test("0.25-0.0i", 10, 5, "1.2871#10", Less, Equal);
}

#[test]
fn test_ln_gamma_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.ln_gamma_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().ln_gamma_round(rm_re, rm_im),
            x.ln_gamma_round_ref(rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "-3.516739398#27+0.2515109256#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "-3.516739368#27+0.2515109219#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-3.516739368#27+0.2515109256#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "-3.516739398#27+0.2515109219#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "-3.516739368#27+0.2515109256#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", Nearest, Floor, "Infinity-4.0#1i", Equal, Less);
    test("-0.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "Infinity+2.0#1i", Equal, Less);
    test("1.0", Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("1.0i", Nearest, Floor, "-0.50#1-2.0#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "-0.50#1+1.0#1i", Greater, Less);
    test("-1.0+1.0i", Nearest, Floor, "-1.0#1-8.0#1i", Less, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1+4.0#1i", Less, Less);
    test("-2.0", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-2.0-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-3.0-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-2.0#1-8.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "0.0", Equal, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.12#1+0.50#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "69.00#7+0.7812#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "1.0#1-4.0#1i", Less, Less);
    test("3.0+4.0i", Nearest, Floor, "-2.0#2+4.0#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "-0.406#4-0.750#4i", Less, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.281#4-3.00#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", Nearest, Floor, "-1.0#1-2.0#1i", Greater, Less);
    test("-1.5-1.5i", Nearest, Floor, "-3.0#2+4.0#2i", Less, Less);
    test("2.5i", Nearest, Floor, "-3.5#3-1.2#3i", Less, Less);
    test("-0.0-3.0i", Nearest, Floor, "-4.0#2+0.50#2i", Greater, Less);
    test(
        "Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0i", Nearest, Floor, "-2.0#1-2.0#1i", Greater, Less);
    test("-2.0i", Nearest, Floor, "-2.0#1+1.0#1i", Greater, Less);
    test("0.5+3.0i", Nearest, Floor, "-4.0#2+0.25#2i", Less, Less);
    test("-0.5-3.0i", Nearest, Floor, "-4.0#2+1.0#2i", Greater, Less);
    test("1.0+0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.4375-0.0i", Nearest, Floor, "-0.121#5", Greater, Equal);
    test(
        "1.46875-0.0i",
        Nearest,
        Floor,
        "-0.121#6-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        Nearest,
        Floor,
        "-0.1211#7-0.0i",
        Greater,
        Equal,
    );
    test("2.0-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        Nearest,
        Floor,
        "0.6953#7+9.186e-11#7i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        Nearest,
        Floor,
        "23.00#7-4.750#7i",
        Less,
        Less,
    );
    test("-7.0-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.5+0.0i", Nearest, Floor, "1.0#1-4.0#1i", Less, Less);
    test("-0.5-0.0i", Nearest, Floor, "1.0#1+2.0#1i", Less, Less);
    test("-1.5+0.0i", Nearest, Floor, "0.75#2-8.0#2i", Less, Less);
    test(
        "-1.625+0.0i",
        Nearest,
        Floor,
        "0.875#4-6.50#4i",
        Greater,
        Less,
    );
    test(
        "-2.25-0.0i",
        Nearest,
        Floor,
        "0.562#4+9.00#4i",
        Greater,
        Less,
    );
    test(
        "-2.75+0.0i",
        Nearest,
        Floor,
        "0.00439#4-10.0#4i",
        Less,
        Less,
    );
    test("-10.0+5.0i", Nearest, Floor, "-28.0#3-24.0#3i", Less, Less);
    test("30.0+4.0i", Nearest, Floor, "72.0#4+13.0#4i", Greater, Less);
    test(
        "-30.25+0.125i",
        Nearest,
        Floor,
        "-74.00#7-97.00#7i",
        Greater,
        Less,
    );
    test("4.0+30.0i", Nearest, Floor, "-36.0#4+72.0#4i", Less, Less);
    test(
        "200.0-100.0i",
        Nearest,
        Floor,
        "832.0#5-544.0#5i",
        Less,
        Less,
    );
    test(
        "-Infinity+4.0i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "4.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+4.0i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-4.0i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-2.0+0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-7.0+0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-10.0-5.0i", Nearest, Floor, "-28.0#3+20.0#3i", Less, Less);
    test(
        "4.0+Infinity*i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-4.0i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.0i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("3.0-0.0i", Nearest, Floor, "0.75#2-0.0i", Greater, Equal);
    test("20.0-0.0i", Nearest, Floor, "40.0#3-0.0i", Greater, Equal);
    test("0.25-0.0i", Nearest, Floor, "1.0#1", Less, Equal);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec(0, 10);
}

#[test]
#[should_panic]
fn ln_gamma_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn ln_gamma_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn ln_gamma_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec(10, 0);
}

#[test]
#[should_panic]
fn ln_gamma_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn ln_gamma_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn ln_gamma_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_round(Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn ln_gamma_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_round(Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn ln_gamma_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.ln_gamma_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.ln_gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.ln_gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .ln_gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .ln_gamma_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 {
        // - the real part agrees with the real function on the real axis
        let (y, _, o) = x.real.ln_abs_gamma_prec_round_ref(prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real.is_nan(), y.is_nan());
        if !y.is_nan() {
            assert_eq!(z.real, y);
        }
        if x.real > 0u32 {
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
    if x.real.lt_abs(&1000000u32)
        && x.imaginary.lt_abs(&1000000u32)
        && x != 0u32
        && (x.imaginary != 0u32 || x.imaginary.is_sign_positive())
    {
        // - agrees with `ComplexBigExponentFloat`, if there is no overflow or underflow
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).ln_gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn ln_gamma_prec_round_properties() {
    complex_float_ln_gamma_part_precs_and_rms_gen().test_properties(ln_gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gamma_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.ln_gamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.ln_gamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().ln_gamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.ln_gamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn ln_gamma_prec_properties() {
    complex_float_part_precs_gen().test_properties(ln_gamma_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gamma_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.ln_gamma_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.ln_gamma_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().ln_gamma_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.ln_gamma_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn ln_gamma_round_properties() {
    complex_float_ln_gamma_rms_gen().test_properties(ln_gamma_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn ln_gamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.ln_gamma_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long for some of the inputs that are very large, or that are extremely
        // close to 0 with a much smaller imaginary part.
        if !s.contains("E+") && !s.starts_with("1.0E-4000000") && !s.starts_with("1.0E-5000") {
            oracle_row!(
                "azurite",
                "az_complex_float",
                "({:#x}).ln_gamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
                {o_im:?})",
                ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
                ComparableComplexFloatRef(&z)
            );
        }
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test("1.0E-8000000", Floor, Ceiling, "1.5E+6-0.0i", Less, Equal);
    test(
        "1.0E-8000000",
        Ceiling,
        Floor,
        "1.6E+6-0.0i",
        Greater,
        Equal,
    );
    test("1.0E-8000000", Down, Up, "1.5E+6-0.0i", Less, Equal);
    test("1.0E-8000000", Up, Down, "1.6E+6-0.0i", Greater, Equal);
    test("1.0E-8000000", Nearest, Nearest, "1.5E+6-0.0i", Less, Equal);
    test(
        "-1.0E-8000000",
        Floor,
        Ceiling,
        "1.5E+6-3.24i",
        Less,
        Greater,
    );
    test(
        "-1.0E-8000000",
        Ceiling,
        Floor,
        "1.6E+6-3.25i",
        Greater,
        Less,
    );
    test("-1.0E-8000000", Down, Up, "1.5E+6-3.25i", Less, Less);
    test("-1.0E-8000000", Up, Down, "1.6E+6-3.24i", Greater, Greater);
    test(
        "-1.0E-8000000",
        Nearest,
        Nearest,
        "1.5E+6-3.24i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-1.928i",
        Greater,
        Less,
    );
    test("1.0E-8000000i", Down, Up, "1.5E+6-1.928i", Less, Less);
    test("1.0E-8000000i", Up, Down, "1.6E+6-1.920i", Greater, Greater);
    test(
        "1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-0.c90i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-0.c94i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Down,
        Up,
        "1.5E+6-0.c94i",
        Less,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Up,
        Down,
        "1.6E+6-0.c90i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-0.c90i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Floor,
        Ceiling,
        "1.5E+6-3.1ei",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Ceiling,
        Floor,
        "1.6E+6-3.1fi",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Down,
        Up,
        "1.5E+6-3.1fi",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Up,
        Down,
        "1.6E+6-3.1ei",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Nearest,
        Nearest,
        "1.5E+6-3.1fi",
        Less,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6+1.900i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6+1.8f8i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Down,
        Up,
        "1.5E+6+1.900i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Up,
        Down,
        "1.6E+6+1.8f8i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6+1.900i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-d.8E-16000001-9.3cE-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-d.0E-16000001-9.40E-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Down,
        Up,
        "-d.0E-16000001-9.40E-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Up,
        Down,
        "-d.8E-16000001-9.3cE-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-d.0E-16000001-9.3cE-8000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-5.4E-16000001+6.c4E-8000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-5.0E-16000001+6.c2E-8000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Down,
        Up,
        "-5.0E-16000001+6.c4E-8000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Up,
        Down,
        "-5.4E-16000001+6.c2E-8000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-5.4E-16000001+6.c4E-8000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "6.8-1.df0E-8000000i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "6.c-1.df8E-8000000i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Down,
        Up,
        "6.8-1.df8E-8000000i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Up,
        Down,
        "6.c-1.df0E-8000000i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "6.8-1.df8E-8000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-4.b6i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-4.b8i",
        Greater,
        Less,
    );
    test("-1.0+1.0E-8000000i", Down, Up, "1.5E+6-4.b8i", Less, Less);
    test(
        "-1.0+1.0E-8000000i",
        Up,
        Down,
        "1.6E+6-4.b6i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-4.b6i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-4.b6i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-4.b8i",
        Greater,
        Less,
    );
    test("-1.0+3.0E-8000000i", Down, Up, "1.5E+6-4.b8i", Less, Less);
    test(
        "-1.0+3.0E-8000000i",
        Up,
        Down,
        "1.6E+6-4.b6i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-4.b6i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6+7.dci",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6+7.dai",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-8000000i",
        Down,
        Up,
        "1.5E+6+7.dci",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Up,
        Down,
        "1.6E+6+7.dai",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6+7.dai",
        Less,
        Less,
    );
    test(
        "-3.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-a.fci",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-b.00i",
        Greater,
        Less,
    );
    test("-3.0+1.0E-8000000i", Down, Up, "1.5E+6-b.00i", Less, Less);
    test(
        "-3.0+1.0E-8000000i",
        Up,
        Down,
        "1.6E+6-a.fci",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-b.00i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.90-1.f68E-8000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "0.98-1.f70E-8000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Down,
        Up,
        "0.90-1.f70E-8000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Up,
        Down,
        "0.98-1.f68E-8000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "0.90-1.f68E-8000000i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.4-3.24i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.5-3.25i",
        Greater,
        Less,
    );
    test("-0.8+1.0E-8000000i", Down, Up, "1.4-3.25i", Less, Less);
    test(
        "-0.8+1.0E-8000000i",
        Up,
        Down,
        "1.5-3.24i",
        Greater,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.4-3.24i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Floor,
        Ceiling,
        "-8.8+19.28i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Ceiling,
        Floor,
        "-8.0+19.20i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-8000000i",
        Down,
        Up,
        "-8.0+19.28i",
        Greater,
        Greater,
    );
    test("-7.8-1.0E-8000000i", Up, Down, "-8.8+19.20i", Less, Less);
    test(
        "-7.8-1.0E-8000000i",
        Nearest,
        Nearest,
        "-8.8+19.20i",
        Less,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.20+6.aaE-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.1f+6.a8E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Down,
        Up,
        "-0.1f+6.aaE-8000014i",
        Greater,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Up,
        Down,
        "-0.20+6.a8E-8000014i",
        Less,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.1f+6.a8E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.20-8.d0E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.1f-8.d4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Down,
        Up,
        "-0.1f-8.d4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Up,
        Down,
        "-0.20-8.d0E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.1f-8.d4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0i",
        Floor,
        Ceiling,
        "-0.a8-1.df0i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Ceiling,
        Floor,
        "-0.a0-1.df8i",
        Greater,
        Less,
    );
    test("1.0E-8000000+1.0i", Down, Up, "-0.a0-1.df8i", Greater, Less);
    test("1.0E-8000000+1.0i", Up, Down, "-0.a8-1.df0i", Less, Greater);
    test(
        "1.0E-8000000+1.0i",
        Nearest,
        Nearest,
        "-0.a8-1.df8i",
        Less,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Floor,
        Ceiling,
        "e.8-0.c90i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Ceiling,
        Floor,
        "f.0-0.c94i",
        Greater,
        Less,
    );
    test("0.000004+0.000004i", Down, Up, "e.8-0.c94i", Less, Less);
    test(
        "0.000004+0.000004i",
        Up,
        Down,
        "f.0-0.c90i",
        Greater,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Nearest,
        Nearest,
        "f.0-0.c90i",
        Greater,
        Greater,
    );
    test("0.000004i", Floor, Ceiling, "f.0-1.920i", Less, Greater);
    test("0.000004i", Ceiling, Floor, "f.8-1.928i", Greater, Less);
    test("0.000004i", Down, Up, "f.0-1.928i", Less, Less);
    test("0.000004i", Up, Down, "f.8-1.920i", Greater, Greater);
    test("0.000004i", Nearest, Nearest, "f.0-1.920i", Less, Greater);
    test(
        "1.0E-10+1.0i",
        Floor,
        Ceiling,
        "-0.a8-1.df0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0i",
        Ceiling,
        Floor,
        "-0.a0-1.df8i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0i", Down, Up, "-0.a0-1.df8i", Greater, Less);
    test("1.0E-10+1.0i", Up, Down, "-0.a8-1.df0i", Less, Greater);
    test("1.0E-10+1.0i", Nearest, Nearest, "-0.a8-1.df8i", Less, Less);
    test(
        "1.0E+268435000+1.0i",
        Floor,
        Ceiling,
        "2.cE+268435007+2.c6E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0i",
        Ceiling,
        Floor,
        "2.eE+268435007+2.c5E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0i",
        Down,
        Up,
        "2.cE+268435007+2.c6E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0i",
        Up,
        Down,
        "2.eE+268435007+2.c5E+7i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0i",
        Nearest,
        Nearest,
        "2.cE+268435007+2.c6E+7i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Floor,
        Ceiling,
        "2.cE+268435007+2.c6E-268434993i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Ceiling,
        Floor,
        "2.eE+268435007+2.c5E-268434993i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Down,
        Up,
        "2.cE+268435007+2.c6E-268434993i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Up,
        Down,
        "2.eE+268435007+2.c5E-268434993i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Nearest,
        Nearest,
        "2.cE+268435007+2.c6E-268434993i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Floor,
        Ceiling,
        "2.cE+268435007-2.c5E-7999993i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Ceiling,
        Floor,
        "2.eE+268435007-2.c6E-7999993i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Down,
        Up,
        "2.cE+268435007-2.c6E-7999993i",
        Less,
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Up,
        Down,
        "2.eE+268435007-2.c5E-7999993i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Nearest,
        Nearest,
        "2.cE+268435007-2.c6E-7999993i",
        Less,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Floor,
        Ceiling,
        "-2.eE+268435007-3.24E+268435000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0i",
        Ceiling,
        Floor,
        "-2.cE+268435007-3.25E+268435000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Down,
        Up,
        "-2.cE+268435007-3.25E+268435000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Up,
        Down,
        "-2.eE+268435007-3.24E+268435000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0i",
        Nearest,
        Nearest,
        "-2.cE+268435007-3.24E+268435000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Floor,
        Ceiling,
        "-2.eE+268435007-3.24E+268435000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Ceiling,
        Floor,
        "-2.cE+268435007-3.25E+268435000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Down,
        Up,
        "-2.cE+268435007-3.25E+268435000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Up,
        Down,
        "-2.eE+268435007-3.24E+268435000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Nearest,
        Nearest,
        "-2.cE+268435007-3.24E+268435000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Floor,
        Ceiling,
        "1.1E+102+1.158E+92i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Ceiling,
        Floor,
        "1.2E+102+1.150E+92i",
        Greater,
        Less,
    );
    test(
        "1.0E+100+1.0E+90i",
        Down,
        Up,
        "1.1E+102+1.158E+92i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Up,
        Down,
        "1.2E+102+1.150E+92i",
        Greater,
        Less,
    );
    test(
        "1.0E+100+1.0E+90i",
        Nearest,
        Nearest,
        "1.1E+102+1.158E+92i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Floor,
        Ceiling,
        "-1.2E+102-3.24E+100i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Ceiling,
        Floor,
        "-1.1E+102-3.25E+100i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Down,
        Up,
        "-1.1E+102-3.25E+100i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Up,
        Down,
        "-1.2E+102-3.24E+100i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Nearest,
        Nearest,
        "-1.1E+102-3.24E+100i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+100i",
        Floor,
        Ceiling,
        "-1.aE+100+1.148E+102i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+100i",
        Ceiling,
        Floor,
        "-1.9E+100+1.140E+102i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+100i",
        Down,
        Up,
        "-1.9E+100+1.148E+102i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+100i",
        Up,
        Down,
        "-1.aE+100+1.140E+102i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+100i",
        Nearest,
        Nearest,
        "-1.9E+100+1.148E+102i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100i",
        Floor,
        Ceiling,
        "-1.aE+100+1.148E+102i",
        Less,
        Greater,
    );
    test(
        "1.0E+100i",
        Ceiling,
        Floor,
        "-1.9E+100+1.140E+102i",
        Greater,
        Less,
    );
    test(
        "1.0E+100i",
        Down,
        Up,
        "-1.9E+100+1.148E+102i",
        Greater,
        Greater,
    );
    test("1.0E+100i", Up, Down, "-1.aE+100+1.140E+102i", Less, Less);
    test(
        "1.0E+100i",
        Nearest,
        Nearest,
        "-1.9E+100+1.148E+102i",
        Greater,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Floor,
        Ceiling,
        "2.2E+22+ad.8i",
        Less,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Ceiling,
        Floor,
        "2.4E+22+ad.4i",
        Greater,
        Less,
    );
    test("a.0E+20+3.0i", Down, Up, "2.2E+22+ad.8i", Less, Greater);
    test("a.0E+20+3.0i", Up, Down, "2.4E+22+ad.4i", Greater, Less);
    test(
        "a.0E+20+3.0i",
        Nearest,
        Nearest,
        "2.4E+22+ad.4i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Floor,
        Ceiling,
        "-3.0E+7+1.548E+9i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Ceiling,
        Floor,
        "-2.eE+7+1.540E+9i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Down,
        Up,
        "-2.eE+7+1.548E+9i",
        Greater,
        Greater,
    );
    test("1.0E+7+1.0E+8i", Up, Down, "-3.0E+7+1.540E+9i", Less, Less);
    test(
        "1.0E+7+1.0E+8i",
        Nearest,
        Nearest,
        "-3.0E+7+1.548E+9i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Floor,
        Ceiling,
        "-0.20-0.0i",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Ceiling,
        Floor,
        "-0.1f-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Down,
        Up,
        "-0.1f-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Up,
        Down,
        "-0.20-0.0i",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Nearest,
        Nearest,
        "-0.1f-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Floor,
        Ceiling,
        "1.4-3.24i",
        Less,
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Ceiling,
        Floor,
        "1.5-3.25i",
        Greater,
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Down,
        Up,
        "1.4-3.25i",
        Less,
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Up,
        Down,
        "1.5-3.24i",
        Greater,
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Nearest,
        Nearest,
        "1.4-3.24i",
        Less,
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Floor,
        Ceiling,
        "0.d0-6.48i",
        Less,
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Ceiling,
        Floor,
        "0.d8-6.4ai",
        Greater,
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Down,
        Up,
        "0.d0-6.4ai",
        Less,
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Up,
        Down,
        "0.d8-6.48i",
        Greater,
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Nearest,
        Nearest,
        "0.d8-6.48i",
        Greater,
        Greater,
    );
    test("-28.4+0.0i", Floor, Ceiling, "-70.0-80.ci", Less, Greater);
    test("-28.4+0.0i", Ceiling, Floor, "-6c.0-81.0i", Greater, Less);
    test("-28.4+0.0i", Down, Up, "-6c.0-81.0i", Greater, Less);
    test("-28.4+0.0i", Up, Down, "-70.0-80.ci", Less, Greater);
    test(
        "-28.4+0.0i",
        Nearest,
        Nearest,
        "-6c.0-80.ci",
        Greater,
        Greater,
    );
    test("30.8+0.0i", Floor, Ceiling, "88.0", Less, Equal);
    test("30.8+0.0i", Ceiling, Floor, "90.0", Greater, Equal);
    test("30.8+0.0i", Down, Up, "88.0", Less, Equal);
    test("30.8+0.0i", Up, Down, "90.0", Greater, Equal);
    test("30.8+0.0i", Nearest, Nearest, "88.0", Less, Equal);
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Floor,
        Ceiling,
        "-0.20",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Ceiling,
        Floor,
        "-0.1f",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Down,
        Up,
        "-0.1f",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Up,
        Down,
        "-0.20",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Nearest,
        Nearest,
        "-0.1f",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Floor,
        Ceiling,
        "1.4+3.25i",
        Less,
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Ceiling,
        Floor,
        "1.5+3.24i",
        Greater,
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Down,
        Up,
        "1.4+3.25i",
        Less,
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Up,
        Down,
        "1.5+3.24i",
        Greater,
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Nearest,
        Nearest,
        "1.4+3.24i",
        Less,
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Floor,
        Ceiling,
        "0.d0+6.4ai",
        Less,
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Ceiling,
        Floor,
        "0.d8+6.48i",
        Greater,
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Down,
        Up,
        "0.d0+6.4ai",
        Less,
        Greater,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Up,
        Down,
        "0.d8+6.48i",
        Greater,
        Less,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Nearest,
        Nearest,
        "0.d8+6.48i",
        Greater,
        Less,
    );
    test("-28.4-0.0i", Floor, Ceiling, "-70.0+81.0i", Less, Greater);
    test("-28.4-0.0i", Ceiling, Floor, "-6c.0+80.ci", Greater, Less);
    test("-28.4-0.0i", Down, Up, "-6c.0+81.0i", Greater, Greater);
    test("-28.4-0.0i", Up, Down, "-70.0+80.ci", Less, Less);
    test("-28.4-0.0i", Nearest, Nearest, "-6c.0+80.ci", Greater, Less);
    test("30.8-0.0i", Floor, Ceiling, "88.0-0.0i", Less, Equal);
    test("30.8-0.0i", Ceiling, Floor, "90.0-0.0i", Greater, Equal);
    test("30.8-0.0i", Down, Up, "88.0-0.0i", Less, Equal);
    test("30.8-0.0i", Up, Down, "90.0-0.0i", Greater, Equal);
    test("30.8-0.0i", Nearest, Nearest, "88.0-0.0i", Less, Equal);
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Floor,
        Ceiling,
        "3.4E+2+1.a70E+20i",
        Less,
        Greater,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Ceiling,
        Floor,
        "3.6E+2+1.a68E+20i",
        Greater,
        Less,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Down,
        Up,
        "3.4E+2+1.a70E+20i",
        Less,
        Greater,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Up,
        Down,
        "3.6E+2+1.a68E+20i",
        Greater,
        Less,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        Nearest,
        "3.6E+2+1.a70E+20i",
        Greater,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Floor,
        Ceiling,
        "-1.bE+19+1.a68E+20i",
        Less,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Ceiling,
        Floor,
        "-1.aE+19+1.a60E+20i",
        Greater,
        Less,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Down,
        Up,
        "-1.aE+19+1.a68E+20i",
        Greater,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Up,
        Down,
        "-1.bE+19+1.a60E+20i",
        Less,
        Less,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        Nearest,
        "-1.aE+19+1.a60E+20i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "a.8E+5-1.000E-4000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "b.0E+5-1.008E-4000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Down,
        Up,
        "a.8E+5-1.008E-4000000i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Up,
        Down,
        "b.0E+5-1.000E-4000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "a.8E+5-1.000E-4000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Floor,
        Ceiling,
        "a.8E+5-7.00E-4000003i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Ceiling,
        Floor,
        "b.0E+5-7.02E-4000003i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Down,
        Up,
        "a.8E+5-7.02E-4000003i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Up,
        Down,
        "b.0E+5-7.00E-4000003i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Nearest,
        Nearest,
        "a.8E+5-7.00E-4000003i",
        Less,
        Greater,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.9-5.a2E-8000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.a-5.a4E-8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Down,
        Up,
        "1.9-5.a4E-8000000i",
        Less,
        Less,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Up,
        Down,
        "1.a-5.a2E-8000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.9-5.a4E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Floor,
        Ceiling,
        "a.8E+5-1.000E-2000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Ceiling,
        Floor,
        "b.0E+5-1.008E-2000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Down,
        Up,
        "a.8E+5-1.008E-2000000i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Up,
        Down,
        "b.0E+5-1.000E-2000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Nearest,
        Nearest,
        "a.8E+5-1.000E-2000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Floor,
        Ceiling,
        "1b.0-1.000E-10i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Ceiling,
        Floor,
        "1c.0-1.008E-10i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0E-20i", Down, Up, "1b.0-1.008E-10i", Less, Less);
    test(
        "1.0E-10+1.0E-20i",
        Up,
        Down,
        "1c.0-1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Nearest,
        Nearest,
        "1c.0-1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Floor,
        Ceiling,
        "1b.0-1.000E-8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Ceiling,
        Floor,
        "1c.0-1.008E-8i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0E-18i", Down, Up, "1b.0-1.008E-8i", Less, Less);
    test(
        "1.0E-10+1.0E-18i",
        Up,
        Down,
        "1c.0-1.000E-8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Nearest,
        Nearest,
        "1c.0-1.000E-8i",
        Greater,
        Greater,
    );
    test(
        "3.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.b0-e.c0E-8000001i",
        Less,
        Greater,
    );
    test(
        "3.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.b8-e.c4E-8000001i",
        Greater,
        Less,
    );
    test(
        "3.0-1.0E-8000000i",
        Down,
        Up,
        "0.b0-e.c4E-8000001i",
        Less,
        Less,
    );
    test(
        "3.0-1.0E-8000000i",
        Up,
        Down,
        "0.b8-e.c0E-8000001i",
        Greater,
        Greater,
    );
    test(
        "3.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.b0-e.c4E-8000001i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.c+1.420E-8000000i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.d+1.418E-8000000i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-8000000i",
        Down,
        Up,
        "1.c+1.420E-8000000i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-8000000i",
        Up,
        Down,
        "1.d+1.418E-8000000i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.d+1.418E-8000000i",
        Greater,
        Less,
    );
    test(
        "-6.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-14.68i",
        Less,
        Greater,
    );
    test(
        "-6.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-14.70i",
        Greater,
        Less,
    );
    test("-6.0+1.0E-8000000i", Down, Up, "1.5E+6-14.70i", Less, Less);
    test(
        "-6.0+1.0E-8000000i",
        Up,
        Down,
        "1.6E+6-14.68i",
        Greater,
        Greater,
    );
    test(
        "-6.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-14.68i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-11.40i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-11.48i",
        Greater,
        Less,
    );
    test("-5.0+3.0E-8000000i", Down, Up, "1.5E+6-11.48i", Less, Less);
    test(
        "-5.0+3.0E-8000000i",
        Up,
        Down,
        "1.6E+6-11.40i",
        Greater,
        Greater,
    );
    test(
        "-5.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-11.48i",
        Less,
        Less,
    );
    test(
        "-20.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-66.0i",
        Less,
        Greater,
    );
    test(
        "-20.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-66.2i",
        Greater,
        Less,
    );
    test("-20.0+1.0E-8000000i", Down, Up, "1.5E+6-66.2i", Less, Less);
    test(
        "-20.0+1.0E-8000000i",
        Up,
        Down,
        "1.6E+6-66.0i",
        Greater,
        Greater,
    );
    test(
        "-20.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-66.2i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Floor,
        Ceiling,
        "a.8E+5-f.fcE-1000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Ceiling,
        Floor,
        "b.0E+5-1.000E-1000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Down,
        Up,
        "a.8E+5-1.000E-1000000i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Up,
        Down,
        "b.0E+5-f.fcE-1000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Nearest,
        Nearest,
        "a.8E+5-1.000E-1000000i",
        Less,
        Less,
    );
}

#[test]
fn test_ln_gamma() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.ln_gamma_assign();
        for z in [x.clone().ln_gamma(), (&x).ln_gamma(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "-3.516739368#27+0.2515109256#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-Infinity+Infinity*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-Infinity*i");
    test("Infinity+Infinity*i", "NaN+NaN*i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "Infinity+NaN*i");
    test("-Infinity-0.0i", "Infinity+NaN*i");
    test("-Infinity+1.0i", "-Infinity-Infinity*i");
    test("-Infinity-Infinity*i", "NaN+NaN*i");
    test("0.0", "Infinity-0.0i");
    test("-0.0", "Infinity-4.0#1i");
    test("-0.0i", "Infinity");
    test("-0.0-0.0i", "Infinity+4.0#1i");
    test("1.0", "-0.0i");
    test("1.0-0.0i", "0.0");
    test("-1.0", "Infinity+NaN*i");
    test("-1.0-0.0i", "Infinity+NaN*i");
    test("1.0i", "-0.50#1-2.0#1i");
    test("-1.0i", "-0.50#1+2.0#1i");
    test("-1.0+1.0i", "-1.0#1-4.0#1i");
    test("-1.0-1.0i", "-1.0#1+4.0#1i");
    test("-2.0", "Infinity+NaN*i");
    test("-2.0-0.0i", "Infinity+NaN*i");
    test("-3.0-0.0i", "Infinity+NaN*i");
    test("-2.0+1.0i", "-2.0#1-8.0#1i");
    test("2.0", "0.0");
    test("0.5-0.5i", "0.12#1+1.0#1i");
    test("-0.5", "1.0#1-4.0#1i");
    test("3.0+4.0i", "-2.0#2+4.0#2i");
    test("0.6+0.8i", "-0.406#4-0.750#4i");
    test("-0.4+0.8i", "-0.281#4-2.75#4i");
    test("2.0-2.0i", "-1.0#1-1.0#1i");
    test("-1.5-1.5i", "-3.0#2+6.0#2i");
    test("2.5i", "-3.5#3-1.0#3i");
    test("-0.0-3.0i", "-4.0#2+0.50#2i");
    test("Infinity+1.0i", "Infinity+Infinity*i");
    test("-Infinity-1.0i", "-Infinity+Infinity*i");
    test("2.0+Infinity*i", "-Infinity+Infinity*i");
    test("-2.0-Infinity*i", "-Infinity-Infinity*i");
    test("-Infinity+Infinity*i", "NaN+NaN*i");
    test("2.0i", "-2.0#1-1.0#1i");
    test("-2.0i", "-2.0#1+1.0#1i");
    test("0.5+3.0i", "-4.0#2+0.25#2i");
    test("-0.5-3.0i", "-4.0#2+1.5#2i");
    test("1.0+0.0i", "-0.0i");
    test("1.4375-0.0i", "-0.121#5");
    test("1.46875-0.0i", "-0.121#6-0.0i");
    test("1.453125+0.0i", "-0.1211#7-0.0i");
    test("2.0-0.0i", "-0.0i");
    test("-7.0-0.0i", "Infinity+NaN*i");
    test("-0.5+0.0i", "1.0#1-4.0#1i");
    test("-0.5-0.0i", "1.0#1+4.0#1i");
    test("-1.5+0.0i", "0.75#2-6.0#2i");
    test("-1.625+0.0i", "0.875#4-6.50#4i");
    test("-2.25-0.0i", "0.562#4+9.00#4i");
    test("-2.75+0.0i", "0.00439#4-9.00#4i");
    test("-10.0+5.0i", "-28.0#3-20.0#3i");
    test("30.0+4.0i", "72.0#4+14.0#4i");
    test("-30.25+0.125i", "-74.00#7-97.00#7i");
    test("4.0+30.0i", "-36.0#4+80.0#4i");
    test("200.0-100.0i", "832.0#5-544.0#5i");
    test("-Infinity+4.0i", "-Infinity-Infinity*i");
    test("4.0-Infinity*i", "-Infinity-Infinity*i");
    test("Infinity-Infinity*i", "NaN+NaN*i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
    test("Infinity+4.0i", "Infinity+Infinity*i");
    test("Infinity-4.0i", "Infinity-Infinity*i");
    test("-2.0+0.0i", "Infinity+NaN*i");
    test("-7.0+0.0i", "Infinity+NaN*i");
    test("-10.0-5.0i", "-28.0#3+20.0#3i");
    test("4.0+Infinity*i", "-Infinity+Infinity*i");
    test("-Infinity-4.0i", "-Infinity+Infinity*i");
    test("-Infinity+0.0i", "Infinity+NaN*i");
    test("3.0-0.0i", "0.75#2-0.0i");
    test("20.0-0.0i", "40.0#3-0.0i");
    test("0.25-0.0i", "1.0#1");
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gamma_helper(x: ComplexFloat) {
    let z = (&x).ln_gamma();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.ln_gamma_assign();
    for z_alt in [x.clone().ln_gamma(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.ln_gamma_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn ln_gamma_properties() {
    complex_float_gen().test_properties(ln_gamma_helper);
}

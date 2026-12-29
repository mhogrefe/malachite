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
use malachite_base::num::exponential::traits::{WrightOmega, WrightOmegaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen,
    complex_float_wright_omega_part_precs_and_rms_gen, complex_float_wright_omega_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_wright_omega_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.wright_omega_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.wright_omega_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.062#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.12#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.062#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.12#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.12#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.062#1-1.2395048895187430450673543068383#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.12#1-1.2395048895187430450673543068399#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.062#1-1.2395048895187430450673543068399#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.12#1-1.2395048895187430450673543068383#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.12#1-1.2395048895187430450673543068383#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.11438153664056732960532378601046#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.11438153664056732960532378601056#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.11438153664056732960532378601046#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.11438153664056732960532378601056#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.11438153664056732960532378601056#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.11438143#20-1.2395048895187428#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.11438155#20-1.2395048895187430#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.11438143#20-1.2395048895187430#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.11438155#20-1.2395048895187428#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.11438155#20-1.2395048895187430#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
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
        "NaN-Infinity*i",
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
        "Infinity-2.00#5i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.56738#10", Greater, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.56738#10", Greater, Equal);
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.56738#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.56738#10-0.0i",
        Greater,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "0.27832#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.27832#10-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49170#10+0.359#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49170#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.21021#10+0.211#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.21021#10-0.219#5i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.12000#10", Less, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.12000#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.047485#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.077637#10+0.0977#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.5566#10", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.74902#10-0.219#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "0.56738#10-3.70e-31#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.40479#10", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7617#10+2.88#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.77637#10+0.359#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.38281#10+0.242#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3770#10-1.31#5i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.056946#10-0.203#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.034790#10+0.938#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.23462#10-1.25#5i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+0.0010i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.000488#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.62695#10+0.281#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3281#10+0.391#5i",
        Less,
        Less,
    );
    test(
        "-1.0-3.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3281#10-0.406#5i",
        Less,
        Less,
    );
    test(
        "-20.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1132e-9#10+1.69e-9#5i",
        Less,
        Less,
    );
    test(
        "-1000.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.7446e-435#10+4.11e-435#5i",
        Greater,
        Less,
    );
    test(
        "-1000.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1007.0#10-0.875#5i",
        Less,
        Less,
    );
    test(
        "1000.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "993.00#10+4.75#5i",
        Less,
        Less,
    );
    test(
        "2.0+100.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.5898#10+96.0#5i",
        Less,
        Less,
    );
    test(
        "-Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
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
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 20, 20, Exact, Exact, "1.0000000#20", Equal, Equal);
    test(
        "1.0-0.0i",
        20,
        20,
        Exact,
        Exact,
        "1.0000000#20-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity+2.0i", 20, 20, Exact, Exact, "-0.0", Equal, Equal);
    test(
        "Infinity-3.0i",
        20,
        20,
        Exact,
        Exact,
        "Infinity-3.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("NaN", 20, 20, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_wright_omega_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.wright_omega_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().wright_omega_prec(prec_re, prec_im),
                x.wright_omega_prec_ref(prec_re, prec_im),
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
        "0.12#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.12#1-1.2395048895187430450673543068383#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.11438153664056732960532378601056#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.11438155#20-1.2395048895187430#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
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
    test("NaN-Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-2.00#5i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.56738#10", Greater, Equal);
    test("-0.0", 10, 5, "0.56738#10", Greater, Equal);
    test("-0.0i", 10, 5, "0.56738#10-0.0i", Greater, Equal);
    test("-0.0-0.0i", 10, 5, "0.56738#10-0.0i", Greater, Equal);
    test("1.0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", 10, 5, "0.27832#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "0.27832#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "0.49170#10+0.359#5i", Less, Less);
    test("-1.0i", 10, 5, "0.49170#10-0.359#5i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "0.21021#10+0.211#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.21021#10-0.211#5i", Greater, Greater);
    test("-2.0", 10, 5, "0.12000#10", Less, Equal);
    test("-2.0-0.0i", 10, 5, "0.12000#10-0.0i", Less, Equal);
    test("-3.0-0.0i", 10, 5, "0.047485#10-0.0i", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "0.077637#10+0.0977#5i", Less, Less);
    test("2.0", 10, 5, "1.5566#10", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.74902#10-0.219#5i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "0.56738#10-3.57e-31#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "0.40479#10", Greater, Equal);
    test("3.0+4.0i", 10, 5, "1.7617#10+3.00#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.77637#10+0.375#5i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "0.38281#10+0.242#5i", Less, Less);
    test("2.0-2.0i", 10, 5, "1.3770#10-1.25#5i", Greater, Greater);
    test("-1.5-1.5i", 10, 5, "0.056946#10-0.203#5i", Less, Less);
    test("2.5i", 10, 5, "0.034790#10+0.969#5i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "-0.23462#10-1.25#5i", Greater, Less);
    test("Infinity+1.0i", 10, 5, "Infinity+1.00#5i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "-0.0i", Equal, Equal);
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
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+0.0010i",
        10,
        5,
        "1.0000#10+0.000519#5i",
        Greater,
        Greater,
    );
    test("-1.0+3.0i", 10, 5, "-0.62695#10+0.281#5i", Greater, Less);
    test("-1.0+3.25i", 10, 5, "-1.3281#10+0.406#5i", Less, Greater);
    test("-1.0-3.25i", 10, 5, "-1.3281#10-0.406#5i", Less, Less);
    test(
        "-20.0+1.0i",
        10,
        5,
        "1.1132e-9#10+1.75e-9#5i",
        Less,
        Greater,
    );
    test(
        "-1000.0+1.0i",
        10,
        5,
        "2.7446e-435#10+4.37e-435#5i",
        Greater,
        Greater,
    );
    test("-1000.0-4.0i", 10, 5, "-1007.0#10-0.844#5i", Less, Greater);
    test("1000.0+5.0i", 10, 5, "993.00#10+5.00#5i", Less, Greater);
    test("2.0+100.0i", 10, 5, "-2.5898#10+100.0#5i", Less, Greater);
    test("-Infinity+2.0i", 10, 5, "-0.0", Equal, Equal);
    test(
        "-Infinity-4.0i",
        10,
        5,
        "-Infinity-0.844#5i",
        Equal,
        Greater,
    );
    test("-Infinity-3.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_wright_omega_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.wright_omega_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().wright_omega_round(rm_re, rm_im),
            x.wright_omega_round_ref(rm_re, rm_im),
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
        "0.1143815359#27-1.239504889#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.1143815368#27-1.239504904#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.1143815359#27-1.239504904#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.1143815368#27-1.239504889#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.1143815368#27-1.239504889#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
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
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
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
        "Infinity-2.0#1i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.50#1", Less, Equal);
    test("-0.0", Nearest, Floor, "0.50#1", Less, Equal);
    test("-0.0i", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("-0.0-0.0i", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0", Nearest, Floor, "0.25#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "0.50#1+0.25#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "0.50#1-0.50#1i", Greater, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.25#1+0.12#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "0.25#1-0.25#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "0.12#1", Greater, Equal);
    test("-2.0-0.0i", Nearest, Floor, "0.12#1-0.0i", Greater, Equal);
    test("-3.0-0.0i", Nearest, Floor, "0.047#2-0.0i", Less, Equal);
    test("-2.0+1.0i", Nearest, Floor, "0.062#1+0.062#1i", Less, Less);
    test("2.0", Nearest, Floor, "2.0#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-0.25#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "0.5703#7-3.636e-31#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "0.50#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "2.0#2+2.0#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "0.750#4+0.344#4i", Less, Less);
    test("-0.4+0.8i", Nearest, Floor, "0.375#4+0.234#4i", Less, Less);
    test("2.0-2.0i", Nearest, Floor, "1.0#1-2.0#1i", Less, Less);
    test(
        "-1.5-1.5i",
        Nearest,
        Floor,
        "0.062#2-0.25#2i",
        Greater,
        Less,
    );
    test("2.5i", Nearest, Floor, "0.031#3+0.88#3i", Less, Less);
    test("-0.0-3.0i", Nearest, Floor, "-0.25#2-1.5#2i", Less, Less);
    test(
        "Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Equal,
    );
    test("-Infinity-1.0i", Nearest, Floor, "-0.0i", Equal, Equal);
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
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+0.0010i",
        Nearest,
        Floor,
        "1.000#7+0.0005035#7i",
        Greater,
        Less,
    );
    test("-1.0+3.0i", Nearest, Floor, "-0.75#2+0.25#2i", Less, Less);
    test("-1.0+3.25i", Nearest, Floor, "-1.38#4+0.375#4i", Less, Less);
    test("-1.0-3.25i", Nearest, Floor, "-1.38#4-0.406#4i", Less, Less);
    test(
        "-20.0+1.0i",
        Nearest,
        Floor,
        "1.2e-9#3+1.6e-9#3i",
        Greater,
        Less,
    );
    test(
        "-1000.0+1.0i",
        Nearest,
        Floor,
        "2.729e-435#7+4.237e-435#7i",
        Less,
        Less,
    );
    test(
        "-1000.0-4.0i",
        Nearest,
        Floor,
        "-1008.0#7-0.8594#7i",
        Less,
        Less,
    );
    test(
        "1000.0+5.0i",
        Nearest,
        Floor,
        "992.0#7+4.938#7i",
        Less,
        Less,
    );
    test("2.0+100.0i", Nearest, Floor, "-2.62#5+96.0#5i", Less, Less);
    test("-Infinity+2.0i", Nearest, Floor, "-0.0", Equal, Equal);
    test(
        "-Infinity-4.0i",
        Nearest,
        Floor,
        "-Infinity-1.0#1i",
        Equal,
        Less,
    );
    test("-Infinity-3.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec(0, 10);
}

#[test]
#[should_panic]
fn wright_omega_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn wright_omega_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn wright_omega_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec(10, 0);
}

#[test]
#[should_panic]
fn wright_omega_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn wright_omega_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn wright_omega_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_round(Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_round(Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.wright_omega_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.wright_omega_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .wright_omega_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 && !x.real.is_nan() {
        // - agrees with the real function
        let (y, o) = x.real.wright_omega_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real > -1000000i32 && !x.imaginary.is_nan() {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn wright_omega_prec_round_properties() {
    complex_float_wright_omega_part_precs_and_rms_gen()
        .test_properties(wright_omega_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.wright_omega_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.wright_omega_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().wright_omega_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.wright_omega_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn wright_omega_prec_properties() {
    complex_float_part_precs_gen().test_properties(wright_omega_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.wright_omega_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.wright_omega_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().wright_omega_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.wright_omega_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn wright_omega_round_properties() {
    complex_float_wright_omega_rms_gen().test_properties(wright_omega_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn wright_omega_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.wright_omega_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long if the imaginary part is huge.
        if !s.ends_with("E+8000000i") {
            oracle_row!(
                "azurite",
                "az_complex_float",
                "({:#x}).wright_omega_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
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
    test("1.0i", Floor, Ceiling, "0.7c+0.5d2i", Less, Greater);
    test("1.0i", Ceiling, Floor, "0.80+0.5d0i", Greater, Less);
    test("1.0i", Down, Up, "0.7c+0.5d2i", Less, Greater);
    test("1.0i", Up, Down, "0.80+0.5d0i", Greater, Less);
    test("1.0i", Nearest, Nearest, "0.7c+0.5d0i", Less, Less);
    test(
        "3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.50+1.560i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a308di",
        Down,
        Up,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test("3.243f6a8885a308di", Up, Down, "-0.54+1.560i", Less, Less);
    test(
        "3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test(
        "3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-0.50+1.560i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a308ei",
        Down,
        Up,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test("3.243f6a8885a308ei", Up, Down, "-0.54+1.560i", Less, Less);
    test(
        "3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test("4.0i", Floor, Ceiling, "-0.d0+2.10i", Less, Greater);
    test("4.0i", Ceiling, Floor, "-0.c8+2.0fi", Greater, Less);
    test("4.0i", Down, Up, "-0.c8+2.10i", Greater, Greater);
    test("4.0i", Up, Down, "-0.d0+2.0fi", Less, Less);
    test("4.0i", Nearest, Nearest, "-0.c8+2.10i", Greater, Greater);
    test(
        "-1.0E+8000000i",
        Floor,
        Ceiling,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000i",
        Ceiling,
        Floor,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000i",
        Down,
        Up,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000i",
        Up,
        Down,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000i",
        Nearest,
        Nearest,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000i",
        Floor,
        Ceiling,
        "0.90+1.160E-8000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000i",
        Ceiling,
        Floor,
        "0.98+1.158E-8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000i",
        Down,
        Up,
        "0.90+1.160E-8000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000i",
        Up,
        Down,
        "0.98+1.158E-8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000i",
        Nearest,
        Nearest,
        "0.90+1.160E-8000000i",
        Less,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.e8+0.818i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.f0+0.814i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.e8+0.818i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.f0+0.814i", Greater, Less);
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "0.f0+0.818i",
        Greater,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "0.64+1.ca0i",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Down,
        Up,
        "0.64+1.ca0i",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Up,
        Down,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "0.64+1.ca0i",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "0.64+1.ca0i",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Down,
        Up,
        "0.64+1.ca0i",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Up,
        Down,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "0.64+1.ca0i",
        Less,
        Greater,
    );
    test("1.0+4.0i", Floor, Ceiling, "0.18+2.78i", Less, Greater);
    test("1.0+4.0i", Ceiling, Floor, "0.19+2.77i", Greater, Less);
    test("1.0+4.0i", Down, Up, "0.18+2.78i", Less, Greater);
    test("1.0+4.0i", Up, Down, "0.19+2.77i", Greater, Less);
    test("1.0+4.0i", Nearest, Nearest, "0.19+2.78i", Greater, Greater);
    test(
        "1.0-1.0E+8000000i",
        Floor,
        Ceiling,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+8000000i",
        Ceiling,
        Floor,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+8000000i",
        Down,
        Up,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+8000000i",
        Up,
        Down,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+8000000i",
        Nearest,
        Nearest,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "0.f8+1.808E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.0+1.800E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0+3.0E-8000000i",
        Down,
        Up,
        "0.f8+1.808E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0+3.0E-8000000i",
        Up,
        Down,
        "1.0+1.800E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "1.0+1.800E-8000000i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", Floor, Ceiling, "0.34+0.363i", Less, Greater);
    test("-1.0+1.0i", Ceiling, Floor, "0.36+0.362i", Greater, Less);
    test("-1.0+1.0i", Down, Up, "0.34+0.363i", Less, Greater);
    test("-1.0+1.0i", Up, Down, "0.36+0.362i", Greater, Less);
    test("-1.0+1.0i", Nearest, Nearest, "0.36+0.362i", Greater, Less);
    test(
        "-1.0+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-1.0+1.c10E-8i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.f8+1.c08E-8i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Down,
        Up,
        "-0.f8+1.c10E-8i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Up,
        Down,
        "-1.0+1.c08E-8i",
        Less,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-1.0+1.c10E-8i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-1.1+3.99E-8i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-1.0+3.98E-8i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Down,
        Up,
        "-1.0+3.99E-8i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Up,
        Down,
        "-1.1+3.98E-8i",
        Less,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-1.0+3.98E-8i",
        Greater,
        Less,
    );
    test("-1.0+4.0i", Floor, Ceiling, "-1.f+1.8b0i", Less, Greater);
    test("-1.0+4.0i", Ceiling, Floor, "-1.e+1.8a8i", Greater, Less);
    test("-1.0+4.0i", Down, Up, "-1.e+1.8b0i", Greater, Greater);
    test("-1.0+4.0i", Up, Down, "-1.f+1.8a8i", Less, Less);
    test(
        "-1.0+4.0i",
        Nearest,
        Nearest,
        "-1.e+1.8b0i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+8000000i",
        Floor,
        Ceiling,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+8000000i",
        Ceiling,
        Floor,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+8000000i",
        Down,
        Up,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+8000000i",
        Up,
        Down,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+8000000i",
        Nearest,
        Nearest,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "0.44+a.78E-8000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "0.48+a.74E-8000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Down,
        Up,
        "0.44+a.78E-8000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Up,
        Down,
        "0.48+a.74E-8000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "0.48+a.74E-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0i",
        Floor,
        Ceiling,
        "f.8E+7999999+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0i",
        Ceiling,
        Floor,
        "1.0E+8000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0i",
        Down,
        Up,
        "f.8E+7999999+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0i",
        Up,
        Down,
        "1.0E+8000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0i",
        Nearest,
        Nearest,
        "1.0E+8000000+1.000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "f.8E+7999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "1.0E+8000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308di",
        Down,
        Up,
        "f.8E+7999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308di",
        Up,
        Down,
        "1.0E+8000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "1.0E+8000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "f.8E+7999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "1.0E+8000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308ei",
        Down,
        Up,
        "f.8E+7999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308ei",
        Up,
        Down,
        "1.0E+8000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "1.0E+8000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+4.0i",
        Floor,
        Ceiling,
        "f.8E+7999999+4.00i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+4.0i",
        Ceiling,
        Floor,
        "1.0E+8000000+3.ffi",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+4.0i",
        Down,
        Up,
        "f.8E+7999999+4.00i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+4.0i",
        Up,
        Down,
        "1.0E+8000000+3.ffi",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+4.0i",
        Nearest,
        Nearest,
        "1.0E+8000000+4.00i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8000000-1.0E+8000000i",
        Floor,
        Ceiling,
        "f.8E+7999999-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000-1.0E+8000000i",
        Ceiling,
        Floor,
        "1.0E+8000000-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000-1.0E+8000000i",
        Down,
        Up,
        "f.8E+7999999-1.000E+8000000i",
        Less,
        Less,
    );
    test(
        "1.0E+8000000-1.0E+8000000i",
        Up,
        Down,
        "1.0E+8000000-f.fcE+7999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8000000-1.0E+8000000i",
        Nearest,
        Nearest,
        "1.0E+8000000-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Floor,
        Ceiling,
        "f.8E+7999999+3.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.0E+8000000+2.ffE-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Down,
        Up,
        "f.8E+7999999+3.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Up,
        Down,
        "1.0E+8000000+2.ffE-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+3.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E+8000000+3.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+8000000+1.0i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+1.0i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+1.0i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test("-1.0E+8000000+1.0i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "-1.0E+8000000+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308di",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308di",
        Up,
        Down,
        "-1.0E-268435456",
        Less,
        Less,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-1.1E+8000000+c.f0E-16i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-1.0E+8000000+c.ecE-16i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308ei",
        Down,
        Up,
        "-1.0E+8000000+c.f0E-16i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308ei",
        Up,
        Down,
        "-1.1E+8000000+c.ecE-16i",
        Less,
        Less,
    );
    test(
        "-1.0E+8000000+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-1.0E+8000000+c.ecE-16i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+4.0i",
        Floor,
        Ceiling,
        "-1.1E+8000000+0.dc0i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+4.0i",
        Ceiling,
        Floor,
        "-1.0E+8000000+0.dbci",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+4.0i",
        Down,
        Up,
        "-1.0E+8000000+0.dc0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+8000000+4.0i",
        Up,
        Down,
        "-1.1E+8000000+0.dbci",
        Less,
        Less,
    );
    test(
        "-1.0E+8000000+4.0i",
        Nearest,
        Nearest,
        "-1.0E+8000000+0.dbci",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000-1.0E+8000000i",
        Floor,
        Ceiling,
        "-1.1E+8000000-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000-1.0E+8000000i",
        Ceiling,
        Floor,
        "-1.0E+8000000-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000-1.0E+8000000i",
        Down,
        Up,
        "-1.0E+8000000-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000-1.0E+8000000i",
        Up,
        Down,
        "-1.1E+8000000-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000-1.0E+8000000i",
        Nearest,
        Nearest,
        "-1.0E+8000000-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+3.0E-8000000i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+3.0E-8000000i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+3.0E-8000000i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+3.0E-8000000i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+3.0E-8000000i",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+1.0i",
        Floor,
        Ceiling,
        "0.7c+0.5d2i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0i",
        Ceiling,
        Floor,
        "0.80+0.5d0i",
        Greater,
        Less,
    );
    test("-3.0E-8000000+1.0i", Down, Up, "0.7c+0.5d2i", Less, Greater);
    test("-3.0E-8000000+1.0i", Up, Down, "0.80+0.5d0i", Greater, Less);
    test(
        "-3.0E-8000000+1.0i",
        Nearest,
        Nearest,
        "0.7c+0.5d0i",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.50+1.560i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308di",
        Down,
        Up,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308di",
        Up,
        Down,
        "-0.54+1.560i",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-0.50+1.560i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308ei",
        Down,
        Up,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308ei",
        Up,
        Down,
        "-0.54+1.560i",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-0.50+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+4.0i",
        Floor,
        Ceiling,
        "-0.d0+2.10i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+4.0i",
        Ceiling,
        Floor,
        "-0.c8+2.0fi",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+4.0i",
        Down,
        Up,
        "-0.c8+2.10i",
        Greater,
        Greater,
    );
    test("-3.0E-8000000+4.0i", Up, Down, "-0.d0+2.0fi", Less, Less);
    test(
        "-3.0E-8000000+4.0i",
        Nearest,
        Nearest,
        "-0.c8+2.10i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000-1.0E+8000000i",
        Floor,
        Ceiling,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000-1.0E+8000000i",
        Ceiling,
        Floor,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000-1.0E+8000000i",
        Down,
        Up,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000-1.0E+8000000i",
        Up,
        Down,
        "-1.6E+6-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000-1.0E+8000000i",
        Nearest,
        Nearest,
        "-1.5E+6-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+3.0E-8000000i",
        Floor,
        Ceiling,
        "0.90+1.160E-8000000i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+3.0E-8000000i",
        Ceiling,
        Floor,
        "0.98+1.158E-8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+3.0E-8000000i",
        Down,
        Up,
        "0.90+1.160E-8000000i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+3.0E-8000000i",
        Up,
        Down,
        "0.98+1.158E-8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+3.0E-8000000i",
        Nearest,
        Nearest,
        "0.90+1.160E-8000000i",
        Less,
        Greater,
    );
    test("-1.0E+8000000", Floor, Ceiling, "0.0", Less, Equal);
    test(
        "-1.0E+8000000",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Equal,
    );
    test("-1.0E+8000000", Down, Up, "0.0", Less, Equal);
    test("-1.0E+8000000", Up, Down, "1.0E-268435456", Greater, Equal);
    test("-1.0E+8000000", Nearest, Nearest, "0.0", Less, Equal);
    test(
        "-Infinity+1.0E+8000000i",
        Floor,
        Ceiling,
        "-Infinity+1.000E+8000000i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+1.0E+8000000i",
        Ceiling,
        Floor,
        "-Infinity+f.fcE+7999999i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0E+8000000i",
        Down,
        Up,
        "-Infinity+1.000E+8000000i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+1.0E+8000000i",
        Up,
        Down,
        "-Infinity+f.fcE+7999999i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0E+8000000i",
        Nearest,
        Nearest,
        "-Infinity+1.000E+8000000i",
        Equal,
        Greater,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Ceiling,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Down,
        Up,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Up,
        Down,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
}

#[test]
fn test_wright_omega() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.wright_omega_assign();
        for z in [x.clone().wright_omega(), (&x).wright_omega(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.1143815368#27-1.239504889#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-Infinity+Infinity*i");
    test("NaN-Infinity*i", "NaN-Infinity*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-2.0#1i");
    test("Infinity+Infinity*i", "Infinity+Infinity*i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "0.0");
    test("-Infinity-0.0i", "-0.0i");
    test("-Infinity+1.0i", "0.0");
    test("-Infinity-Infinity*i", "-Infinity-Infinity*i");
    test("0.0", "0.50#1");
    test("-0.0", "0.50#1");
    test("-0.0i", "0.50#1-0.0i");
    test("-0.0-0.0i", "0.50#1-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "0.25#1");
    test("-1.0-0.0i", "0.25#1-0.0i");
    test("1.0i", "0.50#1+0.25#1i");
    test("-1.0i", "0.50#1-0.25#1i");
    test("-1.0+1.0i", "0.25#1+0.25#1i");
    test("-1.0-1.0i", "0.25#1-0.25#1i");
    test("-2.0", "0.12#1");
    test("-2.0-0.0i", "0.12#1-0.0i");
    test("-3.0-0.0i", "0.047#2-0.0i");
    test("-2.0+1.0i", "0.062#1+0.12#1i");
    test("2.0", "2.0#1");
    test("0.5-0.5i", "0.50#1-0.25#1i");
    test("-0.5", "0.50#1");
    test("3.0+4.0i", "2.0#2+3.0#2i");
    test("0.6+0.8i", "0.750#4+0.375#4i");
    test("-0.4+0.8i", "0.375#4+0.250#4i");
    test("2.0-2.0i", "1.0#1-1.0#1i");
    test("-1.5-1.5i", "0.062#2-0.19#2i");
    test("2.5i", "0.031#3+1.0#3i");
    test("-0.0-3.0i", "-0.25#2-1.0#2i");
    test("Infinity+1.0i", "Infinity+1.0#1i");
    test("-Infinity-1.0i", "-0.0i");
    test("2.0+Infinity*i", "-Infinity+Infinity*i");
    test("-2.0-Infinity*i", "-Infinity-Infinity*i");
    test("-Infinity+Infinity*i", "-Infinity+Infinity*i");
    test("1.0+0.0010i", "1.000#7+0.0005035#7i");
    test("-1.0+3.0i", "-0.75#2+0.25#2i");
    test("-1.0+3.25i", "-1.38#4+0.406#4i");
    test("-1.0-3.25i", "-1.38#4-0.406#4i");
    test("-20.0+1.0i", "1.2e-9#3+1.6e-9#3i");
    test("-1000.0+1.0i", "2.729e-435#7+4.301e-435#7i");
    test("-1000.0-4.0i", "-1008.0#7-0.8594#7i");
    test("1000.0+5.0i", "992.0#7+5.000#7i");
    test("2.0+100.0i", "-2.62#5+100.0#5i");
    test("-Infinity+2.0i", "-0.0");
    test("-Infinity-4.0i", "-Infinity-1.0#1i");
    test("-Infinity-3.0i", "-0.0-0.0i");
    test("Infinity-Infinity*i", "Infinity-Infinity*i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN");
    test("NaN+Infinity*i", "NaN+Infinity*i");
    test("-Infinity+NaN*i", "NaN+NaN*i");
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_helper(x: ComplexFloat) {
    let z = (&x).wright_omega();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.wright_omega_assign();
    for z_alt in [x.clone().wright_omega(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.wright_omega_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn wright_omega_properties() {
    complex_float_gen().test_properties(wright_omega_helper);
}

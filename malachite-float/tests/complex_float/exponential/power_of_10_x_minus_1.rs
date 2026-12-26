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
use malachite_base::num::exponential::traits::{PowerOf10XMinus1, PowerOf10XMinus1Assign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_7, complex_float_part_precs_gen,
    complex_float_rms_gen_var_6,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_power_of_10_x_minus_1_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.power_of_10_x_minus_1_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.power_of_10_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.power_of_10_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1+0.062#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1+0.031#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0#1+0.062#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0#1+0.031#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+0.062#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1+0.051938696063887667617832590441275#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1+0.051938696063887667617832590441226#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0#1+0.051938696063887667617832590441275#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0#1+0.051938696063887667617832590441226#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1+0.051938696063887667617832590441275#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.1538085103582600613151875883692#100+0.062#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.1538085103582600613151875883708#100+0.031#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.1538085103582600613151875883692#100+0.062#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.1538085103582600613151875883708#100+0.031#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.1538085103582600613151875883708#100+0.062#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.1538067#20+0.051938696063887672#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.1538086#20+0.051938696063887665#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.1538067#20+0.051938696063887672#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.1538086#20+0.051938696063887665#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.1538086#20+0.051938696063887665#53i",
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
        "NaN+NaN*i",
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
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "9.0000#10", Equal, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "9.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-0.90039#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90039#10-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6680#10+0.719#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.6680#10-0.750#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0664#10+0.0742#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0664#10-0.0781#5i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.99023#10", Less, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99023#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99902#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0059#10+0.00732#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "99.000#10", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.28809#10-3.00#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "2.2988e-30#10-2.37e-30#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.68359#10", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-978.00#10+208.0#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-2.2461#10+4.00#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1152#10+0.359#5i",
        Greater,
        Less,
    );
    test("5.0", 10, 5, Nearest, Floor, "99968.0#10", Less, Equal);
    test("-3.0", 10, 5, Nearest, Floor, "-0.99902#10", Less, Equal);
    test("0.5", 10, 5, Nearest, Floor, "2.1641#10", Greater, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-6.6796e999423#10+7.10e999423#5i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10+9.91e-999425#5i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("3.0", 10, 1, Exact, Exact, "999.00#10", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_power_of_10_x_minus_1_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.power_of_10_x_minus_1_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.power_of_10_x_minus_1_prec_ref(prec_re, prec_im),
                x.power_of_10_x_minus_1_prec(prec_re, prec_im),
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
        1,
        1,
        "1.0#1+0.062#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0#1+0.051938696063887667617832590441275#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.1538085103582600613151875883708#100+0.062#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.1538086#20+0.051938696063887665#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "-Infinity+Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.0000#10", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "9.0000#10", Equal, Equal);
    test("1.0-0.0i", 10, 5, "9.0000#10-0.0i", Equal, Equal);
    test("-1.0", 10, 5, "-0.90039#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.90039#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "-1.6680#10+0.750#5i", Greater, Greater);
    test("-1.0i", 10, 5, "-1.6680#10-0.750#5i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "-1.0664#10+0.0742#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-1.0664#10-0.0742#5i", Greater, Greater);
    test("-2.0", 10, 5, "-0.99023#10", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-0.99023#10-0.0i", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-0.99902#10-0.0i", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-1.0059#10+0.00732#5i", Greater, Less);
    test("2.0", 10, 5, "99.000#10", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.28809#10-2.88#5i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "2.2988e-30#10-2.27e-30#5i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.68359#10", Greater, Equal);
    test("3.0+4.0i", 10, 5, "-978.00#10+216.0#5i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "-2.2461#10+4.00#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "-1.1152#10+0.375#5i", Greater, Greater);
    test("5.0", 10, 5, "99968.0#10", Less, Equal);
    test("-3.0", 10, 5, "-0.99902#10", Less, Equal);
    test("0.5", 10, 5, "2.1641#10", Greater, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        "-6.6796e999423#10+7.49e999423#5i",
        Greater,
        Greater,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        "-1.0000#10+9.91e-999425#5i",
        Greater,
        Less,
    );
}

#[test]
fn test_power_of_10_x_minus_1_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.power_of_10_x_minus_1_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.power_of_10_x_minus_1_round_ref(rm_re, rm_im),
            x.power_of_10_x_minus_1_round(rm_re, rm_im),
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
        Floor,
        Ceiling,
        "1.153808504#27+0.05193869630#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.153808519#27+0.05193869583#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "1.153808504#27+0.05193869630#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.153808519#27+0.05193869583#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "1.153808504#27+0.05193869583#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
    test("-Infinity", Nearest, Floor, "-1.0#1", Equal, Equal);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity+1.0i", Nearest, Floor, "-1.0#1", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-1.0#1",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "8.0#1", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "8.0#1-0.0i", Less, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "-2.0#1+0.50#1i", Less, Less);
    test("-1.0i", Nearest, Floor, "-2.0#1-1.0#1i", Less, Less);
    test(
        "-1.0+1.0i",
        Nearest,
        Floor,
        "-1.0#1+0.062#1i",
        Greater,
        Less,
    );
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1-0.12#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-1.0#2-0.0i", Less, Equal);
    test(
        "-2.0+1.0i",
        Nearest,
        Floor,
        "-1.0#1+0.0039#1i",
        Greater,
        Less,
    );
    test("2.0", Nearest, Floor, "1.3e2#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.25#1-4.0#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "2.293e-30#7-2.317e-30#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "-1.0e3#2+1.9e2#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "-2.25#4+4.00#4i", Less, Less);
    test("-0.4+0.8i", Nearest, Floor, "-1.12#4+0.344#4i", Less, Less);
    test("5.0", Nearest, Floor, "9.8e4#3", Less, Equal);
    test("-3.0", Nearest, Floor, "-1.0#2", Less, Equal);
    test("0.5", Nearest, Floor, "2.0#1", Less, Equal);
    test(
        "1.0e6+1.0i",
        Nearest,
        Floor,
        "-6.704e999423#7+7.394e999423#7i",
        Less,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        Nearest,
        Floor,
        "-1.000#7+9.905e-999425#7i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec(0, 10);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec(10, 0);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_round(Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_round(Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_10_x_minus_1_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.power_of_10_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .power_of_10_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.power_of_10_x_minus_1_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .power_of_10_x_minus_1_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the imaginary part is that of the power
    let (power, _, o_im_alt) = ComplexFloat::power_of_10_of_complex_float_prec_round_ref(
        &x,
        prec_re,
        prec_im,
        if rm_re == Exact { Nearest } else { rm_re },
        rm_im,
    );
    assert_eq!(
        ComparableFloatRef(&z.imaginary),
        ComparableFloatRef(&power.imaginary)
    );
    assert_eq!(o_im, o_im_alt);
    // - agrees with the function of a `Float`, if the input is real
    if x.imaginary == 0u32 {
        let (real, o) = x.real.power_of_10_x_minus_1_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows or underflows
        if x.real.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .power_of_10_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
            if x.imaginary.get_exponent().is_none_or(|e| e > -1000) {
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(&z_alt),
                    ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
                );
                assert_eq!(o_re_alt, o_re);
                assert_eq!(o_im_alt, o_im);
            }
        }
    }
}

#[test]
fn power_of_10_x_minus_1_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_7()
        .test_properties(power_of_10_x_minus_1_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.power_of_10_x_minus_1_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().power_of_10_x_minus_1_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.power_of_10_x_minus_1_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.power_of_10_x_minus_1_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .power_of_10_x_minus_1_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_10_x_minus_1_prec_properties() {
    complex_float_part_precs_gen().test_properties(power_of_10_x_minus_1_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_round_helper(
    (x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.power_of_10_x_minus_1_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().power_of_10_x_minus_1_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.power_of_10_x_minus_1_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.power_of_10_x_minus_1_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate().power_of_10_x_minus_1_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_10_x_minus_1_round_properties() {
    complex_float_rms_gen_var_6().test_properties(power_of_10_x_minus_1_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn power_of_10_x_minus_1_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.power_of_10_x_minus_1_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "-2.cE-200000000+2.4eE-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "-2.aE-200000000+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "-2.aE-200000000+2.4eE-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "-2.cE-200000000+2.4dE-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "-2.aE-200000000+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "3.eE+2+9.00E-99999998i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "4.0E+2+8.fcE-99999998i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        Down,
        Up,
        "3.eE+2+9.00E-99999998i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        Up,
        Down,
        "4.0E+2+8.fcE-99999998i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "3.eE+2+9.00E-99999998i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "-0.e8-3.afE-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.e0-3.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Down,
        Up,
        "-0.e0-3.b0E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Up,
        Down,
        "-0.e8-3.afE-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "-0.e8-3.afE-100000001i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "60.0-e.64E-99999999i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "64.0-e.68E-99999999i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-100000000i",
        Down,
        Up,
        "60.0-e.68E-99999999i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-100000000i",
        Up,
        Down,
        "64.0-e.64E-99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "64.0-e.64E-99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.4E-100000000+2.4eE-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.6E-100000000+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "2.4E-100000000+2.4eE-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "2.6E-100000000+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.4E-100000000+2.4dE-100000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-2.6E-100000000+2.4eE-100000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-2.4E-100000000+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "-2.4E-100000000+2.4eE-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "-2.6E-100000000+2.4dE-100000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-2.4E-100000000+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-5.cE-200000001+2.4eE-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-5.8E-200000001+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "-5.8E-200000001+2.4eE-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "-5.cE-200000001+2.4dE-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-5.8E-200000001+2.4dE-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.2+7.4aE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.4+7.48E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Down,
        Up,
        "2.2+7.4aE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Up,
        Down,
        "2.4+7.48E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.2+7.48E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "-1.0E-268435456+2.4eE-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "-0.0+2.4dE-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "-0.0+2.4eE-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Up,
        Down,
        "-1.0E-268435456+2.4dE-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "-0.0+2.4dE-268435456i",
        Greater,
        Less,
    );
    test(
        "3fffffff.0+1.0i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "3fffffff.0+1.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.0+1.0i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "3fffffff.0+1.0i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "3fffffff.0+1.0i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "3fffffff.8+1.0i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "3fffffff.8+1.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.8+1.0i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "3fffffff.8+1.0i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "3fffffff.8+1.0i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-3fffffff.0+1.0i",
        Floor,
        Ceiling,
        "-1.1+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-3fffffff.0+1.0i", Ceiling, Floor, "-1.0", Greater, Less);
    test(
        "-3fffffff.0+1.0i",
        Down,
        Up,
        "-1.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-3fffffff.0+1.0i", Up, Down, "-1.1", Less, Less);
    test("-3fffffff.0+1.0i", Nearest, Nearest, "-1.0", Greater, Less);
    test(
        "-40000001.0+1.0i",
        Floor,
        Ceiling,
        "-1.1+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-40000001.0+1.0i", Ceiling, Floor, "-1.0", Greater, Less);
    test(
        "-40000001.0+1.0i",
        Down,
        Up,
        "-1.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-40000001.0+1.0i", Up, Down, "-1.1", Less, Less);
    test("-40000001.0+1.0i", Nearest, Nearest, "-1.0", Greater, Less);
    test(
        "-40000000.0+1.0E-10i",
        Floor,
        Ceiling,
        "-1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-40000000.0+1.0E-10i",
        Ceiling,
        Floor,
        "-0.f8",
        Greater,
        Less,
    );
    test(
        "-40000000.0+1.0E-10i",
        Down,
        Up,
        "-0.f8+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-40000000.0+1.0E-10i", Up, Down, "-1.0", Less, Less);
    test("-40000000.0+1.0E-10i", Nearest, Nearest, "-1.0", Less, Less);
    test(
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000-1.0i",
        Floor,
        Ceiling,
        "-1.1-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000-1.0i",
        Ceiling,
        Floor,
        "-1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000-1.0i",
        Down,
        Up,
        "-1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test("-1.0E+100000000-1.0i", Up, Down, "-1.1-0.0i", Less, Greater);
    test(
        "-1.0E+100000000-1.0i",
        Nearest,
        Nearest,
        "-1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8+4.0i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+8+4.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+8+4.0i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8+4.0i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0E+8+4.0i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8+4.0i",
        Floor,
        Ceiling,
        "-1.1+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-1.0E+8+4.0i", Ceiling, Floor, "-1.0", Greater, Less);
    test(
        "-1.0E+8+4.0i",
        Down,
        Up,
        "-1.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-1.0E+8+4.0i", Up, Down, "-1.1", Less, Less);
    test("-1.0E+8+4.0i", Nearest, Nearest, "-1.0", Greater, Less);
    test("1.0+1.0i", Floor, Ceiling, "-7.c+7.72i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "-7.8+7.70i", Greater, Less);
    test("1.0+1.0i", Down, Up, "-7.8+7.72i", Greater, Greater);
    test("1.0+1.0i", Up, Down, "-7.c+7.70i", Less, Less);
    test("1.0+1.0i", Nearest, Nearest, "-7.c+7.70i", Less, Less);
    test("1.8-0.0i", Floor, Ceiling, "1e.0-0.0i", Less, Equal);
    test("1.8-0.0i", Ceiling, Floor, "1f.0-0.0i", Greater, Equal);
    test("1.8-0.0i", Down, Up, "1e.0-0.0i", Less, Equal);
    test("1.8-0.0i", Up, Down, "1f.0-0.0i", Greater, Equal);
    test("1.8-0.0i", Nearest, Nearest, "1f.0-0.0i", Greater, Equal);
}

#[test]
fn test_power_of_10_x_minus_1() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.power_of_10_x_minus_1_assign();
        for z in [(&x).power_of_10_x_minus_1(), x.power_of_10_x_minus_1(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "1.153808504#27+0.05193869583#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "-Infinity+Infinity*i");
    test("Infinity+Infinity*i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "-1.0#1");
    test("-Infinity-0.0i", "-1.0#1-0.0i");
    test("-Infinity+1.0i", "-1.0#1");
    test("-Infinity-Infinity*i", "-1.0#1");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "8.0#1");
    test("1.0-0.0i", "8.0#1-0.0i");
    test("-1.0", "-1.0#1");
    test("-1.0-0.0i", "-1.0#1-0.0i");
    test("1.0i", "-2.0#1+0.50#1i");
    test("-1.0i", "-2.0#1-0.50#1i");
    test("-1.0+1.0i", "-1.0#1+0.062#1i");
    test("-1.0-1.0i", "-1.0#1-0.062#1i");
    test("-2.0", "-1.0#1");
    test("-2.0-0.0i", "-1.0#1-0.0i");
    test("-3.0-0.0i", "-1.0#2-0.0i");
    test("-2.0+1.0i", "-1.0#1+0.0078#1i");
    test("2.0", "1.3e2#1");
    test("0.5-0.5i", "0.25#1-2.0#1i");
    test("1.0e-30-1.0e-30i", "2.293e-30#7-2.293e-30#7i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "-1.0e3#2+1.9e2#2i");
    test("0.6+0.8i", "-2.25#4+4.00#4i");
    test("-0.4+0.8i", "-1.12#4+0.375#4i");
}

#[test]
fn power_of_10_x_minus_1_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).power_of_10_x_minus_1();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().power_of_10_x_minus_1()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.power_of_10_x_minus_1_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.power_of_10_x_minus_1_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

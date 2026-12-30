// Copyright © 2026 Mikhail Hogrefe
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
use malachite_base::num::gamma::traits::{ReciprocalGamma, ReciprocalGammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen,
    complex_float_reciprocal_gamma_part_precs_and_rms_gen, complex_float_reciprocal_gamma_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_reciprocal_gamma_prec_round() {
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
        let (o_re_1, o_im_1) =
            z_1.reciprocal_gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.reciprocal_gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "32.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "64.0#1-16.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "32.0#1-16.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "64.0#1-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "32.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "32.0#1-8.3804804911375822899348986140825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "64.0#1-8.3804804911375822899348986140951#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "32.0#1-8.3804804911375822899348986140951#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "64.0#1-8.3804804911375822899348986140825#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "32.0#1-8.3804804911375822899348986140951#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "32.614967522841178507960200144056#100-8.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "32.614967522841178507960200144107#100-16.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "32.614967522841178507960200144056#100-16.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "32.614967522841178507960200144107#100-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "32.614967522841178507960200144107#100-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "32.614929#20-8.3804804911375808#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "32.614990#20-8.3804804911375825#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "32.614929#20-8.3804804911375825#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "32.614990#20-8.3804804911375808#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "32.614990#20-8.3804804911375825#53i",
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
    test("Infinity", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
    test("-1.0", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.56934#10+1.81#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.56934#10-1.88#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2617#10-2.50#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2617#10+2.38#5i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.9219#10+3.50#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0000#10-0.0i", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.65332#10-0.625#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.9840e-31#10-1.04e-30#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.28223#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.17529#10+5.75#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.0957#10+1.00#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2676#10+0.422#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.95703#10+2.75#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "5.4922#10+13.0#5i",
        Greater,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "16.531#10+27.0#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "66.875#10-40.0#5i",
        Greater,
        Less,
    );
    test("Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
        "1.6875#10+12.5#5i",
        Less,
        Less,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6875#10-13.0#5i",
        Less,
        Less,
    );
    test(
        "0.5+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "42.312#10-14.0#5i",
        Greater,
        Less,
    );
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "19.469#10-136.0#5i",
        Less,
        Less,
    );
    test("1.0+0.0i", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.4375-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1289#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.46875-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1289#10",
        Less,
        Equal,
    );
    test(
        "1.453125+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1289#10",
        Less,
        Equal,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-4.73e-11#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "-4.2285e-21#10-1.02e-10#5i",
        Greater,
        Less,
    );
    test("-7.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.28223#10",
        Less,
        Equal,
    );
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.28223#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.42334#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.625+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.42822#10",
        Less,
        Equal,
    );
    test(
        "-2.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.57422#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99512#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.1619e11#10+9.62e11#5i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "8.2141e-32#10-1.29e-31#5i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1425e32#10+1.12e32#5i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.7735e14#10-7.39e14#5i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "6.2317e-363#10-4.31e-363#5i",
        Greater,
        Less,
    );
    test(
        "-Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "4.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
    test("Infinity+4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("-2.0+0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-7.0+0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-10.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.1619e11#10-9.96e11#5i",
        Greater,
        Less,
    );
    test(
        "4.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10",
        Equal,
        Equal,
    );
    test(
        "20.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "8.2264e-18#10",
        Greater,
        Equal,
    );
    test(
        "0.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.27588#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0",
        20,
        20,
        Exact,
        Exact,
        "0.50000000#20-0.0i",
        Equal,
        Equal,
    );
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "-0.0i", Equal, Equal);
    test("Infinity+2.0i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_reciprocal_gamma_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.reciprocal_gamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().reciprocal_gamma_prec(prec_re, prec_im),
                x.reciprocal_gamma_prec_ref(prec_re, prec_im),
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
        "32.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "32.0#1-8.3804804911375822899348986140951#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "32.614967522841178507960200144107#100-8.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "32.614990#20-8.3804804911375825#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", 10, 5, "-0.0i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0i", 10, 5, "-0.56934#10+1.81#5i", Greater, Less);
    test("-1.0i", 10, 5, "-0.56934#10-1.81#5i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "-1.2617#10-2.38#5i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-1.2617#10+2.38#5i", Less, Less);
    test("-2.0", 10, 5, "0.0", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "4.9219#10+3.50#5i", Less, Less);
    test("2.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.65332#10-0.625#5i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.28223#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.17529#10+5.75#5i", Less, Less);
    test("0.6+0.8i", 10, 5, "1.0957#10+1.00#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "-1.2676#10+0.422#5i", Greater, Less);
    test("2.0-2.0i", 10, 5, "0.95703#10+2.75#5i", Less, Less);
    test("-1.5-1.5i", 10, 5, "5.4922#10+13.0#5i", Greater, Less);
    test("2.5i", 10, 5, "16.531#10+27.0#5i", Less, Less);
    test("-0.0-3.0i", 10, 5, "66.875#10-38.0#5i", Greater, Greater);
    test("Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 5, "1.6875#10+13.0#5i", Less, Greater);
    test("-2.0i", 10, 5, "1.6875#10-13.0#5i", Less, Less);
    test("0.5+3.0i", 10, 5, "42.312#10-13.5#5i", Greater, Greater);
    test("-0.5-3.0i", 10, 5, "19.469#10-136.0#5i", Less, Less);
    test("1.0+0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("1.4375-0.0i", 10, 5, "1.1289#10-0.0i", Greater, Equal);
    test("1.46875-0.0i", 10, 5, "1.1289#10", Less, Equal);
    test("1.453125+0.0i", 10, 5, "1.1289#10", Less, Equal);
    test("2.0-0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        "0.50000#10-4.55e-11#5i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        "-4.2285e-21#10-1.02e-10#5i",
        Greater,
        Less,
    );
    test("-7.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "-0.28223#10", Less, Equal);
    test("-0.5-0.0i", 10, 5, "-0.28223#10-0.0i", Less, Equal);
    test("-1.5+0.0i", 10, 5, "0.42334#10-0.0i", Greater, Equal);
    test("-1.625+0.0i", 10, 5, "0.42822#10", Less, Equal);
    test("-2.25-0.0i", 10, 5, "-0.57422#10-0.0i", Less, Equal);
    test("-2.75+0.0i", 10, 5, "-0.99512#10-0.0i", Greater, Equal);
    test(
        "-10.0+5.0i",
        10,
        5,
        "-7.1619e11#10+9.96e11#5i",
        Greater,
        Greater,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        "8.2141e-32#10-1.23e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        "-1.1425e32#10+1.17e32#5i",
        Less,
        Greater,
    );
    test("4.0+30.0i", 10, 5, "-2.7735e14#10-7.39e14#5i", Less, Less);
    test(
        "200.0-100.0i",
        10,
        5,
        "6.2317e-363#10-4.08e-363#5i",
        Greater,
        Greater,
    );
    test("-Infinity+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+4.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-4.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-2.0+0.0i", 10, 5, "0.0", Equal, Equal);
    test("-7.0+0.0i", 10, 5, "-0.0i", Equal, Equal);
    test(
        "-10.0-5.0i",
        10,
        5,
        "-7.1619e11#10-9.96e11#5i",
        Greater,
        Less,
    );
    test("4.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0-0.0i", 10, 5, "0.50000#10", Equal, Equal);
    test("20.0-0.0i", 10, 5, "8.2264e-18#10", Greater, Equal);
    test("0.25-0.0i", 10, 5, "0.27588#10-0.0i", Greater, Equal);
}

#[test]
fn test_reciprocal_gamma_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.reciprocal_gamma_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().reciprocal_gamma_round(rm_re, rm_im),
            x.reciprocal_gamma_round_ref(rm_re, rm_im),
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
        "32.61496735#27-8.380480409#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "32.61496782#27-8.380480528#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "32.61496735#27-8.380480528#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "32.61496782#27-8.380480409#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "32.61496735#27-8.380480528#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("1.0i", Nearest, Floor, "-0.50#1+1.0#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "-0.50#1-2.0#1i", Greater, Less);
    test("-1.0+1.0i", Nearest, Floor, "-1.0#1-4.0#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1+2.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-3.0-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0+1.0i", Nearest, Floor, "4.0#1+2.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-1.0#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-1.011e-30#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.25#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "0.19#2+4.0#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "1.12#4+1.00#4i", Greater, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-1.25#4+0.406#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", Nearest, Floor, "1.0#1+2.0#1i", Greater, Less);
    test("-1.5-1.5i", Nearest, Floor, "6.0#2+12.0#2i", Greater, Less);
    test("2.5i", Nearest, Floor, "16.0#3+24.0#3i", Less, Less);
    test("-0.0-3.0i", Nearest, Floor, "64.0#2-48.0#2i", Less, Less);
    test("Infinity+1.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0i", Nearest, Floor, "2.0#1+8.0#1i", Greater, Less);
    test("-2.0i", Nearest, Floor, "2.0#1-16.0#1i", Greater, Less);
    test("0.5+3.0i", Nearest, Floor, "48.0#2-16.0#2i", Greater, Less);
    test("-0.5-3.0i", Nearest, Floor, "16.0#2-1.9e2#2i", Less, Less);
    test("1.0+0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.4375-0.0i", Nearest, Floor, "1.12#5-0.0i", Less, Equal);
    test("1.46875-0.0i", Nearest, Floor, "1.12#6", Less, Equal);
    test("1.453125+0.0i", Nearest, Floor, "1.125#7", Less, Equal);
    test("2.0-0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        Nearest,
        Floor,
        "0.5000#7-4.638e-11#7i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        Nearest,
        Floor,
        "-4.235e-21#7-1.010e-10#7i",
        Less,
        Less,
    );
    test("-7.0-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.5+0.0i", Nearest, Floor, "-0.25#1", Greater, Equal);
    test("-0.5-0.0i", Nearest, Floor, "-0.25#1-0.0i", Greater, Equal);
    test("-1.5+0.0i", Nearest, Floor, "0.38#2-0.0i", Less, Equal);
    test("-1.625+0.0i", Nearest, Floor, "0.438#4", Greater, Equal);
    test(
        "-2.25-0.0i",
        Nearest,
        Floor,
        "-0.562#4-0.0i",
        Greater,
        Equal,
    );
    test("-2.75+0.0i", Nearest, Floor, "-1.00#4-0.0i", Less, Equal);
    test(
        "-10.0+5.0i",
        Nearest,
        Floor,
        "-6.9e11#3+9.6e11#3i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        Nearest,
        Floor,
        "8.01e-32#4-1.36e-31#4i",
        Less,
        Less,
    );
    test(
        "-30.25+0.125i",
        Nearest,
        Floor,
        "-1.141e32#7+1.141e32#7i",
        Greater,
        Less,
    );
    test(
        "4.0+30.0i",
        Nearest,
        Floor,
        "-2.81e14#4-7.74e14#4i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        Nearest,
        Floor,
        "6.13e-363#5-4.31e-363#5i",
        Less,
        Less,
    );
    test("-Infinity+4.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
    test("Infinity+4.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-4.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-2.0+0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-7.0+0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-10.0-5.0i",
        Nearest,
        Floor,
        "-6.9e11#3-1.1e12#3i",
        Greater,
        Less,
    );
    test("4.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-4.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3.0-0.0i", Nearest, Floor, "0.50#2", Equal, Equal);
    test("20.0-0.0i", Nearest, Floor, "8.7e-18#3", Greater, Equal);
    test("0.25-0.0i", Nearest, Floor, "0.25#1-0.0i", Less, Equal);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_round(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_round(Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.reciprocal_gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.reciprocal_gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.real.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 {
        // - the real part agrees with the real function on the real axis
        let (y, o) = x.real.reciprocal_gamma_prec_round_ref(prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real.is_nan(), y.is_nan());
        if !y.is_nan() {
            assert_eq!(z.real, y);
        }
        if !y.is_nan() {
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
    if x.real.lt_abs(&1000000u32) && x.imaginary.lt_abs(&1000000u32) && x != 0u32 {
        // - agrees with `ComplexBigExponentFloat`, if there is no overflow or underflow
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        if !z.real.is_nan() {
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn reciprocal_gamma_prec_round_properties() {
    complex_float_reciprocal_gamma_part_precs_and_rms_gen()
        .test_properties(reciprocal_gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.reciprocal_gamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.reciprocal_gamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().reciprocal_gamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.reciprocal_gamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn reciprocal_gamma_prec_properties() {
    complex_float_part_precs_gen().test_properties(reciprocal_gamma_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.reciprocal_gamma_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.reciprocal_gamma_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().reciprocal_gamma_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.reciprocal_gamma_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn reciprocal_gamma_round_properties() {
    complex_float_reciprocal_gamma_rms_gen().test_properties(reciprocal_gamma_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn reciprocal_gamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_gamma_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long for some of the inputs that are very large.
        if !s.contains("E+") {
            oracle_row!(
                "azurite",
                "az_complex_float",
                "({:#x}).reciprocal_gamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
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
    test("1.0E-8000000", Floor, Ceiling, "1.0E-8000000", Less, Equal);
    test(
        "1.0E-8000000",
        Ceiling,
        Floor,
        "1.1E-8000000",
        Greater,
        Equal,
    );
    test("1.0E-8000000", Down, Up, "1.0E-8000000", Less, Equal);
    test("1.0E-8000000", Up, Down, "1.1E-8000000", Greater, Equal);
    test(
        "1.0E-8000000",
        Nearest,
        Nearest,
        "1.0E-8000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-8000000",
        Floor,
        Ceiling,
        "-1.0E-8000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-8000000",
        Ceiling,
        Floor,
        "-f.8E-8000001",
        Greater,
        Equal,
    );
    test("-1.0E-8000000", Down, Up, "-f.8E-8000001", Greater, Equal);
    test("-1.0E-8000000", Up, Down, "-1.0E-8000000", Less, Equal);
    test(
        "-1.0E-8000000",
        Nearest,
        Nearest,
        "-1.0E-8000000",
        Less,
        Equal,
    );
    test(
        "1.0E-8000000i",
        Floor,
        Ceiling,
        "-9.8E-16000001+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Ceiling,
        Floor,
        "-9.0E-16000001+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000i",
        Down,
        Up,
        "-9.0E-16000001+1.008E-8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Up,
        Down,
        "-9.8E-16000001+1.000E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-8000000i",
        Nearest,
        Nearest,
        "-9.0E-16000001+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.0E-8000000+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.1E-8000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Down,
        Up,
        "1.0E-8000000+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Up,
        Down,
        "1.1E-8000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-8000000+1.000E-8000000i",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Floor,
        Ceiling,
        "-3.0E-8000000+1.000E-8000001i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Ceiling,
        Floor,
        "-2.eE-8000000+f.fcE-8000002i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Down,
        Up,
        "-2.eE-8000000+1.000E-8000001i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Up,
        Down,
        "-3.0E-8000000+f.fcE-8000002i",
        Less,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Nearest,
        Nearest,
        "-3.0E-8000000+1.000E-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Floor,
        Ceiling,
        "f.8E-8000002-7.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Ceiling,
        Floor,
        "1.0E-8000001-7.02E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Down,
        Up,
        "f.8E-8000002-7.02E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Up,
        Down,
        "1.0E-8000001-7.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-8000001-7.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.0+9.40E-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.1+9.3cE-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Down,
        Up,
        "1.0+9.40E-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Up,
        Down,
        "1.1+9.3cE-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0+9.3cE-8000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.0-6.c2E-8000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.1-6.c4E-8000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Down,
        Up,
        "1.0-6.c4E-8000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Up,
        Down,
        "1.1-6.c2E-8000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0-6.c4E-8000001i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.0058+a.a8E-8000003i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.005c+a.a4E-8000003i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Down,
        Up,
        "0.0058+a.a8E-8000003i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Up,
        Down,
        "0.005c+a.a4E-8000003i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.005c+a.a8E-8000003i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-7.0E-16000001-1.000E-8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-6.cE-16000001-1.008E-8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-8000000i",
        Down,
        Up,
        "-6.cE-16000001-1.008E-8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-8000000i",
        Up,
        Down,
        "-7.0E-16000001-1.000E-8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-6.cE-16000001-1.000E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "-3.eE-16000000-3.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "-3.cE-16000000-3.01E-8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Down,
        Up,
        "-3.cE-16000000-3.01E-8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Up,
        Down,
        "-3.eE-16000000-3.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "-3.cE-16000000-3.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.dE-16000000-2.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.eE-16000000-2.01E-8000000i",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-8000000i",
        Down,
        Up,
        "1.dE-16000000-2.01E-8000000i",
        Less,
        Less,
    );
    test(
        "-2.0-1.0E-8000000i",
        Up,
        Down,
        "1.eE-16000000-2.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.eE-16000000-2.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-7.cE-16000000-6.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-7.8E-16000000-6.02E-8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-8000000i",
        Down,
        Up,
        "-7.8E-16000000-6.02E-8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-8000000i",
        Up,
        Down,
        "-7.cE-16000000-6.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-7.8E-16000000-6.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.90+1.1c0E-8000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "0.98+1.1b8E-8000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Down,
        Up,
        "0.90+1.1c0E-8000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Up,
        Down,
        "0.98+1.1b8E-8000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "0.90+1.1b8E-8000000i",
        Less,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.4c+2.a3E-8000002i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.48+2.a2E-8000002i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Down,
        Up,
        "-0.48+2.a3E-8000002i",
        Greater,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Up,
        Down,
        "-0.4c+2.a2E-8000002i",
        Less,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.48+2.a3E-8000002i",
        Greater,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.1E+3+2.45E-7999997i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.2E+3+2.44E-7999997i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-8000000i",
        Down,
        Up,
        "1.1E+3+2.45E-7999997i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Up,
        Down,
        "1.2E+3+2.44E-7999997i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.1E+3+2.45E-7999997i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.2-7.84E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.3-7.86E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Down,
        Up,
        "1.2-7.86E-8000014i",
        Less,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Up,
        Down,
        "1.3-7.84E-8000014i",
        Greater,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.2-7.84E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.2+9.f8E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.3+9.f4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Down,
        Up,
        "1.2+9.f8E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Up,
        Down,
        "1.3+9.f4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.2+9.f8E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Floor,
        Ceiling,
        "-0.98+1.d50i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Ceiling,
        Floor,
        "-0.90+1.d48i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0i",
        Down,
        Up,
        "-0.90+1.d50i",
        Greater,
        Greater,
    );
    test("1.0E-8000000+1.0i", Up, Down, "-0.98+1.d48i", Less, Less);
    test(
        "1.0E-8000000+1.0i",
        Nearest,
        Nearest,
        "-0.90+1.d48i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Floor,
        Ceiling,
        "4.0E-6+4.02E-6i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Ceiling,
        Floor,
        "4.4E-6+4.00E-6i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Down,
        Up,
        "4.0E-6+4.02E-6i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Up,
        Down,
        "4.4E-6+4.00E-6i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Nearest,
        Nearest,
        "4.0E-6+4.00E-6i",
        Less,
        Less,
    );
    test(
        "0.000004i",
        Floor,
        Ceiling,
        "-9.8E-12+4.02E-6i",
        Less,
        Greater,
    );
    test(
        "0.000004i",
        Ceiling,
        Floor,
        "-9.0E-12+4.00E-6i",
        Greater,
        Less,
    );
    test("0.000004i", Down, Up, "-9.0E-12+4.02E-6i", Greater, Greater);
    test("0.000004i", Up, Down, "-9.8E-12+4.00E-6i", Less, Less);
    test(
        "0.000004i",
        Nearest,
        Nearest,
        "-9.0E-12+4.00E-6i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0i",
        Floor,
        Ceiling,
        "-0.98+1.d50i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0i",
        Ceiling,
        Floor,
        "-0.90+1.d48i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0i", Down, Up, "-0.90+1.d50i", Greater, Greater);
    test("1.0E-10+1.0i", Up, Down, "-0.98+1.d48i", Less, Less);
    test(
        "1.0E-10+1.0i",
        Nearest,
        Nearest,
        "-0.90+1.d48i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E+268435000+1.0i", Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "1.0E+268435000+1.0i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435000+1.0i",
        Up,
        Down,
        "-1.0E-268435456",
        Less,
        Less,
    );
    test(
        "1.0E+268435000+1.0i",
        Nearest,
        Nearest,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Floor,
        Ceiling,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Ceiling,
        Floor,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+100+1.0E+90i",
        Down,
        Up,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+100+1.0E+90i",
        Up,
        Down,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+100i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+100i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+100i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+100i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+100i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+100i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+100i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+100i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+100i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test("a.0E+20+3.0i", Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "a.0E+20+3.0i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("a.0E+20+3.0i", Up, Down, "-1.0E-268435456", Less, Less);
    test("a.0E+20+3.0i", Nearest, Nearest, "-0.0", Greater, Less);
    test(
        "1.0E+7+1.0E+8i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Floor,
        Ceiling,
        "1.2",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Ceiling,
        Floor,
        "1.3",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Down,
        Up,
        "1.2",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Up,
        Down,
        "1.3",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Nearest,
        Nearest,
        "1.2",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Floor,
        Ceiling,
        "-0.4c-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Ceiling,
        Floor,
        "-0.48-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Down,
        Up,
        "-0.48-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Up,
        Down,
        "-0.4c-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Nearest,
        Nearest,
        "-0.48-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Floor,
        Ceiling,
        "0.6c",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Ceiling,
        Floor,
        "0.70",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Down,
        Up,
        "0.6c",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Up,
        Down,
        "0.70",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Nearest,
        Nearest,
        "0.70",
        Greater,
        Equal,
    );
    test("-28.4+0.0i", Floor, Ceiling, "-5.4E+39", Less, Equal);
    test("-28.4+0.0i", Ceiling, Floor, "-5.0E+39", Greater, Equal);
    test("-28.4+0.0i", Down, Up, "-5.0E+39", Greater, Equal);
    test("-28.4+0.0i", Up, Down, "-5.4E+39", Less, Equal);
    test("-28.4+0.0i", Nearest, Nearest, "-5.0E+39", Greater, Equal);
    test("30.8+0.0i", Floor, Ceiling, "e.0E-51-0.0i", Less, Equal);
    test("30.8+0.0i", Ceiling, Floor, "e.8E-51-0.0i", Greater, Equal);
    test("30.8+0.0i", Down, Up, "e.0E-51-0.0i", Less, Equal);
    test("30.8+0.0i", Up, Down, "e.8E-51-0.0i", Greater, Equal);
    test(
        "30.8+0.0i",
        Nearest,
        Nearest,
        "e.8E-51-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Floor,
        Ceiling,
        "1.2-0.0i",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Ceiling,
        Floor,
        "1.3-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Down,
        Up,
        "1.2-0.0i",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Up,
        Down,
        "1.3-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Nearest,
        Nearest,
        "1.2-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Floor,
        Ceiling,
        "-0.4c",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Ceiling,
        Floor,
        "-0.48",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Down,
        Up,
        "-0.48",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Up,
        Down,
        "-0.4c",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Nearest,
        Nearest,
        "-0.48",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Floor,
        Ceiling,
        "0.6c-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Ceiling,
        Floor,
        "0.70-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Down,
        Up,
        "0.6c-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Up,
        Down,
        "0.70-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Nearest,
        Nearest,
        "0.70-0.0i",
        Greater,
        Equal,
    );
    test("-28.4-0.0i", Floor, Ceiling, "-5.4E+39-0.0i", Less, Equal);
    test(
        "-28.4-0.0i",
        Ceiling,
        Floor,
        "-5.0E+39-0.0i",
        Greater,
        Equal,
    );
    test("-28.4-0.0i", Down, Up, "-5.0E+39-0.0i", Greater, Equal);
    test("-28.4-0.0i", Up, Down, "-5.4E+39-0.0i", Less, Equal);
    test(
        "-28.4-0.0i",
        Nearest,
        Nearest,
        "-5.0E+39-0.0i",
        Greater,
        Equal,
    );
    test("30.8-0.0i", Floor, Ceiling, "e.0E-51", Less, Equal);
    test("30.8-0.0i", Ceiling, Floor, "e.8E-51", Greater, Equal);
    test("30.8-0.0i", Down, Up, "e.0E-51", Less, Equal);
    test("30.8-0.0i", Up, Down, "e.8E-51", Greater, Equal);
    test("30.8-0.0i", Nearest, Nearest, "e.8E-51", Greater, Equal);
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Floor,
        Ceiling,
        "8.8E-312+1.068E-312i",
        Less,
        Greater,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Ceiling,
        Floor,
        "9.0E-312+1.060E-312i",
        Greater,
        Less,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Down,
        Up,
        "8.8E-312+1.068E-312i",
        Less,
        Greater,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Up,
        Down,
        "9.0E-312+1.060E-312i",
        Greater,
        Less,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        Nearest,
        "8.8E-312+1.068E-312i",
        Less,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.0E-4000000+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.1E-4000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Down,
        Up,
        "1.0E-4000000+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Up,
        Down,
        "1.1E-4000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-4000000+1.000E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Floor,
        Ceiling,
        "1.0E-4000000+7.02E-8000003i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Ceiling,
        Floor,
        "1.1E-4000000+7.00E-8000003i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Down,
        Up,
        "1.0E-4000000+7.02E-8000003i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Up,
        Down,
        "1.1E-4000000+7.00E-8000003i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+7.0E-8000003i",
        Nearest,
        Nearest,
        "1.0E-4000000+7.00E-8000003i",
        Less,
        Less,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.34+1.260E-8000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Ceiling,
        Floor,
        "0.36+1.258E-8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Down,
        Up,
        "0.34+1.260E-8000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Up,
        Down,
        "0.36+1.258E-8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-1+1.0E-8000000i",
        Nearest,
        Nearest,
        "0.34+1.258E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Floor,
        Ceiling,
        "1.0E-4000000+1.008E-6000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Ceiling,
        Floor,
        "1.1E-4000000+1.000E-6000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Down,
        Up,
        "1.0E-4000000+1.008E-6000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Up,
        Down,
        "1.1E-4000000+1.000E-6000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-6000000i",
        Nearest,
        Nearest,
        "1.0E-4000000+1.000E-6000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10+1.0E-20i",
        Floor,
        Ceiling,
        "1.0E-10+1.008E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Ceiling,
        Floor,
        "1.1E-10+1.000E-20i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-20i",
        Down,
        Up,
        "1.0E-10+1.008E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Up,
        Down,
        "1.1E-10+1.000E-20i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-20i",
        Nearest,
        Nearest,
        "1.0E-10+1.000E-20i",
        Less,
        Less,
    );
    test(
        "1.0E-10+1.0E-18i",
        Floor,
        Ceiling,
        "1.0E-10+1.008E-18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Ceiling,
        Floor,
        "1.1E-10+1.000E-18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-18i",
        Down,
        Up,
        "1.0E-10+1.008E-18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Up,
        Down,
        "1.1E-10+1.000E-18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-18i",
        Nearest,
        Nearest,
        "1.0E-10+1.000E-18i",
        Less,
        Less,
    );
    test(
        "3.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.7c+7.62E-8000001i",
        Less,
        Greater,
    );
    test(
        "3.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.80+7.60E-8000001i",
        Greater,
        Less,
    );
    test(
        "3.0-1.0E-8000000i",
        Down,
        Up,
        "0.7c+7.62E-8000001i",
        Less,
        Greater,
    );
    test(
        "3.0-1.0E-8000000i",
        Up,
        Down,
        "0.80+7.60E-8000001i",
        Greater,
        Less,
    );
    test(
        "3.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.80+7.62E-8000001i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.2a-3.59E-8000001i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "0.2c-3.5aE-8000001i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-8000000i",
        Down,
        Up,
        "0.2a-3.5aE-8000001i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-8000000i",
        Up,
        Down,
        "0.2c-3.59E-8000001i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "0.2a-3.5aE-8000001i",
        Less,
        Less,
    );
    test(
        "-6.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "5.4E-15999998+2.d0E-7999998i",
        Less,
        Greater,
    );
    test(
        "-6.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "5.8E-15999998+2.cfE-7999998i",
        Greater,
        Less,
    );
    test(
        "-6.0+1.0E-8000000i",
        Down,
        Up,
        "5.4E-15999998+2.d0E-7999998i",
        Less,
        Greater,
    );
    test(
        "-6.0+1.0E-8000000i",
        Up,
        Down,
        "5.8E-15999998+2.cfE-7999998i",
        Greater,
        Less,
    );
    test(
        "-6.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "5.4E-15999998+2.d0E-7999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "-7.4E-15999998-1.680E-7999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "-7.0E-15999998-1.688E-7999998i",
        Greater,
        Less,
    );
    test(
        "-5.0+3.0E-8000000i",
        Down,
        Up,
        "-7.0E-15999998-1.688E-7999998i",
        Greater,
        Less,
    );
    test(
        "-5.0+3.0E-8000000i",
        Up,
        Down,
        "-7.4E-15999998-1.680E-7999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "-7.4E-15999998-1.680E-7999998i",
        Less,
        Greater,
    );
    test(
        "-20.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "b.0E-15999971+3.2bE-7999971i",
        Less,
        Greater,
    );
    test(
        "-20.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "b.8E-15999971+3.2aE-7999971i",
        Greater,
        Less,
    );
    test(
        "-20.0+1.0E-8000000i",
        Down,
        Up,
        "b.0E-15999971+3.2bE-7999971i",
        Less,
        Greater,
    );
    test(
        "-20.0+1.0E-8000000i",
        Up,
        Down,
        "b.8E-15999971+3.2aE-7999971i",
        Greater,
        Less,
    );
    test(
        "-20.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "b.0E-15999971+3.2bE-7999971i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Floor,
        Ceiling,
        "1.0E-4000000+1.008E-5000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Ceiling,
        Floor,
        "1.1E-4000000+1.000E-5000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Down,
        Up,
        "1.0E-4000000+1.008E-5000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Up,
        Down,
        "1.1E-4000000+1.000E-5000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Nearest,
        Nearest,
        "1.0E-4000000+1.000E-5000000i",
        Less,
        Less,
    );
}

#[test]
fn test_reciprocal_gamma() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.reciprocal_gamma_assign();
        for z in [x.clone().reciprocal_gamma(), (&x).reciprocal_gamma(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "32.61496735#27-8.380480528#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "-0.0i");
    test("Infinity-0.0i", "0.0");
    test("Infinity-2.0i", "-0.0i");
    test("Infinity+Infinity*i", "NaN+NaN*i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN+NaN*i");
    test("-Infinity-0.0i", "NaN+NaN*i");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "NaN+NaN*i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "-0.0i");
    test("-1.0-0.0i", "0.0");
    test("1.0i", "-0.50#1+2.0#1i");
    test("-1.0i", "-0.50#1-2.0#1i");
    test("-1.0+1.0i", "-1.0#1-2.0#1i");
    test("-1.0-1.0i", "-1.0#1+2.0#1i");
    test("-2.0", "0.0");
    test("-2.0-0.0i", "-0.0i");
    test("-3.0-0.0i", "0.0");
    test("-2.0+1.0i", "4.0#1+4.0#1i");
    test("2.0", "1.0#1-0.0i");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("-0.5", "-0.25#1");
    test("3.0+4.0i", "0.19#2+6.0#2i");
    test("0.6+0.8i", "1.12#4+1.00#4i");
    test("-0.4+0.8i", "-1.25#4+0.438#4i");
    test("2.0-2.0i", "1.0#1+2.0#1i");
    test("-1.5-1.5i", "6.0#2+12.0#2i");
    test("2.5i", "16.0#3+28.0#3i");
    test("-0.0-3.0i", "64.0#2-32.0#2i");
    test("Infinity+1.0i", "0.0");
    test("-Infinity-1.0i", "NaN+NaN*i");
    test("2.0+Infinity*i", "NaN+NaN*i");
    test("-2.0-Infinity*i", "NaN+NaN*i");
    test("-Infinity+Infinity*i", "NaN+NaN*i");
    test("2.0i", "2.0#1+16.0#1i");
    test("-2.0i", "2.0#1-16.0#1i");
    test("0.5+3.0i", "48.0#2-12.0#2i");
    test("-0.5-3.0i", "16.0#2-1.3e2#2i");
    test("1.0+0.0i", "1.0#1");
    test("1.4375-0.0i", "1.12#5-0.0i");
    test("1.46875-0.0i", "1.12#6");
    test("1.453125+0.0i", "1.125#7");
    test("2.0-0.0i", "1.0#1");
    test("-7.0-0.0i", "0.0");
    test("-0.5+0.0i", "-0.25#1");
    test("-0.5-0.0i", "-0.25#1-0.0i");
    test("-1.5+0.0i", "0.38#2-0.0i");
    test("-1.625+0.0i", "0.438#4");
    test("-2.25-0.0i", "-0.562#4-0.0i");
    test("-2.75+0.0i", "-1.00#4-0.0i");
    test("-10.0+5.0i", "-6.9e11#3+9.6e11#3i");
    test("30.0+4.0i", "8.01e-32#4-1.23e-31#4i");
    test("-30.25+0.125i", "-1.141e32#7+1.141e32#7i");
    test("4.0+30.0i", "-2.81e14#4-7.04e14#4i");
    test("200.0-100.0i", "6.13e-363#5-4.08e-363#5i");
    test("-Infinity+4.0i", "NaN+NaN*i");
    test("4.0-Infinity*i", "NaN+NaN*i");
    test("Infinity-Infinity*i", "NaN+NaN*i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
    test("Infinity+4.0i", "0.0");
    test("Infinity-4.0i", "-0.0i");
    test("-2.0+0.0i", "0.0");
    test("-7.0+0.0i", "-0.0i");
    test("-10.0-5.0i", "-6.9e11#3-9.6e11#3i");
    test("4.0+Infinity*i", "NaN+NaN*i");
    test("-Infinity-4.0i", "NaN+NaN*i");
    test("-Infinity+0.0i", "NaN+NaN*i");
    test("3.0-0.0i", "0.50#2");
    test("20.0-0.0i", "8.7e-18#3");
    test("0.25-0.0i", "0.25#1-0.0i");
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_helper(x: ComplexFloat) {
    let z = (&x).reciprocal_gamma();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.reciprocal_gamma_assign();
    for z_alt in [x.clone().reciprocal_gamma(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.reciprocal_gamma_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn reciprocal_gamma_properties() {
    complex_float_gen().test_properties(reciprocal_gamma_helper);
}

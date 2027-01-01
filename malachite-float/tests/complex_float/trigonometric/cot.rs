// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::{Cot, CotAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen, complex_float_tanh_part_precs_and_rms_gen,
    complex_float_tanh_rms_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_cot_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.cot_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.cot_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.cot_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.0039#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.0078#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.0039#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.0078#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.0039#1+1.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.0039#1+1.0068530194663916334886513057178#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.0078#1+1.0068530194663916334886513057163#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.0039#1+1.0068530194663916334886513057178#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.0078#1+1.0068530194663916334886513057163#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.0039#1+1.0068530194663916334886513057163#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.0054222932112081944801242475977793#100+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.0054222932112081944801242475977855#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.0054222932112081944801242475977793#100+2.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.0054222932112081944801242475977855#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.0054222932112081944801242475977855#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.0054222867#20+1.0068530194663918#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.0054222941#20+1.0068530194663916#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.0054222867#20+1.0068530194663918#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.0054222941#20+1.0068530194663916#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.0054222941#20+1.0068530194663916#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.00#5i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.00#5i",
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
    test("-Infinity", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.64258#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.64258#10",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.64258#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.64258#10",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-1.38#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "1.31#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.21753#10-0.875#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.21753#10+0.844#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.45752#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.45752#10",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "7.0156#10",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.17139#10-0.844#5i",
        Greater,
        Less,
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.45752#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.83887#10+1.12#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-1.8301#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.00018764#10-1.06#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.40869#10-1.06#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.37256#10-1.31#5i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.06#5i",
        Equal,
        Less,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "1.00#5i", Equal, Less);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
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
        "-0.0-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4336#10-0.906#5i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "Infinity+NaN*i", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN-0.0i", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "1.0#1i",
        Equal,
        Equal,
    );
    test("-Infinity*i", 10, 1, Exact, Exact, "1.0#1i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "-1.0#1i",
        Equal,
        Equal,
    );
    test("NaN+2.0i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "-2.0#1i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "-0.45801#10-0.0i", Less, Equal);
}

#[test]
fn test_cot_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.cot_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.cot_prec_ref(prec_re, prec_im),
                x.cot_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.0039#1+1.0#1i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.0039#1+1.0068530194663916334886513057163#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.0054222932112081944801242475977855#100+1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.0054222941#20+1.0068530194663916#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "-1.00#5i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "1.00#5i", Equal, Equal);
    test("Infinity", 10, 5, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "-1.00#5i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test("0.0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "0.64258#10-0.0i", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.64258#10", Greater, Equal);
    test("-1.0", 10, 5, "-0.64258#10-0.0i", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.64258#10", Less, Equal);
    test("1.0i", 10, 5, "-1.31#5i", Equal, Greater);
    test("-1.0i", 10, 5, "1.31#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.21753#10-0.875#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.21753#10+0.875#5i", Greater, Greater);
    test("-2.0", 10, 5, "0.45752#10-0.0i", Less, Equal);
    test("-2.0-0.0i", 10, 5, "0.45752#10", Less, Equal);
    test("-3.0-0.0i", 10, 5, "7.0156#10", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "0.17139#10-0.812#5i", Greater, Greater);
    test("2.0", 10, 5, "-0.45752#10-0.0i", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.83887#10+1.19#5i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, "-1.8301#10-0.0i", Greater, Equal);
    test("3.0+4.0i", 10, 5, "-0.00018764#10-1.00#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.40869#10-1.06#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "-0.37256#10-1.25#5i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "-0.0-1.00#5i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "1.00#5i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-0.0-1.06#5i", Equal, Less);
    test("0.0-2.0i", 10, 5, "1.06#5i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "-1.00#5i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "-0.0-1.00#5i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "1.00#5i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-1.4336#10-0.875#5i", Less, Greater);
}

#[test]
fn test_cot_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.cot_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in
            [x.cot_round_ref(rm_re, rm_im), x.cot_round(rm_re, rm_im), (z_alt, o_re_alt, o_im_alt)]
        {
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
        "0.005422293209#27+1.006853029#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.005422293267#27+1.006853014#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.005422293209#27+1.006853029#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.005422293267#27+1.006853014#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.005422293209#27+1.006853014#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "-1.0#1i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "1.0#1i", Equal, Equal);
    test("Infinity", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "-1.0#1i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-0.0+1.0#1i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.0", Nearest, Floor, "-Infinity+NaN*i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-Infinity+NaN*i", Equal, Equal);
    test("1.0", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "0.50#1", Less, Equal);
    test("-1.0", Nearest, Floor, "-0.50#1-0.0i", Greater, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-0.25#1-1.0#1i", Less, Less);
    test("-1.0-1.0i", Nearest, Floor, "-0.25#1+0.50#1i", Less, Less);
    test("-2.0", Nearest, Floor, "0.50#1-0.0i", Greater, Equal);
    test("-2.0-0.0i", Nearest, Floor, "0.50#1", Greater, Equal);
    test("-3.0-0.0i", Nearest, Floor, "8.0#2", Greater, Equal);
    test("-2.0+1.0i", Nearest, Floor, "0.12#1-1.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "-0.50#1-0.0i", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+1.0#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "5.001e29#7+5.001e29#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-2.0#1-0.0i", Less, Equal);
    test(
        "3.0+4.0i",
        Nearest,
        Floor,
        "-0.00018#2-1.5#2i",
        Greater,
        Less,
    );
    test("0.6+0.8i", Nearest, Floor, "0.406#4-1.12#4i", Less, Less);
    test("-0.4+0.8i", Nearest, Floor, "-0.375#4-1.38#4i", Less, Less);
    test(
        "-0.0+Infinity*i",
        Nearest,
        Floor,
        "-0.0-1.0#1i",
        Equal,
        Equal,
    );
    test("0.0-Infinity*i", Nearest, Floor, "1.0#1i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "-0.0+NaN*i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        Nearest,
        Floor,
        "-0.0+1.0#1i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", Nearest, Floor, "-0.0-2.0#1i", Equal, Less);
    test("0.0-2.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("NaN+Infinity*i", Nearest, Floor, "-1.0#1i", Equal, Equal);
    test("Infinity+2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "-0.0-1.0#1i",
        Equal,
        Equal,
    );
    test("-2.0-Infinity*i", Nearest, Floor, "1.0#1i", Equal, Equal);
    test("-0.5+0.25i", Nearest, Floor, "-1.0#1-1.0#1i", Greater, Less);
}

#[test]
#[should_panic]
fn cot_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cot_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cot_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cot_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cot_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec(0, 10);
}

#[test]
#[should_panic]
fn cot_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn cot_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn cot_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec(10, 0);
}

#[test]
#[should_panic]
fn cot_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn cot_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn cot_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_round(Exact, Floor);
}

#[test]
#[should_panic]
fn cot_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn cot_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn cot_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_round(Floor, Exact);
}

#[test]
#[should_panic]
fn cot_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn cot_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cot_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn cot_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.cot_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cot_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cot_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .cot_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).cot_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.real != 0u32 || x.imaginary != 0u32 {
        // - cot(x) = i coth(ix), except at the pole
        let ix = ComplexFloat {
            real: -&x.imaginary,
            imaginary: x.real.clone(),
        };
        let (y, o_re_alt, o_im_alt) = ix.coth_prec_round(prec_im, prec_re, rm_im, -rm_re);
        let z_alt = ComplexFloat {
            real: -y.imaginary,
            imaginary: y.real,
        };
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_im_alt.reverse(), o_re);
        assert_eq!(o_re_alt, o_im);
    }
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 && x.real != 0u32 {
        let (y, o) = x.real.cot_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 && x.imaginary != 0u32 {
        let (y, o) = x.imaginary.coth_prec_round_ref(prec_im, -rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&-y));
        assert_eq!(o_im, o.reverse());
    }
    if x.real.is_finite() && x.imaginary.is_finite() && (x.real != 0u32 || x.imaginary != 0u32) {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cot_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.imaginary.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).cot_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn cot_prec_round_properties() {
    complex_float_tanh_part_precs_and_rms_gen().test_properties(cot_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cot_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.cot_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cot_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cot_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.cot_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cot_prec_properties() {
    complex_float_part_precs_gen().test_properties(cot_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cot_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.cot_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cot_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cot_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.cot_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cot_round_properties() {
    complex_float_tanh_rms_gen().test_properties(cot_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn cot_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cot_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).cot_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE+99999999-8.00E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0E+99999999-8.04E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "7.cE+99999999-8.04E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "8.0E+99999999-8.00E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E+99999999-8.00E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.2E+99999999-6.66E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "3.4E+99999999-6.68E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "3.2E+99999999-6.68E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "3.4E+99999999-6.66E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.4E+99999999-6.66E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "6.4E+99999999-3.33E+99999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "6.8E+99999999-3.34E+99999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "6.4E+99999999-3.34E+99999999i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "6.8E+99999999-3.33E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "6.8E+99999999-3.33E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "2.6E+99999999-3.b1E+99999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "2.8E+99999999-3.b2E+99999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "2.6E+99999999-3.b2E+99999999i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "2.8E+99999999-3.b1E+99999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "2.8E+99999999-3.b1E+99999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.aE+99999999-2.76E+99999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "3.cE+99999999-2.77E+99999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "3.aE+99999999-2.77E+99999999i",
        Less,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "3.cE+99999999-2.76E+99999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.cE+99999999-2.76E+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE+99999999+8.04E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0E+99999999+8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Down,
        Up,
        "7.cE+99999999+8.04E+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Up,
        Down,
        "8.0E+99999999+8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E+99999999+8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.0-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.f8-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "-0.f8-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "-1.0-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.0-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E+99999999-0.ffci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0E+100000000-1.000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "f.8E+99999999-1.000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.0E+100000000-0.ffci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E+100000000-1.000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.a0-1.698E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.a8-1.6a0E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.a0-1.6a0E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.a8-1.698E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.a8-1.698E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "b.8E-100000001-1.500i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "c.0E-100000001-1.508i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "b.8E-100000001-1.508i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "c.0E-100000001-1.500i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-100000001-1.500i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "f.8E+99999999-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.0E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        Down,
        Up,
        "f.8E+99999999-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Up,
        Down,
        "1.0E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.000E+100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.008E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "-1.008E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "-1.000E+100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.000E+100000000i",
        Equal,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Floor,
        Ceiling,
        "-3.cE-100000000+2.2ai",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Ceiling,
        Floor,
        "-3.aE-100000000+2.29i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Down,
        Up,
        "-3.aE-100000000+2.2ai",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Up,
        Down,
        "-3.cE-100000000+2.29i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Nearest,
        Nearest,
        "-3.aE-100000000+2.2ai",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "7.cE+4-8.00E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "8.0E+4-8.04E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "7.cE+4-8.04E+4i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "8.0E+4-8.00E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "7.cE+4-8.00E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "8.0E+4-8.04E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "7.cE+4-8.04E+4i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "8.0E+4-8.00E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "7.cE+4-8.00E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "8.0E+4-8.04E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "7.cE+4-8.04E+4i",
        Less,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "8.0E+4-8.00E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-2.6E+9-1.690E+9i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "-2.4E+9-1.698E+9i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "-2.4E+9-1.698E+9i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "-2.6E+9-1.690E+9i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-2.6E+9-1.698E+9i",
        Less,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "6.4E+4-3.33E+4i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "6.8E+4-3.34E+4i",
        Greater,
        Less,
    );
    test("0.00002+0.00001i", Down, Up, "6.4E+4-3.34E+4i", Less, Less);
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "6.8E+4-3.33E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "6.8E+4-3.33E+4i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.36-0.de0i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.38-0.de4i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.36-0.de4i", Less, Less);
    test("1.0+1.0i", Up, Down, "0.38-0.de0i", Greater, Greater);
    test("1.0+1.0i", Nearest, Nearest, "0.38-0.de4i", Greater, Less);
    test("1.0", Floor, Ceiling, "0.a0-0.0i", Less, Equal);
    test("1.0", Ceiling, Floor, "0.a8-0.0i", Greater, Equal);
    test("1.0", Down, Up, "0.a0-0.0i", Less, Equal);
    test("1.0", Up, Down, "0.a8-0.0i", Greater, Equal);
    test("1.0", Nearest, Nearest, "0.a8-0.0i", Greater, Equal);
    test("1.8i", Floor, Ceiling, "-1.1a8i", Equal, Greater);
    test("1.8i", Ceiling, Floor, "-1.1b0i", Equal, Less);
    test("1.8i", Down, Up, "-1.1b0i", Equal, Less);
    test("1.8i", Up, Down, "-1.1a8i", Equal, Greater);
    test("1.8i", Nearest, Nearest, "-1.1b0i", Equal, Less);
    test("3.0+4.0i", Floor, Ceiling, "-0.000c8-1.000i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "-0.000c0-1.008i", Greater, Less);
    test("3.0+4.0i", Down, Up, "-0.000c0-1.008i", Greater, Less);
    test("3.0+4.0i", Up, Down, "-0.000c8-1.000i", Less, Greater);
    test(
        "3.0+4.0i",
        Nearest,
        Nearest,
        "-0.000c8-1.000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "1.2E-12102203-0.ffci",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "1.3E-12102203-1.000i",
        Greater,
        Less,
    );
    test("1.0+1.0E+6i", Down, Up, "1.2E-12102203-1.000i", Less, Less);
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "1.3E-12102203-0.ffci",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "1.3E-12102203-1.000i",
        Greater,
        Less,
    );
    test("1.0+2c5c85fd.0i", Floor, Ceiling, "-0.ffci", Less, Greater);
    test(
        "1.0+2c5c85fd.0i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000i",
        Greater,
        Less,
    );
    test("1.0+2c5c85fd.0i", Down, Up, "-1.000i", Less, Less);
    test(
        "1.0+2c5c85fd.0i",
        Up,
        Down,
        "1.0E-268435456-0.ffci",
        Greater,
        Greater,
    );
    test("1.0+2c5c85fd.0i", Nearest, Nearest, "-1.000i", Less, Less);
    test("1.0+2c5c85fe.0i", Floor, Ceiling, "-0.ffci", Less, Greater);
    test(
        "1.0+2c5c85fe.0i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000i",
        Greater,
        Less,
    );
    test("1.0+2c5c85fe.0i", Down, Up, "-1.000i", Less, Less);
    test(
        "1.0+2c5c85fe.0i",
        Up,
        Down,
        "1.0E-268435456-0.ffci",
        Greater,
        Greater,
    );
    test("1.0+2c5c85fe.0i", Nearest, Nearest, "-1.000i", Less, Less);
    test("1.0-2c5c8600.0i", Floor, Ceiling, "1.000i", Less, Greater);
    test(
        "1.0-2c5c8600.0i",
        Ceiling,
        Floor,
        "1.0E-268435456+0.ffci",
        Greater,
        Less,
    );
    test("1.0-2c5c8600.0i", Down, Up, "1.000i", Less, Greater);
    test(
        "1.0-2c5c8600.0i",
        Up,
        Down,
        "1.0E-268435456+0.ffci",
        Greater,
        Less,
    );
    test("1.0-2c5c8600.0i", Nearest, Nearest, "1.000i", Less, Greater);
    test(
        "1.0E-100000000+2c5c8600.0i",
        Floor,
        Ceiling,
        "-1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.008i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Down,
        Up,
        "-1.008i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Up,
        Down,
        "1.0E-268435456-1.000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Nearest,
        Nearest,
        "-1.000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Floor,
        Ceiling,
        "-1.0E-268435456-1.000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Ceiling,
        Floor,
        "-0.0-1.008i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Down,
        Up,
        "-0.0-1.008i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Up,
        Down,
        "-1.0E-268435456-1.000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Nearest,
        Nearest,
        "-0.0-1.000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "0.d8-1.be8E-268435456i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "0.e0-1.bf0E-268435456i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Down,
        Up,
        "0.d8-1.bf0E-268435456i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Up,
        Down,
        "0.e0-1.be8E-268435456i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "0.e0-1.bf0E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "7.cE+149999999-8.00E+149999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "8.0E+149999999-8.04E+149999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "7.cE+149999999-8.04E+149999999i",
        Less,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "8.0E+149999999-8.00E+149999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "8.0E+149999999-8.00E+149999999i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "-0.0+0.ffci",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Down,
        Up,
        "-0.0+1.000i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Up,
        Down,
        "-1.0E-268435456+0.ffci",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "-0.0+1.000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Floor,
        Ceiling,
        "-3.cE-100000000-2.29i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Ceiling,
        Floor,
        "-3.aE-100000000-2.2ai",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Down,
        Up,
        "-3.aE-100000000-2.2ai",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Up,
        Down,
        "-3.cE-100000000-2.29i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Nearest,
        Nearest,
        "-3.aE-100000000-2.2ai",
        Greater,
        Less,
    );
    test(
        "1.0+100.0i",
        Floor,
        Ceiling,
        "4.8E-185-0.ffci",
        Less,
        Greater,
    );
    test(
        "1.0+100.0i",
        Ceiling,
        Floor,
        "4.cE-185-1.000i",
        Greater,
        Less,
    );
    test("1.0+100.0i", Down, Up, "4.8E-185-1.000i", Less, Less);
    test("1.0+100.0i", Up, Down, "4.cE-185-0.ffci", Greater, Greater);
    test(
        "1.0+100.0i",
        Nearest,
        Nearest,
        "4.8E-185-1.000i",
        Less,
        Less,
    );
    test(
        "0.8+100.0i",
        Floor,
        Ceiling,
        "4.4E-185-1.000i",
        Less,
        Greater,
    );
    test(
        "0.8+100.0i",
        Ceiling,
        Floor,
        "4.8E-185-1.008i",
        Greater,
        Less,
    );
    test("0.8+100.0i", Down, Up, "4.4E-185-1.008i", Less, Less);
    test("0.8+100.0i", Up, Down, "4.8E-185-1.000i", Greater, Greater);
    test(
        "0.8+100.0i",
        Nearest,
        Nearest,
        "4.4E-185-1.000i",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Floor,
        Ceiling,
        "-3.eE-185-0.ffci",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Ceiling,
        Floor,
        "-3.cE-185-1.000i",
        Greater,
        Less,
    );
    test("2.0+100.0i", Down, Up, "-3.cE-185-1.000i", Greater, Less);
    test("2.0+100.0i", Up, Down, "-3.eE-185-0.ffci", Less, Greater);
    test(
        "2.0+100.0i",
        Nearest,
        Nearest,
        "-3.eE-185-1.000i",
        Less,
        Less,
    );
    test(
        "3.0+100.0i",
        Floor,
        Ceiling,
        "-1.7E-185-1.000i",
        Less,
        Greater,
    );
    test(
        "3.0+100.0i",
        Ceiling,
        Floor,
        "-1.6E-185-1.008i",
        Greater,
        Less,
    );
    test("3.0+100.0i", Down, Up, "-1.6E-185-1.008i", Greater, Less);
    test("3.0+100.0i", Up, Down, "-1.7E-185-1.000i", Less, Greater);
    test(
        "3.0+100.0i",
        Nearest,
        Nearest,
        "-1.7E-185-1.000i",
        Less,
        Greater,
    );
    test(
        "1.0-100.0i",
        Floor,
        Ceiling,
        "4.8E-185+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0-100.0i",
        Ceiling,
        Floor,
        "4.cE-185+0.ffci",
        Greater,
        Less,
    );
    test("1.0-100.0i", Down, Up, "4.8E-185+1.000i", Less, Greater);
    test("1.0-100.0i", Up, Down, "4.cE-185+0.ffci", Greater, Less);
    test(
        "1.0-100.0i",
        Nearest,
        Nearest,
        "4.8E-185+1.000i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Floor,
        Ceiling,
        "-e.8E-194-1.000i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Ceiling,
        Floor,
        "-e.0E-194-1.008i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Down,
        Up,
        "-e.0E-194-1.008i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Up,
        Down,
        "-e.8E-194-1.000i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Nearest,
        Nearest,
        "-e.8E-194-1.000i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Floor,
        Ceiling,
        "b.8E-27-0.c2ci",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Ceiling,
        Floor,
        "c.0E-27-0.c30i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Down,
        Up,
        "b.8E-27-0.c30i",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Up,
        Down,
        "c.0E-27-0.c2ci",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Nearest,
        Nearest,
        "b.8E-27-0.c30i",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Floor,
        Ceiling,
        "1.bE-26-0.00ffci",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Ceiling,
        Floor,
        "1.cE-26-0.01000i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Down,
        Up,
        "1.bE-26-0.01000i",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Up,
        Down,
        "1.cE-26-0.00ffci",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Nearest,
        Nearest,
        "1.cE-26-0.01000i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Floor,
        Ceiling,
        "-1.cE-26-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Ceiling,
        Floor,
        "-1.bE-26-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Down,
        Up,
        "-1.bE-26-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Up,
        Down,
        "-1.cE-26-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Nearest,
        Nearest,
        "-1.cE-26-1.000E-10i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Floor,
        Ceiling,
        "-e.0E-6-1.000E+10i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Ceiling,
        Floor,
        "-d.8E-6-1.008E+10i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Down,
        Up,
        "-d.8E-6-1.008E+10i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Up,
        Down,
        "-e.0E-6-1.000E+10i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Nearest,
        Nearest,
        "-e.0E-6-1.000E+10i",
        Less,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.64-1.000E+100000000i",
        Less,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.68-1.008E+100000000i",
        Greater,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.64-1.008E+100000000i",
        Less,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Up,
        Down,
        "0.68-1.000E+100000000i",
        Greater,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.68-1.000E+100000000i",
        Greater,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.68-1.000E+100000000i",
        Less,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.6c-1.008E+100000000i",
        Greater,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.68-1.008E+100000000i",
        Less,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Up,
        Down,
        "0.6c-1.000E+100000000i",
        Greater,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.68-1.000E+100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Floor,
        Ceiling,
        "f.8E+99999999-0.930i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Ceiling,
        Floor,
        "1.0E+100000000-0.934i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Down,
        Up,
        "f.8E+99999999-0.934i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Up,
        Down,
        "1.0E+100000000-0.930i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000-0.930i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Floor,
        Ceiling,
        "f.8E+99999999-0.93ci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Ceiling,
        Floor,
        "1.0E+100000000-0.940i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Down,
        Up,
        "f.8E+99999999-0.940i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Up,
        Down,
        "1.0E+100000000-0.93ci",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000-0.940i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "-0.68-1.000E+100000000i",
        Less,
        Greater,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.64-1.008E+100000000i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Down,
        Up,
        "-0.64-1.008E+100000000i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Up,
        Down,
        "-0.68-1.000E+100000000i",
        Less,
        Greater,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "-0.68-1.000E+100000000i",
        Less,
        Greater,
    );
    test("0.0", Floor, Ceiling, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Ceiling, Floor, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Down, Up, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Up, Down, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Nearest, Nearest, "Infinity+NaN*i", Equal, Equal);
}

#[test]
fn test_cot() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.cot_assign();
        for z in [(&x).cot(), x.cot(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.005422293209#27+1.006853014#27i");
    test("NaN", "NaN-0.0i");
    test("NaN-0.0i", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-1.0#1i");
    test("NaN-Infinity*i", "1.0#1i");
    test("Infinity", "NaN-0.0i");
    test("Infinity-0.0i", "NaN");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "-1.0#1i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN-0.0i");
    test("-Infinity-0.0i", "NaN");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "-0.0+1.0#1i");
    test("0.0", "Infinity+NaN*i");
    test("-0.0", "-Infinity+NaN*i");
    test("-0.0i", "Infinity+NaN*i");
    test("-0.0-0.0i", "-Infinity+NaN*i");
    test("1.0", "0.50#1-0.0i");
    test("1.0-0.0i", "0.50#1");
    test("-1.0", "-0.50#1-0.0i");
    test("-1.0-0.0i", "-0.50#1");
    test("1.0i", "-1.0#1i");
    test("-1.0i", "1.0#1i");
    test("-1.0+1.0i", "-0.25#1-1.0#1i");
    test("-1.0-1.0i", "-0.25#1+1.0#1i");
    test("-2.0", "0.50#1-0.0i");
    test("-2.0-0.0i", "0.50#1");
    test("-3.0-0.0i", "8.0#2");
    test("-2.0+1.0i", "0.12#1-1.0#1i");
    test("2.0", "-0.50#1-0.0i");
    test("0.5-0.5i", "1.0#1+1.0#1i");
    test("1.0e-30-1.0e-30i", "5.001e29#7+5.001e29#7i");
    test("-0.5", "-2.0#1-0.0i");
    test("3.0+4.0i", "-0.00018#2-1.0#2i");
    test("0.6+0.8i", "0.406#4-1.00#4i");
    test("-0.4+0.8i", "-0.375#4-1.25#4i");
}

#[test]
fn cot_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).cot();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().cot()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.cot_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.cot_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

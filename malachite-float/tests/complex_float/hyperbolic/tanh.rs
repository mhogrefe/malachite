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
use malachite_base::num::hyperbolic::traits::{Tanh, TanhAssign};
use malachite_base::num::logic::traits::SignificantBits;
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
fn test_tanh_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.tanh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.tanh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.tanh_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.25#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25#1+0.39567337585243101587738466589543#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50#1+0.39567337585243101587738466589503#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25#1+0.39567337585243101587738466589543#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50#1+0.39567337585243101587738466589503#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1+0.39567337585243101587738466589503#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.37882895784653104884970085999723#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.37882895784653104884970085999763#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.37882895784653104884970085999723#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.37882895784653104884970085999763#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.37882895784653104884970085999723#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.37882853#20+0.39567337585243106#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.37882900#20+0.39567337585243101#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.37882853#20+0.39567337585243106#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.37882900#20+0.39567337585243101#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.37882900#20+0.39567337585243101#53i",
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
    test("Infinity", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-1.0000#10-0.0i",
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
    test("1.0", 10, 5, Nearest, Floor, "0.76172#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.76172#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-0.76172#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.76172#10-0.0i",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "1.50#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-1.56#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0840#10+0.266#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0840#10-0.281#5i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.96387#10", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.96387#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99512#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0156#10+0.0332#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.96387#10", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.56445#10-0.406#5i",
        Greater,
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
    test("-0.5", 10, 5, Nearest, Floor, "-0.46191#10", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+0.00488#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.87305#10+0.531#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.69922#10+0.750#5i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-2.25#5i",
        Equal,
        Less,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "2.12#5i", Equal, Less);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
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
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-0.48535#10+0.195#5i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 1, Exact, Exact, "1.0000#10", Equal, Equal);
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
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "-4.0#1i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "0.96387#10", Less, Equal);
}

#[test]
fn test_tanh_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.tanh_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.tanh_prec_ref(prec_re, prec_im),
                x.tanh_prec(prec_re, prec_im),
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
        "0.50#1+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.50#1+0.39567337585243101587738466589503#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.37882895784653104884970085999723#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.37882900#20+0.39567337585243101#53i",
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
    test("Infinity", 10, 5, "1.0000#10", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.0000#10", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "1.0000#10", Equal, Equal);
    test("-Infinity", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.0000#10", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "0.76172#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.76172#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-0.76172#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.76172#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "1.56#5i", Equal, Greater);
    test("-1.0i", 10, 5, "-1.56#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-1.0840#10+0.266#5i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-1.0840#10-0.266#5i", Less, Greater);
    test("-2.0", 10, 5, "-0.96387#10", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.96387#10-0.0i", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.99512#10-0.0i", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-1.0156#10+0.0332#5i", Less, Less);
    test("2.0", 10, 5, "0.96387#10", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.56445#10-0.406#5i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.46191#10", Greater, Equal);
    test("3.0+4.0i", 10, 5, "1.0000#10+0.00488#5i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.87305#10+0.531#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.69922#10+0.781#5i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-0.0-2.12#5i", Equal, Greater);
    test("0.0-2.0i", 10, 5, "2.12#5i", Equal, Less);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "-1.0000#10", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-0.48535#10+0.195#5i", Greater, Less);
}

#[test]
fn test_tanh_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.tanh_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.tanh_round_ref(rm_re, rm_im),
            x.tanh_round(rm_re, rm_im),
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
        "0.3788289577#27+0.3956733793#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.3788289614#27+0.3956733756#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.3788289577#27+0.3956733793#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.3788289614#27+0.3956733756#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.3788289577#27+0.3956733756#27i",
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
    test("Infinity", Nearest, Floor, "1.0#1", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("Infinity+Infinity*i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("Infinity+NaN*i", Nearest, Floor, "1.0#1", Equal, Equal);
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
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-1.0#1+0.25#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1-0.50#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-1.0#1", Less, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-1.0#2-0.0i", Less, Equal);
    test(
        "-2.0+1.0i",
        Nearest,
        Floor,
        "-1.0#1+0.031#1i",
        Greater,
        Less,
    );
    test("2.0", Nearest, Floor, "1.0#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-9.984e-31#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Less, Equal);
    test("3.0+4.0i", Nearest, Floor, "1.0#2+0.0039#2i", Less, Less);
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.875#4+0.500#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.688#4+0.750#4i",
        Greater,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        Nearest,
        Floor,
        "-0.0+NaN*i",
        Equal,
        Equal,
    );
    test("0.0-Infinity*i", Nearest, Floor, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "-0.0+NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", Nearest, Floor, "-0.0-4.0#1i", Equal, Less);
    test("0.0-2.0i", Nearest, Floor, "2.0#1i", Equal, Less);
    test("NaN+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-Infinity-2.0i", Nearest, Floor, "-1.0#1", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", Nearest, Floor, "-0.50#1+0.12#1i", Less, Less);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec(0, 10);
}

#[test]
#[should_panic]
fn tanh_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn tanh_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn tanh_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec(10, 0);
}

#[test]
#[should_panic]
fn tanh_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn tanh_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn tanh_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_round(Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn tanh_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_round(Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn tanh_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.tanh_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.tanh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tanh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tanh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .tanh_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).tanh_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.tanh_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.tan_prec_round_ref(prec_im, rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&y));
        assert_eq!(o_im, o);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::tanh_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.real.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).tanh_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn tanh_prec_round_properties() {
    complex_float_tanh_part_precs_and_rms_gen().test_properties(tanh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.tanh_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tanh_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tanh_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.tanh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tanh_prec_properties() {
    complex_float_part_precs_gen().test_properties(tanh_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.tanh_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().tanh_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.tanh_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.tanh_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tanh_round_properties() {
    complex_float_tanh_rms_gen().test_properties(tanh_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn tanh_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.tanh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).tanh_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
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
        "1.0E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.0E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.1E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.fE-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.fE-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "2.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-100000000+2.01E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E-100000000+2.00E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "1.0E-100000000+2.01E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "1.1E-100000000+2.00E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+2.00E-100000000i",
        Less,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.0E-100000000+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "3.2E-100000000+1.ff8E-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "3.0E-100000000+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "3.2E-100000000+1.ff8E-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.0E-100000000+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "2.0E-100000000+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "2.2E-100000000+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "2.0E-100000000+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "2.2E-100000000+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.1E-100000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.0E-100000000+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "-1.0E-100000000+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "-1.1E-100000000+f.fcE-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.0E-100000000+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E-100000001-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0E-100000000-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Down,
        Up,
        "f.8E-100000001-1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Up,
        Down,
        "1.0E-100000000-f.fcE-200000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-200000000+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1E-200000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "1.0E-200000000+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.1E-200000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-200000000+1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "3.6E-100000000+1.8f0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "3.8E-100000000+1.8e8i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "3.6E-100000000+1.8f0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "3.8E-100000000+1.8e8i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "3.6E-100000000+1.8e8i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.c0+6.baE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.c8+6.b8E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.c0+6.baE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.c8+6.b8E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.c0+6.b8E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "1.008E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "1.000E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "1.008E-100000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "1.000E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.000E-100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "f.8E-100000001",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.0E-100000000",
        Greater,
        Equal,
    );
    test("1.0E-100000000", Down, Up, "f.8E-100000001", Less, Equal);
    test("1.0E-100000000", Up, Down, "1.0E-100000000", Greater, Equal);
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E-100000000",
        Greater,
        Equal,
    );
    test(
        "-0.8-1.0E-100000000i",
        Floor,
        Ceiling,
        "-0.78-c.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-100000000i",
        Ceiling,
        Floor,
        "-0.74-c.98E-100000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-100000000i",
        Down,
        Up,
        "-0.74-c.98E-100000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-100000000i",
        Up,
        Down,
        "-0.78-c.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-100000000i",
        Nearest,
        Nearest,
        "-0.78-c.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "3.0E-10-4.feE-10i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "3.2E-10-5.00E-10i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Down,
        Up,
        "3.0E-10-5.00E-10i",
        Less,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "3.2E-10-4.feE-10i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "3.0E-10-5.00E-10i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "0.000010+0.0000201i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "0.000011+0.0000200i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Down,
        Up,
        "0.000010+0.0000201i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "0.000011+0.0000200i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "0.000010+0.0000200i",
        Less,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "1.1+0.45ai", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.2+0.458i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.1+0.45ai", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.2+0.458i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.1+0.45ai", Less, Greater);
    test("1.0i", Floor, Ceiling, "1.8f0i", Equal, Greater);
    test("1.0i", Ceiling, Floor, "1.8e8i", Equal, Less);
    test("1.0i", Down, Up, "1.8f0i", Equal, Greater);
    test("1.0i", Up, Down, "1.8e8i", Equal, Less);
    test("1.0i", Nearest, Nearest, "1.8e8i", Equal, Less);
    test("1.8", Floor, Ceiling, "0.e0", Less, Equal);
    test("1.8", Ceiling, Floor, "0.e8", Greater, Equal);
    test("1.8", Down, Up, "0.e0", Less, Equal);
    test("1.8", Up, Down, "0.e8", Greater, Equal);
    test("1.8", Nearest, Nearest, "0.e8", Greater, Equal);
    test("4.0+3.0i", Floor, Ceiling, "0.f8-0.000c44i", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "1.0-0.000c48i", Greater, Less);
    test("4.0+3.0i", Down, Up, "0.f8-0.000c48i", Less, Less);
    test("4.0+3.0i", Up, Down, "1.0-0.000c44i", Greater, Greater);
    test("4.0+3.0i", Nearest, Nearest, "1.0-0.000c48i", Greater, Less);
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "1.0+1.298E-12102203i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "1.1+1.290E-12102203i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Down,
        Up,
        "1.0+1.298E-12102203i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "1.1+1.290E-12102203i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.0+1.298E-12102203i",
        Less,
        Greater,
    );
    test(
        "2c5c85fd.0+1.0i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("2c5c85fd.0+1.0i", Ceiling, Floor, "1.1", Greater, Less);
    test(
        "2c5c85fd.0+1.0i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("2c5c85fd.0+1.0i", Up, Down, "1.1", Greater, Less);
    test("2c5c85fd.0+1.0i", Nearest, Nearest, "1.0", Less, Less);
    test(
        "2c5c85fe.0+1.0i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("2c5c85fe.0+1.0i", Ceiling, Floor, "1.1", Greater, Less);
    test(
        "2c5c85fe.0+1.0i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("2c5c85fe.0+1.0i", Up, Down, "1.1", Greater, Less);
    test("2c5c85fe.0+1.0i", Nearest, Nearest, "1.0", Less, Less);
    test(
        "-2c5c8600.0+1.0i",
        Floor,
        Ceiling,
        "-1.1+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-2c5c8600.0+1.0i", Ceiling, Floor, "-1.0", Greater, Less);
    test(
        "-2c5c8600.0+1.0i",
        Down,
        Up,
        "-1.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-2c5c8600.0+1.0i", Up, Down, "-1.1", Less, Less);
    test("-2c5c8600.0+1.0i", Nearest, Nearest, "-1.0", Greater, Less);
    test(
        "2c5c8600.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Less,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test("2c5c8600.0+1.0E-100000000i", Up, Down, "1.0", Greater, Less);
    test(
        "2c5c8600.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Less,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.1E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.1E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+4.0i",
        Floor,
        Ceiling,
        "2.4E-268435456+1.288i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+4.0i",
        Ceiling,
        Floor,
        "2.6E-268435456+1.280i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+4.0i",
        Down,
        Up,
        "2.4E-268435456+1.288i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+4.0i",
        Up,
        Down,
        "2.6E-268435456+1.280i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+4.0i",
        Nearest,
        Nearest,
        "2.6E-268435456+1.288i",
        Greater,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "1.0E-150000000+1.000E-150000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "1.1E-150000000+f.fcE-150000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "1.0E-150000000+1.000E-150000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "1.1E-150000000+f.fcE-150000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "1.0E-150000000+1.000E-150000000i",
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
        "0.8-1.0E-100000000i",
        Floor,
        Ceiling,
        "0.74-c.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-100000000i",
        Ceiling,
        Floor,
        "0.78-c.98E-100000001i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-100000000i",
        Down,
        Up,
        "0.74-c.98E-100000001i",
        Less,
        Less,
    );
    test(
        "0.8-1.0E-100000000i",
        Up,
        Down,
        "0.78-c.94E-100000001i",
        Greater,
        Greater,
    );
    test(
        "0.8-1.0E-100000000i",
        Nearest,
        Nearest,
        "0.78-c.94E-100000001i",
        Greater,
        Greater,
    );
    test(
        "100.0+1.0i",
        Floor,
        Ceiling,
        "1.0+4.9cE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Ceiling,
        Floor,
        "1.1+4.9aE-185i",
        Greater,
        Less,
    );
    test("100.0+1.0i", Down, Up, "1.0+4.9cE-185i", Less, Greater);
    test("100.0+1.0i", Up, Down, "1.1+4.9aE-185i", Greater, Less);
    test("100.0+1.0i", Nearest, Nearest, "1.0+4.9aE-185i", Less, Less);
    test(
        "100.0+0.8i",
        Floor,
        Ceiling,
        "0.f8+4.44E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+0.8i",
        Ceiling,
        Floor,
        "1.0+4.42E-185i",
        Greater,
        Less,
    );
    test("100.0+0.8i", Down, Up, "0.f8+4.44E-185i", Less, Greater);
    test("100.0+0.8i", Up, Down, "1.0+4.42E-185i", Greater, Less);
    test(
        "100.0+0.8i",
        Nearest,
        Nearest,
        "1.0+4.42E-185i",
        Greater,
        Less,
    );
    test(
        "100.0+2.0i",
        Floor,
        Ceiling,
        "1.0-3.d5E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Ceiling,
        Floor,
        "1.1-3.d6E-185i",
        Greater,
        Less,
    );
    test("100.0+2.0i", Down, Up, "1.0-3.d6E-185i", Less, Less);
    test("100.0+2.0i", Up, Down, "1.1-3.d5E-185i", Greater, Greater);
    test(
        "100.0+2.0i",
        Nearest,
        Nearest,
        "1.0-3.d5E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Floor,
        Ceiling,
        "0.f8-1.6a0E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Ceiling,
        Floor,
        "1.0-1.6a8E-185i",
        Greater,
        Less,
    );
    test("100.0+3.0i", Down, Up, "0.f8-1.6a8E-185i", Less, Less);
    test("100.0+3.0i", Up, Down, "1.0-1.6a0E-185i", Greater, Greater);
    test(
        "100.0+3.0i",
        Nearest,
        Nearest,
        "1.0-1.6a0E-185i",
        Greater,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Floor,
        Ceiling,
        "-1.1+4.9cE-185i",
        Less,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Ceiling,
        Floor,
        "-1.0+4.9aE-185i",
        Greater,
        Less,
    );
    test("-100.0+1.0i", Down, Up, "-1.0+4.9cE-185i", Greater, Greater);
    test("-100.0+1.0i", Up, Down, "-1.1+4.9aE-185i", Less, Less);
    test(
        "-100.0+1.0i",
        Nearest,
        Nearest,
        "-1.0+4.9aE-185i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Floor,
        Ceiling,
        "0.f8-e.44E-194i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Ceiling,
        Floor,
        "1.0-e.48E-194i",
        Greater,
        Less,
    );
    test("100.0+c.90fdaa22i", Down, Up, "0.f8-e.48E-194i", Less, Less);
    test(
        "100.0+c.90fdaa22i",
        Up,
        Down,
        "1.0-e.44E-194i",
        Greater,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Nearest,
        Nearest,
        "1.0-e.44E-194i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.5+1.3f0E-26i",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.6+1.3e8E-26i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.5+1.3f0E-26i",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.6+1.3e8E-26i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.5+1.3f0E-26i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.0E+2+1.b88E-22i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.1E+2+1.b80E-22i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.0E+2+1.b88E-22i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.1E+2+1.b80E-22i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.0E+2+1.b80E-22i",
        Less,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.0E+10-1.b80E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.1E+10-1.b88E-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.0E+10-1.b88E-6i",
        Less,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.1E+10-1.b80E-6i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.0E+10-1.b80E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Floor,
        Ceiling,
        "f.8E-11-d.c0E-26i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Ceiling,
        Floor,
        "1.0E-10-d.c4E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Down,
        Up,
        "f.8E-11-d.c4E-26i",
        Less,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Up,
        Down,
        "1.0E-10-d.c0E-26i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Nearest,
        Nearest,
        "1.0E-10-d.c0E-26i",
        Greater,
        Greater,
    );
}

#[test]
fn test_tanh() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.tanh_assign();
        for z in [(&x).tanh(), x.tanh(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.3788289577#27+0.3956733756#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "1.0#1");
    test("Infinity-0.0i", "1.0#1-0.0i");
    test("Infinity-2.0i", "1.0#1");
    test("Infinity+Infinity*i", "1.0#1");
    test("Infinity+NaN*i", "1.0#1");
    test("-Infinity", "-1.0#1");
    test("-Infinity-0.0i", "-1.0#1-0.0i");
    test("-Infinity+1.0i", "-1.0#1");
    test("-Infinity-Infinity*i", "-1.0#1-0.0i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "-1.0#1");
    test("-1.0-0.0i", "-1.0#1-0.0i");
    test("1.0i", "2.0#1i");
    test("-1.0i", "-2.0#1i");
    test("-1.0+1.0i", "-1.0#1+0.25#1i");
    test("-1.0-1.0i", "-1.0#1-0.25#1i");
    test("-2.0", "-1.0#1");
    test("-2.0-0.0i", "-1.0#1-0.0i");
    test("-3.0-0.0i", "-1.0#2-0.0i");
    test("-2.0+1.0i", "-1.0#1+0.031#1i");
    test("2.0", "1.0#1");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("1.0e-30-1.0e-30i", "9.984e-31#7-9.984e-31#7i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "1.0#2+0.0059#2i");
    test("0.6+0.8i", "0.875#4+0.562#4i");
    test("-0.4+0.8i", "-0.688#4+0.750#4i");
}

#[test]
fn tanh_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).tanh();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().tanh()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.tanh_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.tanh_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

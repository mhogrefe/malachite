// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Cbrt, CbrtAssign, Conjugate, Pow};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_cbrt_part_precs_and_rms_gen, complex_float_cbrt_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_cbrt_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.cbrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().cbrt_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.cbrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "1.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0#1-1.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-0.64969865742591569573148238620782#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-0.64969865742591569573148238620860#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0#1-0.64969865742591569573148238620860#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0#1-0.64969865742591569573148238620782#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-0.64969865742591569573148238620860#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.2390883788727901727538095501264#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.2390883788727901727538095501280#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.2390883788727901727538095501264#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.2390883788727901727538095501280#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.2390883788727901727538095501264#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.2390881#20-0.64969865742591559#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.2390900#20-0.64969865742591570#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.2390881#20-0.64969865742591570#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.2390900#20-0.64969865742591559#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.2390881#20-0.64969865742591570#53i",
        Less,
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
        "Infinity-0.0i",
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
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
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
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10-0.812#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.72070#10-1.25#5i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.82031#10+1.00#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.2598#10", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.86035#10-0.234#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0834e-10#10-2.91e-11#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "0.39697#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.6289#10+0.500#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.96191#10+0.297#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.75391#10+0.594#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3652#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.90820#10-0.938#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.1758#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10-0.750#5i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-8.0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.69#5i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-1.75#5i",
        Equal,
        Less,
    );
    test("8.0", 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "8.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7324#10+1.00#5i",
        Greater,
        Equal,
    );
    test("8.0", 20, 20, Exact, Exact, "2.0000000#20", Equal, Equal);
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test(
        "-2.0+2.0i",
        20,
        20,
        Exact,
        Exact,
        "1.0000000#20+1.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "2.0+11.0i",
        20,
        20,
        Exact,
        Exact,
        "2.0000000#20+1.0000000#20i",
        Equal,
        Equal,
    );
}

#[test]
fn test_cbrt_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.cbrt_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().cbrt_prec(prec_re, prec_im),
                x.cbrt_prec_ref(prec_re, prec_im),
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
        "1.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0#1-0.64969865742591569573148238620860#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.2390883788727901727538095501264#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.2390881#20-0.64969865742591570#53i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("1.0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test("-1.0-0.0i", 10, 5, "0.50000#10-0.875#5i", Equal, Less);
    test("1.0i", 10, 5, "0.86621#10+0.500#5i", Greater, Equal);
    test("-1.0i", 10, 5, "0.86621#10-0.500#5i", Greater, Equal);
    test("-1.0+1.0i", 10, 5, "0.79395#10+0.781#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.79395#10-0.781#5i", Greater, Greater);
    test("-2.0", 10, 5, "0.62988#10+1.06#5i", Less, Less);
    test("-2.0-0.0i", 10, 5, "0.62988#10-1.06#5i", Less, Greater);
    test("-3.0-0.0i", 10, 5, "0.72070#10-1.25#5i", Less, Less);
    test("-2.0+1.0i", 10, 5, "0.82031#10+1.00#5i", Less, Less);
    test("2.0", 10, 5, "1.2598#10", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.86035#10-0.234#5i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "1.0834e-10#10-2.91e-11#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, "0.39697#10+0.688#5i", Greater, Greater);
    test("3.0+4.0i", 10, 5, "1.6289#10+0.531#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.96191#10+0.297#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "0.75391#10+0.594#5i", Less, Less);
    test("2.0-2.0i", 10, 5, "1.3652#10-0.359#5i", Less, Greater);
    test("-1.5-1.5i", 10, 5, "0.90820#10-0.906#5i", Less, Greater);
    test("2.5i", 10, 5, "1.1758#10+0.688#5i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "1.2500#10-0.719#5i", Greater, Greater);
    test("Infinity+1.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-8.0", 10, 5, "1.0000#10+1.75#5i", Equal, Greater);
    test("-8.0-0.0i", 10, 5, "1.0000#10-1.75#5i", Equal, Less);
    test("8.0", 10, 5, "2.0000#10", Equal, Equal);
    test("8.0i", 10, 5, "1.7324#10+1.00#5i", Greater, Equal);
}

#[test]
fn test_cbrt_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.cbrt_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().cbrt_round(rm_re, rm_im),
            x.cbrt_round_ref(rm_re, rm_im),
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
        "1.239088371#27-0.6496986523#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.239088386#27-0.6496986598#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "1.239088371#27-0.6496986598#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.239088386#27-0.6496986523#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "1.239088386#27-0.6496986598#27i",
        Greater,
        Less,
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
        "Infinity-0.0i",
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
    test(
        "-Infinity",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0", Nearest, Floor, "0.50#1+0.50#1i", Equal, Less);
    test("-1.0-0.0i", Nearest, Floor, "0.50#1-1.0#1i", Equal, Less);
    test("1.0i", Nearest, Floor, "1.0#1+0.50#1i", Greater, Equal);
    test("-1.0i", Nearest, Floor, "1.0#1-0.50#1i", Greater, Equal);
    test("-1.0+1.0i", Nearest, Floor, "1.0#1+0.50#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "1.0#1-1.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "0.50#1+1.0#1i", Less, Less);
    test("-2.0-0.0i", Nearest, Floor, "0.50#1-2.0#1i", Less, Less);
    test("-3.0-0.0i", Nearest, Floor, "0.75#2-1.5#2i", Greater, Less);
    test("-2.0+1.0i", Nearest, Floor, "1.0#1+1.0#1i", Greater, Less);
    test("2.0", Nearest, Floor, "1.0#1", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1-0.25#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "1.082e-10#7-2.910e-11#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "0.50#1+0.50#1i", Greater, Less);
    test("3.0+4.0i", Nearest, Floor, "1.5#2+0.50#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "0.938#4+0.281#4i", Less, Less);
    test("-0.4+0.8i", Nearest, Floor, "0.750#4+0.562#4i", Less, Less);
    test("2.0-2.0i", Nearest, Floor, "1.0#1-0.50#1i", Less, Less);
    test("-1.5-1.5i", Nearest, Floor, "1.0#2-1.0#2i", Greater, Less);
    test("2.5i", Nearest, Floor, "1.2#3+0.62#3i", Greater, Less);
    test("-0.0-3.0i", Nearest, Floor, "1.0#2-0.75#2i", Less, Less);
    test("Infinity+1.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-Infinity-1.0i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-8.0", Nearest, Floor, "1.0#1+1.0#1i", Equal, Less);
    test("-8.0-0.0i", Nearest, Floor, "1.0#1-2.0#1i", Equal, Less);
    test("8.0", Nearest, Floor, "2.0#1", Equal, Equal);
    test("8.0i", Nearest, Floor, "2.0#1+1.0#1i", Greater, Equal);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec(0, 10);
}

#[test]
#[should_panic]
fn cbrt_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn cbrt_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn cbrt_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec(10, 0);
}

#[test]
#[should_panic]
fn cbrt_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn cbrt_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn cbrt_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_round(Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_round(Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.cbrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.cbrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().cbrt_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) = x.pow_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from(Rational::from_unsigneds(1u32, 3)),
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
    // - agrees with the 3rd root
    let (z_alt, o_re_alt, o_im_alt) = x.root_u_prec_round_ref(3, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.imaginary == 0u32 && x.real.is_finite() && x.real > 0u32 {
        // - agrees with the real function
        let (y, o) = x.real.cbrt_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if o_re == Equal
        && o_im == Equal
        && z.real.is_finite()
        && z.imaginary.is_finite()
        && x.real
            .get_exponent()
            .is_none_or(|e| e.unsigned_abs() < 1000)
        && x.imaginary
            .get_exponent()
            .is_none_or(|e| e.unsigned_abs() < 1000)
    {
        // - an exact root can be raised to the power of n
        assert_eq!(
            GaussianRational::try_from(&z).unwrap().pow(3u64),
            GaussianRational::try_from(&x).unwrap()
        );
    }
    if !x.imaginary.is_nan()
        && !z.imaginary.is_nan()
        && (z.imaginary != 0u32 || x.real == 0u32 || x.imaginary == 0u32)
    {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .cbrt_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn cbrt_prec_round_properties() {
    complex_float_cbrt_part_precs_and_rms_gen().test_properties(cbrt_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.cbrt_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.cbrt_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().cbrt_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.cbrt_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cbrt_prec_properties() {
    complex_float_part_precs_gen().test_properties(cbrt_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.cbrt_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.cbrt_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [x.clone().cbrt_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.cbrt_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cbrt_round_properties() {
    complex_float_cbrt_rms_gen().test_properties(cbrt_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn cbrt_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cbrt_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).cbrt_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+5.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.1+5.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+1.bb0i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        Down,
        Up,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        Up,
        Down,
        "1.1+1.bb0i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.d8+0.800i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.e0+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "0.d8+0.800i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.e0+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.e0+0.800i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "6.cE-33333334+1.d88E-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "7.0E-33333334+1.d80E-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "6.cE-33333334+1.d88E-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "7.0E-33333334+1.d80E-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "7.0E-33333334+1.d80E-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "6.4E-33333334+2.1eE-133333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "6.8E-33333334+2.1dE-133333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "6.4E-33333334+2.1eE-133333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "6.8E-33333334+2.1dE-133333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "6.4E-33333334+2.1eE-133333334i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        Floor,
        Ceiling,
        "2.8E+33333333",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        Ceiling,
        Floor,
        "2.aE+33333333",
        Greater,
        Equal,
    );
    test("1.0E+100000000", Down, Up, "2.8E+33333333", Less, Equal);
    test("1.0E+100000000", Up, Down, "2.aE+33333333", Greater, Equal);
    test(
        "1.0E+100000000",
        Nearest,
        Nearest,
        "2.8E+33333333",
        Less,
        Equal,
    );
    test(
        "-1.0E+100000000",
        Floor,
        Ceiling,
        "1.4E+33333333+2.2fE+33333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000",
        Ceiling,
        Floor,
        "1.5E+33333333+2.2eE+33333333i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000",
        Down,
        Up,
        "1.4E+33333333+2.2fE+33333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000",
        Up,
        Down,
        "1.5E+33333333+2.2eE+33333333i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000",
        Nearest,
        Nearest,
        "1.4E+33333333+2.2fE+33333333i",
        Less,
        Greater,
    );
    test(
        "1.b0E+100000000+1.0i",
        Floor,
        Ceiling,
        "3.0E+33333333+9.7cE-66666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+100000000+1.0i",
        Ceiling,
        Floor,
        "3.2E+33333333+9.78E-66666668i",
        Greater,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        Down,
        Up,
        "3.0E+33333333+9.7cE-66666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+100000000+1.0i",
        Up,
        Down,
        "3.2E+33333333+9.78E-66666668i",
        Greater,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        Nearest,
        Nearest,
        "3.0E+33333333+9.7cE-66666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.8E+33333333+d.74E-166666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.aE+33333333+d.70E-166666668i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Down,
        Up,
        "2.8E+33333333+d.74E-166666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Up,
        Down,
        "2.aE+33333333+d.70E-166666668i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.8E+33333333+d.70E-166666668i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "5.4E-33333334+3.2dE-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "5.8E-33333334+3.2cE-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "5.4E-33333334+3.2dE-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "5.8E-33333334+3.2cE-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "5.8E-33333334+3.2dE-33333334i",
        Greater,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0-1.550E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "2.2-1.558E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        Down,
        Up,
        "2.0-1.558E-100000001i",
        Less,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        Up,
        Down,
        "2.2-1.550E-100000001i",
        Greater,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0-1.558E-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        Floor,
        Ceiling,
        "1.b+1.008i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+8.0i",
        Ceiling,
        Floor,
        "1.c+1.000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        Down,
        Up,
        "1.b+1.008i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+8.0i",
        Up,
        Down,
        "1.c+1.000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        Nearest,
        Nearest,
        "1.c+1.000i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Floor,
        Ceiling,
        "1.0+4.00E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Ceiling,
        Floor,
        "1.1+3.ffE-8i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Down,
        Up,
        "1.0+4.00E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Up,
        Down,
        "1.1+3.ffE-8i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Nearest,
        Nearest,
        "1.0+4.00E-8i",
        Less,
        Greater,
    );
}

#[test]
fn test_cbrt() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.cbrt_assign();
        for z in [x.clone().cbrt(), (&x).cbrt(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "1.239088386#27-0.6496986598#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity+Infinity*i");
    test("NaN-Infinity*i", "Infinity+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-0.0i");
    test("Infinity+Infinity*i", "Infinity+Infinity*i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "Infinity+Infinity*i");
    test("-Infinity-0.0i", "Infinity-Infinity*i");
    test("-Infinity+1.0i", "Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "Infinity-Infinity*i");
    test("0.0", "0.0");
    test("-0.0", "0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "0.50#1+1.0#1i");
    test("-1.0-0.0i", "0.50#1-1.0#1i");
    test("1.0i", "1.0#1+0.50#1i");
    test("-1.0i", "1.0#1-0.50#1i");
    test("-1.0+1.0i", "1.0#1+1.0#1i");
    test("-1.0-1.0i", "1.0#1-1.0#1i");
    test("-2.0", "0.50#1+1.0#1i");
    test("-2.0-0.0i", "0.50#1-1.0#1i");
    test("-3.0-0.0i", "0.75#2-1.0#2i");
    test("-2.0+1.0i", "1.0#1+1.0#1i");
    test("2.0", "1.0#1");
    test("0.5-0.5i", "1.0#1-0.25#1i");
    test("-0.5", "0.50#1+0.50#1i");
    test("3.0+4.0i", "1.5#2+0.50#2i");
    test("0.6+0.8i", "0.938#4+0.312#4i");
    test("-0.4+0.8i", "0.750#4+0.625#4i");
    test("2.0-2.0i", "1.0#1-0.25#1i");
    test("-1.5-1.5i", "1.0#2-1.0#2i");
    test("2.5i", "1.2#3+0.62#3i");
    test("-0.0-3.0i", "1.0#2-0.75#2i");
    test("Infinity+1.0i", "Infinity");
    test("-Infinity-1.0i", "Infinity-Infinity*i");
    test("2.0+Infinity*i", "Infinity+Infinity*i");
    test("-2.0-Infinity*i", "Infinity-Infinity*i");
    test("-Infinity+Infinity*i", "Infinity+Infinity*i");
    test("-8.0", "1.0#1+2.0#1i");
    test("-8.0-0.0i", "1.0#1-2.0#1i");
    test("8.0", "2.0#1");
    test("8.0i", "2.0#1+1.0#1i");
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_helper(x: ComplexFloat) {
    let z = (&x).cbrt();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.cbrt_assign();
    for z_alt in [x.clone().cbrt(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.cbrt_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn cbrt_properties() {
    complex_float_gen().test_properties(cbrt_helper);
}

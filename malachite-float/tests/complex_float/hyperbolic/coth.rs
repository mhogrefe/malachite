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
use malachite_base::num::hyperbolic::traits::{Coth, CothAssign};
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
fn test_coth_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.coth_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.coth_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.coth_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.3186088533653512167376530419310#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.3186088533653512167376530419325#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0#1-1.3186088533653512167376530419325#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0#1-1.3186088533653512167376530419310#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.3186088533653512167376530419325#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.2624736669517719421963438009592#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.2624736669517719421963438009608#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.2624736669517719421963438009592#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.2624736669517719421963438009608#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.2624736669517719421963438009592#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.2624722#20-1.3186088533653511#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.2624741#20-1.3186088533653513#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.2624722#20-1.3186088533653513#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.2624741#20-1.3186088533653511#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.2624741#20-1.3186088533653513#53i",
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
    test(
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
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
    test("1.0", 10, 5, Nearest, Floor, "1.3125#10-0.0i", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.3125#10", Less, Equal);
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.3125#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.3125#10",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-0.656#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.625#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86816#10-0.219#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86816#10+0.211#5i",
        Less,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.0371#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0371#10",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0059#10",
        Less,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.98438#10-0.0332#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0371#10-0.0i", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.1719#10+0.812#5i",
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
        "-2.1641#10-0.0i",
        Less,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.99902#10-0.00513#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.82422#10-0.531#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.64551#10-0.719#5i",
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
        "-0.0+0.453#5i",
        Equal,
        Less,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-0.469#5i", Equal, Less);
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
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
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
        "-1.7656#10-0.750#5i",
        Greater,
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
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        10,
        1,
        Exact,
        Exact,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "0.25#1i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "1.0371#10-0.0i", Less, Equal);
}

#[test]
fn test_coth_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.coth_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.coth_prec_ref(prec_re, prec_im),
                x.coth_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0#1-1.0#1i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0#1-1.3186088533653512167376530419325#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.2624736669517719421963438009592#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.2624741#20-1.3186088533653513#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-Infinity", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.0000#10", Equal, Equal);
    test("0.0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "1.3125#10-0.0i", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.3125#10", Less, Equal);
    test("-1.0", 10, 5, "-1.3125#10-0.0i", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.3125#10", Greater, Equal);
    test("1.0i", 10, 5, "-0.656#5i", Equal, Less);
    test("-1.0i", 10, 5, "0.656#5i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "-0.86816#10-0.219#5i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-0.86816#10+0.219#5i", Less, Greater);
    test("-2.0", 10, 5, "-1.0371#10-0.0i", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-1.0371#10", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-1.0059#10", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.98438#10-0.0332#5i", Less, Less);
    test("2.0", 10, 5, "1.0371#10-0.0i", Less, Equal);
    test("0.5-0.5i", 10, 5, "1.1719#10+0.844#5i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, "-2.1641#10-0.0i", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.99902#10-0.00488#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.82422#10-0.500#5i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.64551#10-0.719#5i", Less, Less);
    test("-0.0+Infinity*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-0.0+0.453#5i", Equal, Less);
    test("0.0-2.0i", 10, 5, "-0.453#5i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-1.7656#10-0.719#5i", Greater, Greater);
}

#[test]
fn test_coth_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.coth_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.coth_round_ref(rm_re, rm_im),
            x.coth_round(rm_re, rm_im),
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
        "1.262473658#27-1.318608850#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "1.262473673#27-1.318608865#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "1.262473658#27-1.318608865#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "1.262473673#27-1.318608850#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "1.262473673#27-1.318608850#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "1.0#1-0.0i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "-1.0#1-0.0i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "-1.0#1", Equal, Equal);
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-1.0#1",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.0", Nearest, Floor, "-Infinity+NaN*i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-Infinity+NaN*i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1", Less, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("1.0i", Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "0.50#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-1.0#1-0.25#1i", Less, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1+0.12#1i", Less, Less);
    test("-2.0", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-1.0#2", Greater, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-1.0#1-0.062#1i", Less, Less);
    test("2.0", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "5.001e29#7+5.001e29#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-2.0#1-0.0i", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "1.0#2-0.0059#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "0.812#4-0.562#4i", Less, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.625#4-0.750#4i",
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
    test("-0.0+2.0i", Nearest, Floor, "-0.0+0.25#1i", Equal, Less);
    test("0.0-2.0i", Nearest, Floor, "-0.50#1i", Equal, Less);
    test("NaN+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test(
        "-Infinity-2.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test("2.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", Nearest, Floor, "-2.0#1-1.0#1i", Less, Less);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn coth_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn coth_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn coth_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn coth_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec(0, 10);
}

#[test]
#[should_panic]
fn coth_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn coth_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn coth_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec(10, 0);
}

#[test]
#[should_panic]
fn coth_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn coth_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn coth_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_round(Exact, Floor);
}

#[test]
#[should_panic]
fn coth_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn coth_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn coth_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_round(Floor, Exact);
}

#[test]
#[should_panic]
fn coth_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn coth_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.coth_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn coth_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.coth_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().coth_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.coth_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .coth_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).coth_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 && x.real != 0u32 {
        let (y, o) = x.real.coth_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 && x.imaginary != 0u32 {
        let (y, o) = x.imaginary.cot_prec_round_ref(prec_im, -rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&-y));
        assert_eq!(o_im, o.reverse());
    }
    if x.real.is_finite() && x.imaginary.is_finite() && (x.real != 0u32 || x.imaginary != 0u32) {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::coth_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.real.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).coth_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn coth_prec_round_properties() {
    complex_float_tanh_part_precs_and_rms_gen().test_properties(coth_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn coth_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.coth_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().coth_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.coth_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.coth_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn coth_prec_properties() {
    complex_float_part_precs_gen().test_properties(coth_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn coth_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.coth_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().coth_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.coth_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.coth_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn coth_round_properties() {
    complex_float_tanh_rms_gen().test_properties(coth_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn coth_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.coth_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).coth_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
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
        "8.0E+99999999-7.feE+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.8E+99999999-8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "8.0E+99999999-8.00E+99999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "8.8E+99999999-7.feE+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E+99999999-8.00E+99999999i",
        Less,
        Less,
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
        "-1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-8.8E+99999999-7.feE+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "-8.0E+99999999-8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "-8.0E+99999999-8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "-8.8E+99999999-7.feE+99999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-8.0E+99999999-8.00E+99999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E+99999999+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0E+100000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Down,
        Up,
        "f.8E+99999999+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Up,
        Down,
        "1.0E+100000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E+100000000+1.000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "0.f8-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.0-f.fcE+99999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "1.6E-100000000-0.a44i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "1.7E-100000000-0.a48i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "1.6E-100000000-0.a48i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "1.7E-100000000-0.a44i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "1.7E-100000000-0.a48i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.5-b.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.6-b.98E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "1.5-b.98E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.6-b.94E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.5-b.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "-f.fcE+99999999i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "-1.000E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "-1.000E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "-f.fcE+99999999i",
        Equal,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.000E+100000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "1.0E+100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.1E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        Down,
        Up,
        "1.0E+100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        Up,
        Down,
        "1.1E+100000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E+100000000-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.8-1.0E-100000000i",
        Floor,
        Ceiling,
        "-2.4+3.afE-100000000i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-100000000i",
        Ceiling,
        Floor,
        "-2.2+3.aeE-100000000i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-100000000i",
        Down,
        Up,
        "-2.2+3.afE-100000000i",
        Greater,
        Greater,
    );
    test(
        "-0.8-1.0E-100000000i",
        Up,
        Down,
        "-2.4+3.aeE-100000000i",
        Less,
        Less,
    );
    test(
        "-0.8-1.0E-100000000i",
        Nearest,
        Nearest,
        "-2.2+3.afE-100000000i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.00E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "8.0E+4-8.00E+4i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.00E+4i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "8.0E+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "8.8E+4-8.00E+4i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "8.8E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.00E+4i",
        Less,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "1.6E+9+2.5bE+9i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Down,
        Up,
        "1.6E+9+2.5bE+9i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "3.2E+4-6.66E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "3.4E+4-6.68E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00002i", Down, Up, "3.2E+4-6.68E+4i", Less, Less);
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "3.4E+4-6.66E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "3.4E+4-6.66E+4i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.d8-0.37bi", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.e0-0.37ci", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.d8-0.37ci", Less, Less);
    test("1.0+1.0i", Up, Down, "0.e0-0.37bi", Greater, Greater);
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "0.e0-0.37bi",
        Greater,
        Greater,
    );
    test("1.0i", Floor, Ceiling, "-0.a44i", Equal, Greater);
    test("1.0i", Ceiling, Floor, "-0.a48i", Equal, Less);
    test("1.0i", Down, Up, "-0.a48i", Equal, Less);
    test("1.0i", Up, Down, "-0.a44i", Equal, Greater);
    test("1.0i", Nearest, Nearest, "-0.a48i", Equal, Less);
    test("1.8", Floor, Ceiling, "1.1-0.0i", Less, Equal);
    test("1.8", Ceiling, Floor, "1.2-0.0i", Greater, Equal);
    test("1.8", Down, Up, "1.1-0.0i", Less, Equal);
    test("1.8", Up, Down, "1.2-0.0i", Greater, Equal);
    test("1.8", Nearest, Nearest, "1.2-0.0i", Greater, Equal);
    test("4.0+3.0i", Floor, Ceiling, "1.0+0.000c4ci", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "1.1+0.000c48i", Greater, Less);
    test("4.0+3.0i", Down, Up, "1.0+0.000c4ci", Less, Greater);
    test("4.0+3.0i", Up, Down, "1.1+0.000c48i", Greater, Less);
    test("4.0+3.0i", Nearest, Nearest, "1.0+0.000c4ci", Less, Greater);
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "0.f8-1.290E-12102203i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "1.0-1.298E-12102203i",
        Greater,
        Less,
    );
    test("1.0E+6+1.0i", Down, Up, "0.f8-1.298E-12102203i", Less, Less);
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "1.0-1.290E-12102203i",
        Greater,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.0-1.298E-12102203i",
        Greater,
        Less,
    );
    test(
        "2c5c85fd.0+1.0i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "2c5c85fd.0+1.0i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "2c5c85fd.0+1.0i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test("2c5c85fd.0+1.0i", Up, Down, "1.0-0.0i", Greater, Greater);
    test(
        "2c5c85fd.0+1.0i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "2c5c85fe.0+1.0i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "2c5c85fe.0+1.0i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "2c5c85fe.0+1.0i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test("2c5c85fe.0+1.0i", Up, Down, "1.0-0.0i", Greater, Greater);
    test(
        "2c5c85fe.0+1.0i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "-2c5c8600.0+1.0i",
        Floor,
        Ceiling,
        "-1.0-0.0i",
        Less,
        Greater,
    );
    test(
        "-2c5c8600.0+1.0i",
        Ceiling,
        Floor,
        "-0.f8-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-2c5c8600.0+1.0i",
        Down,
        Up,
        "-0.f8-1.000E-268435456i",
        Greater,
        Less,
    );
    test("-2c5c8600.0+1.0i", Up, Down, "-1.0-0.0i", Less, Greater);
    test(
        "-2c5c8600.0+1.0i",
        Nearest,
        Nearest,
        "-1.0-0.0i",
        Less,
        Greater,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0-0.0i",
        Less,
        Greater,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Down,
        Up,
        "1.0-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Up,
        Down,
        "1.1-0.0i",
        Greater,
        Greater,
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E+8-1.0E-268435456i", Up, Down, "1.1", Greater, Less);
    test(
        "1.0E+8-1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Less,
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
        "1.0E-268435456+4.0i",
        Floor,
        Ceiling,
        "1.bE-268435456-0.dd0i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+4.0i",
        Ceiling,
        Floor,
        "1.cE-268435456-0.dd4i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+4.0i",
        Down,
        Up,
        "1.bE-268435456-0.dd4i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+4.0i",
        Up,
        Down,
        "1.cE-268435456-0.dd0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+4.0i",
        Nearest,
        Nearest,
        "1.cE-268435456-0.dd0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "8.0E+149999999-7.feE+149999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "8.8E+149999999-8.00E+149999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "8.0E+149999999-8.00E+149999999i",
        Less,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "8.8E+149999999-7.feE+149999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "8.0E+149999999-8.00E+149999999i",
        Less,
        Less,
    );
    test(
        "-1.0E+100000000-1.0i",
        Floor,
        Ceiling,
        "-1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000-1.0i",
        Ceiling,
        Floor,
        "-0.f8",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000-1.0i",
        Down,
        Up,
        "-0.f8+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-1.0E+100000000-1.0i", Up, Down, "-1.0", Less, Less);
    test("-1.0E+100000000-1.0i", Nearest, Nearest, "-1.0", Less, Less);
    test(
        "0.8-1.0E-100000000i",
        Floor,
        Ceiling,
        "2.2+3.afE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-100000000i",
        Ceiling,
        Floor,
        "2.4+3.aeE-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-100000000i",
        Down,
        Up,
        "2.2+3.afE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-100000000i",
        Up,
        Down,
        "2.4+3.aeE-100000000i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-100000000i",
        Nearest,
        Nearest,
        "2.2+3.afE-100000000i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Floor,
        Ceiling,
        "0.f8-4.9aE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Ceiling,
        Floor,
        "1.0-4.9cE-185i",
        Greater,
        Less,
    );
    test("100.0+1.0i", Down, Up, "0.f8-4.9cE-185i", Less, Less);
    test("100.0+1.0i", Up, Down, "1.0-4.9aE-185i", Greater, Greater);
    test(
        "100.0+1.0i",
        Nearest,
        Nearest,
        "1.0-4.9aE-185i",
        Greater,
        Greater,
    );
    test(
        "100.0+0.8i",
        Floor,
        Ceiling,
        "1.0-4.42E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+0.8i",
        Ceiling,
        Floor,
        "1.1-4.44E-185i",
        Greater,
        Less,
    );
    test("100.0+0.8i", Down, Up, "1.0-4.44E-185i", Less, Less);
    test("100.0+0.8i", Up, Down, "1.1-4.42E-185i", Greater, Greater);
    test(
        "100.0+0.8i",
        Nearest,
        Nearest,
        "1.0-4.42E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Floor,
        Ceiling,
        "0.f8+3.d6E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Ceiling,
        Floor,
        "1.0+3.d5E-185i",
        Greater,
        Less,
    );
    test("100.0+2.0i", Down, Up, "0.f8+3.d6E-185i", Less, Greater);
    test("100.0+2.0i", Up, Down, "1.0+3.d5E-185i", Greater, Less);
    test(
        "100.0+2.0i",
        Nearest,
        Nearest,
        "1.0+3.d5E-185i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        Floor,
        Ceiling,
        "1.0+1.6a8E-185i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Ceiling,
        Floor,
        "1.1+1.6a0E-185i",
        Greater,
        Less,
    );
    test("100.0+3.0i", Down, Up, "1.0+1.6a8E-185i", Less, Greater);
    test("100.0+3.0i", Up, Down, "1.1+1.6a0E-185i", Greater, Less);
    test(
        "100.0+3.0i",
        Nearest,
        Nearest,
        "1.0+1.6a0E-185i",
        Less,
        Less,
    );
    test(
        "-100.0+1.0i",
        Floor,
        Ceiling,
        "-1.0-4.9aE-185i",
        Less,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Ceiling,
        Floor,
        "-0.f8-4.9cE-185i",
        Greater,
        Less,
    );
    test("-100.0+1.0i", Down, Up, "-0.f8-4.9cE-185i", Greater, Less);
    test("-100.0+1.0i", Up, Down, "-1.0-4.9aE-185i", Less, Greater);
    test(
        "-100.0+1.0i",
        Nearest,
        Nearest,
        "-1.0-4.9aE-185i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Floor,
        Ceiling,
        "1.0+e.48E-194i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Ceiling,
        Floor,
        "1.1+e.44E-194i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Down,
        Up,
        "1.0+e.48E-194i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Up,
        Down,
        "1.1+e.44E-194i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Nearest,
        Nearest,
        "1.0+e.44E-194i",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "0.c0-b.8cE-27i",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "0.c8-b.90E-27i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "0.c0-b.90E-27i",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "0.c8-b.8cE-27i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "0.c0-b.90E-27i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "0.00f8-1.b80E-26i",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "0.010-1.b88E-26i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "0.00f8-1.b88E-26i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "0.010-1.b80E-26i",
        Greater,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "0.010-1.b80E-26i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "f.8E-11+1.b88E-26i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.0E-10+1.b80E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Down,
        Up,
        "f.8E-11+1.b88E-26i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.0E-10+1.b80E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.0E-10+1.b80E-26i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Floor,
        Ceiling,
        "1.0E+10+d.c4E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Ceiling,
        Floor,
        "1.1E+10+d.c0E-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Down,
        Up,
        "1.0E+10+d.c4E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Up,
        Down,
        "1.1E+10+d.c0E-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Nearest,
        Nearest,
        "1.0E+10+d.c0E-6i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+6.8E-200000001i",
        Floor,
        Ceiling,
        "1.0E+100000000-0.67ei",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+6.8E-200000001i",
        Ceiling,
        Floor,
        "1.1E+100000000-0.680i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+6.8E-200000001i",
        Down,
        Up,
        "1.0E+100000000-0.680i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+6.8E-200000001i",
        Up,
        Down,
        "1.1E+100000000-0.67ei",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+6.8E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000-0.680i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+6.9E-200000001i",
        Floor,
        Ceiling,
        "1.0E+100000000-0.68ei",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+6.9E-200000001i",
        Ceiling,
        Floor,
        "1.1E+100000000-0.690i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+6.9E-200000001i",
        Down,
        Up,
        "1.0E+100000000-0.690i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+6.9E-200000001i",
        Up,
        Down,
        "1.1E+100000000-0.68ei",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+6.9E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000-0.690i",
        Less,
        Less,
    );
    test(
        "9.3E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.90-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "9.3E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.98-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "9.3E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.90-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "9.3E-200000001+1.0E-100000000i",
        Up,
        Down,
        "0.98-f.fcE+99999999i",
        Greater,
        Greater,
    );
    test(
        "9.3E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.90-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "9.4E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.90-f.fcE+99999999i",
        Less,
        Greater,
    );
    test(
        "9.4E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.98-1.000E+100000000i",
        Greater,
        Less,
    );
    test(
        "9.4E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.90-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "9.4E-200000001+1.0E-100000000i",
        Up,
        Down,
        "0.98-f.fcE+99999999i",
        Greater,
        Greater,
    );
    test(
        "9.4E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.90-1.000E+100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-6.8E-200000001i",
        Floor,
        Ceiling,
        "1.0E+100000000+0.680i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-6.8E-200000001i",
        Ceiling,
        Floor,
        "1.1E+100000000+0.67ei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-6.8E-200000001i",
        Down,
        Up,
        "1.0E+100000000+0.680i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-6.8E-200000001i",
        Up,
        Down,
        "1.1E+100000000+0.67ei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-6.8E-200000001i",
        Nearest,
        Nearest,
        "1.0E+100000000+0.680i",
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
fn test_coth() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.coth_assign();
        for z in [(&x).coth(), x.coth(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "1.262473673#27-1.318608850#27i");
    test("NaN", "NaN-0.0i");
    test("NaN-0.0i", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "1.0#1-0.0i");
    test("Infinity-0.0i", "1.0#1");
    test("Infinity-2.0i", "1.0#1-0.0i");
    test("Infinity+Infinity*i", "1.0#1-0.0i");
    test("Infinity+NaN*i", "1.0#1-0.0i");
    test("-Infinity", "-1.0#1-0.0i");
    test("-Infinity-0.0i", "-1.0#1");
    test("-Infinity+1.0i", "-1.0#1-0.0i");
    test("-Infinity-Infinity*i", "-1.0#1");
    test("0.0", "Infinity+NaN*i");
    test("-0.0", "-Infinity+NaN*i");
    test("-0.0i", "Infinity+NaN*i");
    test("-0.0-0.0i", "-Infinity+NaN*i");
    test("1.0", "1.0#1-0.0i");
    test("1.0-0.0i", "1.0#1");
    test("-1.0", "-1.0#1-0.0i");
    test("-1.0-0.0i", "-1.0#1");
    test("1.0i", "-0.50#1i");
    test("-1.0i", "0.50#1i");
    test("-1.0+1.0i", "-1.0#1-0.25#1i");
    test("-1.0-1.0i", "-1.0#1+0.25#1i");
    test("-2.0", "-1.0#1-0.0i");
    test("-2.0-0.0i", "-1.0#1");
    test("-3.0-0.0i", "-1.0#2");
    test("-2.0+1.0i", "-1.0#1-0.031#1i");
    test("2.0", "1.0#1-0.0i");
    test("0.5-0.5i", "1.0#1+1.0#1i");
    test("1.0e-30-1.0e-30i", "5.001e29#7+5.001e29#7i");
    test("-0.5", "-2.0#1-0.0i");
    test("3.0+4.0i", "1.0#2-0.0059#2i");
    test("0.6+0.8i", "0.812#4-0.500#4i");
    test("-0.4+0.8i", "-0.625#4-0.688#4i");
}

#[test]
fn coth_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).coth();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().coth()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.coth_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.coth_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

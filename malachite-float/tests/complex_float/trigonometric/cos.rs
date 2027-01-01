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
use malachite_base::num::trigonometric::traits::{Cos, CosAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_cosh_part_precs_and_rms_gen, complex_float_cosh_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_cos_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.cos_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.cos_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "4.0#1+4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "8.0#1+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "4.0#1+4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "8.0#1+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "8.0#1+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "4.0#1+2.4684015594054684414172608225572#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "8.0#1+2.4684015594054684414172608225540#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "4.0#1+2.4684015594054684414172608225572#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "8.0#1+2.4684015594054684414172608225540#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "8.0#1+2.4684015594054684414172608225540#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "7.1912404609078720832521068149506#100+4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "7.1912404609078720832521068149569#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "7.1912404609078720832521068149506#100+4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "7.1912404609078720832521068149569#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "7.1912404609078720832521068149569#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "7.1912384#20+2.4684015594054687#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "7.1912460#20+2.4684015594054682#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "7.1912384#20+2.4684015594054687#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "7.1912460#20+2.4684015594054682#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "7.1912384#20+2.4684015594054682#53i",
        Less,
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
        "Infinity-Infinity*i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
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
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "0.54004#10-0.0i", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.54004#10", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.54004#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.54004#10-0.0i",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "1.5430#10-0.0i", Less, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "1.5430#10", Less, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.83398#10+0.969#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.83398#10-1.00#5i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.41602#10", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.41602#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99023#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.64258#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.41602#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.98926#10+0.242#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+9.72e-61#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.87793#10", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-27.031#10-3.88#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.0938#10-0.531#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.2383#10+0.344#5i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "3.7617#10", Less, Equal);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "3.7617#10", Less, Equal);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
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
        "-Infinity-Infinity*i",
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
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "0.90527#10+0.121#5i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0000#10-0.0i", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "NaN-0.0i", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN-0.0i", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0", 10, 1, Floor, Exact, "-0.41650#10-0.0i", Less, Equal);
    test("2.0i", 10, 1, Floor, Exact, "3.7617#10-0.0i", Less, Equal);
}

#[test]
fn test_cos_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.cos_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.cos_prec_ref(prec_re, prec_im),
                x.cos_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "8.0#1+2.0#1i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "8.0#1+2.4684015594054684414172608225540#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "7.1912404609078720832521068149569#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "7.1912384#20+2.4684015594054682#53i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0", 10, 5, "0.54004#10-0.0i", Less, Equal);
    test("1.0-0.0i", 10, 5, "0.54004#10", Less, Equal);
    test("-1.0", 10, 5, "0.54004#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "0.54004#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "1.5430#10-0.0i", Less, Equal);
    test("-1.0i", 10, 5, "1.5430#10", Less, Equal);
    test("-1.0+1.0i", 10, 5, "0.83398#10+1.00#5i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "0.83398#10-1.00#5i", Greater, Less);
    test("-2.0", 10, 5, "-0.41602#10", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.41602#10-0.0i", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.99023#10-0.0i", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.64258#10+1.06#5i", Less, Less);
    test("2.0", 10, 5, "-0.41602#10-0.0i", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.98926#10+0.250#5i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "1.0000#10+1.01e-60#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "0.87793#10", Greater, Equal);
    test("3.0+4.0i", 10, 5, "-27.031#10-3.88#5i", Greater, Less);
    test("0.6+0.8i", 10, 5, "1.0938#10-0.531#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "1.2383#10+0.359#5i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "Infinity", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN-0.0i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, "3.7617#10", Less, Equal);
    test("0.0-2.0i", 10, 5, "3.7617#10", Less, Equal);
    test("NaN+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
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
    test("-0.5+0.25i", 10, 5, "0.90527#10+0.121#5i", Greater, Less);
}

#[test]
fn test_cos_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.cos_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in
            [x.cos_round_ref(rm_re, rm_im), x.cos_round(rm_re, rm_im), (z_alt, o_re_alt, o_im_alt)]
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
        "7.191240430#27+2.468401581#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "7.191240489#27+2.468401551#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "7.191240430#27+2.468401581#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "7.191240489#27+2.468401551#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "7.191240489#27+2.468401551#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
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
    test("Infinity", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "0.50#1", Less, Equal);
    test("-1.0", Nearest, Floor, "0.50#1", Less, Equal);
    test("-1.0-0.0i", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("1.0i", Nearest, Floor, "2.0#1-0.0i", Greater, Equal);
    test("-1.0i", Nearest, Floor, "2.0#1", Greater, Equal);
    test("-1.0+1.0i", Nearest, Floor, "1.0#1+0.50#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "1.0#1-1.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-0.50#1", Less, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-0.50#1-0.0i", Less, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-1.0#2-0.0i", Less, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-0.50#1+1.0#1i", Greater, Less);
    test("2.0", Nearest, Floor, "-0.50#1-0.0i", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.12#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "1.000#7+9.918e-61#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "1.0#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "-24.0#2-4.0#2i", Greater, Less);
    test("0.6+0.8i", Nearest, Floor, "1.12#4-0.562#4i", Greater, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "1.25#4+0.344#4i",
        Greater,
        Less,
    );
    test("-0.0+Infinity*i", Nearest, Floor, "Infinity", Equal, Equal);
    test("0.0-Infinity*i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", Nearest, Floor, "4.0#1", Greater, Equal);
    test("0.0-2.0i", Nearest, Floor, "4.0#1", Greater, Equal);
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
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
        "-0.5+0.25i",
        Nearest,
        Floor,
        "1.0#1+0.062#1i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn cos_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cos_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cos_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cos_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cos_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec(0, 10);
}

#[test]
#[should_panic]
fn cos_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn cos_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn cos_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec(10, 0);
}

#[test]
#[should_panic]
fn cos_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn cos_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn cos_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_round(Exact, Floor);
}

#[test]
#[should_panic]
fn cos_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn cos_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn cos_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_round(Floor, Exact);
}

#[test]
#[should_panic]
fn cos_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn cos_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.cos_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn cos_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cos_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cos_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .cos_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).cos_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - cos(x) = cosh(ix)
    let ix = ComplexFloat {
        real: -&x.imaginary,
        imaginary: x.real.clone(),
    };
    let (z_alt, o_re_alt, o_im_alt) = ix.cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the functions of a `Float` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.cos_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.cosh_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::cos_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.imaginary.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).cos_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn cos_prec_round_properties() {
    complex_float_cosh_part_precs_and_rms_gen().test_properties(cos_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cos_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.cos_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cos_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cos_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.cos_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cos_prec_properties() {
    complex_float_part_precs_gen().test_properties(cos_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cos_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.cos_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().cos_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.cos_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.cos_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cos_round_properties() {
    complex_float_cosh_rms_gen().test_properties(cos_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn cos_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cos_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).cos_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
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
        "0.f8-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "0.f8-1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0-f.fcE-200000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "1.0-2.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "1.1-2.01E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "1.0-2.01E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "1.1-2.00E-200000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-2.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-1.ff8E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-2.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "0.f8-2.00E-200000000i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0-1.ff8E-200000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-2.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "1.0-6.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "1.1-6.02E-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "1.0-6.02E-200000000i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "1.1-6.00E-200000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-6.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-5.feE-200000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-6.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "0.f8-6.00E-200000000i",
        Less,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "1.0-5.feE-200000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-6.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+1.000E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Down,
        Up,
        "0.f8+1.000E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Up,
        Down,
        "1.0+f.fcE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+1.000E-200000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.1",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.88-d.74E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.90-d.78E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.88-d.78E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.90-d.74E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.88-d.78E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "1.8-1.2c8E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "1.9-1.2d0E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "1.8-1.2d0E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "1.9-1.2c8E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "1.9-1.2d0E-100000000i",
        Greater,
        Less,
    );
    test("1.0E-100000000", Floor, Ceiling, "0.f8-0.0i", Less, Equal);
    test("1.0E-100000000", Ceiling, Floor, "1.0-0.0i", Greater, Equal);
    test("1.0E-100000000", Down, Up, "0.f8-0.0i", Less, Equal);
    test("1.0E-100000000", Up, Down, "1.0-0.0i", Greater, Equal);
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Equal,
    );
    test("1.0E-100000000i", Floor, Ceiling, "1.0-0.0i", Less, Equal);
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1-0.0i",
        Greater,
        Equal,
    );
    test("1.0E-100000000i", Down, Up, "1.0-0.0i", Less, Equal);
    test("1.0E-100000000i", Up, Down, "1.1-0.0i", Greater, Equal);
    test("1.0E-100000000i", Nearest, Nearest, "1.0-0.0i", Less, Equal);
    test(
        "-1.0E-100000000-0.8i",
        Floor,
        Ceiling,
        "1.2-8.54E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Ceiling,
        Floor,
        "1.3-8.58E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Down,
        Up,
        "1.2-8.58E-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Up,
        Down,
        "1.3-8.54E-100000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Nearest,
        Nearest,
        "1.2-8.58E-100000001i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "1.0-1.000E-10i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "0.f8-1.000E-10i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "1.0-f.fcE-11i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "1.0-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "1.0-1.000E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "1.1-1.008E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "1.0-1.008E-10i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "1.1-1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "1.0-1.000E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "1.0-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "0.f8-1.000E-10i",
        Less,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "1.0-f.fcE-11i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "1.0-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "0.f8+f.00E-20i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "1.0+e.fcE-20i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "0.f8+f.00E-20i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "1.0+e.fcE-20i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "1.0+f.00E-20i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.f8-1.ff8E-10i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "1.0-2.00E-10i",
        Greater,
        Less,
    );
    test("0.00002+0.00001i", Down, Up, "0.f8-2.00E-10i", Less, Less);
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "1.0-1.ff8E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "1.0-2.00E-10i",
        Greater,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.d0-0.fd0i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.d8-0.fd4i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.d0-0.fd4i", Less, Less);
    test("1.0+1.0i", Up, Down, "0.d8-0.fd0i", Greater, Greater);
    test("1.0+1.0i", Nearest, Nearest, "0.d8-0.fd4i", Greater, Less);
    test("1.0", Floor, Ceiling, "0.88-0.0i", Less, Equal);
    test("1.0", Ceiling, Floor, "0.90-0.0i", Greater, Equal);
    test("1.0", Down, Up, "0.88-0.0i", Less, Equal);
    test("1.0", Up, Down, "0.90-0.0i", Greater, Equal);
    test("1.0", Nearest, Nearest, "0.88-0.0i", Less, Equal);
    test("1.8i", Floor, Ceiling, "2.4-0.0i", Less, Equal);
    test("1.8i", Ceiling, Floor, "2.6-0.0i", Greater, Equal);
    test("1.8i", Down, Up, "2.4-0.0i", Less, Equal);
    test("1.8i", Up, Down, "2.6-0.0i", Greater, Equal);
    test("1.8i", Nearest, Nearest, "2.6-0.0i", Greater, Equal);
    test("3.0+4.0i", Floor, Ceiling, "-1c.0-3.d9i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "-1b.0-3.dai", Greater, Less);
    test("3.0+4.0i", Down, Up, "-1b.0-3.dai", Greater, Less);
    test("3.0+4.0i", Up, Down, "-1c.0-3.d9i", Less, Greater);
    test("3.0+4.0i", Nearest, Nearest, "-1b.0-3.dai", Greater, Less);
    test("1.0E+20+1.0i", Floor, Ceiling, "0.c8+1.028i", Less, Greater);
    test("1.0E+20+1.0i", Ceiling, Floor, "0.d0+1.020i", Greater, Less);
    test("1.0E+20+1.0i", Down, Up, "0.c8+1.028i", Less, Greater);
    test("1.0E+20+1.0i", Up, Down, "0.d0+1.020i", Greater, Less);
    test("1.0E+20+1.0i", Nearest, Nearest, "0.c8+1.020i", Less, Less);
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "1.5E+6051101-2.1aE+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "1.6E+6051101-2.1bE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "1.5E+6051101-2.1bE+6051101i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "1.6E+6051101-2.1aE+6051101i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "1.6E+6051101-2.1bE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Floor,
        Ceiling,
        "1.aE+268435455-2.97E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Ceiling,
        Floor,
        "1.bE+268435455-2.98E+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Down,
        Up,
        "1.aE+268435455-2.98E+268435455i",
        Less,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Up,
        Down,
        "1.bE+268435455-2.97E+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Nearest,
        Nearest,
        "1.bE+268435455-2.97E+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Floor,
        Ceiling,
        "4.8E+268435455-7.0aE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Ceiling,
        Floor,
        "4.cE+268435455-7.0cE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Down,
        Up,
        "4.8E+268435455-7.0cE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Up,
        Down,
        "4.cE+268435455-7.0aE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Nearest,
        Nearest,
        "4.8E+268435455-7.0aE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0-2c5c8600.0i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Floor,
        Ceiling,
        "7.cE+268435455-3.ddE+168435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Ceiling,
        Floor,
        "Infinity-3.deE+168435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Down,
        Up,
        "7.cE+268435455-3.deE+168435456i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Up,
        Down,
        "Infinity-3.ddE+168435456i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Nearest,
        Nearest,
        "Infinity-3.ddE+168435456i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "-0.a8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "-0.a0",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Down,
        Up,
        "-0.a0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("4.0+1.0E-268435456i", Up, Down, "-0.a8", Less, Less);
    test(
        "4.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "-0.a8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
}

#[test]
fn test_cos() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.cos_assign();
        for z in [(&x).cos(), x.cos(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "7.191240489#27+2.468401551#27i");
    test("NaN", "NaN-0.0i");
    test("NaN-0.0i", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity-Infinity*i");
    test("NaN-Infinity*i", "Infinity+NaN*i");
    test("Infinity", "NaN-0.0i");
    test("Infinity-0.0i", "NaN");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN");
    test("-Infinity-0.0i", "NaN-0.0i");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "Infinity+NaN*i");
    test("0.0", "1.0#1-0.0i");
    test("-0.0", "1.0#1");
    test("-0.0i", "1.0#1");
    test("-0.0-0.0i", "1.0#1-0.0i");
    test("1.0", "0.50#1-0.0i");
    test("1.0-0.0i", "0.50#1");
    test("-1.0", "0.50#1");
    test("-1.0-0.0i", "0.50#1-0.0i");
    test("1.0i", "2.0#1-0.0i");
    test("-1.0i", "2.0#1");
    test("-1.0+1.0i", "1.0#1+1.0#1i");
    test("-1.0-1.0i", "1.0#1-1.0#1i");
    test("-2.0", "-0.50#1");
    test("-2.0-0.0i", "-0.50#1-0.0i");
    test("-3.0-0.0i", "-1.0#2-0.0i");
    test("-2.0+1.0i", "-0.50#1+1.0#1i");
    test("2.0", "-0.50#1-0.0i");
    test("0.5-0.5i", "1.0#1+0.25#1i");
    test("1.0e-30-1.0e-30i", "1.000#7+1.002e-60#7i");
    test("-0.5", "1.0#1");
    test("3.0+4.0i", "-24.0#2-4.0#2i");
    test("0.6+0.8i", "1.12#4-0.500#4i");
    test("-0.4+0.8i", "1.25#4+0.344#4i");
}

#[test]
fn cos_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).cos();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().cos()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.cos_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.cos_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

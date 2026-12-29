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
use malachite_base::num::hyperbolic::traits::{InverseGudermannian, InverseGudermannianAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_inverse_gudermannian_part_precs_and_rms_gen,
    complex_float_inverse_gudermannian_rms_gen, complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_inverse_gudermannian_prec_round() {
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
            z_1.inverse_gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.inverse_gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.031#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.062#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.031#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.062#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.031#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.031#1-1.4461881650694916482864649354990#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062#1-1.4461881650694916482864649355005#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031#1-1.4461881650694916482864649355005#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062#1-1.4461881650694916482864649354990#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031#1-1.4461881650694916482864649354990#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.043021176176313733172389399702821#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.043021176176313733172389399702870#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.043021176176313733172389399702821#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.043021176176313733172389399702870#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.043021176176313733172389399702821#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.043021142#20-1.4461881650694914#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.043021202#20-1.4461881650694917#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.043021142#20-1.4461881650694917#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.043021202#20-1.4461881650694914#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.043021202#20-1.4461881650694917#53i",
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
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
    );
    test("Infinity", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
        "1.56#5i",
        Equal,
        Less,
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
        "-0.0-1.62#5i",
        Equal,
        Less,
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
    test("1.0", 10, 5, Nearest, Floor, "1.2266#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.2266#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-1.2266#10", Less, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2266#10-0.0i",
        Less,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "0.844#5i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.875#5i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.61133#10+1.12#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.61133#10-1.19#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.5234#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5234#10-3.25#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.14209#10-3.25#5i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.67676#10+1.88#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "1.5234#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.45410#10-0.562#5i",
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
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.52246#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0051651#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.46484#10+0.812#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.30176#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.24658#10-1.69#5i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.45264#10-1.56#5i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.38#5i", Equal, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.50#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
        "1.56#5i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.62#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+1.56#5i",
        Equal,
        Less,
    );
    test("2.0i", 10, 5, Nearest, Floor, "1.25#5i", Equal, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+1.25#5i",
        Equal,
        Less,
    );
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5234#10-3.25#5i",
        Less,
        Less,
    );
    test("-2.0i", 10, 5, Nearest, Floor, "-1.31#5i", Equal, Less);
    test(
        "-0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.31#5i",
        Equal,
        Less,
    );
    test("4.75i", 10, 5, Nearest, Floor, "1.50#5i", Equal, Less);
    test("1.5i", 10, 5, Nearest, Floor, "1.12#5i", Equal, Less);
    test(
        "100.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0068207#10+1.50#5i",
        Greater,
        Less,
    );
    test(
        "5.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.1379e-44#10-1.62#5i",
        Less,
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
        "-0.0-1.62#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62#5i",
        Equal,
        Less,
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
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56#5i",
        Equal,
        Less,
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
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_inverse_gudermannian_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.inverse_gudermannian_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().inverse_gudermannian_prec(prec_re, prec_im),
                x.inverse_gudermannian_prec_ref(prec_re, prec_im),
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
        "0.031#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.031#1-1.4461881650694916482864649354990#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.043021176176313733172389399702821#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.043021202#20-1.4461881650694917#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-0.0-1.56#5i",
        Equal,
        Greater,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "1.2266#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "1.2266#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-1.2266#10", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-1.2266#10-0.0i", Less, Equal);
    test("1.0i", 10, 5, "0.875#5i", Equal, Greater);
    test("-1.0i", 10, 5, "-0.875#5i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.61133#10+1.12#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.61133#10-1.12#5i", Greater, Greater);
    test("-2.0", 10, 5, "-1.5234#10+3.12#5i", Greater, Less);
    test("-2.0-0.0i", 10, 5, "-1.5234#10-3.12#5i", Greater, Greater);
    test("-3.0-0.0i", 10, 5, "-0.14209#10-3.12#5i", Less, Greater);
    test("-2.0+1.0i", 10, 5, "-0.67676#10+1.94#5i", Less, Greater);
    test("2.0", 10, 5, "1.5234#10+3.12#5i", Less, Less);
    test("0.5-0.5i", 10, 5, "0.45410#10-0.531#5i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.52246#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.0051651#10+1.62#5i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.46484#10+0.844#5i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "-0.30176#10+0.781#5i", Greater, Greater);
    test("2.0-2.0i", 10, 5, "0.24658#10-1.69#5i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "-0.45264#10-1.56#5i", Less, Less);
    test("2.5i", 10, 5, "1.44#5i", Equal, Greater);
    test("-0.0-3.0i", 10, 5, "-0.0-1.50#5i", Equal, Less);
    test("Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("-2.0-Infinity*i", 10, 5, "-0.0-1.56#5i", Equal, Greater);
    test("-Infinity+Infinity*i", 10, 5, "-0.0+1.56#5i", Equal, Less);
    test("2.0i", 10, 5, "1.31#5i", Equal, Greater);
    test("-0.0+2.0i", 10, 5, "-0.0+1.31#5i", Equal, Greater);
    test("2.0-0.0i", 10, 5, "1.5234#10-3.12#5i", Less, Greater);
    test("-2.0i", 10, 5, "-1.31#5i", Equal, Less);
    test("-0.0-2.0i", 10, 5, "-0.0-1.31#5i", Equal, Less);
    test("4.75i", 10, 5, "1.56#5i", Equal, Greater);
    test("1.5i", 10, 5, "1.12#5i", Equal, Less);
    test(
        "100.0+5.0i",
        10,
        5,
        "-0.0068207#10+1.56#5i",
        Greater,
        Greater,
    );
    test("5.0-100.0i", 10, 5, "-7.1379e-44#10-1.56#5i", Less, Greater);
    test("-Infinity+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "-0.0-1.56#5i", Equal, Greater);
    test("Infinity-Infinity*i", 10, 5, "-1.56#5i", Equal, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "-0.0+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "1.56#5i", Equal, Less);
    test("-Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_inverse_gudermannian_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.inverse_gudermannian_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().inverse_gudermannian_round(rm_re, rm_im),
            x.inverse_gudermannian_round_ref(rm_re, rm_im),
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
        "0.04302117601#27-1.446188152#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.04302117648#27-1.446188167#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.04302117601#27-1.446188167#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.04302117648#27-1.446188152#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.04302117601#27-1.446188167#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("NaN-Infinity*i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-0.0-2.0#1i",
        Equal,
        Less,
    );
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1", Less, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1", Greater, Equal);
    test("-1.0-0.0i", Nearest, Floor, "-1.0#1-0.0i", Greater, Equal);
    test("1.0i", Nearest, Floor, "0.50#1i", Equal, Less);
    test("-1.0i", Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-1.0+1.0i", Nearest, Floor, "-0.50#1+1.0#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-0.50#1-2.0#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-2.0#1+2.0#1i", Less, Less);
    test("-2.0-0.0i", Nearest, Floor, "-2.0#1-4.0#1i", Less, Less);
    test("-3.0-0.0i", Nearest, Floor, "-0.12#2-4.0#2i", Greater, Less);
    test("-2.0+1.0i", Nearest, Floor, "-0.50#1+1.0#1i", Greater, Less);
    test("2.0", Nearest, Floor, "2.0#1+2.0#1i", Greater, Less);
    test("0.5-0.5i", Nearest, Floor, "0.50#1-1.0#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-1.011e-30#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("3.0+4.0i", Nearest, Floor, "0.0059#2+1.5#2i", Greater, Less);
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.469#4+0.812#4i",
        Greater,
        Less,
    );
    test("-0.4+0.8i", Nearest, Floor, "-0.312#4+0.750#4i", Less, Less);
    test("2.0-2.0i", Nearest, Floor, "0.25#1-2.0#1i", Greater, Less);
    test("-1.5-1.5i", Nearest, Floor, "-0.50#2-2.0#2i", Less, Less);
    test("2.5i", Nearest, Floor, "1.2#3i", Equal, Less);
    test("-0.0-3.0i", Nearest, Floor, "-0.0-1.5#2i", Equal, Less);
    test("Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "1.0#1i", Equal, Less);
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "-0.0-2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "-0.0+1.0#1i",
        Equal,
        Less,
    );
    test("2.0i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-0.0+2.0i", Nearest, Floor, "-0.0+1.0#1i", Equal, Less);
    test("2.0-0.0i", Nearest, Floor, "2.0#1-4.0#1i", Greater, Less);
    test("-2.0i", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-0.0-2.0i", Nearest, Floor, "-0.0-2.0#1i", Equal, Less);
    test("4.75i", Nearest, Floor, "1.50#5i", Equal, Less);
    test("1.5i", Nearest, Floor, "1.0#2i", Equal, Less);
    test(
        "100.0+5.0i",
        Nearest,
        Floor,
        "-0.00684#5+1.50#5i",
        Less,
        Less,
    );
    test(
        "5.0-100.0i",
        Nearest,
        Floor,
        "-7.01e-44#5-1.62#5i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", Nearest, Floor, "-0.0-2.0#1i", Equal, Less);
    test(
        "Infinity-Infinity*i",
        Nearest,
        Floor,
        "-2.0#1i",
        Equal,
        Less,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "-0.0+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", Nearest, Floor, "1.0#1i", Equal, Less);
    test("-Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec(0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec(10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_round(Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_round(Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.inverse_gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) =
        z_1.inverse_gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            (-&x).inverse_gudermannian_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the Gudermannian function are exchanged, if those of x are
    let y = ComplexFloat {
        real: x.imaginary.clone(),
        imaginary: x.real.clone(),
    };
    let (y, o_im_alt, o_re_alt) = y.gudermannian_prec_round_ref(prec_im, prec_re, rm_im, rm_re);
    let z_alt = ComplexFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.real == 0u32 && !x.imaginary.is_nan() {
        // - agrees with the real function on the imaginary axis
        let (y, o) = x.imaginary.gudermannian_prec_round_ref(prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
        assert_eq!(z.real, 0u32);
        assert_eq!(o_re, Equal);
    }
    if x.real.lt_abs(&1000000u32)
        && x.imaginary.lt_abs(&1000000u32)
        && !(x.imaginary == 0u32 && x.imaginary.is_sign_negative())
    {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn inverse_gudermannian_prec_round_properties() {
    complex_float_inverse_gudermannian_part_precs_and_rms_gen()
        .test_properties(inverse_gudermannian_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.inverse_gudermannian_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.inverse_gudermannian_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().inverse_gudermannian_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.inverse_gudermannian_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn inverse_gudermannian_prec_properties() {
    complex_float_part_precs_gen().test_properties(inverse_gudermannian_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_round_helper(
    (x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.inverse_gudermannian_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.inverse_gudermannian_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().inverse_gudermannian_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.inverse_gudermannian_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn inverse_gudermannian_round_properties() {
    complex_float_inverse_gudermannian_rms_gen().test_properties(inverse_gudermannian_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn inverse_gudermannian_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.inverse_gudermannian_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).inverse_gudermannian_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
            {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-8000000i",
        Floor,
        Ceiling,
        "1.000E-8000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Ceiling,
        Floor,
        "f.fcE-8000001i",
        Equal,
        Less,
    );
    test("1.0E-8000000i", Down, Up, "1.000E-8000000i", Equal, Greater);
    test("1.0E-8000000i", Up, Down, "f.fcE-8000001i", Equal, Less);
    test(
        "1.0E-8000000i",
        Nearest,
        Nearest,
        "1.000E-8000000i",
        Equal,
        Greater,
    );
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
        "1.0E-8000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "f.8E-8000001+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.0E-8000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Down,
        Up,
        "f.8E-8000001+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Up,
        Down,
        "1.0E-8000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-8000000+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "5.0E-8000000+7.0E-8000000i",
        Floor,
        Ceiling,
        "4.cE-8000000+7.02E-8000000i",
        Less,
        Greater,
    );
    test(
        "5.0E-8000000+7.0E-8000000i",
        Ceiling,
        Floor,
        "5.0E-8000000+7.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "5.0E-8000000+7.0E-8000000i",
        Down,
        Up,
        "4.cE-8000000+7.02E-8000000i",
        Less,
        Greater,
    );
    test(
        "5.0E-8000000+7.0E-8000000i",
        Up,
        Down,
        "5.0E-8000000+7.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "5.0E-8000000+7.0E-8000000i",
        Nearest,
        Nearest,
        "5.0E-8000000+7.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "4.0E-8000000+7.0E-8000000i",
        Floor,
        Ceiling,
        "3.eE-8000000+7.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "4.0E-8000000+7.0E-8000000i",
        Ceiling,
        Floor,
        "4.0E-8000000+6.feE-8000000i",
        Greater,
        Less,
    );
    test(
        "4.0E-8000000+7.0E-8000000i",
        Down,
        Up,
        "3.eE-8000000+7.00E-8000000i",
        Less,
        Greater,
    );
    test(
        "4.0E-8000000+7.0E-8000000i",
        Up,
        Down,
        "4.0E-8000000+6.feE-8000000i",
        Greater,
        Less,
    );
    test(
        "4.0E-8000000+7.0E-8000000i",
        Nearest,
        Nearest,
        "4.0E-8000000+7.00E-8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000001-3.0E-8000000i",
        Floor,
        Ceiling,
        "f.8E-8000002-2.ffE-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-3.0E-8000000i",
        Ceiling,
        Floor,
        "1.0E-8000001-3.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-3.0E-8000000i",
        Down,
        Up,
        "f.8E-8000002-3.00E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-8000001-3.0E-8000000i",
        Up,
        Down,
        "1.0E-8000001-2.ffE-8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000001-3.0E-8000000i",
        Nearest,
        Nearest,
        "1.0E-8000001-3.00E-8000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000+1.0E-8000001i",
        Floor,
        Ceiling,
        "3.0E-8000000+1.008E-8000001i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000+1.0E-8000001i",
        Ceiling,
        Floor,
        "3.2E-8000000+1.000E-8000001i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000+1.0E-8000001i",
        Down,
        Up,
        "3.0E-8000000+1.008E-8000001i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000+1.0E-8000001i",
        Up,
        Down,
        "3.2E-8000000+1.000E-8000001i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000+1.0E-8000001i",
        Nearest,
        Nearest,
        "3.0E-8000000+1.000E-8000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.3+1.da0E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.4+1.d98E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Down,
        Up,
        "1.3+1.da0E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Up,
        Down,
        "1.4+1.d98E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.4+1.da0E-8000000i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.8+3.25i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.9+3.24i",
        Greater,
        Less,
    );
    test("2.0+1.0E-8000000i", Down, Up, "1.8+3.25i", Less, Greater);
    test("2.0+1.0E-8000000i", Up, Down, "1.9+3.24i", Greater, Less);
    test(
        "2.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.8+3.24i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.8-3.24i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.9-3.25i",
        Greater,
        Less,
    );
    test("2.0-1.0E-8000000i", Down, Up, "1.8-3.25i", Less, Less);
    test("2.0-1.0E-8000000i", Up, Down, "1.9-3.24i", Greater, Greater);
    test(
        "2.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.8-3.24i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+2.0i",
        Floor,
        Ceiling,
        "4.4E-8000001+1.4d8i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+2.0i",
        Ceiling,
        Floor,
        "4.8E-8000001+1.4d0i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+2.0i",
        Down,
        Up,
        "4.4E-8000001+1.4d8i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+2.0i",
        Up,
        Down,
        "4.8E-8000001+1.4d0i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+2.0i",
        Nearest,
        Nearest,
        "4.4E-8000001+1.4d8i",
        Less,
        Greater,
    );
    test("1.0E+8000000i", Floor, Ceiling, "1.928i", Equal, Greater);
    test("1.0E+8000000i", Ceiling, Floor, "1.920i", Equal, Less);
    test("1.0E+8000000i", Down, Up, "1.928i", Equal, Greater);
    test("1.0E+8000000i", Up, Down, "1.920i", Equal, Less);
    test("1.0E+8000000i", Nearest, Nearest, "1.920i", Equal, Less);
    test("1.921fb54442d18", Floor, Ceiling, "26.0", Less, Equal);
    test("1.921fb54442d18", Ceiling, Floor, "28.0", Greater, Equal);
    test("1.921fb54442d18", Down, Up, "26.0", Less, Equal);
    test("1.921fb54442d18", Up, Down, "28.0", Greater, Equal);
    test("1.921fb54442d18", Nearest, Nearest, "26.0", Less, Equal);
    test(
        "1.921fb54442d19",
        Floor,
        Ceiling,
        "24.0+3.25i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d19",
        Ceiling,
        Floor,
        "26.0+3.24i",
        Greater,
        Less,
    );
    test("1.921fb54442d19", Down, Up, "24.0+3.25i", Less, Greater);
    test("1.921fb54442d19", Up, Down, "26.0+3.24i", Greater, Less);
    test(
        "1.921fb54442d19",
        Nearest,
        Nearest,
        "26.0+3.24i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Floor,
        Ceiling,
        "1c.0+1.928i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Ceiling,
        Floor,
        "1d.0+1.920i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Down,
        Up,
        "1c.0+1.928i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Up,
        Down,
        "1d.0+1.920i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Nearest,
        Nearest,
        "1c.0+1.920i",
        Less,
        Less,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Floor,
        Ceiling,
        "1.bE-7+1.008E-7i",
        Less,
        Greater,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Ceiling,
        Floor,
        "1.cE-7+1.000E-7i",
        Greater,
        Less,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Down,
        Up,
        "1.bE-7+1.008E-7i",
        Less,
        Greater,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Up,
        Down,
        "1.cE-7+1.000E-7i",
        Greater,
        Less,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Nearest,
        Nearest,
        "1.cE-7+1.000E-7i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Floor,
        Ceiling,
        "e.0E-15+1.ac0i",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Ceiling,
        Floor,
        "e.8E-15+1.ab8i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Down,
        Up,
        "e.0E-15+1.ac0i",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Up,
        Down,
        "e.8E-15+1.ab8i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Nearest,
        Nearest,
        "e.0E-15+1.ab8i",
        Less,
        Less,
    );
    test("2.0+1.0E+8000000i", Floor, Ceiling, "1.928i", Less, Greater);
    test(
        "2.0+1.0E+8000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+1.920i",
        Greater,
        Less,
    );
    test("2.0+1.0E+8000000i", Down, Up, "1.928i", Less, Greater);
    test(
        "2.0+1.0E+8000000i",
        Up,
        Down,
        "1.0E-268435456+1.920i",
        Greater,
        Less,
    );
    test("2.0+1.0E+8000000i", Nearest, Nearest, "1.920i", Less, Less);
    test(
        "-4.0-1.0E+8000000i",
        Floor,
        Ceiling,
        "-1.920i",
        Less,
        Greater,
    );
    test(
        "-4.0-1.0E+8000000i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.928i",
        Greater,
        Less,
    );
    test("-4.0-1.0E+8000000i", Down, Up, "-1.928i", Less, Less);
    test(
        "-4.0-1.0E+8000000i",
        Up,
        Down,
        "1.0E-268435456-1.920i",
        Greater,
        Greater,
    );
    test(
        "-4.0-1.0E+8000000i",
        Nearest,
        Nearest,
        "-1.920i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000+1.0E+8000000i",
        Floor,
        Ceiling,
        "1.928i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000+1.0E+8000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+1.920i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000+1.0E+8000000i",
        Down,
        Up,
        "1.928i",
        Less,
        Greater,
    );
    test(
        "3.0E-8000000+1.0E+8000000i",
        Up,
        Down,
        "1.0E-268435456+1.920i",
        Greater,
        Less,
    );
    test(
        "3.0E-8000000+1.0E+8000000i",
        Nearest,
        Nearest,
        "1.920i",
        Less,
        Less,
    );
}

#[test]
fn test_inverse_gudermannian() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.inverse_gudermannian_assign();
        for z in [x.clone().inverse_gudermannian(), (&x).inverse_gudermannian(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.04302117601#27-1.446188167#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "2.0#1i");
    test("NaN-Infinity*i", "-2.0#1i");
    test("Infinity", "NaN+NaN*i");
    test("Infinity-0.0i", "NaN+NaN*i");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "2.0#1i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN+NaN*i");
    test("-Infinity-0.0i", "NaN+NaN*i");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "-0.0-2.0#1i");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "1.0#1");
    test("1.0-0.0i", "1.0#1-0.0i");
    test("-1.0", "-1.0#1");
    test("-1.0-0.0i", "-1.0#1-0.0i");
    test("1.0i", "1.0#1i");
    test("-1.0i", "-1.0#1i");
    test("-1.0+1.0i", "-0.50#1+1.0#1i");
    test("-1.0-1.0i", "-0.50#1-1.0#1i");
    test("-2.0", "-2.0#1+4.0#1i");
    test("-2.0-0.0i", "-2.0#1-4.0#1i");
    test("-3.0-0.0i", "-0.12#2-3.0#2i");
    test("-2.0+1.0i", "-0.50#1+2.0#1i");
    test("2.0", "2.0#1+4.0#1i");
    test("0.5-0.5i", "0.50#1-0.50#1i");
    test("-0.5", "-0.50#1");
    test("3.0+4.0i", "0.0059#2+1.5#2i");
    test("0.6+0.8i", "0.469#4+0.812#4i");
    test("-0.4+0.8i", "-0.312#4+0.750#4i");
    test("2.0-2.0i", "0.25#1-2.0#1i");
    test("-1.5-1.5i", "-0.50#2-1.5#2i");
    test("2.5i", "1.5#3i");
    test("-0.0-3.0i", "-0.0-1.5#2i");
    test("Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-1.0i", "NaN+NaN*i");
    test("2.0+Infinity*i", "2.0#1i");
    test("-2.0-Infinity*i", "-0.0-2.0#1i");
    test("-Infinity+Infinity*i", "-0.0+2.0#1i");
    test("2.0i", "1.0#1i");
    test("-0.0+2.0i", "-0.0+1.0#1i");
    test("2.0-0.0i", "2.0#1-4.0#1i");
    test("-2.0i", "-1.0#1i");
    test("-0.0-2.0i", "-0.0-1.0#1i");
    test("4.75i", "1.56#5i");
    test("1.5i", "1.0#2i");
    test("100.0+5.0i", "-0.00684#5+1.56#5i");
    test("5.0-100.0i", "-7.01e-44#5-1.56#5i");
    test("-Infinity+4.0i", "NaN+NaN*i");
    test("4.0-Infinity*i", "-0.0-2.0#1i");
    test("Infinity-Infinity*i", "-2.0#1i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
    test("-0.0+NaN*i", "-0.0+NaN*i");
    test("NaN+Infinity*i", "2.0#1i");
    test("-Infinity+NaN*i", "NaN+NaN*i");
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_helper(x: ComplexFloat) {
    let z = (&x).inverse_gudermannian();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.inverse_gudermannian_assign();
    for z_alt in [x.clone().inverse_gudermannian(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.inverse_gudermannian_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn inverse_gudermannian_properties() {
    complex_float_gen().test_properties(inverse_gudermannian_helper);
}

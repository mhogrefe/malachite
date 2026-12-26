// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_pow_s_part_precs_and_rms_gen,
    complex_big_exponent_float_pow_s_part_precs_gen,
};
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_pow_s_prec_round() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .pow_s_prec_round(n, prec_re, prec_im, rm_re, rm_im),
            x.pow_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Floor,
        Ceiling,
        "-0.031-0.031i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Ceiling,
        Floor,
        "-0.016-0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Down,
        Up,
        "-0.016-0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Up,
        Down,
        "-0.031-0.031i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Nearest,
        Nearest,
        "-0.016-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Floor,
        Ceiling,
        "-0.031-0.045459343994601738591146699805185i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Ceiling,
        Floor,
        "-0.016-0.04545934399460173859114669980523i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Down,
        Up,
        "-0.016-0.04545934399460173859114669980523i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Up,
        Down,
        "-0.031-0.045459343994601738591146699805185i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Nearest,
        Nearest,
        "-0.016-0.04545934399460173859114669980523i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Floor,
        Ceiling,
        "-0.01742584295018756001603943385600-0.031i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Ceiling,
        Floor,
        "-0.017425842950187560016039433855971-0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Down,
        Up,
        "-0.017425842950187560016039433855971-0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Up,
        Down,
        "-0.01742584295018756001603943385600-0.031i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Nearest,
        Nearest,
        "-0.017425842950187560016039433855971-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Floor,
        Ceiling,
        "-0.017425865-0.045459343994601734i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Ceiling,
        Floor,
        "-0.01742584-0.045459343994601741i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Down,
        Up,
        "-0.01742584-0.045459343994601741i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Up,
        Down,
        "-0.017425865-0.045459343994601734i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Nearest,
        Nearest,
        "-0.01742584-0.045459343994601741i",
        Greater,
        Less,
    );
    test("NaN", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("NaN", 1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 10, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "NaN-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+NaN*i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "NaN+NaN*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0+NaN*i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1.0+NaN*i",
        1,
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
        2,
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
        3,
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
        -1,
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
        -2,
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
        -3,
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "NaN+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "Infinity", 1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", 2, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", 3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("Infinity", -1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", -2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", -3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity", 10, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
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
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        1,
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
        2,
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
        3,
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
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-Infinity",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("-Infinity", -1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", -2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", -3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        1,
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
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0.0", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", -2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", -2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0i", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", -1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", -2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", -3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", -1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", -2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", -3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", 2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 3, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", -1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", -2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", -3, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", 10, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0-0.0i", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0-0.0i", 2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0-0.0i", 3, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0-0.0i", -1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0-0.0i", -2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0-0.0i", -3, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0-0.0i", 10, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0i", 1, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("1.0i", 2, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("1.0i", 3, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("1.0i", -1, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("1.0i", -2, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("1.0i", -3, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("1.0i", 10, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0i", 1, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-1.0i", 2, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0i", 3, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1.0i", -1, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1.0i", -2, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0i", -3, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-1.0i", 10, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0+1.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0+1.0i",
        Equal,
        Equal,
    );
    test("-1.0+1.0i", 2, 10, 5, Nearest, Floor, "-2.0i", Equal, Equal);
    test(
        "-1.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "2.0+2.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.50i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.25-0.25i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-32.0i",
        Equal,
        Equal,
    );
    test("-1.0-1.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1.0-1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0-1.0i",
        Equal,
        Equal,
    );
    test("-1.0-1.0i", 2, 10, 5, Nearest, Floor, "2.0i", Equal, Equal);
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "2.0-2.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.50i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.50i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.25+0.25i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "32.0i",
        Equal,
        Equal,
    );
    test("-2.0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-2.0", 1, 10, 5, Nearest, Floor, "-2.0", Equal, Equal);
    test("-2.0", 2, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("-2.0", 3, 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test("-2.0", -1, 10, 5, Nearest, Floor, "-0.50", Equal, Equal);
    test("-2.0", -2, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("-2.0", -3, 10, 5, Nearest, Floor, "-0.12", Equal, Equal);
    test("-2.0", 10, 10, 5, Nearest, Floor, "1.0e3", Equal, Equal);
    test("-2.0-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-2.0-0.0i", 1, 10, 5, Nearest, Floor, "-2.0", Equal, Equal);
    test("-2.0-0.0i", 2, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("-2.0-0.0i", 3, 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test(
        "-2.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50",
        Equal,
        Equal,
    );
    test("-2.0-0.0i", -2, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test(
        "-2.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.12",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0e3",
        Equal,
        Equal,
    );
    test("-3.0-0.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-3.0-0.0i", 1, 10, 5, Nearest, Floor, "-3.0", Equal, Equal);
    test("-3.0-0.0i", 2, 10, 5, Nearest, Floor, "9.00", Equal, Equal);
    test("-3.0-0.0i", 3, 10, 5, Nearest, Floor, "-27.0", Equal, Equal);
    test(
        "-3.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.1111",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.037048",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "59072.0",
        Greater,
        Equal,
    );
    test("-2.0+1.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-2.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.0+1.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.0-4.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-2.0+11.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.39990-0.203i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.12000+0.16i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.01599-0.0898i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-237.0+3.1e3i",
        Equal,
        Less,
    );
    test("2.0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("2.0", 1, 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("2.0", 2, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("2.0", 3, 10, 5, Nearest, Floor, "8.0", Equal, Equal);
    test("2.0", -1, 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("2.0", -2, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("2.0", -3, 10, 5, Nearest, Floor, "0.12", Equal, Equal);
    test("2.0", 10, 10, 5, Nearest, Floor, "1.0e3", Equal, Equal);
    test("0.5-0.5i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "0.5-0.5i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("0.5-0.5i", 2, 10, 5, Nearest, Floor, "-0.50i", Equal, Equal);
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.25-0.25i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i", -1, 10, 5, Nearest, Floor, "1.0+1.0i", Equal, Equal,
    );
    test("0.5-0.5i", -2, 10, 5, Nearest, Floor, "2.0i", Equal, Equal);
    test(
        "0.5-0.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-2.0+2.0i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i", 10, 10, 5, Nearest, Floor, "-0.031i", Equal, Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Equal,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.02e-60i",
        Equal,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-1.9905e-90-2.09e-90i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "5.0075e29+4.95e29i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "4.77e59i",
        Equal,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-2.511e89+2.47e89i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-3.29e-299i",
        Equal,
        Less,
    );
    test("-0.5", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.5", 1, 10, 5, Nearest, Floor, "-0.50", Equal, Equal);
    test("-0.5", 2, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("-0.5", 3, 10, 5, Nearest, Floor, "-0.12", Equal, Equal);
    test("-0.5", -1, 10, 5, Nearest, Floor, "-2.0", Equal, Equal);
    test("-0.5", -2, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("-0.5", -3, 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test("-0.5", 10, 10, 5, Nearest, Floor, "0.00098", Equal, Equal);
    test("3.0+4.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3.0+4.0i", 1, 10, 5, Nearest, Floor, "3.0+4.0i", Equal, Equal,
    );
    test(
        "3.0+4.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-7.0+24.0i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-117.0+44.0i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.12000-0.164i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.01120-0.039i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0074844-0.0029i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-9.6502e6+1.44e6i",
        Greater,
        Less,
    );
    test("0.6+0.8i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "0.6+0.8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62+0.812i",
        Equal,
        Equal,
    );
    test(
        "0.6+0.8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.2695+1.0i",
        Equal,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.9941+0.406i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.59473-0.781i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.2441-0.938i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.85645-0.359i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-1.2324+0.344i",
        Greater,
        Less,
    );
    test("-0.4+0.8i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-0.4+0.8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.406+0.812i",
        Equal,
        Equal,
    );
    test(
        "-0.4+0.8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.4951-0.688i",
        Equal,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.73730-0.141i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.492-1.0i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.72754+0.969i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.31+0.234i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.029022+0.38i",
        Greater,
        Less,
    );
    test("2.0-2.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "2.0-2.0i", 1, 10, 5, Nearest, Floor, "2.0-2.0i", Equal, Equal,
    );
    test("2.0-2.0i", 2, 10, 5, Nearest, Floor, "-8.0i", Equal, Equal);
    test(
        "2.0-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-16.0-16.0i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.25+0.25i",
        Equal,
        Equal,
    );
    test("2.0-2.0i", -2, 10, 5, Nearest, Floor, "0.12i", Equal, Equal);
    test(
        "2.0-2.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.031+0.031i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i", 10, 10, 5, Nearest, Floor, "-3.3e4i", Equal, Equal,
    );
    test("-1.5-1.5i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1.5-1.5i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5-1.5i",
        Equal,
        Equal,
    );
    test("-1.5-1.5i", 2, 10, 5, Nearest, Floor, "4.50i", Equal, Equal);
    test(
        "-1.5-1.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "6.75-6.75i",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350+0.328i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.227i",
        Equal,
        Less,
    );
    test(
        "-1.5-1.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.074097+0.0703i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.8e3i",
        Equal,
        Less,
    );
    test("2.5i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("2.5i", 1, 10, 5, Nearest, Floor, "2.5i", Equal, Equal);
    test("2.5i", 2, 10, 5, Nearest, Floor, "-6.25", Equal, Equal);
    test("2.5i", 3, 10, 5, Nearest, Floor, "-16.0i", Equal, Less);
    test("2.5i", -1, 10, 5, Nearest, Floor, "-0.406i", Equal, Less);
    test(
        "2.5i", -2, 10, 5, Nearest, Floor, "-0.15991", Greater, Equal,
    );
    test("2.5i", -3, 10, 5, Nearest, Floor, "0.062i", Equal, Less);
    test("2.5i", 10, 10, 5, Nearest, Floor, "-9536.0", Greater, Equal);
    test("-0.0-3.0i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-3.0i", 1, 10, 5, Nearest, Floor, "-3.0i", Equal, Equal);
    test("-0.0-3.0i", 2, 10, 5, Nearest, Floor, "-9.00", Equal, Equal);
    test("-0.0-3.0i", 3, 10, 5, Nearest, Floor, "27.0i", Equal, Equal);
    test(
        "-0.0-3.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.328i",
        Equal,
        Less,
    );
    test(
        "-0.0-3.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.1111",
        Greater,
        Equal,
    );
    test(
        "-0.0-3.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0371i",
        Equal,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-59072.0",
        Less,
        Equal,
    );
    test(
        "Infinity+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        10,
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
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        2,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        5,
        20,
        20,
        Exact,
        Exact,
        "41.0-38.0i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        2,
        20,
        20,
        Exact,
        Exact,
        "-7.0+24.0i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        3,
        20,
        20,
        Exact,
        Exact,
        "-16.0-16.0i",
        Equal,
        Equal,
    );
    test("0.0", 1, 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 2, 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity", 3, 20, 20, Exact, Exact, "Infinity", Equal, Equal,
    );
    test(
        "1.5+0.5i",
        1,
        20,
        20,
        Exact,
        Exact,
        "1.5+0.50i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        -3,
        20,
        20,
        Exact,
        Exact,
        "-0.031+0.031i",
        Equal,
        Equal,
    );
    test("4.0i", -1, 1, 1, Exact, Exact, "-0.25i", Equal, Equal);
}

#[test]
fn test_pow_s_prec() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_s_prec_assign(n, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.clone().pow_s_prec(n, prec_re, prec_im),
            x.pow_s_prec_ref(n, prec_re, prec_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        "-0.016-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        "-0.016-0.04545934399460173859114669980523i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        "-0.017425842950187560016039433855971-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        "-0.01742584-0.045459343994601741i",
        Greater,
        Less,
    );
    test("NaN", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("1.0+Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity-0.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity-0.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("0.0", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", -2, 10, 5, "1.0", Equal, Equal);
    test("1.0", -3, 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", -2, 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", -3, 10, 5, "1.0", Equal, Equal);
    test("-1.0", -2, 10, 5, "1.0", Equal, Equal);
    test("-1.0", -3, 10, 5, "-1.0", Equal, Equal);
    test("-1.0-0.0i", -2, 10, 5, "1.0", Equal, Equal);
    test("-1.0-0.0i", -3, 10, 5, "-1.0", Equal, Equal);
    test("1.0i", -2, 10, 5, "-1.0", Equal, Equal);
    test("1.0i", -3, 10, 5, "1.0i", Equal, Equal);
    test("-1.0i", -2, 10, 5, "-1.0", Equal, Equal);
    test("-1.0i", -3, 10, 5, "-1.0i", Equal, Equal);
    test("-1.0+1.0i", -2, 10, 5, "0.50i", Equal, Equal);
    test("-1.0+1.0i", -3, 10, 5, "0.25-0.25i", Equal, Equal);
    test("-1.0-1.0i", -2, 10, 5, "-0.50i", Equal, Equal);
    test("-1.0-1.0i", -3, 10, 5, "0.25+0.25i", Equal, Equal);
    test("-2.0", -2, 10, 5, "0.25", Equal, Equal);
    test("-2.0", -3, 10, 5, "-0.12", Equal, Equal);
    test("-2.0-0.0i", -2, 10, 5, "0.25", Equal, Equal);
    test("-2.0-0.0i", -3, 10, 5, "-0.12", Equal, Equal);
    test("-3.0-0.0i", -2, 10, 5, "0.1111", Less, Equal);
    test("-3.0-0.0i", -3, 10, 5, "-0.037048", Less, Equal);
    test("-2.0+1.0i", -2, 10, 5, "0.12000+0.16i", Less, Less);
    test("-2.0+1.0i", -3, 10, 5, "-0.01599-0.0898i", Greater, Less);
    test("2.0", -2, 10, 5, "0.25", Equal, Equal);
    test("2.0", -3, 10, 5, "0.12", Equal, Equal);
    test("0.5-0.5i", -2, 10, 5, "2.0i", Equal, Equal);
    test("0.5-0.5i", -3, 10, 5, "-2.0+2.0i", Equal, Equal);
    test("1.0e-30-1.0e-30i", -2, 10, 5, "5.0e59i", Equal, Greater);
    test(
        "1.0e-30-1.0e-30i",
        -3,
        10,
        5,
        "-2.511e89+2.5e89i",
        Greater,
        Greater,
    );
    test("-0.5", -2, 10, 5, "4.0", Equal, Equal);
    test("-0.5", -3, 10, 5, "-8.0", Equal, Equal);
    test("3.0+4.0i", -2, 10, 5, "-0.01120-0.039i", Greater, Less);
    test(
        "3.0+4.0i",
        -3,
        10,
        5,
        "-0.0074844-0.00281i",
        Greater,
        Greater,
    );
    test("0.6+0.8i", -2, 10, 5, "-0.2441-0.906i", Less, Greater);
    test("0.6+0.8i", -3, 10, 5, "-0.85645-0.359i", Less, Less);
    test("-0.4+0.8i", -2, 10, 5, "-0.72754+0.969i", Less, Less);
    test("-0.4+0.8i", -3, 10, 5, "1.31+0.242i", Less, Greater);
    test("2.0-2.0i", -2, 10, 5, "0.12i", Equal, Equal);
    test("2.0-2.0i", -3, 10, 5, "-0.031+0.031i", Equal, Equal);
    test("-1.5-1.5i", -2, 10, 5, "-0.22i", Equal, Greater);
    test("-1.5-1.5i", -3, 10, 5, "0.074097+0.0742i", Greater, Greater);
    test("2.5i", -2, 10, 5, "-0.15991", Greater, Equal);
    test("2.5i", -3, 10, 5, "0.062i", Equal, Less);
    test("-0.0-3.0i", -2, 10, 5, "-0.1111", Greater, Equal);
    test("-0.0-3.0i", -3, 10, 5, "-0.0371i", Equal, Less);
    test("Infinity+1.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity+1.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity+Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity+Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
}

#[test]
#[should_panic]
fn pow_s_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_s_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_s_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_s_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_s_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn pow_s_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn pow_s_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn pow_s_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn pow_s_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn pow_s_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_s_prec_assign(3, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_s_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.pow_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .pow_s_prec_round(n, prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the other functions for integer exponents
    let (z_alt, o_re_alt, o_im_alt) =
        x.pow_integer_prec_round_ref_ref(&Integer::from(n), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the power of the conjugate is the conjugate of the power
    if !x.imaginary.is_nan() && !z.imaginary.is_nan() && n != 0 && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .pow_s_prec_round_ref(n, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if n.unsigned_abs() < 30
        && (n > 0 || x != 0u32)
        && x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with an exact power, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                q.pow(n),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn pow_s_prec_round_properties() {
    complex_big_exponent_float_pow_s_part_precs_and_rms_gen()
        .test_properties(pow_s_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_s_prec_helper((x, n, prec_re, prec_im): (ComplexBigExponentFloat, i64, u64, u64)) {
    let (z, o_re, o_im) = x.pow_s_prec_ref(n, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_s_prec_assign(n, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().pow_s_prec(n, prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.pow_s_prec_round_ref(n, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_s_prec_properties() {
    complex_big_exponent_float_pow_s_part_precs_gen().test_properties(pow_s_prec_helper);
}

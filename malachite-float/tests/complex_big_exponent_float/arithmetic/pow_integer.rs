// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_pow_integer_part_precs_and_rms_gen,
    complex_big_exponent_float_pow_integer_part_precs_gen,
};
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_pow_integer_prec_round() {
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
        let n = Integer::from(n);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.pow_integer_prec_round_assign(n.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.pow_integer_prec_round_assign_ref(&n, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .pow_integer_prec_round(n.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .pow_integer_prec_round_val_ref(&n, prec_re, prec_im, rm_re, rm_im),
            x.pow_integer_prec_round_ref_val(n.clone(), prec_re, prec_im, rm_re, rm_im),
            x.pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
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
fn test_pow_integer_prec() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let n = Integer::from(n);
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_integer_prec_assign(n.clone(), prec_re, prec_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.pow_integer_prec_assign_ref(&n, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.clone().pow_integer_prec(n.clone(), prec_re, prec_im),
            x.clone().pow_integer_prec_val_ref(&n, prec_re, prec_im),
            x.pow_integer_prec_ref_val(n.clone(), prec_re, prec_im),
            x.pow_integer_prec_ref_ref(&n, prec_re, prec_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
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
fn pow_integer_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round(Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_val_ref(&Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_val(Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_ref(&Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign(Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign_ref(&Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round(Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_val_ref(&Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_val(Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_ref(&Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign(Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign_ref(&Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round(Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_val_ref(&Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_val(Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_ref(&Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign(Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign_ref(&Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round(Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_val_ref(&Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_val(Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_ref_ref(&Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign(Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_integer_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_round_assign_ref(&Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_integer_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec(Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn pow_integer_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_val_ref(&Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn pow_integer_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_ref_val(Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn pow_integer_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_ref_ref(&Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn pow_integer_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_assign(Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn pow_integer_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_assign_ref(&Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn pow_integer_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec(Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn pow_integer_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_val_ref(&Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn pow_integer_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_ref_val(Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn pow_integer_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_ref_ref(&Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn pow_integer_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_assign(Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn pow_integer_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_integer_prec_assign_ref(&Integer::from(3), 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_integer_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) =
        z_1.pow_integer_prec_round_assign(n.clone(), prec_re, prec_im, rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) =
        z_2.pow_integer_prec_round_assign_ref(&n, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .pow_integer_prec_round(n.clone(), prec_re, prec_im, rm_re, rm_im),
        x.clone()
            .pow_integer_prec_round_val_ref(&n, prec_re, prec_im, rm_re, rm_im),
        x.pow_integer_prec_round_ref_val(n.clone(), prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the power of the conjugate is the conjugate of the power
    if !x.imaginary.is_nan()
        && !z.imaginary.is_nan()
        && *n.unsigned_abs_ref() != 0u32
        && z.imaginary != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(n) = i64::try_from(&n)
        && n.unsigned_abs() < 30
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
fn pow_integer_prec_round_properties() {
    complex_big_exponent_float_pow_integer_part_precs_and_rms_gen()
        .test_properties(pow_integer_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_integer_prec_helper((x, n, prec_re, prec_im): (ComplexBigExponentFloat, Integer, u64, u64)) {
    let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&n, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_integer_prec_assign(n.clone(), prec_re, prec_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.pow_integer_prec_assign_ref(&n, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone().pow_integer_prec(n.clone(), prec_re, prec_im),
        x.clone().pow_integer_prec_val_ref(&n, prec_re, prec_im),
        x.pow_integer_prec_ref_val(n.clone(), prec_re, prec_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.pow_integer_prec_round_ref_ref(&n, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_integer_prec_properties() {
    complex_big_exponent_float_pow_integer_part_precs_gen()
        .test_properties(pow_integer_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, or the parts
// have very different sizes.
#[test]
fn pow_integer_extreme() {
    let test = |s, n: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.pow_integer_prec_round(Integer::from(n), 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).pow_integer_prec_round({}, 5, 10, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap(),
            Integer::from(n)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-10000000000000000000000i",
        2,
        Down,
        Up,
        "0.f8+2.0E-10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        3,
        Floor,
        Ceiling,
        "0.f8+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        3,
        Ceiling,
        Floor,
        "1.0+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        3,
        Down,
        Up,
        "0.f8+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        3,
        Up,
        Down,
        "1.0+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        3,
        Nearest,
        Nearest,
        "1.0+3.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        7,
        Down,
        Up,
        "0.f8+7.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -1,
        Down,
        Up,
        "0.f8-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -2,
        Floor,
        Ceiling,
        "0.f8-1.ff8E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -2,
        Ceiling,
        Floor,
        "1.0-2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -2,
        Down,
        Up,
        "0.f8-2.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -2,
        Up,
        Down,
        "1.0-1.ff8E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -2,
        Nearest,
        Nearest,
        "1.0-2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        -5,
        Down,
        Up,
        "0.f8-5.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        1000001,
        Down,
        Up,
        "0.f8+f.44E-9999999999999999999996i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        2,
        Down,
        Up,
        "8.8+6.0E-10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        3,
        Floor,
        Ceiling,
        "1a.0+1.bE-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        3,
        Ceiling,
        Floor,
        "1b.0+1.af8E-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        3,
        Down,
        Up,
        "1a.0+1.bE-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        3,
        Up,
        Down,
        "1b.0+1.af8E-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        3,
        Nearest,
        Nearest,
        "1b.0+1.bE-9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        7,
        Down,
        Up,
        "8.8E+2+1.3fE-9999999999999999999997i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -1,
        Down,
        Up,
        "0.54-1.c78E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -2,
        Floor,
        Ceiling,
        "0.1c-1.2fE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -2,
        Ceiling,
        Floor,
        "0.1d-1.2f8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -2,
        Down,
        Up,
        "0.1c-1.2f8E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -2,
        Up,
        Down,
        "0.1d-1.2fE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -2,
        Nearest,
        Nearest,
        "0.1c-1.2f8E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        -5,
        Down,
        Up,
        "0.01-1.c18E-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        1000001,
        Down,
        Up,
        "1.0E+396241+5.66E-9999999999999999603755i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        2,
        Down,
        Up,
        "-8.8-6.0E-10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        3,
        Floor,
        Ceiling,
        "-1.bE-9999999999999999999999+1b.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        3,
        Ceiling,
        Floor,
        "-1.aE-9999999999999999999999+1a.f8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        3,
        Down,
        Up,
        "-1.aE-9999999999999999999999+1b.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        3,
        Up,
        Down,
        "-1.bE-9999999999999999999999+1a.f8i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        3,
        Nearest,
        Nearest,
        "-1.bE-9999999999999999999999+1b.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        7,
        Down,
        Up,
        "-1.3E-9999999999999999999997+88c.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -1,
        Down,
        Up,
        "1.cE-10000000000000000000001+0.556i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -2,
        Floor,
        Ceiling,
        "-0.1d+1.2f8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -2,
        Ceiling,
        Floor,
        "-0.1c+1.2fE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -2,
        Down,
        Up,
        "-0.1c+1.2f8E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -2,
        Up,
        Down,
        "-0.1d+1.2fE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -2,
        Nearest,
        Nearest,
        "-0.1c+1.2f8E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        -5,
        Down,
        Up,
        "1.cE-10000000000000000000002+0.010ei",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-3.0i",
        1000001,
        Down,
        Up,
        "5.4E-9999999999999999603755-1.1E+396241i",
        Less,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        2,
        Down,
        Up,
        "18.0-9.6E-9999999999999999999999i",
        Less,
        Equal,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        3,
        Floor,
        Ceiling,
        "-8.0E+1+4.66E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        3,
        Ceiling,
        Floor,
        "-7c.0+4.64E-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        3,
        Down,
        Up,
        "-7c.0+4.66E-9999999999999999999998i",
        Greater,
        Greater,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        3,
        Up,
        Down,
        "-8.0E+1+4.64E-9999999999999999999998i",
        Less,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        3,
        Nearest,
        Nearest,
        "-7c.0+4.64E-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        7,
        Down,
        Up,
        "-1.3E+4+1.91E-9999999999999999999995i",
        Greater,
        Greater,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -1,
        Down,
        Up,
        "-0.32-9.9cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -2,
        Floor,
        Ceiling,
        "0.0a+3.d8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -2,
        Ceiling,
        Floor,
        "0.0a8+3.d7E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -2,
        Down,
        Up,
        "0.0a+3.d8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -2,
        Up,
        Down,
        "0.0a8+3.d7E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -2,
        Nearest,
        Nearest,
        "0.0a+3.d7E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        -5,
        Down,
        Up,
        "-0.0014-1.3bE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "-5.0+f.0E-10000000000000000000000i",
        1000001,
        Down,
        Up,
        "-5.4E+580482+f.48E-9999999999999999419513i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        2,
        Down,
        Up,
        "f.8E+19999999999999999999999+2.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        3,
        Floor,
        Ceiling,
        "f.8E+29999999999999999999999+3.0E+20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        3,
        Ceiling,
        Floor,
        "1.0E+30000000000000000000000+2.ffE+20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        3,
        Down,
        Up,
        "f.8E+29999999999999999999999+3.0E+20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        3,
        Up,
        Down,
        "1.0E+30000000000000000000000+2.ffE+20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        3,
        Nearest,
        Nearest,
        "1.0E+30000000000000000000000+3.0E+20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        7,
        Down,
        Up,
        "f.8E+69999999999999999999999+7.0E+60000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -1,
        Down,
        Up,
        "f.8E-10000000000000000000001-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -2,
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001-1.ff8E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -2,
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000-2.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -2,
        Down,
        Up,
        "f.8E-20000000000000000000001-2.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -2,
        Up,
        Down,
        "1.0E-20000000000000000000000-1.ff8E-30000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -2,
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000-2.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        -5,
        Down,
        Up,
        "f.8E-50000000000000000000001-5.0E-60000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        1000001,
        Down,
        Up,
        "f.8E+10000009999999999999999999999+f.44E+10000000000000000000000000004i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        2,
        Down,
        Up,
        "2.0E-20000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        3,
        Floor,
        Ceiling,
        "-2.0E-30000000000000000000000+2.0E-30000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        3,
        Ceiling,
        Floor,
        "-2.0E-30000000000000000000000+2.0E-30000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        3,
        Down,
        Up,
        "-2.0E-30000000000000000000000+2.0E-30000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        3,
        Up,
        Down,
        "-2.0E-30000000000000000000000+2.0E-30000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        3,
        Nearest,
        Nearest,
        "-2.0E-30000000000000000000000+2.0E-30000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        7,
        Down,
        Up,
        "8.0E-70000000000000000000000-8.0E-70000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -1,
        Down,
        Up,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -2,
        Floor,
        Ceiling,
        "-8.0E+19999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -2,
        Ceiling,
        Floor,
        "-8.0E+19999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -2,
        Down,
        Up,
        "-8.0E+19999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -2,
        Up,
        Down,
        "-8.0E+19999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -2,
        Nearest,
        Nearest,
        "-8.0E+19999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        -5,
        Down,
        Up,
        "-2.0E+49999999999999999999999+2.0E+49999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        1000001,
        Down,
        Up,
        "1.0E-10000009999999999999999875000+1.0E-10000009999999999999999875000i",
        Equal,
        Equal,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        2,
        Down,
        Up,
        "8.8E-20000000000000000000000+1.eE-29999999999999999999999i",
        Less,
        Equal,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        3,
        Floor,
        Ceiling,
        "1.aE-29999999999999999999999+8.7E-39999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        3,
        Ceiling,
        Floor,
        "1.bE-29999999999999999999999+8.6cE-39999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        3,
        Down,
        Up,
        "1.aE-29999999999999999999999+8.7E-39999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        3,
        Up,
        Down,
        "1.bE-29999999999999999999999+8.6cE-39999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        3,
        Nearest,
        Nearest,
        "1.bE-29999999999999999999999+8.7E-39999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        7,
        Down,
        Up,
        "8.8E-69999999999999999999998+6.3cE-79999999999999999999997i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -1,
        Down,
        Up,
        "5.4E+9999999999999999999999-0.8e4i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -2,
        Floor,
        Ceiling,
        "1.cE+19999999999999999999999-5.ecE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -2,
        Ceiling,
        Floor,
        "1.dE+19999999999999999999999-5.eeE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -2,
        Down,
        Up,
        "1.cE+19999999999999999999999-5.eeE+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -2,
        Up,
        Down,
        "1.dE+19999999999999999999999-5.ecE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -2,
        Nearest,
        Nearest,
        "1.cE+19999999999999999999999-5.eeE+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        -5,
        Down,
        Up,
        "1.0E+49999999999999999999998-8.c8E+39999999999999999999998i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+5.0E-20000000000000000000000i",
        1000001,
        Down,
        Up,
        "1.0E-10000009999999999999999603759+1.bE-10000019999999999999999603754i",
        Less,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        2,
        Down,
        Up,
        "3e.0+1.0E-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        3,
        Floor,
        Ceiling,
        "1.fE+2+c.0E-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        3,
        Ceiling,
        Floor,
        "2.0E+2+b.fcE-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        3,
        Down,
        Up,
        "1.fE+2+c.0E-9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        3,
        Up,
        Down,
        "2.0E+2+b.fcE-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        3,
        Nearest,
        Nearest,
        "2.0E+2+b.fcE-9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        7,
        Down,
        Up,
        "1.fE+5+1.bfE-9999999999999999999995i",
        Less,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -1,
        Down,
        Up,
        "0.2-4.02E-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -2,
        Floor,
        Ceiling,
        "0.04-1.0E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -2,
        Ceiling,
        Floor,
        "0.044-1.008E-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -2,
        Down,
        Up,
        "0.04-1.008E-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -2,
        Up,
        Down,
        "0.044-1.0E-10000000000000000000002i",
        Greater,
        Greater,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -2,
        Nearest,
        Nearest,
        "0.04-1.008E-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        -5,
        Down,
        Up,
        "0.0002-1.41E-10000000000000000000004i",
        Less,
        Less,
    );
    test(
        "7.ff+1.0E-10000000000000000000000i",
        1000001,
        Down,
        Up,
        "5.0E+749824+9.fcE-9999999999999999250172i",
        Less,
        Greater,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        2,
        Down,
        Up,
        "-8.8+3.6E-9999999999999999999999i",
        Greater,
        Equal,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        3,
        Floor,
        Ceiling,
        "-f.8E-9999999999999999999999-1a.f8i",
        Less,
        Greater,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        3,
        Ceiling,
        Floor,
        "-f.0E-9999999999999999999999-1b.0i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        3,
        Down,
        Up,
        "-f.0E-9999999999999999999999-1b.0i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        3,
        Up,
        Down,
        "-f.8E-9999999999999999999999-1a.f8i",
        Less,
        Greater,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        3,
        Nearest,
        Nearest,
        "-f.0E-9999999999999999999999-1b.0i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        7,
        Down,
        Up,
        "-b.0E-9999999999999999999997-88c.0i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -1,
        Down,
        Up,
        "f.8E-10000000000000000000001-0.556i",
        Less,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -2,
        Floor,
        Ceiling,
        "-0.1d-a.a8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -2,
        Ceiling,
        Floor,
        "-0.1c-a.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -2,
        Down,
        Up,
        "-0.1c-a.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -2,
        Up,
        Down,
        "-0.1d-a.a8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -2,
        Nearest,
        Nearest,
        "-0.1c-a.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        -5,
        Down,
        Up,
        "f.8E-10000000000000000000002-0.010ei",
        Less,
        Less,
    );
    test(
        "9.0E-10000000000000000000000+3.0i",
        1000001,
        Down,
        Up,
        "3.0E-9999999999999999603754+1.1E+396241i",
        Less,
        Greater,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn pow_integer_branches() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            x.pow_integer_prec_round(Integer::from(n), prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a part of a positive power is decided despite an error
    test(
        "-1.0E+0+1.0E-40i",
        20,
        2,
        5,
        Up,
        Up,
        "1.0-1.4E-39i",
        Greater,
        Less,
    );
    test(
        "-7.0E-30+1.0E+0i",
        40,
        5,
        2,
        Up,
        Up,
        "1.0+1.8E-28i",
        Greater,
        Greater,
    );
    test(
        "1.0E+0+1.0E-40i",
        9,
        5,
        10,
        Up,
        Down,
        "1.0+8.fcE-40i",
        Greater,
        Less,
    );
    // - a part of a positive power is exact
    test("1.0+2.0i", 5, 5, 1, Floor, Up, "28.0-4.0E+1i", Less, Less);
    test(
        "1.0E+0+3.0E+0i",
        6,
        5,
        2,
        Up,
        Up,
        "1.6E+2+4.0E+2i",
        Equal,
        Greater,
    );
    test(
        "3.0+4.0i",
        2,
        5,
        20,
        Floor,
        Down,
        "-7.0+18.0i",
        Equal,
        Equal,
    );
    // - a part of a positive power is not decided
    test(
        "-1.0E+0+1.0E-10i",
        8,
        5,
        1,
        Floor,
        Up,
        "0.f8-8.0E-10i",
        Less,
        Less,
    );
    test(
        "1.0E-10+1.0E+0i",
        4,
        2,
        2,
        Ceiling,
        Up,
        "1.0-4.0E-10i",
        Greater,
        Less,
    );
    test(
        "1.0E-10-1.0E+0i",
        6,
        53,
        100,
        Up,
        Down,
        "-1.0-5.ffffffffffffffffffecE-10i",
        Less,
        Greater,
    );
    // - a term is dropped because it is less than a rounding error
    test(
        "-1.0E-40-9.0E+0i",
        -40,
        2,
        5,
        Up,
        Up,
        "3.0E-32+a.8E-72i",
        Greater,
        Greater,
    );
    test(
        "f.0E+0-d.0E-60i",
        20,
        5,
        5,
        Up,
        Down,
        "4.8E+19-4.cE-40i",
        Greater,
        Greater,
    );
    test(
        "b436b.0E+0-b.0E-60i",
        6,
        1,
        5,
        Up,
        Up,
        "2.0E+29-b.8E-35i",
        Greater,
        Less,
    );
    // - a term is dropped because there are too many
    test(
        "3.0E+0-1.0E-60i",
        -9,
        2,
        2,
        Up,
        Up,
        "0.0004+c.0E-64i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+0+1.0E-40i",
        20,
        2,
        5,
        Up,
        Up,
        "1.0-1.4E-39i",
        Greater,
        Less,
    );
    test(
        "-5.0E+0-1.0E-60i",
        -8,
        1,
        5,
        Up,
        Up,
        "0.00004-4.8E-65i",
        Greater,
        Less,
    );
    // - a term is rounded
    test(
        "1.0E+0-5.0E-10i",
        -2,
        5,
        1,
        Up,
        Up,
        "1.0+1.0E-9i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10+1.0E+0i",
        -2,
        2,
        1,
        Up,
        Up,
        "-1.0-8.0E-10i",
        Less,
        Less,
    );
    test(
        "-1.0E-40-9.0E+0i",
        -40,
        2,
        5,
        Up,
        Up,
        "3.0E-32+a.8E-72i",
        Greater,
        Greater,
    );
    // - an approximation is not accurate enough
    test(
        "-1.0E-10-1.0E+0i",
        -1000,
        100,
        5,
        Up,
        Up,
        "0.fffffffffffffff85cec00001+4.0E-8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10+1.0E+0i",
        -12345,
        10,
        10,
        Down,
        Up,
        "3.03E-7-1.0i",
        Less,
        Less,
    );
    test(
        "f.0E+0-f.0E-40i",
        -1000,
        5,
        5,
        Up,
        Ceiling,
        "2.4E-977+8.8E-1015i",
        Greater,
        Greater,
    );
    // - n < -1, more terms or bits are needed
    test(
        "1.0E+0-5.0E-10i",
        -2,
        5,
        1,
        Up,
        Up,
        "1.0+1.0E-9i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10+1.0E+0i",
        -2,
        2,
        1,
        Up,
        Up,
        "-1.0-8.0E-10i",
        Less,
        Less,
    );
    test(
        "1.0E+0+1.0E-10i",
        -12,
        100,
        1,
        Up,
        Up,
        "0.ffffffffffffffffffb200001-1.0E-9i",
        Greater,
        Less,
    );
    // - n < -1, sparse powers
    test(
        "1.0E+0-5.0E-10i",
        -2,
        5,
        1,
        Up,
        Up,
        "1.0+1.0E-9i",
        Greater,
        Greater,
    );
    test(
        "3.0E+0-1.0E-60i",
        -9,
        2,
        2,
        Up,
        Up,
        "0.0004+c.0E-64i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10+1.0E+0i",
        -2,
        2,
        1,
        Up,
        Up,
        "-1.0-8.0E-10i",
        Less,
        Less,
    );
    // - n < -1, the first approximation is good enough
    test("1.0+2.0i", -4, 1, 5, Up, Down, "-0.04+0.098i", Less, Less);
    test("3.0+4.0i", -3, 1, 1, Down, Up, "-0.01-0.01i", Greater, Less);
    test(
        "3.0+4.0i",
        -2,
        20,
        20,
        Down,
        Up,
        "-0.02de00c-0.09d496i",
        Greater,
        Less,
    );
    // - n = -1
    test(
        "3.0+4.0i",
        -1,
        5,
        1,
        Nearest,
        Floor,
        "0.1f-0.4i",
        Greater,
        Less,
    );
    test(
        "1.0+2.0i",
        -1,
        1,
        20,
        Ceiling,
        Nearest,
        "0.4-0.666668i",
        Greater,
        Less,
    );
    // - n = 1
    test("1.0+2.0i", 1, 5, 20, Up, Ceiling, "1.0+2.0i", Equal, Equal);
    test(
        "3.0+4.0i", 1, 20, 1, Ceiling, Nearest, "3.0+4.0i", Equal, Equal,
    );
    // - n > 1, more terms or bits are needed
    test(
        "-1.0E+0+1.0E-10i",
        8,
        5,
        1,
        Floor,
        Up,
        "0.f8-8.0E-10i",
        Less,
        Less,
    );
    test(
        "1.0E-10+1.0E+0i",
        4,
        2,
        2,
        Ceiling,
        Up,
        "1.0-4.0E-10i",
        Greater,
        Less,
    );
    test(
        "1.0E-10-1.0E+0i",
        6,
        53,
        100,
        Up,
        Down,
        "-1.0-5.ffffffffffffffffffecE-10i",
        Less,
        Greater,
    );
    // - n > 1, sparse powers
    test("1.0+2.0i", 5, 5, 1, Floor, Up, "28.0-4.0E+1i", Less, Less);
    test(
        "1.0E+0+3.0E+0i",
        6,
        5,
        2,
        Up,
        Up,
        "1.6E+2+4.0E+2i",
        Equal,
        Greater,
    );
    test(
        "3.0+4.0i",
        2,
        5,
        20,
        Floor,
        Down,
        "-7.0+18.0i",
        Equal,
        Equal,
    );
    // - n > 1, the first approximation is good enough
    test(
        "3.0+4.0i",
        5,
        5,
        1,
        Down,
        Down,
        "-e8.0-8.0E+2i",
        Greater,
        Greater,
    );
    test(
        "1.0E+0+3.0E-1i",
        5,
        1,
        1,
        Up,
        Up,
        "1.0+1.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-3+1.0E+0i",
        8,
        1,
        2,
        Up,
        Up,
        "1.0+0.008i",
        Greater,
        Greater,
    );
    // - sign: no terms
    test(
        "1.0E+0-5.0E-10i",
        -2,
        5,
        1,
        Up,
        Up,
        "1.0+1.0E-9i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10+1.0E+0i",
        -2,
        2,
        1,
        Up,
        Up,
        "-1.0-8.0E-10i",
        Less,
        Less,
    );
    test(
        "b.0E-10+1.0E+0i",
        -5,
        1,
        1,
        Up,
        Floor,
        "4.0E-9-1.0i",
        Greater,
        Less,
    );
    // - sign: not clear
    test(
        "1.0E+0+1.0E-10i",
        -12,
        100,
        1,
        Up,
        Up,
        "0.ffffffffffffffffffb200001-1.0E-9i",
        Greater,
        Less,
    );
    test(
        "-1.0E+0-7.0E-10i",
        -4,
        1,
        100,
        Floor,
        Up,
        "0.8-1.bffffffffffffffffe5340002E-9i",
        Less,
        Less,
    );
    test(
        "1.0E-10-1.0E+0i",
        -7,
        1,
        100,
        Ceiling,
        Up,
        "-4.0E-10-0.ffffffffffffffffffe400001i",
        Greater,
        Less,
    );
    // - terms are combined
    test("1.0+2.0i", 5, 5, 1, Floor, Up, "28.0-4.0E+1i", Less, Less);
    test(
        "1.0E+0+3.0E+0i",
        6,
        5,
        2,
        Up,
        Up,
        "1.6E+2+4.0E+2i",
        Equal,
        Greater,
    );
    test(
        "3.0+4.0i",
        2,
        5,
        20,
        Floor,
        Down,
        "-7.0+18.0i",
        Equal,
        Equal,
    );
    // - terms cancel
    test(
        "1.0E+0-5.0E-10i",
        -2,
        5,
        1,
        Up,
        Up,
        "1.0+1.0E-9i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10+1.0E+0i",
        -2,
        2,
        1,
        Up,
        Up,
        "-1.0-8.0E-10i",
        Less,
        Less,
    );
    test(
        "3.0E-30+1.0E+0i",
        -5,
        1,
        10,
        Up,
        Up,
        "1.0E-29-1.0i",
        Greater,
        Less,
    );
    // - z is imaginary, even n
    test("-3.0i", 4, 5, 1, Ceiling, Up, "54.0", Greater, Equal);
    test("5.0i", -2, 5, 1, Down, Floor, "-0.0a", Greater, Equal);
    test("-3.0i", -4, 5, 1, Nearest, Up, "0.032", Less, Equal);
    // - z is imaginary, odd n
    test("-3.0i", 5, 20, 5, Up, Up, "-f8.0i", Equal, Less);
    test("5.0i", -3, 5, 5, Up, Down, "0.02i", Equal, Less);
    test("5.0i", -1, 5, 1, Floor, Down, "-0.2i", Equal, Greater);
    // - z is on a diagonal, even n, different signs
    test("-5.0+5.0i", -2, 1, 1, Up, Down, "0.04i", Equal, Less);
    test("3.0-3.0i", 2, 1, 5, Nearest, Up, "-12.0i", Equal, Equal);
    test("-5.0+5.0i", 2, 1, 5, Up, Nearest, "-32.0i", Equal, Equal);
    // - z is on a diagonal, even n, same signs
    test("3.0+3.0i", -4, 20, 1, Up, Up, "-0.00ca459", Less, Equal);
    test("3.0+3.0i", -2, 1, 1, Down, Up, "-0.1i", Equal, Less);
    test("3.0+3.0i", 4, 20, 5, Down, Down, "-144.0", Equal, Equal);
    // - z is on a diagonal, odd n, different signs
    test(
        "3.0-3.0i",
        -3,
        20,
        5,
        Down,
        Down,
        "-0.025ed08+0.024i",
        Greater,
        Less,
    );
    test(
        "3.0-3.0i",
        5,
        20,
        5,
        Up,
        Ceiling,
        "-3cc.0+3.eE+2i",
        Equal,
        Greater,
    );
    test(
        "-5.0+5.0i",
        5,
        20,
        5,
        Ceiling,
        Up,
        "30d4.0-3.2E+3i",
        Equal,
        Less,
    );
    // - z is on a diagonal, odd n, same signs
    test("-3.0-3.0i", -1, 1, 1, Up, Floor, "-0.4+0.2i", Less, Less);
    test(
        "-3.0-3.0i",
        -3,
        20,
        1,
        Down,
        Up,
        "0.025ed08+0.04i",
        Less,
        Greater,
    );
    test(
        "3.0+3.0i",
        5,
        5,
        1,
        Up,
        Ceiling,
        "-3.eE+2-2.0E+2i",
        Less,
        Greater,
    );
    // - z is real
    test("3.0", 5, 5, 5, Up, Up, "f8.0", Greater, Equal);
    test("3.0", -3, 20, 5, Up, Up, "0.097b43", Greater, Equal);
    test("3.0", 4, 5, 20, Floor, Up, "5.0E+1", Less, Equal);
}

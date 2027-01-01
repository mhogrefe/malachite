// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gaussian_rational_part_precs_gen,
    complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_pow_gaussian_rational_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) =
            z_1.pow_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) =
            z_2.pow_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .pow_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .pow_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.pow_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.pow_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        "1/3+i/7",
        1,
        1,
        Floor,
        Ceiling,
        "1.0-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        1,
        Down,
        Up,
        "1.0-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        1,
        Up,
        Down,
        "2.0-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.57224705343448378219444868866127i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.5722470534344837821944486886621i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        Down,
        Up,
        "1.0-0.5722470534344837821944486886621i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        Up,
        Down,
        "2.0-0.57224705343448378219444868866127i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.5722470534344837821944486886621i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.6228635301659819760917451367313-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.622863530165981976091745136733-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        Down,
        Up,
        "1.6228635301659819760917451367313-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        Up,
        Down,
        "1.622863530165981976091745136733-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.6228635301659819760917451367313-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.6228619-0.57224705343448368i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.62286-0.57224705343448379i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        Down,
        Up,
        "1.6228619-0.57224705343448379i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        Up,
        Down,
        "1.62286-0.57224705343448368i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.62286-0.57224705343448379i",
        Greater,
        Less,
    );
    test("NaN", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("NaN", "1", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "2", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN*i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "NaN*i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN*i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "Infinity", "1", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("Infinity", "-1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity", "2", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "1/2", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-1/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "Infinity", "1/3", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "2/3", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-5/6", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "Infinity",
        "i",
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
        "i/3",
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
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-1.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        "0",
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
        "1",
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
        "-1",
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
        "2",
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
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        "-1/2",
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
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        "-5/6",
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
        "i",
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
        "i/3",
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
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "0",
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
        "1",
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
        "-1",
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
        "2",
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
        "1/2",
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
        "-1/2",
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
        "1/3",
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
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "-5/6",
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
        "i",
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
        "i/3",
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
        "1/3+i/2",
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
        "0",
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
        "1",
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
        "-1",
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
        "2",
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
        "1/2",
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
        "-1/2",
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
        "1/3",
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
        "2/3",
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
        "-5/6",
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
        "i",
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
        "i/3",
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
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0.0", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", "1/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", "2/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "0.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", "1/3+i/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0", "2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", "1/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0", "1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", "2/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "1/3+i/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test("-0.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0i", "2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", "1/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0i", "1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", "2/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0i",
        "-5/6",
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
        "i",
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
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0i", "1/3+i/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test("-0.0-0.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", "2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1/2",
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
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-5/6",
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
        "i",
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
        "i/3",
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
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("1.0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "-1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "1/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "-1/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "1/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "2/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "-5/6", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "i/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", "1/3+i/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", "1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", "-1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", "2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1.0-0.0i", "1/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test(
        "1.0-0.0i", "-1/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test(
        "1.0-0.0i", "1/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test(
        "1.0-0.0i", "2/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test(
        "1.0-0.0i", "-5/6", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test("1.0-0.0i", "i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1.0-0.0i", "i/3", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test(
        "1.0-0.0i", "1/3+i/2", 10, 5, Nearest, Floor, "1.0", Equal, Equal,
    );
    test("-1.0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", "1", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", "-1", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", "2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", "1/2", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1.0", "-1/2", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test(
        "-1.0",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.86621-0.50i",
        Less,
        Equal,
    );
    test("-1.0", "i", 10, 5, Nearest, Floor, "0.04321", Less, Equal);
    test(
        "-1.0", "i/3", 10, 5, Nearest, Floor, "0.35107", Greater, Equal,
    );
    test(
        "-1.0",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.10388+0.180i",
        Less,
        Less,
    );
    test("-1.0-0.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1.0-0.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test("-1.0-0.0i", "2", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1.0-0.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "1.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "-1.0-0.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "-1.0-0.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.86621-0.50i",
        Less,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.04321",
        Less,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.35107",
        Greater,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.10388+0.180i",
        Less,
        Less,
    );
    test("1.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0i", "1", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("1.0i", "-1", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("1.0i", "2", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test(
        "1.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070+0.688i",
        Less,
        Less,
    );
    test(
        "1.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070-0.719i",
        Less,
        Less,
    );
    test(
        "1.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test(
        "1.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "1.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.2588-0.969i",
        Less,
        Less,
    );
    test("1.0i", "i", 10, 5, Nearest, Floor, "0.20776", Less, Equal);
    test(
        "1.0i", "i/3", 10, 5, Nearest, Floor, "0.59277", Greater, Equal,
    );
    test(
        "1.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.39502+0.227i",
        Greater,
        Less,
    );
    test("-0.0-1.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-0.0-1.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-1.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "1.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070-0.719i",
        Less,
        Less,
    );
    test(
        "-0.0-1.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.7070+0.688i",
        Less,
        Less,
    );
    test(
        "-0.0-1.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.86621-0.50i",
        Greater,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "-0.0-1.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.2588+0.938i",
        Less,
        Less,
    );
    test(
        "-0.0-1.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "4.812",
        Greater,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.69",
        Less,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "1.9004-1.12i",
        Greater,
        Less,
    );
    test("2.0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("2.0", "1", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("2.0", "-1", 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("2.0", "2", 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("2.0", "1/2", 10, 5, Nearest, Floor, "1.414", Less, Equal);
    test("2.0", "-1/2", 10, 5, Nearest, Floor, "0.7070", Less, Equal);
    test("2.0", "1/3", 10, 5, Nearest, Floor, "1.2598", Less, Equal);
    test(
        "2.0", "2/3", 10, 5, Nearest, Floor, "1.5879", Greater, Equal,
    );
    test(
        "2.0", "-5/6", 10, 5, Nearest, Floor, "0.56152", Greater, Equal,
    );
    test(
        "2.0",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.7695+0.62i",
        Greater,
        Less,
    );
    test(
        "2.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.97363+0.227i",
        Greater,
        Less,
    );
    test(
        "2.0",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "1.1855+0.422i",
        Greater,
        Less,
    );
    test("-8.0", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-8.0", "1", 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test("-8.0", "-1", 10, 5, Nearest, Floor, "-0.12", Equal, Equal);
    test("-8.0", "2", 10, 5, Nearest, Floor, "64.0", Equal, Equal);
    test("-8.0", "1/2", 10, 5, Nearest, Floor, "2.75i", Equal, Less);
    test(
        "-8.0", "-1/2", 10, 5, Nearest, Floor, "-0.359i", Equal, Less,
    );
    test(
        "-8.0",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.69i",
        Equal,
        Less,
    );
    test(
        "-8.0",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.0+3.38i",
        Equal,
        Less,
    );
    test(
        "-8.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.15308-0.0898i",
        Greater,
        Less,
    );
    test(
        "-8.0",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.02106+0.0371i",
        Less,
        Less,
    );
    test(
        "-8.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.27002+0.22i",
        Greater,
        Less,
    );
    test(
        "-8.0",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.2051+0.359i",
        Greater,
        Less,
    );
    test("-8.0-0.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-8.0-0.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-8.0",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-0.12",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "64.0",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "2.75i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.359i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.69i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.0+3.38i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.15308-0.0898i",
        Greater,
        Less,
    );
    test(
        "-8.0-0.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.02106+0.0371i",
        Less,
        Less,
    );
    test(
        "-8.0-0.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.27002+0.22i",
        Greater,
        Less,
    );
    test(
        "-8.0-0.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.2051+0.359i",
        Greater,
        Less,
    );
    test("-2.0+2.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-2.0+2.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-2.0+2.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+2.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-0.25-0.25i",
        Equal,
        Equal,
    );
    test(
        "-2.0+2.0i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-8.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+2.0i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.64355+1.5i",
        Less,
        Less,
    );
    test(
        "-2.0+2.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.2275-0.562i",
        Less,
        Less,
    );
    test(
        "-2.0+2.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+2.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "2.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+2.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-0.16089-0.391i",
        Greater,
        Less,
    );
    test(
        "-2.0+2.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.04797+0.078i",
        Less,
        Less,
    );
    test(
        "-2.0+2.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.4287+0.148i",
        Less,
        Less,
    );
    test(
        "-2.0+2.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.1143+0.406i",
        Greater,
        Less,
    );
    test("3.0+4.0i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3.0+4.0i", "1", 10, 5, Nearest, Floor, "3.0+4.0i", Equal, Equal,
    );
    test(
        "3.0+4.0i",
        "-1",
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
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-7.0+24.0i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i", "1/2", 10, 5, Nearest, Floor, "2.0+1.0i", Equal, Equal,
    );
    test(
        "3.0+4.0i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.39990-0.203i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.629+0.50i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "2.383+1.69i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.18726-0.19i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "-0.01529+0.391i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.6309+0.38i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.4746+0.938i",
        Greater,
        Less,
    );
    test("0.5-0.25i", "0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "0.5-0.25i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.25i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "1.5996+0.781i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "0.19-0.25i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.72754-0.172i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "1.301+0.297i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.81348-0.133i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.6465-0.211i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "1.504+0.594i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "1.328-0.88i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.145-0.227i",
        Less,
        Less,
    );
    test(
        "0.5-0.25i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.938-0.453i",
        Greater,
        Less,
    );
    test(
        "-8.0",
        "1/3",
        5,
        10,
        Exact,
        Floor,
        "1.0+1.730i",
        Equal,
        Less,
    );
    test(
        "-2.0+2.0i",
        "1/3",
        5,
        1,
        Exact,
        Exact,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test("NaN", "0", 1, 1, Exact, Exact, "1.0", Equal, Equal);
}

#[test]
fn test_pow_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) =
                z_1.pow_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
            let mut z_2 = x.clone();
            let (o_re_2, o_im_2) = z_2.pow_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone()
                    .pow_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .pow_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.pow_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.pow_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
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
        "1/3+i/7",
        1,
        1,
        "2.0-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        "2.0-0.5722470534344837821944486886621i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        "1.6228635301659819760917451367313-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        "1.62286-0.57224705343448379i",
        Greater,
        Less,
    );
    test("NaN", "0", 10, 5, "1.0", Equal, Equal);
    test("NaN", "1/3+i/2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN*i", "i/3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-1.0i", "-5/6", 10, 5, "0.0", Equal, Equal);
    test(
        "-Infinity+1.0i",
        "2/3",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "1/3",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", "-1/2", 10, 5, "0.0", Equal, Equal);
    test("0.0", "1/2", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "2", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", "-1", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", "1", 10, 5, "0.0", Equal, Equal);
    test("1.0", "0", 10, 5, "1.0", Equal, Equal);
    test("1.0", "1/3+i/2", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", "i/3", 10, 5, "1.0", Equal, Equal);
    test("-1.0", "i", 10, 5, "0.04321", Less, Equal);
    test("-1.0-0.0i", "-5/6", 10, 5, "-0.86621-0.50i", Less, Equal);
    test("1.0i", "2/3", 10, 5, "0.50+0.88i", Equal, Greater);
    test("-0.0-1.0i", "1/3", 10, 5, "0.86621-0.50i", Greater, Equal);
    test("2.0", "-1/2", 10, 5, "0.7070", Less, Equal);
    test("-8.0", "1/2", 10, 5, "2.88i", Equal, Greater);
    test("-8.0-0.0i", "2", 10, 5, "64.0", Equal, Equal);
    test("-2.0+2.0i", "-1", 10, 5, "-0.25-0.25i", Equal, Equal);
    test("3.0+4.0i", "1", 10, 5, "3.0+4.0i", Equal, Equal);
    test("0.5-0.25i", "0", 10, 5, "1.0", Equal, Equal);
    test("0.5-0.25i", "1/3+i/2", 10, 5, "0.938-0.453i", Greater, Less);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign_ref(&y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.pow_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) =
        z_1.pow_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) =
        z_2.pow_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .pow_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
        x.clone()
            .pow_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
        x.pow_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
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
    // - agrees with the function of two `ComplexBigExponentFloat`s, except for the signs of zeros
    if let Ok(w) = ComplexBigExponentFloat::try_from(&y) {
        let (z_alt, o_re_alt, o_im_alt) =
            x.pow_prec_round_ref_val(w, prec_re, prec_im, rm_re, rm_im);
        assert!(z_alt == z || z.real.is_nan() || z.imaginary.is_nan());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - x^conj(y) = conj(conj(x)^y)
    if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().pow_gaussian_rational_prec_round(
            (&y).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of two `GaussianRational`s, except for the signs of zeros
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && (x.real != 0u32 || x.imaginary != 0u32)
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
                q, y, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn pow_gaussian_rational_prec_round_properties() {
    complex_big_exponent_float_gaussian_rational_power_part_precs_and_rms_gen()
        .test_properties(pow_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_gaussian_rational_prec_helper(
    (x, y, prec_re, prec_im): (ComplexBigExponentFloat, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = x.pow_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.pow_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .pow_gaussian_rational_prec(y.clone(), prec_re, prec_im),
        x.clone()
            .pow_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
        x.pow_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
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
        x.pow_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_gaussian_rational_prec_properties() {
    complex_big_exponent_float_gaussian_rational_part_precs_gen()
        .test_properties(pow_gaussian_rational_prec_helper);
}

// Inputs for which a part of the result is extremely small or extremely close to a number with few
// bits.
#[test]
fn pow_gaussian_rational_extreme() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let (z, o_re, o_im) = x.pow_gaussian_rational_prec_round(y, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.0+5.56E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.1+5.54E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.0+5.56E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "1.0+a.acE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "1.1+a.a8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "1.0+a.acE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.f8-2.aaE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "1.0-2.abE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "1.0-2.abE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "1.0+d.58E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "1.1+d.54E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "1.0+d.54E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "0.f8+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "1.0+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "1.0+8.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.f8+2.abE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "1.0+2.aaE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "1.0+2.abE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "0.f8+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "1.0+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "1.0+2.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "-0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "-0.7c+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "-0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.d8-0.7fei",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.e-0.8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.e-0.8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "-0.e+0.804i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "-0.d8+0.8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "-0.e+0.8i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "2.cE-10000000000000000000001+0.59ei",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "2.eE-10000000000000000000001+0.59ci",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "2.cE-10000000000000000000001+0.59ei",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.58+e.fcE-20000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.5c+e.f8E-20000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.58+e.f8E-20000000000000000000002i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "0.a-1.468E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "0.a8-1.47E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "0.a-1.47E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.7+2.91E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.8+2.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.7+2.9E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "2.0+7.66E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "2.2+7.64E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "2.2+7.66E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.d-b.d4E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.d8-b.d8E-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.d8-b.d8E-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "2.6+b.1cE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "2.8+b.18E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "2.8+b.1cE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "1.9+0.9fi",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "1.a+0.9eci",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "1.a+0.9eci",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.e8+0.5bci",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.f+0.5bai",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.f+0.5bai",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "8.8+1.688i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "9.0+1.68i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "9.0+1.68i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.1+1.bbi",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "-2.0+3.77i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "-1.f+3.76i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "-2.0+3.77i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.98-0.5a8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.a-0.5aai",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.a-0.5a8i",
        Greater,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "-5.0+2.d5i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "-4.c+2.d4i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "-5.0+2.d4i",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "-0.a8+0.c38i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "-0.a+0.c34i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "-0.a+0.c38i",
        Greater,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.44+0.397i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.48+0.396i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.44+0.396i",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "26.0+b.f8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "28.0+b.f4i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "28.0+b.f4i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.8+2.9ai",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.9+2.99i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.8+2.99i",
        Less,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "-4.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "-4.4+7.cai",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "-4.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.8-0.49ei",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.88-0.4ai",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.8-0.49ei",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "-d.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "-d.0+7.cai",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "-d.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "-1.a+0.d48i",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "-1.9+0.d44i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "-1.a+0.d44i",
        Less,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.28+0.502i",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.2a+0.5i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.28+0.5i",
        Less,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "1.9E+2+d3.4i",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "1.aE+2+d3.0i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "1.aE+2+d3.0i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "2.0+1.3cE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "2.2+1.3b8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "2.2+1.3b8E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "4.4+5.22E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "4.8+5.2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "4.4+5.2E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.b-3.49E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.b8-3.4aE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.b-3.49E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "6.0+9.4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "6.4+9.3cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "6.4+9.4E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "2.2+2.02i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "2.4+2.01i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "2.4+2.02i",
        Greater,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.b8+0.ab4i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.c+0.abi",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.c+0.ab4i",
        Greater,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "4c.0+19.08i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "5.0E+1+19.0i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "4c.0+19.0i",
        Less,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "0.5+0.8bci",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "0.54+0.8b8i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "0.5+0.8bci",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "2/3",
        Floor,
        Ceiling,
        "-0.34+0.58i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "2/3",
        Ceiling,
        Floor,
        "-0.32+0.57ei",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "2/3",
        Nearest,
        Nearest,
        "-0.32+0.58i",
        Greater,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "-1/6",
        Floor,
        Ceiling,
        "1.1-0.a14i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "-1/6",
        Ceiling,
        Floor,
        "1.2-0.a18i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "-1/6",
        Nearest,
        Nearest,
        "1.1-0.a14i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "5/6",
        Floor,
        Ceiling,
        "-0.48+0.286i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "5/6",
        Ceiling,
        Floor,
        "-0.44+0.285i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "5/6",
        Nearest,
        Nearest,
        "-0.44+0.285i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "0.14+0.284i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "0.15+0.283i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "0.14+0.283i",
        Less,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.5-0.28i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.54-0.281i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.5-0.281i",
        Less,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "0.0a-0.0202i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "0.0a8-0.0203i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-10000000000000000000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "0.0a-0.0202i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "1/3",
        Floor,
        Ceiling,
        "0.d8+0.8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "1/3",
        Ceiling,
        Floor,
        "0.e+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        "1/3",
        Nearest,
        Nearest,
        "0.e+0.8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+8.0i",
        "-2/3",
        Floor,
        Ceiling,
        "0.2-0.376i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+8.0i",
        "-2/3",
        Ceiling,
        Floor,
        "0.22-0.377i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+8.0i",
        "-2/3",
        Nearest,
        Nearest,
        "0.2-0.377i",
        Less,
        Less,
    );
    test(
        "-8.0-1.0E-20000000000000000000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.0-1.bbi",
        Less,
        Greater,
    );
    test(
        "-8.0-1.0E-20000000000000000000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.1-1.bb8i",
        Greater,
        Less,
    );
    test(
        "-8.0-1.0E-20000000000000000000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.0-1.bb8i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        "1/3+i",
        Floor,
        Ceiling,
        "0.24+9.ai",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        "1/3+i",
        Ceiling,
        Floor,
        "0.26+9.9ci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-8.0i",
        "1/3+i",
        Nearest,
        Nearest,
        "0.24+9.ai",
        Less,
        Greater,
    );
}

// x is the n-th power of 64 + i, or extremely close to it. The root is only found, or rejected, if
// enough bits are used.
#[test]
fn pow_gaussian_rational_near_exact_root() {
    let root = GaussianInteger::from_str("64+i").unwrap();
    for n in [3u64, 7, 101] {
        let power = ComplexBigExponentFloat::from((&root).pow(n));
        for m in [1i64, 2, -1] {
            let y = GaussianRational::from_str(&format!("{m}/{n}")).unwrap();
            let z = GaussianRational::from(&root).pow(m);
            let (expected, o_re_expected, o_im_expected) =
                ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                    z, 10, 20, Floor, Ceiling,
                );
            let (z, o_re, o_im) =
                power.pow_gaussian_rational_prec_round_ref_ref(&y, 10, 20, Floor, Ceiling);
            assert_eq!(z, expected);
            assert_eq!(o_re, o_re_expected);
            assert_eq!(o_im, o_im_expected);
        }
        // (z^n (1 + e))^(1 / n) is about z (1 + e / n).
        let y = GaussianRational::from_str(&format!("1/{n}")).unwrap();
        for shift in [100i64, 700, 1500] {
            for is_greater in [false, true] {
                let e = BigExponentFloat::ONE >> shift;
                let factor = if is_greater {
                    BigExponentFloat::ONE + e
                } else {
                    BigExponentFloat::ONE - e
                };
                let x = ComplexBigExponentFloat {
                    real: &power.real * &factor,
                    imaginary: &power.imaginary * &factor,
                };
                let (z, o_re, o_im) =
                    x.pow_gaussian_rational_prec_round_ref_ref(&y, 10, 10, Nearest, Nearest);
                assert_eq!(z, root);
                let o = if is_greater { Less } else { Greater };
                assert_eq!(o_re, o);
                assert_eq!(o_im, o);
            }
        }
    }
}

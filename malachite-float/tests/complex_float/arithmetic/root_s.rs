// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow, Root, RootAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_pow_s_pair_gen, complex_float_pow_s_part_precs_gen,
    complex_float_root_s_part_precs_and_rms_gen, complex_float_root_s_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_root_s_prec_round() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.root_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im),
            x.root_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im),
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
        -3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1+0.50#1i",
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
        "1.0#1+0.25#1i",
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
        "0.50#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Up,
        Down,
        "1.0#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1+0.33191100822408563926287681251312#100i",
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
        "1.0#1+0.33191100822408563926287681251273#100i",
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
        "0.50#1+0.33191100822408563926287681251312#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Up,
        Down,
        "1.0#1+0.33191100822408563926287681251273#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1+0.33191100822408563926287681251273#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Floor,
        Ceiling,
        "0.63301204090499734199953013383794#100+0.50#1i",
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
        "0.63301204090499734199953013383872#100+0.25#1i",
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
        "0.63301204090499734199953013383794#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Up,
        Down,
        "0.63301204090499734199953013383872#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        Nearest,
        Nearest,
        "0.63301204090499734199953013383872#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Floor,
        Ceiling,
        "0.63301182#20+0.33191100822408565#53i",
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
        "0.63301277#20+0.33191100822408559#53i",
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
        "0.63301182#20+0.33191100822408565#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Up,
        Down,
        "0.63301277#20+0.33191100822408559#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        Nearest,
        Nearest,
        "0.63301182#20+0.33191100822408565#53i",
        Less,
        Greater,
    );
    test("NaN", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 10, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN-0.0i",
        0,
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
    test(
        "NaN+NaN*i",
        0,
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
    test(
        "1.0+NaN*i",
        0,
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
    test(
        "NaN+1.0i",
        0,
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "Infinity+Infinity*i",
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
        "-0.0i",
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
        "-0.0i",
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
        "-0.0i",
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
        "Infinity+Infinity*i",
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
        "NaN+NaN*i",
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
    test(
        "Infinity",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", 1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", 2, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", 3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("Infinity", -1, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity", -2, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity", -3, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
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
        "NaN+NaN*i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "NaN+NaN*i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "Infinity+Infinity*i",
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
        "-0.0i",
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
        "-0.0i",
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
        "-0.0i",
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
        "Infinity+Infinity*i",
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
        "NaN+NaN*i",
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
    test(
        "-Infinity",
        0,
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
        "Infinity*i",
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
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
        0,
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
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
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
        "-Infinity*i",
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
        "Infinity-Infinity*i",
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
        "-0.0",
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
        "Infinity-Infinity*i",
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
        "NaN+NaN*i",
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
        "Infinity*i",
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
        "Infinity+Infinity*i",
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
        "-0.0-0.0i",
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
        "-0.0i",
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
        "-0.0i",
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
        "Infinity+Infinity*i",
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
        "NaN+NaN*i",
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
        "Infinity-Infinity*i",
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
        "-0.0",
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
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("0.0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 1, 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 1, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 2, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0i", -2, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0i", -3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0i", 10, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        0,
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
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", 2, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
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
        "Infinity*i",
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 2, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 1, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test("-1.0", 2, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "-1.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", -2, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "-1.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.95117#10+0.297#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        -3,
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
        10,
        5,
        Nearest,
        Floor,
        "0.95117#10-0.312#5i",
        Greater,
        Less,
    );
    test("1.0i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0i", 1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test("1.0i", -1, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test(
        "1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.98730#10+0.156#5i",
        Less,
        Less,
    );
    test("-1.0i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0i", 1, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "-1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test("-1.0i", -1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "-1.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        -3,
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
        10,
        5,
        Nearest,
        Floor,
        "0.98730#10-0.164#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.45508#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.500#5i",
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
        "0.32178#10-0.781#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10-0.656#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0059#10+0.234#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.45508#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10-0.812#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.500#5i",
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
        "0.32178#10+0.750#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0059#10-0.242#5i",
        Less,
        Less,
    );
    test("-2.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0", 1, 10, 5, Nearest, Floor, "-2.0000#10", Equal, Equal);
    test("-2.0", 2, 10, 5, Nearest, Floor, "1.38#5i", Equal, Less);
    test(
        "-2.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "-2.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.0i",
        Equal,
        Equal,
    );
    test("-2.0", -2, 10, 5, Nearest, Floor, "-0.719#5i", Equal, Less);
    test(
        "-2.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.39697#10-0.688#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0195#10+0.328#5i",
        Greater,
        Less,
    );
    test(
        "-2.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.44#5i",
        Equal,
        Less,
    );
    test(
        "-2.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-2.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.688#5i",
        Equal,
        Less,
    );
    test(
        "-2.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.39697#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "-2.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0195#10-0.344#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.75#5i",
        Equal,
        Less,
    );
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.72070#10-1.25#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350#10",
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
        "0.562#5i",
        Equal,
        Less,
    );
    test(
        "-3.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.34668#10+0.594#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0605#10-0.359#5i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10+1.00#5i",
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
        "0.34375#10+1.44#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.82031#10+1.00#5i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.39990#10-0.203#5i",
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
        "0.15356#10-0.656#5i",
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
        "0.47998#10-0.625#5i",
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
        "1.0449#10+0.281#5i",
        Less,
        Less,
    );
    test("2.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0", 1, 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test("2.0", 2, 10, 5, Nearest, Floor, "1.4141#10", Less, Equal);
    test("2.0", 3, 10, 5, Nearest, Floor, "1.2598#10", Less, Equal);
    test(
        "2.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.0",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.0i",
        Less,
        Equal,
    );
    test(
        "2.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "2.0",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0723#10",
        Greater,
        Equal,
    );
    test(
        "0.5-0.5i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.77734#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86035#10-0.234#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.0996#10+0.453#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.0840#10+0.281#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.96289#10-0.0781#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
        "9.9840e-31#10-1.04e-30#5i",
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
        "1.0981e-15#10-4.72e-16#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0834e-10#10-2.91e-11#5i",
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
        "5.0075e29#10+4.95e29#5i",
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
        "7.7735e14#10+3.17e14#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "8.6067e9#10+2.28e9#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.0010319#10-0.0000839#5i",
        Less,
        Less,
    );
    test("-0.5", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.5",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10",
        Equal,
        Equal,
    );
    test("-0.5", 2, 10, 5, Nearest, Floor, "0.688#5i", Equal, Less);
    test(
        "-0.5",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.39697#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-0.5", -2, 10, 5, Nearest, Floor, "-1.44#5i", Equal, Less);
    test(
        "-0.5",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10-1.12#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.88770#10+0.281#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "3.0000#10+4.00#5i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10+1.00#5i",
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
        "1.6289#10+0.500#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.12000#10-0.164#5i",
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
        "0.39990#10-0.203#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.55664#10-0.180#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.1699#10+0.105#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.6+0.8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62500#10+0.812#5i",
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
        "0.90820#10+0.438#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.96191#10+0.297#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.59473#10-0.781#5i",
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
        "0.88574#10-0.438#5i",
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
        "0.94629#10-0.312#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.99805#10+0.0898#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.4+0.8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.40625#10+0.812#5i",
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
        "0.50098#10+0.781#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.75391#10+0.594#5i",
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
        "-0.49219#10-1.00#5i",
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
        "0.55176#10-0.906#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.80371#10-0.656#5i",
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
        "0.96973#10+0.195#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10-2.00#5i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.5547#10-0.656#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.3652#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10+0.250#5i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.54980#10+0.227#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.68262#10+0.180#5i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.1055#10-0.0898#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5000#10-1.50#5i",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.55762#10-1.38#5i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.90820#10-0.938#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.33350#10+0.328#5i",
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
        "0.26270#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.55078#10+0.531#5i",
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
        "1.0488#10-0.266#5i",
        Greater,
        Less,
    );
    test("2.5i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.5i", 1, 10, 5, Nearest, Floor, "2.50#5i", Equal, Equal);
    test(
        "2.5i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.1172#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.1758#10+0.656#5i",
        Greater,
        Less,
    );
    test("2.5i", -1, 10, 5, Nearest, Floor, "-0.406#5i", Equal, Less);
    test(
        "2.5i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.44727#10-0.453#5i",
        Greater,
        Less,
    );
    test(
        "2.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.63770#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0820#10+0.164#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-3.00#5i",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.2246#10-1.25#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.2500#10-0.750#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.0+0.328#5i",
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
        "0.40820#10+0.406#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.60059#10+0.344#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.1016#10-0.180#5i",
        Less,
        Less,
    );
    test(
        "Infinity+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
        "-0.0i",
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
        "-0.0i",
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
        "-0.0i",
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
        "NaN+NaN*i",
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
        "-Infinity-0.0i",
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
        "-Infinity*i",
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
        "Infinity-Infinity*i",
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
        "-0.0",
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
        "Infinity-Infinity*i",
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "Infinity+Infinity*i",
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
        "-0.0i",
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
        "-0.0i",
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
        "-0.0i",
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
        "Infinity+Infinity*i",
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
        "NaN+NaN*i",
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
        "-0.0-Infinity*i",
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
        "Infinity-Infinity*i",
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
        "Infinity-Infinity*i",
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
        "-0.0",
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
        "Infinity-Infinity*i",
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
        "NaN+NaN*i",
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
        "Infinity+Infinity*i",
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
        "-0.0-0.0i",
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
        "-0.0i",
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
        "-0.0i",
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-8.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8.0", 1, 10, 5, Nearest, Floor, "-8.0000#10", Equal, Equal);
    test("-8.0", 2, 10, 5, Nearest, Floor, "2.75#5i", Equal, Less);
    test(
        "-8.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.69#5i",
        Equal,
        Less,
    );
    test(
        "-8.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.12500#10-0.0i",
        Equal,
        Equal,
    );
    test("-8.0", -2, 10, 5, Nearest, Floor, "-0.359#5i", Equal, Less);
    test(
        "-8.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10-0.438#5i",
        Equal,
        Less,
    );
    test(
        "-8.0",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.1699#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "-8.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-8.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.88#5i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-1.75#5i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.12500#10",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.344#5i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10+0.422#5i",
        Equal,
        Less,
    );
    test(
        "-8.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.1699#10-0.391#5i",
        Less,
        Less,
    );
    test("8.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8.0", 1, 10, 5, Nearest, Floor, "8.0000#10", Equal, Equal);
    test("8.0", 2, 10, 5, Nearest, Floor, "2.8281#10", Less, Equal);
    test("8.0", 3, 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "8.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.12500#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "8.0",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.35352#10-0.0i",
        Less,
        Equal,
    );
    test(
        "8.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.0i",
        Equal,
        Equal,
    );
    test("8.0", 10, 10, 5, Nearest, Floor, "1.2305#10", Less, Equal);
    test("8.0i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8.0i", 1, 10, 5, Nearest, Floor, "8.00#5i", Equal, Equal);
    test(
        "8.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "8.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.7324#10+1.00#5i",
        Greater,
        Equal,
    );
    test("8.0i", -1, 10, 5, Nearest, Floor, "-0.125#5i", Equal, Equal);
    test(
        "8.0i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10-0.250#5i",
        Equal,
        Equal,
    );
    test(
        "8.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.43311#10-0.250#5i",
        Greater,
        Equal,
    );
    test(
        "8.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.2168#10+0.188#5i",
        Greater,
        Less,
    );
    test(
        "-3.0+4.0i",
        2,
        20,
        20,
        Exact,
        Exact,
        "1.0000000#20+2.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "-0.25",
        -2,
        20,
        20,
        Exact,
        Exact,
        "-2.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        -1,
        20,
        20,
        Exact,
        Exact,
        "-1.0000000#20i",
        Equal,
        Equal,
    );
}

#[test]
fn test_root_s_prec() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.root_s_prec_assign(n, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.clone().root_s_prec(n, prec_re, prec_im),
            x.root_s_prec_ref(n, prec_re, prec_im),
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
        -3,
        1,
        1,
        "0.50#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        1,
        100,
        "0.50#1+0.33191100822408563926287681251273#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        100,
        1,
        "0.63301204090499734199953013383872#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        20,
        53,
        "0.63301182#20+0.33191100822408565#53i",
        Less,
        Greater,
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
    test("1.0+Infinity*i", -2, 10, 5, "-0.0i", Equal, Equal);
    test("1.0+Infinity*i", -3, 10, 5, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity", -2, 10, 5, "-0.0i", Equal, Equal);
    test("Infinity", -3, 10, 5, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity-0.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", -2, 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+Infinity*i", -3, 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", -2, 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity", -2, 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity", -3, 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity-0.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", -2, 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity+1.0i", -3, 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity-Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("0.0", -2, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("0.0", -3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-0.0", -2, 10, 5, "-Infinity*i", Equal, Equal);
    test("-0.0", -3, 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("-0.0i", -2, 10, 5, "Infinity", Equal, Equal);
    test("-0.0i", -3, 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", -2, 10, 5, "Infinity*i", Equal, Equal);
    test("-0.0-0.0i", -3, 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("1.0", -2, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0", -3, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0-0.0i", -2, 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", -3, 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", -2, 10, 5, "-1.00#5i", Equal, Equal);
    test("-1.0", -3, 10, 5, "0.50000#10-0.875#5i", Equal, Less);
    test("-1.0-0.0i", -2, 10, 5, "1.00#5i", Equal, Equal);
    test(
        "-1.0-0.0i",
        -3,
        10,
        5,
        "0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test("1.0i", -2, 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("1.0i", -3, 10, 5, "0.86621#10-0.500#5i", Greater, Equal);
    test("-1.0i", -2, 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("-1.0i", -3, 10, 5, "0.86621#10+0.500#5i", Greater, Equal);
    test("-1.0+1.0i", -2, 10, 5, "0.32178#10-0.781#5i", Less, Less);
    test("-1.0+1.0i", -3, 10, 5, "0.62988#10-0.625#5i", Less, Greater);
    test("-1.0-1.0i", -2, 10, 5, "0.32178#10+0.781#5i", Less, Greater);
    test("-1.0-1.0i", -3, 10, 5, "0.62988#10+0.625#5i", Less, Less);
    test("-2.0", -2, 10, 5, "-0.719#5i", Equal, Less);
    test("-2.0", -3, 10, 5, "0.39697#10-0.688#5i", Greater, Less);
    test("-2.0-0.0i", -2, 10, 5, "0.719#5i", Equal, Greater);
    test(
        "-2.0-0.0i",
        -3,
        10,
        5,
        "0.39697#10+0.688#5i",
        Greater,
        Greater,
    );
    test("-3.0-0.0i", -2, 10, 5, "0.562#5i", Equal, Less);
    test("-3.0-0.0i", -3, 10, 5, "0.34668#10+0.594#5i", Less, Less);
    test("-2.0+1.0i", -2, 10, 5, "0.15356#10-0.656#5i", Less, Less);
    test(
        "-2.0+1.0i",
        -3,
        10,
        5,
        "0.47998#10-0.594#5i",
        Greater,
        Greater,
    );
    test("2.0", -2, 10, 5, "0.70703#10-0.0i", Less, Equal);
    test("2.0", -3, 10, 5, "0.79395#10-0.0i", Greater, Equal);
    test("0.5-0.5i", -2, 10, 5, "1.0996#10+0.453#5i", Greater, Less);
    test("0.5-0.5i", -3, 10, 5, "1.0840#10+0.297#5i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        -2,
        10,
        5,
        "7.7735e14#10+3.17e14#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        -3,
        10,
        5,
        "8.6067e9#10+2.28e9#5i",
        Less,
        Less,
    );
    test("-0.5", -2, 10, 5, "-1.44#5i", Equal, Less);
    test("-0.5", -3, 10, 5, "0.62988#10-1.06#5i", Less, Greater);
    test("3.0+4.0i", -2, 10, 5, "0.39990#10-0.203#5i", Less, Less);
    test("3.0+4.0i", -3, 10, 5, "0.55664#10-0.180#5i", Less, Less);
    test("0.6+0.8i", -2, 10, 5, "0.88574#10-0.438#5i", Less, Less);
    test(
        "0.6+0.8i",
        -3,
        10,
        5,
        "0.94629#10-0.297#5i",
        Greater,
        Greater,
    );
    test("-0.4+0.8i", -2, 10, 5, "0.55176#10-0.906#5i", Greater, Less);
    test("-0.4+0.8i", -3, 10, 5, "0.80371#10-0.656#5i", Less, Less);
    test("2.0-2.0i", -2, 10, 5, "0.54980#10+0.227#5i", Greater, Less);
    test("2.0-2.0i", -3, 10, 5, "0.68262#10+0.180#5i", Less, Less);
    test("-1.5-1.5i", -2, 10, 5, "0.26270#10+0.625#5i", Less, Less);
    test(
        "-1.5-1.5i",
        -3,
        10,
        5,
        "0.55078#10+0.562#5i",
        Greater,
        Greater,
    );
    test("2.5i", -2, 10, 5, "0.44727#10-0.453#5i", Greater, Less);
    test("2.5i", -3, 10, 5, "0.63770#10-0.375#5i", Less, Less);
    test("-0.0-3.0i", -2, 10, 5, "0.40820#10+0.406#5i", Less, Less);
    test("-0.0-3.0i", -3, 10, 5, "0.60059#10+0.344#5i", Greater, Less);
    test("Infinity+1.0i", -2, 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+1.0i", -3, 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity-1.0i", -2, 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", -3, 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", -2, 10, 5, "-0.0i", Equal, Equal);
    test("2.0+Infinity*i", -3, 10, 5, "-0.0i", Equal, Equal);
    test("-2.0-Infinity*i", -2, 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", -3, 10, 5, "0.0", Equal, Equal);
    test("-Infinity+Infinity*i", -2, 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity+Infinity*i", -3, 10, 5, "-0.0i", Equal, Equal);
    test("-8.0", -2, 10, 5, "-0.359#5i", Equal, Less);
    test("-8.0", -3, 10, 5, "0.25000#10-0.438#5i", Equal, Less);
    test("-8.0-0.0i", -2, 10, 5, "0.359#5i", Equal, Greater);
    test(
        "-8.0-0.0i",
        -3,
        10,
        5,
        "0.25000#10+0.438#5i",
        Equal,
        Greater,
    );
    test("8.0", -2, 10, 5, "0.35352#10-0.0i", Less, Equal);
    test("8.0", -3, 10, 5, "0.50000#10-0.0i", Equal, Equal);
    test("8.0i", -2, 10, 5, "0.25000#10-0.250#5i", Equal, Equal);
    test("8.0i", -3, 10, 5, "0.43311#10-0.250#5i", Greater, Equal);
}

#[test]
fn test_root_s_round() {
    let test = |s, n: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.root_s_round_assign(n, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().root_s_round(n, rm_re, rm_im),
            x.root_s_round_ref(n, rm_re, rm_im),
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
        -3,
        Floor,
        Ceiling,
        "0.6330120340#27+0.3319110088#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        Ceiling,
        Floor,
        "0.6330120414#27+0.3319110051#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        Down,
        Up,
        "0.6330120340#27+0.3319110088#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        Up,
        Down,
        "0.6330120414#27+0.3319110051#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        -3,
        Nearest,
        Nearest,
        "0.6330120414#27+0.3319110088#27i",
        Greater,
        Greater,
    );
    test("NaN", -2, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", -2, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", -3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", -2, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", -3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", -2, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", -3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", -2, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", -3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", -2, Nearest, Floor, "-0.0i", Equal, Equal);
    test("1.0+Infinity*i", -3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("NaN-Infinity*i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", -2, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity", -3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-0.0i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        -2,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        -3,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity+NaN*i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", -2, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity", -3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity-0.0i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity+1.0i", -2, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity+1.0i", -3, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        -2,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        -3,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", -2, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("0.0", -3, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", -2, Nearest, Floor, "-Infinity*i", Equal, Equal);
    test(
        "-0.0",
        -3,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0i", -2, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0i", -3, Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", -2, Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "-0.0-0.0i",
        -3,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("1.0", -2, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0", -3, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0-0.0i", -2, Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", -3, Nearest, Floor, "1.0#1", Equal, Equal);
    test("-1.0", -2, Nearest, Floor, "-1.0#1i", Equal, Equal);
    test("-1.0", -3, Nearest, Floor, "0.50#1-1.0#1i", Equal, Less);
    test("-1.0-0.0i", -2, Nearest, Floor, "1.0#1i", Equal, Equal);
    test(
        "-1.0-0.0i",
        -3,
        Nearest,
        Floor,
        "0.50#1+0.50#1i",
        Equal,
        Less,
    );
    test("1.0i", -2, Nearest, Floor, "0.50#1-1.0#1i", Less, Less);
    test("1.0i", -3, Nearest, Floor, "1.0#1-0.50#1i", Greater, Equal);
    test("-1.0i", -2, Nearest, Floor, "0.50#1+0.50#1i", Less, Less);
    test("-1.0i", -3, Nearest, Floor, "1.0#1+0.50#1i", Greater, Equal);
    test("-1.0+1.0i", -2, Nearest, Floor, "0.25#1-1.0#1i", Less, Less);
    test("-1.0+1.0i", -3, Nearest, Floor, "0.50#1-1.0#1i", Less, Less);
    test(
        "-1.0-1.0i",
        -2,
        Nearest,
        Floor,
        "0.25#1+0.50#1i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        -3,
        Nearest,
        Floor,
        "0.50#1+0.50#1i",
        Less,
        Less,
    );
    test("-2.0", -2, Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-2.0", -3, Nearest, Floor, "0.50#1-1.0#1i", Greater, Less);
    test("-2.0-0.0i", -2, Nearest, Floor, "0.50#1i", Equal, Less);
    test(
        "-2.0-0.0i",
        -3,
        Nearest,
        Floor,
        "0.50#1+0.50#1i",
        Greater,
        Less,
    );
    test("-3.0-0.0i", -2, Nearest, Floor, "0.50#2i", Equal, Less);
    test(
        "-3.0-0.0i",
        -3,
        Nearest,
        Floor,
        "0.38#2+0.50#2i",
        Greater,
        Less,
    );
    test("-2.0+1.0i", -2, Nearest, Floor, "0.12#1-1.0#1i", Less, Less);
    test(
        "-2.0+1.0i",
        -3,
        Nearest,
        Floor,
        "0.50#1-1.0#1i",
        Greater,
        Less,
    );
    test("2.0", -2, Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("2.0", -3, Nearest, Floor, "1.0#1-0.0i", Greater, Equal);
    test("0.5-0.5i", -2, Nearest, Floor, "1.0#1+0.25#1i", Less, Less);
    test("0.5-0.5i", -3, Nearest, Floor, "1.0#1+0.25#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        -2,
        Nearest,
        Floor,
        "7.741e14#7+3.211e14#7i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        -3,
        Nearest,
        Floor,
        "8.590e9#7+2.282e9#7i",
        Less,
        Less,
    );
    test("-0.5", -2, Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-0.5", -3, Nearest, Floor, "0.50#1-2.0#1i", Less, Less);
    test("3.0+4.0i", -2, Nearest, Floor, "0.38#2-0.25#2i", Less, Less);
    test("3.0+4.0i", -3, Nearest, Floor, "0.50#2-0.19#2i", Less, Less);
    test(
        "0.6+0.8i",
        -2,
        Nearest,
        Floor,
        "0.875#4-0.438#4i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        -3,
        Nearest,
        Floor,
        "0.938#4-0.312#4i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        -2,
        Nearest,
        Floor,
        "0.562#4-0.938#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        -3,
        Nearest,
        Floor,
        "0.812#4-0.688#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", -2, Nearest, Floor, "0.50#1+0.12#1i", Less, Less);
    test("2.0-2.0i", -3, Nearest, Floor, "0.50#1+0.12#1i", Less, Less);
    test(
        "-1.5-1.5i",
        -2,
        Nearest,
        Floor,
        "0.25#2+0.50#2i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        -3,
        Nearest,
        Floor,
        "0.50#2+0.50#2i",
        Less,
        Less,
    );
    test("2.5i", -2, Nearest, Floor, "0.44#3-0.50#3i", Less, Less);
    test("2.5i", -3, Nearest, Floor, "0.62#3-0.38#3i", Less, Less);
    test(
        "-0.0-3.0i",
        -2,
        Nearest,
        Floor,
        "0.38#2+0.38#2i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        -3,
        Nearest,
        Floor,
        "0.50#2+0.25#2i",
        Less,
        Less,
    );
    test("Infinity+1.0i", -2, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity+1.0i", -3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity-1.0i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-1.0i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test("2.0+Infinity*i", -2, Nearest, Floor, "-0.0i", Equal, Equal);
    test("2.0+Infinity*i", -3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-2.0-Infinity*i", -2, Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", -3, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        -2,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        -3,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("-8.0", -2, Nearest, Floor, "-0.50#1i", Equal, Less);
    test("-8.0", -3, Nearest, Floor, "0.25#1-0.50#1i", Equal, Less);
    test("-8.0-0.0i", -2, Nearest, Floor, "0.25#1i", Equal, Less);
    test(
        "-8.0-0.0i",
        -3,
        Nearest,
        Floor,
        "0.25#1+0.25#1i",
        Equal,
        Less,
    );
    test("8.0", -2, Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test("8.0", -3, Nearest, Floor, "0.50#1-0.0i", Equal, Equal);
    test("8.0i", -2, Nearest, Floor, "0.25#1-0.25#1i", Equal, Equal);
    test("8.0i", -3, Nearest, Floor, "0.50#1-0.25#1i", Greater, Equal);
}

#[test]
#[should_panic]
fn root_s_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn root_s_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn root_s_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_prec_assign(3, 10, 0);
}

#[test]
#[should_panic]
fn root_s_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_round(3, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_round_ref(3, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_round_assign(3, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_round(3, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_round_ref(3, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.root_s_round_assign(3, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.root_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.root_s_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if n == 0 {
        // - the 0th root is NaN
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
        assert_eq!(o_re, Equal);
        assert_eq!(o_im, Equal);
        return;
    }
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) = x.pow_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from(Rational::from_signeds(1, n)),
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
    if x.imaginary == 0u32 && x.real.is_finite() && x.real > 0u32 {
        // - agrees with the real function
        let (y, o) = x.real.root_s_prec_round_ref(n, prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if n == 2 && x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the square root, except for the signs of zeros
        let (z_alt, o_re_alt, o_im_alt) = x.sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if o_re == Equal
        && o_im == Equal
        && z.real.is_finite()
        && z.imaginary.is_finite()
        && n > 0
        && n < 30
        && x.real
            .get_exponent()
            .is_none_or(|e| e.unsigned_abs() < 1000)
        && x.imaginary
            .get_exponent()
            .is_none_or(|e| e.unsigned_abs() < 1000)
    {
        // - an exact root can be raised to the power of n
        assert_eq!(
            GaussianRational::try_from(&z).unwrap().pow(n),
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
            .root_s_prec_round(n, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn root_s_prec_round_properties() {
    complex_float_root_s_part_precs_and_rms_gen().test_properties(root_s_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_prec_helper((x, n, prec_re, prec_im): (ComplexFloat, i64, u64, u64)) {
    let (z, o_re, o_im) = x.root_s_prec_ref(n, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.root_s_prec_assign(n, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().root_s_prec(n, prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.root_s_prec_round_ref(n, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn root_s_prec_properties() {
    complex_float_pow_s_part_precs_gen().test_properties(root_s_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_round_helper((x, n, rm_re, rm_im): (ComplexFloat, i64, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.root_s_round_ref(n, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.root_s_round_assign(n, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().root_s_round(n, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.root_s_prec_round_ref(n, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn root_s_round_properties() {
    complex_float_root_s_rms_gen().test_properties(root_s_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn root_s_extreme() {
    let test = |s, n: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.root_s_prec_round(n, 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).root_s_prec_round({n}, 5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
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
        3,
        Floor,
        Ceiling,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "1.1+5.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        3,
        Down,
        Up,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        3,
        Up,
        Down,
        "1.1+5.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        -1,
        Down,
        Up,
        "0.f8-1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        -3,
        Down,
        Up,
        "0.f8-5.56E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        -4,
        Down,
        Up,
        "0.f8-4.00E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-2.00E-100000016i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        3,
        Floor,
        Ceiling,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        3,
        Down,
        Up,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        3,
        Up,
        Down,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        -1,
        Down,
        Up,
        "-0.f8-1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        -3,
        Down,
        Up,
        "0.80-0.ddci",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        -4,
        Down,
        Up,
        "0.b0-0.b54i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-6.4aE-16i",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        3,
        Floor,
        Ceiling,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "1.1+1.bb0i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        3,
        Down,
        Up,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        3,
        Up,
        Down,
        "1.1+1.bb0i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        -1,
        Down,
        Up,
        "-0.1f-4.00E-100000002i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        -3,
        Down,
        Up,
        "0.40-0.6eei",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        -4,
        Down,
        Up,
        "0.68-0.6bci",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-6.4aE-16i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        3,
        Floor,
        Ceiling,
        "0.d8+0.800i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        3,
        Ceiling,
        Floor,
        "0.e0+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        3,
        Down,
        Up,
        "0.d8+0.800i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        3,
        Up,
        Down,
        "0.e0+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        3,
        Nearest,
        Nearest,
        "0.e0+0.800i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        -1,
        Down,
        Up,
        "f.8E-100000001-1.000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        -3,
        Down,
        Up,
        "0.d8-0.800i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        -4,
        Down,
        Up,
        "0.e8-0.620i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-3.25E-16i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        3,
        Floor,
        Ceiling,
        "6.cE-33333334+1.d88E-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "7.0E-33333334+1.d80E-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        3,
        Down,
        Up,
        "6.cE-33333334+1.d88E-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        3,
        Up,
        Down,
        "7.0E-33333334+1.d80E-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "7.0E-33333334+1.d80E-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        -1,
        Down,
        Up,
        "8.0E+99999999-8.00E+99999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        -3,
        Down,
        Up,
        "2.2E+33333333-9.4cE+33333332i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        -4,
        Down,
        Up,
        "e.0E+24999999-2.ddE+24999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "1.0-1.928E-16i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        3,
        Floor,
        Ceiling,
        "6.4E-33333334+2.1eE-133333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        3,
        Ceiling,
        Floor,
        "6.8E-33333334+2.1dE-133333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        3,
        Down,
        Up,
        "6.4E-33333334+2.1eE-133333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        3,
        Up,
        Down,
        "6.8E-33333334+2.1dE-133333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        3,
        Nearest,
        Nearest,
        "6.4E-33333334+2.1eE-133333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        -1,
        Down,
        Up,
        "f.8E+99999999-1.000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        -3,
        Down,
        Up,
        "2.8E+33333333-d.74E-66666668i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        -4,
        Down,
        Up,
        "f.8E+24999999-4.00E-75000001i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        -9223372036854775808,
        Down,
        Up,
        "1.0-2.01E-100000016i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000",
        3,
        Floor,
        Ceiling,
        "2.8E+33333333",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        3,
        Ceiling,
        Floor,
        "2.aE+33333333",
        Greater,
        Equal,
    );
    test("1.0E+100000000", 3, Down, Up, "2.8E+33333333", Less, Equal);
    test(
        "1.0E+100000000",
        3,
        Up,
        Down,
        "2.aE+33333333",
        Greater,
        Equal,
    );
    test(
        "1.0E+100000000",
        3,
        Nearest,
        Nearest,
        "2.8E+33333333",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        -1,
        Down,
        Up,
        "1.0E-100000000-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0E+100000000",
        -3,
        Down,
        Up,
        "6.4E-33333334-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E+100000000",
        -4,
        Down,
        Up,
        "1.0E-25000000-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0E+100000000",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E+100000000",
        3,
        Floor,
        Ceiling,
        "1.4E+33333333+2.2fE+33333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000",
        3,
        Ceiling,
        Floor,
        "1.5E+33333333+2.2eE+33333333i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000",
        3,
        Down,
        Up,
        "1.4E+33333333+2.2fE+33333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000",
        3,
        Up,
        Down,
        "1.5E+33333333+2.2eE+33333333i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000",
        3,
        Nearest,
        Nearest,
        "1.4E+33333333+2.2fE+33333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000",
        -1,
        Down,
        Up,
        "-1.0E-100000000-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0E+100000000",
        -3,
        Down,
        Up,
        "3.2E-33333334-5.80E-33333334i",
        Less,
        Less,
    );
    test(
        "-1.0E+100000000",
        -4,
        Down,
        Up,
        "b.0E-25000001-b.54E-25000001i",
        Less,
        Less,
    );
    test(
        "-1.0E+100000000",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-6.4aE-16i",
        Less,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        3,
        Floor,
        Ceiling,
        "3.0E+33333333+9.7cE-66666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+100000000+1.0i",
        3,
        Ceiling,
        Floor,
        "3.2E+33333333+9.78E-66666668i",
        Greater,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        3,
        Down,
        Up,
        "3.0E+33333333+9.7cE-66666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+100000000+1.0i",
        3,
        Up,
        Down,
        "3.2E+33333333+9.78E-66666668i",
        Greater,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        3,
        Nearest,
        Nearest,
        "3.0E+33333333+9.7cE-66666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+100000000+1.0i",
        -1,
        Down,
        Up,
        "9.0E-100000001-5.a0E-200000001i",
        Less,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        -3,
        Down,
        Up,
        "5.4E-33333334-1.0e0E-133333334i",
        Less,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        -4,
        Down,
        Up,
        "e.0E-25000001-2.15E-125000001i",
        Less,
        Less,
    );
    test(
        "1.b0E+100000000+1.0i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-1.2f8E-100000016i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        3,
        Floor,
        Ceiling,
        "2.8E+33333333+d.74E-166666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "2.aE+33333333+d.70E-166666668i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        3,
        Down,
        Up,
        "2.8E+33333333+d.74E-166666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        3,
        Up,
        Down,
        "2.aE+33333333+d.70E-166666668i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "2.8E+33333333+d.70E-166666668i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        -1,
        Down,
        Up,
        "f.8E-100000001-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        -3,
        Down,
        Up,
        "6.4E-33333334-2.1eE-233333334i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        -4,
        Down,
        Up,
        "f.8E-25000001-4.00E-225000001i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-2.00E-200000016i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        3,
        Floor,
        Ceiling,
        "5.4E-33333334+3.2dE-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "5.8E-33333334+3.2cE-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        3,
        Down,
        Up,
        "5.4E-33333334+3.2dE-33333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        3,
        Up,
        Down,
        "5.8E-33333334+3.2cE-33333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "5.8E-33333334+3.2dE-33333334i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        -1,
        Down,
        Up,
        "-1.000E+100000000i",
        Equal,
        Equal,
    );
    test(
        "1.0E-100000000i",
        -3,
        Down,
        Up,
        "2.2E+33333333-1.430E+33333333i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        -4,
        Down,
        Up,
        "e.8E+24999999-6.20E+24999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "1.0-3.25E-16i",
        Less,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        3,
        Floor,
        Ceiling,
        "2.0-1.550E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        3,
        Ceiling,
        Floor,
        "2.2-1.558E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        3,
        Down,
        Up,
        "2.0-1.558E-100000001i",
        Less,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        3,
        Up,
        Down,
        "2.2-1.550E-100000001i",
        Greater,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        3,
        Nearest,
        Nearest,
        "2.0-1.558E-100000001i",
        Less,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        -1,
        Down,
        Up,
        "0.1f+4.00E-100000002i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        -3,
        Down,
        Up,
        "0.7c+5.56E-100000002i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        -4,
        Down,
        Up,
        "0.98+4.c2E-100000002i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8+4.00E-100000017i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+8.0i",
        3,
        Floor,
        Ceiling,
        "1.b+1.008i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+8.0i",
        3,
        Ceiling,
        Floor,
        "1.c+1.000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        3,
        Down,
        Up,
        "1.b+1.008i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+8.0i",
        3,
        Up,
        Down,
        "1.c+1.000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        3,
        Nearest,
        Nearest,
        "1.c+1.000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        -1,
        Down,
        Up,
        "-3.eE-100000002-0.200i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        -3,
        Down,
        Up,
        "0.6c-0.402i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        -4,
        Down,
        Up,
        "0.88-0.3a5i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+8.0i",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-3.25E-16i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        3,
        Floor,
        Ceiling,
        "1.0+4.00E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        3,
        Ceiling,
        Floor,
        "1.1+3.ffE-8i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        3,
        Down,
        Up,
        "1.0+4.00E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        3,
        Up,
        Down,
        "1.1+3.ffE-8i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        3,
        Nearest,
        Nearest,
        "1.0+4.00E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        -1,
        Down,
        Up,
        "0.f8-c.00E-8i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        -3,
        Down,
        Up,
        "0.f8-4.00E-8i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        -4,
        Down,
        Up,
        "0.f8-3.00E-8i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        -9223372036854775808,
        Down,
        Up,
        "0.f8-1.800E-23i",
        Less,
        Less,
    );
}

#[test]
fn test_root_s() {
    let test = |s, n: i64, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.root_assign(n);
        for z in [x.clone().root(n), (&x).root(n), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", 2, "1.239349961#27-1.096656278#27i");
    test(
        "0.33333333-2.7182818i",
        -3,
        "0.6330120414#27+0.3319110088#27i",
    );
    test("NaN", 2, "NaN+NaN*i");
    test("NaN", -3, "NaN+NaN*i");
    test("NaN-0.0i", 2, "NaN+NaN*i");
    test("NaN-0.0i", -3, "NaN+NaN*i");
    test("NaN+NaN*i", 2, "NaN+NaN*i");
    test("NaN+NaN*i", -3, "NaN+NaN*i");
    test("1.0+NaN*i", 2, "NaN+NaN*i");
    test("1.0+NaN*i", -3, "NaN+NaN*i");
    test("NaN+1.0i", 2, "NaN+NaN*i");
    test("NaN+1.0i", -3, "NaN+NaN*i");
    test("1.0+Infinity*i", 2, "Infinity+Infinity*i");
    test("1.0+Infinity*i", -3, "-0.0i");
    test("NaN-Infinity*i", 2, "Infinity+NaN*i");
    test("NaN-Infinity*i", -3, "0.0");
    test("Infinity", 2, "Infinity");
    test("Infinity", -3, "-0.0i");
    test("Infinity-0.0i", 2, "Infinity-0.0i");
    test("Infinity-0.0i", -3, "0.0");
    test("Infinity-2.0i", 2, "Infinity-0.0i");
    test("Infinity-2.0i", -3, "0.0");
    test("Infinity+Infinity*i", 2, "Infinity+Infinity*i");
    test("Infinity+Infinity*i", -3, "-0.0i");
    test("Infinity+NaN*i", 2, "Infinity+NaN*i");
    test("Infinity+NaN*i", -3, "0.0");
    test("-Infinity", 2, "Infinity*i");
    test("-Infinity", -3, "-0.0i");
    test("-Infinity-0.0i", 2, "-Infinity*i");
    test("-Infinity-0.0i", -3, "0.0");
    test("-Infinity+1.0i", 2, "Infinity*i");
    test("-Infinity+1.0i", -3, "-0.0i");
    test("-Infinity-Infinity*i", 2, "Infinity-Infinity*i");
    test("-Infinity-Infinity*i", -3, "0.0");
    test("0.0", 2, "0.0");
    test("0.0", -3, "Infinity-0.0i");
    test("-0.0", 2, "0.0");
    test("-0.0", -3, "Infinity-Infinity*i");
    test("-0.0i", 2, "-0.0i");
    test("-0.0i", -3, "Infinity");
    test("-0.0-0.0i", 2, "-0.0i");
    test("-0.0-0.0i", -3, "Infinity+Infinity*i");
    test("1.0", 2, "1.0#1");
    test("1.0", -3, "1.0#1-0.0i");
    test("1.0-0.0i", 2, "1.0#1-0.0i");
    test("1.0-0.0i", -3, "1.0#1");
    test("-1.0", 2, "1.0#1i");
    test("-1.0", -3, "0.50#1-1.0#1i");
    test("-1.0-0.0i", 2, "-1.0#1i");
    test("-1.0-0.0i", -3, "0.50#1+1.0#1i");
    test("1.0i", 2, "0.50#1+0.50#1i");
    test("1.0i", -3, "1.0#1-0.50#1i");
    test("-1.0i", 2, "0.50#1-0.50#1i");
    test("-1.0i", -3, "1.0#1+0.50#1i");
    test("-1.0+1.0i", 2, "0.50#1+1.0#1i");
    test("-1.0+1.0i", -3, "0.50#1-0.50#1i");
    test("-1.0-1.0i", 2, "0.50#1-1.0#1i");
    test("-1.0-1.0i", -3, "0.50#1+0.50#1i");
    test("-2.0", 2, "1.0#1i");
    test("-2.0", -3, "0.50#1-0.50#1i");
    test("-2.0-0.0i", 2, "-1.0#1i");
    test("-2.0-0.0i", -3, "0.50#1+0.50#1i");
    test("-3.0-0.0i", 2, "-1.5#2i");
    test("-3.0-0.0i", -3, "0.38#2+0.50#2i");
    test("-2.0+1.0i", 2, "0.25#1+1.0#1i");
    test("-2.0+1.0i", -3, "0.50#1-0.50#1i");
    test("2.0", 2, "1.0#1");
    test("2.0", -3, "1.0#1-0.0i");
    test("0.5-0.5i", 2, "1.0#1-0.25#1i");
    test("0.5-0.5i", -3, "1.0#1+0.25#1i");
    test("-0.5", 2, "0.50#1i");
    test("-0.5", -3, "0.50#1-1.0#1i");
    test("3.0+4.0i", 2, "2.0#2+1.0#2i");
    test("3.0+4.0i", -3, "0.50#2-0.19#2i");
    test("0.6+0.8i", 2, "0.938#4+0.438#4i");
    test("0.6+0.8i", -3, "0.938#4-0.312#4i");
    test("-0.4+0.8i", 2, "0.500#4+0.812#4i");
    test("-0.4+0.8i", -3, "0.812#4-0.625#4i");
    test("2.0-2.0i", 2, "2.0#1-0.50#1i");
    test("2.0-2.0i", -3, "0.50#1+0.12#1i");
    test("-1.5-1.5i", 2, "0.50#2-1.5#2i");
    test("-1.5-1.5i", -3, "0.50#2+0.50#2i");
    test("2.5i", 2, "1.0#3+1.0#3i");
    test("2.5i", -3, "0.62#3-0.38#3i");
    test("-0.0-3.0i", 2, "1.0#2-1.0#2i");
    test("-0.0-3.0i", -3, "0.50#2+0.38#2i");
    test("Infinity+1.0i", 2, "Infinity");
    test("Infinity+1.0i", -3, "-0.0i");
    test("-Infinity-1.0i", 2, "-Infinity*i");
    test("-Infinity-1.0i", -3, "0.0");
    test("2.0+Infinity*i", 2, "Infinity+Infinity*i");
    test("2.0+Infinity*i", -3, "-0.0i");
    test("-2.0-Infinity*i", 2, "Infinity-Infinity*i");
    test("-2.0-Infinity*i", -3, "0.0");
    test("-Infinity+Infinity*i", 2, "Infinity+Infinity*i");
    test("-Infinity+Infinity*i", -3, "-0.0i");
    test("-8.0", 2, "2.0#1i");
    test("-8.0", -3, "0.25#1-0.50#1i");
    test("-8.0-0.0i", 2, "-2.0#1i");
    test("-8.0-0.0i", -3, "0.25#1+0.50#1i");
    test("8.0", 2, "2.0#1");
    test("8.0", -3, "0.50#1-0.0i");
    test("8.0i", 2, "2.0#1+2.0#1i");
    test("8.0i", -3, "0.50#1-0.25#1i");
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_helper((x, n): (ComplexFloat, i64)) {
    let z = (&x).root(n);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.root_assign(n);
    for z_alt in [x.clone().root(n), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.root_s_round_ref(n, Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn root_s_properties() {
    complex_float_pow_s_pair_gen().test_properties(root_s_helper);
}

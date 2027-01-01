// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow, PowAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_pair_gen, complex_float_gaussian_rational_part_precs_gen,
    complex_float_gaussian_rational_power_part_precs_and_rms_gen,
    complex_float_gaussian_rational_power_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(s).unwrap();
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
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "1.0#1-0.50#1i",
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
        "2.0#1-1.0#1i",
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
        "1.0#1-1.0#1i",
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
        "2.0#1-0.50#1i",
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
        "2.0#1-0.50#1i",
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
        "1.0#1-0.57224705343448378219444868866127#100i",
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
        "2.0#1-0.57224705343448378219444868866206#100i",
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
        "1.0#1-0.57224705343448378219444868866206#100i",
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
        "2.0#1-0.57224705343448378219444868866127#100i",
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
        "2.0#1-0.57224705343448378219444868866206#100i",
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
        "1.6228635301659819760917451367313#100-0.50#1i",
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
        "1.6228635301659819760917451367329#100-1.0#1i",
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
        "1.6228635301659819760917451367313#100-1.0#1i",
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
        "1.6228635301659819760917451367329#100-0.50#1i",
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
        "1.6228635301659819760917451367313#100-0.50#1i",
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
        "1.6228619#20-0.57224705343448368#53i",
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
        "1.6228638#20-0.57224705343448379#53i",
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
        "1.6228619#20-0.57224705343448379#53i",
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
        "1.6228638#20-0.57224705343448368#53i",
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
        "1.6228638#20-0.57224705343448379#53i",
        Greater,
        Less,
    );
    test("NaN", "0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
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
    test(
        "NaN*i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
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
    test(
        "Infinity",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "Infinity", "1", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-1", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
    );
    test(
        "Infinity", "2", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "1/2", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-1/2", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
    );
    test(
        "Infinity", "1/3", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "2/3", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "-5/6", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal,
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
        "1.0000#10",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "1.0000#10",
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
        "-0.0-0.0i",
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
        "Infinity-0.0i",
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
        "-0.0i",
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
        "-0.0-0.0i",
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
        "1.0000#10",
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
        "-0.0-0.0i",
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
        "-0.0i",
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
        "-0.0-0.0i",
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
        "1.0000#10",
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
    test("0.0", "0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0.0", "1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
    test(
        "-0.0",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test("-0.0", "1", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test(
        "-0.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-0.0", "2", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0", "1/2", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0", "1/3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", "2/3", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test(
        "-0.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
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
    test(
        "-0.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test("-0.0i", "1", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0i", "-1", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("-0.0i", "2", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", "1/2", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0i", "-1/2", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("-0.0i", "1/3", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", "2/3", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0i", "-5/6", 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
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
    test(
        "-0.0-0.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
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
        "-0.0i",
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
        "Infinity*i",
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
        "-0.0i",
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
        "-0.0-0.0i",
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
        "-Infinity+Infinity*i",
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
    test("1.0", "0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", "1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("1.0", "2", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-1/2",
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
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("1.0", "i", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1/3+i/2",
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
        "0",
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
        "1",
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
        "-1",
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
        "2",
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
        "1/2",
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
        "-1/2",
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
        "1/3",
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
        "2/3",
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
        "-5/6",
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
        "i",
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
        "i/3",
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
        "1/3+i/2",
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
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0", "1/2", 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal,
    );
    test(
        "-1.0", "-1/2", 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal,
    );
    test(
        "-1.0",
        "1/3",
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
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10+0.844#5i",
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
        "-0.86621#10-0.500#5i",
        Less,
        Equal,
    );
    test(
        "-1.0",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.043213#10",
        Less,
        Equal,
    );
    test(
        "-1.0",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.35107#10",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.10388#10+0.180#5i",
        Less,
        Less,
    );
    test(
        "-1.0-0.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "1",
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
        "-1",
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
        "2",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "1/2",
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
        "-1/2",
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
        "1/3",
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
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.875#5i",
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
        "-0.86621#10+0.500#5i",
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
        "23.156#10",
        Greater,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "2.8516#10",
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
        "2.4062#10-4.25#5i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test("1.0i", "1", 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "1.0i", "-1", 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal,
    );
    test(
        "1.0i",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        "1/2",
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
        "-1/2",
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
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10+0.500#5i",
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
        "0.50000#10+0.844#5i",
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
        "0.25879#10-0.969#5i",
        Less,
        Less,
    );
    test(
        "1.0i",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.20776#10",
        Less,
        Equal,
    );
    test(
        "1.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.59277#10",
        Greater,
        Equal,
    );
    test(
        "1.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.39502#10+0.227#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-1.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.00#5i",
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
        "-0.0+1.00#5i",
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
        "-1.0000#10",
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
        "0.70703#10-0.719#5i",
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
        "0.70703#10+0.688#5i",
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
        "0.86621#10-0.500#5i",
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
        "0.50000#10-0.875#5i",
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
        "0.25879#10+0.938#5i",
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
        "4.8125#10",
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
        "1.6875#10",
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
        "1.9004#10-1.12#5i",
        Greater,
        Less,
    );
    test("2.0", "0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("2.0", "1", 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "2.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.0i",
        Equal,
        Equal,
    );
    test("2.0", "2", 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test(
        "2.0",
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "1.4141#10",
        Less,
        Equal,
    );
    test(
        "2.0",
        "-1/2",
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
        "1/3",
        10,
        5,
        Nearest,
        Floor,
        "1.2598#10",
        Less,
        Equal,
    );
    test(
        "2.0",
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "1.5879#10",
        Greater,
        Equal,
    );
    test(
        "2.0",
        "-5/6",
        10,
        5,
        Nearest,
        Floor,
        "0.56152#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "2.0",
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.76953#10+0.625#5i",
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
        "0.97363#10+0.227#5i",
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
        "1.1855#10+0.422#5i",
        Greater,
        Less,
    );
    test(
        "-8.0",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-8.0",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-8.0000#10",
        Equal,
        Equal,
    );
    test(
        "-8.0",
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "-0.12500#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-8.0",
        "2",
        10,
        5,
        Nearest,
        Floor,
        "64.000#10-0.0i",
        Equal,
        Equal,
    );
    test("-8.0", "1/2", 10, 5, Nearest, Floor, "2.75#5i", Equal, Less);
    test(
        "-8.0",
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.359#5i",
        Equal,
        Less,
    );
    test(
        "-8.0",
        "1/3",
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
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10+3.38#5i",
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
        "-0.15308#10-0.0898#5i",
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
        "-0.021057#10+0.0371#5i",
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
        "0.27002#10+0.219#5i",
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
        "-0.20508#10+0.359#5i",
        Greater,
        Less,
    );
    test(
        "-8.0-0.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-8.0-0.0i",
        "1",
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
        "-1",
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
        "2",
        10,
        5,
        Nearest,
        Floor,
        "64.000#10",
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
        "-2.88#5i",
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
        "0.344#5i",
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
        "1.0000#10-1.75#5i",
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
        "-2.0000#10-3.50#5i",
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
        "-0.15308#10+0.0859#5i",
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
        "-11.266#10+20.0#5i",
        Greater,
        Less,
    );
    test(
        "-8.0-0.0i",
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "2.1914#10+1.81#5i",
        Less,
        Less,
    );
    test(
        "-8.0-0.0i",
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "9.6250#10-0.0742#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+2.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-2.0+2.0i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10+2.00#5i",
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
        "-0.25000#10-0.250#5i",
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
        "-8.00#5i",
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
        "0.64355#10+1.50#5i",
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
        "0.22754#10-0.562#5i",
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
        "1.0000#10+1.00#5i",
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
        "2.00#5i",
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
        "-0.16089#10-0.391#5i",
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
        "0.047974#10+0.0781#5i",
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
        "0.42871#10+0.148#5i",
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
        "0.11426#10+0.406#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "1",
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
        "-1",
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
        "2",
        10,
        5,
        Nearest,
        Floor,
        "-7.0000#10+24.0#5i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "1/2",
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
        "-1/2",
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
        "1/3",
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
        "2/3",
        10,
        5,
        Nearest,
        Floor,
        "2.3828#10+1.69#5i",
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
        "0.18726#10-0.188#5i",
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
        "-0.015289#10+0.391#5i",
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
        "0.63086#10+0.375#5i",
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
        "0.47461#10+0.938#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.25i",
        "0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "0.5-0.25i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.250#5i",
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
        "1.5996#10+0.781#5i",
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
        "0.18750#10-0.250#5i",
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
        "0.72754#10-0.172#5i",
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
        "1.3008#10+0.297#5i",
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
        "0.81348#10-0.133#5i",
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
        "0.64648#10-0.211#5i",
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
        "1.5039#10+0.594#5i",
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
        "1.3281#10-0.875#5i",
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
        "1.1445#10-0.227#5i",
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
        "0.93750#10-0.453#5i",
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
        "1.00#5+1.7305#10i",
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
        "1.00#5+1.0#1i",
        Equal,
        Equal,
    );
    test("NaN", "0", 1, 1, Exact, Exact, "1.0#1", Equal, Equal);
}

#[test]
fn test_pow_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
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
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        1,
        "2.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        1,
        100,
        "2.0#1-0.57224705343448378219444868866206#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        100,
        1,
        "1.6228635301659819760917451367313#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        20,
        53,
        "1.6228638#20-0.57224705343448379#53i",
        Greater,
        Less,
    );
    test("NaN", "0", 10, 5, "1.0000#10", Equal, Equal);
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
    test("-0.0", "2", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0i", "-1", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", "1", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", "0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", "1/3+i/2", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", "i/3", 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", "i", 10, 5, "0.043213#10", Less, Equal);
    test(
        "-1.0-0.0i",
        "-5/6",
        10,
        5,
        "-0.86621#10+0.500#5i",
        Less,
        Equal,
    );
    test("1.0i", "2/3", 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test(
        "-0.0-1.0i",
        "1/3",
        10,
        5,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test("2.0", "-1/2", 10, 5, "0.70703#10-0.0i", Less, Equal);
    test("-8.0", "1/2", 10, 5, "2.88#5i", Equal, Greater);
    test("-8.0-0.0i", "2", 10, 5, "64.000#10", Equal, Equal);
    test(
        "-2.0+2.0i",
        "-1",
        10,
        5,
        "-0.25000#10-0.250#5i",
        Equal,
        Equal,
    );
    test("3.0+4.0i", "1", 10, 5, "3.0000#10+4.00#5i", Equal, Equal);
    test("0.5-0.25i", "0", 10, 5, "1.0000#10", Equal, Equal);
    test(
        "0.5-0.25i",
        "1/3+i/2",
        10,
        5,
        "0.93750#10-0.453#5i",
        Greater,
        Less,
    );
}

#[test]
fn test_pow_gaussian_rational_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
        let mut z_2 = x.clone();
        let (o_re_2, o_im_2) = z_2.pow_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .pow_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .pow_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.pow_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.pow_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
            (z_2, o_re_2, o_im_2),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        Floor,
        Ceiling,
        "1.622863516#27-0.5722470507#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        Ceiling,
        Floor,
        "1.622863531#27-0.5722470582#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        Down,
        Up,
        "1.622863516#27-0.5722470582#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        Up,
        Down,
        "1.622863531#27-0.5722470507#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        Nearest,
        Nearest,
        "1.622863531#27-0.5722470507#27i",
        Greater,
        Greater,
    );
    test("NaN", "0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("NaN", "1/3+i/2", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN*i", "i/3", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity-1.0i", "-5/6", Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity+1.0i",
        "2/3",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "1/3",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "-1/2",
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "1/2", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", "2", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", "-1", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", "1", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", "0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0", "1/3+i/2", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", "i/3", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-1.0", "i", Nearest, Floor, "0.031#1", Less, Equal);
    test(
        "-1.0-0.0i",
        "-5/6",
        Nearest,
        Floor,
        "-1.0#1+0.50#1i",
        Less,
        Equal,
    );
    test("1.0i", "2/3", Nearest, Floor, "0.50#1+0.50#1i", Equal, Less);
    test(
        "-0.0-1.0i",
        "1/3",
        Nearest,
        Floor,
        "1.0#1-0.50#1i",
        Greater,
        Equal,
    );
    test("2.0", "-1/2", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("-8.0", "1/2", Nearest, Floor, "2.0#1i", Equal, Less);
    test("-8.0-0.0i", "2", Nearest, Floor, "64.0#1", Equal, Equal);
    test(
        "-2.0+2.0i",
        "-1",
        Nearest,
        Floor,
        "-0.25#1-0.25#1i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        "1",
        Nearest,
        Floor,
        "3.0#2+4.0#2i",
        Equal,
        Equal,
    );
    test("0.5-0.25i", "0", Nearest, Floor, "1.0#1", Equal, Equal);
    test(
        "0.5-0.25i",
        "1/3+i/2",
        Nearest,
        Floor,
        "1.0#1-0.50#1i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_val_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_val(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_ref_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign(y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_round_assign_ref(&y, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec(y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_val_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_val(y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign(y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign_ref(&y, 0, 10);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec(y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_val_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_val(y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_ref_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign(y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_prec_assign_ref(&y, 10, 0);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_gaussian_rational_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    x.pow_gaussian_rational_round_assign_ref(&y, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the function of two `ComplexFloat`s, except for the signs of zeros
    if let Ok(w) = ComplexFloat::try_from(&y) {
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of two `GaussianRational`s, except for the signs of zeros
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && (x.real != 0u32 || x.imaginary != 0u32)
        && (x.imaginary != 0u32 || x.imaginary.is_sign_positive())
    {
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::gaussian_rational_pow_gaussian_rational_prec_round(
                q, y, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn pow_gaussian_rational_prec_round_properties() {
    complex_float_gaussian_rational_power_part_precs_and_rms_gen()
        .test_properties(pow_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_gaussian_rational_prec_helper(
    (x, y, prec_re, prec_im): (ComplexFloat, GaussianRational, u64, u64),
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.pow_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_gaussian_rational_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen()
        .test_properties(pow_gaussian_rational_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_gaussian_rational_round_helper(
    (x, y, rm_re, rm_im): (ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.pow_gaussian_rational_round_ref_ref(&y, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
    let mut z_2 = x.clone();
    let (o_re_2, o_im_2) = z_2.pow_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .pow_gaussian_rational_round(y.clone(), rm_re, rm_im),
        x.clone()
            .pow_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
        x.pow_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
        (z_2, o_re_2, o_im_2),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.pow_gaussian_rational_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_gaussian_rational_round_properties() {
    complex_float_gaussian_rational_power_rms_gen()
        .test_properties(pow_gaussian_rational_round_helper);
}

// Inputs for which a part of the result is extremely small or extremely close to a number with few
// bits.
#[test]
fn pow_gaussian_rational_extreme() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let (z, o_re, o_im) = x.pow_gaussian_rational_prec_round(y, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.1+5.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.0+5.56E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "1.0+a.acE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "1.1+a.a8E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "1.0+a.acE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.f8-2.aaE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "1.0-2.abE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "1.0-2.abE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "1.0+d.58E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "1.1+d.54E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "1.0+d.54E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "0.f8+8.00E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "1.0+7.feE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "1.0+8.00E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.f8+2.abE-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "1.0+2.aaE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "1.0+2.abE-200000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "0.f8+2.00E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "1.0+1.ff8E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "1.0+2.00E-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "-0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "-0.7c+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "-0.80+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.d8-0.7fei",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.e0-0.800i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.e0-0.800i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "-0.e0+0.804i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "-0.d8+0.800i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "-0.e0+0.800i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "2.cE-100000001+0.59ei",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "2.eE-100000001+0.59ci",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "2.cE-100000001+0.59ei",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.58+e.fcE-200000002i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.5c+e.f8E-200000002i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.58+e.f8E-200000002i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "0.a0-1.468E-100000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "0.a8-1.470E-100000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "0.a0-1.470E-100000000i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.7+2.91E-100000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.8+2.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.7+2.90E-100000001i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "2.0+7.66E-100000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "2.2+7.64E-100000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "2.2+7.66E-100000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.d0-b.d4E-100000002i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.d8-b.d8E-100000002i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.d8-b.d8E-100000002i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "2.6+b.1cE-100000001i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "2.8+b.18E-100000001i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "2.8+b.1cE-100000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "1.9+0.9f0i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "1.a+0.9eci",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "1.a+0.9eci",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.e8+0.5bci",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.f0+0.5bai",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.f0+0.5bai",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "8.8+1.688i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "9.0+1.680i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "9.0+1.680i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.1+1.bb0i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "-2.0+3.77i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "-1.f+3.76i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "-2.0+3.77i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.98-0.5a8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.a0-0.5aai",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.a0-0.5a8i",
        Greater,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "-5.0+2.d5i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "-4.c+2.d4i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "-5.0+2.d4i",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "-0.a8+0.c38i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "-0.a0+0.c34i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "-0.a0+0.c38i",
        Greater,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.44+0.397i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.48+0.396i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.44+0.396i",
        Less,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "26.0+b.f8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "28.0+b.f4i",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "28.0+b.f4i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.8+2.9ai",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.9+2.99i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.8+2.99i",
        Less,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "-4.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "-4.4+7.cai",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "-4.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.80-0.49ei",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.88-0.4a0i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.80-0.49ei",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "-d.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "-d.0+7.cai",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "-d.8+7.cci",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "-1.a+0.d48i",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "-1.9+0.d44i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "-1.a+0.d44i",
        Less,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.28+0.502i",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.2a+0.500i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.28+0.500i",
        Less,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "1.9E+2+d3.4i",
        Less,
        Greater,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "1.aE+2+d3.0i",
        Greater,
        Less,
    );
    test(
        "-1b.0+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "1.aE+2+d3.0i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "2.0+1.3c0E-100000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "2.2+1.3b8E-100000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "2.2+1.3b8E-100000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "4.4+5.22E-100000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "4.8+5.20E-100000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "4.4+5.20E-100000001i",
        Less,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "0.b0-3.49E-100000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "0.b8-3.4aE-100000002i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "0.b0-3.49E-100000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "6.0+9.40E-100000001i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "6.4+9.3cE-100000001i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "6.4+9.40E-100000001i",
        Greater,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "2.2+2.02i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "2.4+2.01i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "2.4+2.02i",
        Greater,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.b8+0.ab4i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.c0+0.ab0i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.c0+0.ab4i",
        Greater,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "4c.0+19.08i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "50.0+19.00i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "4c.0+19.00i",
        Less,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "1/3",
        Floor,
        Ceiling,
        "0.50+0.8bci",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "1/3",
        Ceiling,
        Floor,
        "0.54+0.8b8i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "1/3",
        Nearest,
        Nearest,
        "0.50+0.8bci",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "2/3",
        Floor,
        Ceiling,
        "-0.34+0.580i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "2/3",
        Ceiling,
        Floor,
        "-0.32+0.57ei",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "2/3",
        Nearest,
        Nearest,
        "-0.32+0.580i",
        Greater,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "-1/6",
        Floor,
        Ceiling,
        "1.1-0.a14i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "-1/6",
        Ceiling,
        Floor,
        "1.2-0.a18i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "-1/6",
        Nearest,
        Nearest,
        "1.1-0.a14i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "5/6",
        Floor,
        Ceiling,
        "-0.48+0.286i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "5/6",
        Ceiling,
        Floor,
        "-0.44+0.285i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "5/6",
        Nearest,
        Nearest,
        "-0.44+0.285i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "1/2+i/3",
        Floor,
        Ceiling,
        "0.14+0.284i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "1/2+i/3",
        Ceiling,
        Floor,
        "0.15+0.283i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "1/2+i/3",
        Nearest,
        Nearest,
        "0.14+0.283i",
        Less,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "i/3",
        Floor,
        Ceiling,
        "0.50-0.280i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "i/3",
        Ceiling,
        Floor,
        "0.54-0.281i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "i/3",
        Nearest,
        Nearest,
        "0.50-0.281i",
        Less,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "2+i/7",
        Floor,
        Ceiling,
        "0.0a0-0.0202i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E-100000000i",
        "2+i/7",
        Ceiling,
        Floor,
        "0.0a8-0.0203i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E-100000000i",
        "2+i/7",
        Nearest,
        Nearest,
        "0.0a0-0.0202i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        "1/3",
        Floor,
        Ceiling,
        "0.d8+0.800i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        "1/3",
        Ceiling,
        Floor,
        "0.e0+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        "1/3",
        Nearest,
        Nearest,
        "0.e0+0.800i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+8.0i",
        "-2/3",
        Floor,
        Ceiling,
        "0.20-0.376i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+8.0i",
        "-2/3",
        Ceiling,
        Floor,
        "0.22-0.377i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+8.0i",
        "-2/3",
        Nearest,
        Nearest,
        "0.20-0.377i",
        Less,
        Less,
    );
    test(
        "-8.0-1.0E-200000000i",
        "1/3",
        Floor,
        Ceiling,
        "1.0-1.bb0i",
        Less,
        Greater,
    );
    test(
        "-8.0-1.0E-200000000i",
        "1/3",
        Ceiling,
        Floor,
        "1.1-1.bb8i",
        Greater,
        Less,
    );
    test(
        "-8.0-1.0E-200000000i",
        "1/3",
        Nearest,
        Nearest,
        "1.0-1.bb8i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-8.0i",
        "1/3+i",
        Floor,
        Ceiling,
        "0.24+9.a0i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-8.0i",
        "1/3+i",
        Ceiling,
        Floor,
        "0.26+9.9ci",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-8.0i",
        "1/3+i",
        Nearest,
        Nearest,
        "0.24+9.a0i",
        Less,
        Greater,
    );
}

#[test]
fn test_pow_gaussian_rational() {
    let test = |s, t, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let mut z_1 = x.clone();
        z_1.pow_assign(y.clone());
        let mut z_2 = x.clone();
        z_2.pow_assign(&y);
        for z in [
            (&x).pow(&y),
            (&x).pow(y.clone()),
            x.clone().pow(&y),
            x.clone().pow(y.clone()),
            z_1,
            z_2,
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "1/3+i/7",
        "1.622863531#27-0.5722470507#27i",
    );
    test("0.33333333-2.7182818i", "0", "1.000000000#27");
    test(
        "0.33333333-2.7182818i",
        "1/3",
        "1.239088386#27-0.6496986598#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        "-7.277944863#27-1.812187850#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "i",
        "2.273758143#27+3.599978179#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "-1",
        "0.04444345366#27+0.3624294996#27i",
    );
    test("1.0i", "1/3+i/7", "0.50#1+0.50#1i");
    test("1.0i", "0", "1.0#1");
    test("1.0i", "1/3", "1.0#1+0.50#1i");
    test("1.0i", "2", "-1.0#1");
    test("1.0i", "i", "0.25#1");
    test("1.0i", "-1", "-1.0#1i");
    test("-8.0", "1/3+i/7", "0.25#1+1.0#1i");
    test("-8.0", "0", "1.0#1");
    test("-8.0", "1/3", "1.0#1+2.0#1i");
    test("-8.0", "2", "64.0#1-0.0i");
    test("-8.0", "i", "-0.016#1+0.031#1i");
    test("-8.0", "-1", "-0.12#1-0.0i");
    test("-8.0-0.0i", "1/3+i/7", "2.0#1-2.0#1i");
    test("-8.0-0.0i", "0", "1.0#1");
    test("-8.0-0.0i", "1/3", "1.0#1-2.0#1i");
    test("-8.0-0.0i", "2", "64.0#1");
    test("-8.0-0.0i", "i", "-8.0#1+16.0#1i");
    test("-8.0-0.0i", "-1", "-0.12#1");
    test("0.0", "1/3+i/7", "0.0");
    test("0.0", "0", "1.0#1");
    test("0.0", "1/3", "0.0");
    test("0.0", "2", "0.0");
    test("0.0", "i", "NaN+NaN*i");
    test("0.0", "-1", "Infinity-0.0i");
    test("Infinity+2.0i", "1/3+i/7", "Infinity+NaN*i");
    test("Infinity+2.0i", "0", "1.0#1");
    test("Infinity+2.0i", "1/3", "Infinity");
    test("Infinity+2.0i", "2", "Infinity");
    test("Infinity+2.0i", "i", "NaN+NaN*i");
    test("Infinity+2.0i", "-1", "-0.0i");
    test("NaN", "1/3+i/7", "NaN+NaN*i");
    test("NaN", "0", "1.0#1");
    test("NaN", "1/3", "NaN+NaN*i");
    test("NaN", "2", "NaN+NaN*i");
    test("NaN", "i", "NaN+NaN*i");
    test("NaN", "-1", "NaN+NaN*i");
}

#[allow(clippy::needless_pass_by_value)]
fn pow_gaussian_rational_helper((x, y): (ComplexFloat, GaussianRational)) {
    let z = (&x).pow(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.pow_assign(y.clone());
    let mut z_2 = x.clone();
    z_2.pow_assign(&y);
    for z_alt in [(&x).pow(y.clone()), x.clone().pow(&y), x.clone().pow(y.clone()), z_1, z_2] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(
            &x.pow_gaussian_rational_round_ref_ref(&y, Nearest, Nearest)
                .0
        ),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn pow_gaussian_rational_properties() {
    complex_float_gaussian_rational_pair_gen().test_properties(pow_gaussian_rational_helper);
}

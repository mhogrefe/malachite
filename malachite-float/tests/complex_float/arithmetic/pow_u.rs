// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow, PowAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_pow_u_pair_gen, complex_float_pow_u_part_precs_and_rms_gen,
    complex_float_pow_u_part_precs_gen, complex_float_pow_u_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_pow_u_prec_round() {
    let test = |s,
                n: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_u_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .pow_u_prec_round(n, prec_re, prec_im, rm_re, rm_im),
            x.pow_u_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im),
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
        3,
        1,
        1,
        Floor,
        Ceiling,
        "-8.0#1+32.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "-4.0#1+16.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Down,
        Up,
        "-4.0#1+32.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Up,
        Down,
        "-8.0#1+16.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "-8.0#1+16.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "-8.0#1+19.179442506421513267439845796848#100i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "-4.0#1+19.179442506421513267439845796848#100i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Down,
        Up,
        "-4.0#1+19.179442506421513267439845796848#100i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Up,
        Down,
        "-8.0#1+19.179442506421513267439845796848#100i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "-8.0#1+19.179442506421513267439845796848#100i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "-7.3520188287085944919060065441093#100+32.0#1i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "-7.3520188287085944919060065441093#100+16.0#1i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Down,
        Up,
        "-7.3520188287085944919060065441093#100+32.0#1i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Up,
        Down,
        "-7.3520188287085944919060065441093#100+16.0#1i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "-7.3520188287085944919060065441093#100+16.0#1i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "-7.3520203#20+19.179442506421516#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Ceiling,
        Floor,
        "-7.3520126#20+19.179442506421513#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Down,
        Up,
        "-7.3520126#20+19.179442506421516#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Up,
        Down,
        "-7.3520203#20+19.179442506421513#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "-7.3520203#20+19.179442506421513#53i",
        Less,
        Less,
    );
    test("NaN", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("NaN", 1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 4, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 10, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
    test(
        "Infinity", 4, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        4,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        "Infinity-0.0i",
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
    test(
        "-Infinity",
        4,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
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
        "Infinity-0.0i",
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
        "1.0000#10",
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
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        4,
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
        "1.0000#10",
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
        "Infinity-0.0i",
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
        4,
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
        "-Infinity-Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        4,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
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
    test("0.0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0.0", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 4, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-0.0", 1, 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0", 2, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0", 4, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0", 10, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-0.0i", 1, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 2, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 4, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 10, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        0,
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
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0-0.0i", 4, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 2, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 4, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0", 10, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "1.0-0.0i",
        0,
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
        4,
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
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1.0", 1, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "-1.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 3, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "-1.0",
        4,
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
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        0,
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
        "1.0000#10",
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
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        4,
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
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test("1.0i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1.0i", 1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test("1.0i", 2, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test(
        "1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("-1.0i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1.0i", 1, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "-1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test("-1.0i", 4, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0+1.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-4.0000#10",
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
        "-32.0#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10-2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0-1.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-4.0000#10",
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
        "32.0#5i",
        Equal,
        Equal,
    );
    test("-2.0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-2.0", 1, 10, 5, Nearest, Floor, "-2.0000#10", Equal, Equal);
    test(
        "-2.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "4.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-2.0", 3, 10, 5, Nearest, Floor, "-8.0000#10", Equal, Equal);
    test(
        "-2.0",
        4,
        10,
        5,
        Nearest,
        Floor,
        "16.000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1024.0#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "4.0000#10",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-8.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-0.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "16.000#10",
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
        "1024.0#10",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "9.0000#10",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-27.000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "81.000#10",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "59072.0#10",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "3.0000#10-4.00#5i",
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
        "-2.0000#10+11.0#5i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-7.0000#10-24.0#5i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-237.00#10+3.07e3#5i",
        Equal,
        Less,
    );
    test("2.0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("2.0", 1, 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test("2.0", 2, 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test("2.0", 3, 10, 5, Nearest, Floor, "8.0000#10", Equal, Equal);
    test("2.0", 4, 10, 5, Nearest, Floor, "16.000#10", Equal, Equal);
    test("2.0", 10, 10, 5, Nearest, Floor, "1024.0#10", Equal, Equal);
    test(
        "0.5-0.5i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.25000#10-0.250#5i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-0.25000#10",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-0.0312#5i",
        Equal,
        Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-2.02e-60#5i",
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
        "-1.9905e-90#10-2.09e-90#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-3.9755e-120#10",
        Less,
        Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-3.29e-299#5i",
        Equal,
        Less,
    );
    test("-0.5", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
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
    test(
        "-0.5",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.5",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.12500#10",
        Equal,
        Equal,
    );
    test(
        "-0.5",
        4,
        10,
        5,
        Nearest,
        Floor,
        "0.062500#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.5",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.00097656#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        0,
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
        "-7.0000#10+24.0#5i",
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
        "-117.00#10+44.0#5i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-527.00#10-336.0#5i",
        Equal,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-9.6502e6#10+1.44e6#5i",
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
        "1.0000#10",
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
        "-0.26953#10+1.00#5i",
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
        "-0.99414#10+0.406#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-0.95898#10-0.562#5i",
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
        "-1.2324#10+0.344#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-0.49512#10-0.688#5i",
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
        "0.73730#10-0.141#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-0.19067#10+0.625#5i",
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
        "0.029022#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "2.0-2.0i", 2, 10, 5, Nearest, Floor, "-8.00#5i", Equal, Equal,
    );
    test(
        "2.0-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-16.000#10-16.0#5i",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-64.000#10",
        Equal,
        Equal,
    );
    test(
        "2.0-2.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-3.28e4#5i",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "4.50#5i",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "6.7500#10-6.75#5i",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "-20.250#10",
        Equal,
        Equal,
    );
    test(
        "-1.5-1.5i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.79e3#5i",
        Equal,
        Less,
    );
    test("2.5i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("2.5i", 1, 10, 5, Nearest, Floor, "2.50#5i", Equal, Equal);
    test("2.5i", 2, 10, 5, Nearest, Floor, "-6.2500#10", Equal, Equal);
    test(
        "2.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-16.0#5i",
        Equal,
        Less,
    );
    test(
        "2.5i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "39.062#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.5i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-9536.0#10",
        Greater,
        Equal,
    );
    test(
        "-0.0-3.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-9.0000#10",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "27.0#5i",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "81.000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-3.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-59072.0#10",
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
        "1.0000#10",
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
        4,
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
        "1.0000#10",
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
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        4,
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
        "1.0000#10",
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
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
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
        "1.0000#10",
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
        4,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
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
        "1.0000#10",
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
        4,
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
        "41.000000#20-38.000000#20i",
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
        "-7.0000000#20+24.000000#20i",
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
        "-16.000000#20-16.000000#20i",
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
        "1.5000000#20+0.50000000#20i",
        Equal,
        Equal,
    );
}

#[test]
fn test_pow_u_prec() {
    let test = |s,
                n: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_u_prec_assign(n, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.clone().pow_u_prec(n, prec_re, prec_im),
            x.pow_u_prec_ref(n, prec_re, prec_im),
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
        3,
        1,
        1,
        "-8.0#1+16.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        "-8.0#1+19.179442506421513267439845796848#100i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        "-7.3520188287085944919060065441093#100+16.0#1i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        "-7.3520203#20+19.179442506421513#53i",
        Less,
        Less,
    );
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 4, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 4, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 4, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 4, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 4, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 3, 10, 5, "-0.0-Infinity*i", Equal, Equal);
    test("1.0+Infinity*i", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("NaN-Infinity*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 4, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity", 4, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-0.0i", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+Infinity*i", 4, 10, 5, "-Infinity", Equal, Equal);
    test("Infinity+NaN*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 4, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 3, 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 4, 10, 5, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity+1.0i", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity-Infinity*i", 4, 10, 5, "-Infinity", Equal, Equal);
    test("0.0", 3, 10, 5, "0.0", Equal, Equal);
    test("0.0", 4, 10, 5, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, "-0.0", Equal, Equal);
    test("-0.0", 4, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0i", 3, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0i", 4, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", 4, 10, 5, "0.0", Equal, Equal);
    test("1.0", 3, 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", 4, 10, 5, "1.0000#10", Equal, Equal);
    test("1.0-0.0i", 3, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0-0.0i", 4, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", 3, 10, 5, "-1.0000#10", Equal, Equal);
    test("-1.0", 4, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0-0.0i", 3, 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-1.0-0.0i", 4, 10, 5, "1.0000#10", Equal, Equal);
    test("1.0i", 3, 10, 5, "-0.0-1.00#5i", Equal, Equal);
    test("1.0i", 4, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0i", 3, 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test("-1.0i", 4, 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0+1.0i", 3, 10, 5, "2.0000#10+2.00#5i", Equal, Equal);
    test("-1.0+1.0i", 4, 10, 5, "-4.0000#10", Equal, Equal);
    test("-1.0-1.0i", 3, 10, 5, "2.0000#10-2.00#5i", Equal, Equal);
    test("-1.0-1.0i", 4, 10, 5, "-4.0000#10", Equal, Equal);
    test("-2.0", 3, 10, 5, "-8.0000#10", Equal, Equal);
    test("-2.0", 4, 10, 5, "16.000#10-0.0i", Equal, Equal);
    test("-2.0-0.0i", 3, 10, 5, "-8.0000#10-0.0i", Equal, Equal);
    test("-2.0-0.0i", 4, 10, 5, "16.000#10", Equal, Equal);
    test("-3.0-0.0i", 3, 10, 5, "-27.000#10-0.0i", Equal, Equal);
    test("-3.0-0.0i", 4, 10, 5, "81.000#10", Equal, Equal);
    test("-2.0+1.0i", 3, 10, 5, "-2.0000#10+11.0#5i", Equal, Equal);
    test("-2.0+1.0i", 4, 10, 5, "-7.0000#10-24.0#5i", Equal, Equal);
    test("2.0", 3, 10, 5, "8.0000#10", Equal, Equal);
    test("2.0", 4, 10, 5, "16.000#10", Equal, Equal);
    test("0.5-0.5i", 3, 10, 5, "-0.25000#10-0.250#5i", Equal, Equal);
    test("0.5-0.5i", 4, 10, 5, "-0.25000#10", Equal, Equal);
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        "-1.9905e-90#10-1.96e-90#5i",
        Less,
        Greater,
    );
    test("1.0e-30-1.0e-30i", 4, 10, 5, "-3.9755e-120#10", Less, Equal);
    test("-0.5", 3, 10, 5, "-0.12500#10", Equal, Equal);
    test("-0.5", 4, 10, 5, "0.062500#10-0.0i", Equal, Equal);
    test("3.0+4.0i", 3, 10, 5, "-117.00#10+44.0#5i", Equal, Equal);
    test("3.0+4.0i", 4, 10, 5, "-527.00#10-336.0#5i", Equal, Equal);
    test("0.6+0.8i", 3, 10, 5, "-0.99414#10+0.422#5i", Less, Greater);
    test("0.6+0.8i", 4, 10, 5, "-0.95898#10-0.562#5i", Less, Less);
    test("-0.4+0.8i", 3, 10, 5, "0.73730#10-0.133#5i", Less, Greater);
    test("-0.4+0.8i", 4, 10, 5, "-0.19067#10+0.656#5i", Less, Greater);
    test("2.0-2.0i", 3, 10, 5, "-16.000#10-16.0#5i", Equal, Equal);
    test("2.0-2.0i", 4, 10, 5, "-64.000#10", Equal, Equal);
    test("-1.5-1.5i", 3, 10, 5, "6.7500#10-6.75#5i", Equal, Equal);
    test("-1.5-1.5i", 4, 10, 5, "-20.250#10", Equal, Equal);
    test("2.5i", 3, 10, 5, "-0.0-15.5#5i", Equal, Greater);
    test("2.5i", 4, 10, 5, "39.062#10-0.0i", Equal, Equal);
    test("-0.0-3.0i", 3, 10, 5, "27.0#5i", Equal, Equal);
    test("-0.0-3.0i", 4, 10, 5, "81.000#10-0.0i", Equal, Equal);
    test("Infinity+1.0i", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity+1.0i", 4, 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", 3, 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-Infinity-1.0i", 4, 10, 5, "Infinity", Equal, Equal);
    test("2.0+Infinity*i", 3, 10, 5, "-0.0-Infinity*i", Equal, Equal);
    test("2.0+Infinity*i", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-2.0-Infinity*i", 3, 10, 5, "Infinity*i", Equal, Equal);
    test("-2.0-Infinity*i", 4, 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        3,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity+Infinity*i", 4, 10, 5, "-Infinity", Equal, Equal);
}

#[test]
fn test_pow_u_round() {
    let test = |s, n: u64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.pow_u_round_assign(n, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().pow_u_round(n, rm_re, rm_im),
            x.pow_u_round_ref(n, rm_re, rm_im),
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
        3,
        Floor,
        Ceiling,
        "-7.352018833#27+19.17944264#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Ceiling,
        Floor,
        "-7.352018774#27+19.17944241#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Down,
        Up,
        "-7.352018774#27+19.17944264#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Up,
        Down,
        "-7.352018833#27+19.17944241#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Nearest,
        Nearest,
        "-7.352018833#27+19.17944241#27i",
        Less,
        Less,
    );
    test("NaN", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 4, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 4, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 4, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 4, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 4, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        3,
        Nearest,
        Floor,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        4,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 3, Nearest, Floor, "Infinity", Equal, Equal);
    test("Infinity", 4, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        3,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        4,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        3,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        4,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 3, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        3,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        4,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        3,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        4,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("0.0", 3, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 4, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0", 4, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 4, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", 4, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 3, Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0", 4, Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0-0.0i", 3, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0-0.0i", 4, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0", 3, Nearest, Floor, "-1.0#1", Equal, Equal);
    test("-1.0", 4, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0-0.0i", 3, Nearest, Floor, "-1.0#1-0.0i", Equal, Equal);
    test("-1.0-0.0i", 4, Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0i", 3, Nearest, Floor, "-0.0-1.0#1i", Equal, Equal);
    test("1.0i", 4, Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-1.0i", 3, Nearest, Floor, "-0.0+1.0#1i", Equal, Equal);
    test("-1.0i", 4, Nearest, Floor, "1.0#1", Equal, Equal);
    test("-1.0+1.0i", 3, Nearest, Floor, "2.0#1+2.0#1i", Equal, Equal);
    test("-1.0+1.0i", 4, Nearest, Floor, "-4.0#1", Equal, Equal);
    test("-1.0-1.0i", 3, Nearest, Floor, "2.0#1-2.0#1i", Equal, Equal);
    test("-1.0-1.0i", 4, Nearest, Floor, "-4.0#1", Equal, Equal);
    test("-2.0", 3, Nearest, Floor, "-8.0#1", Equal, Equal);
    test("-2.0", 4, Nearest, Floor, "16.0#1-0.0i", Equal, Equal);
    test("-2.0-0.0i", 3, Nearest, Floor, "-8.0#1-0.0i", Equal, Equal);
    test("-2.0-0.0i", 4, Nearest, Floor, "16.0#1", Equal, Equal);
    test(
        "-3.0-0.0i",
        3,
        Nearest,
        Floor,
        "-24.0#2-0.0i",
        Greater,
        Equal,
    );
    test("-3.0-0.0i", 4, Nearest, Floor, "96.0#2", Greater, Equal);
    test("-2.0+1.0i", 3, Nearest, Floor, "-2.0#1+8.0#1i", Equal, Less);
    test("-2.0+1.0i", 4, Nearest, Floor, "-8.0#1-32.0#1i", Less, Less);
    test("2.0", 3, Nearest, Floor, "8.0#1", Equal, Equal);
    test("2.0", 4, Nearest, Floor, "16.0#1", Equal, Equal);
    test(
        "0.5-0.5i",
        3,
        Nearest,
        Floor,
        "-0.25#1-0.25#1i",
        Equal,
        Equal,
    );
    test("0.5-0.5i", 4, Nearest, Floor, "-0.25#1", Equal, Equal);
    test(
        "1.0e-30-1.0e-30i",
        3,
        Nearest,
        Floor,
        "-1.994e-90#7-1.994e-90#7i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        4,
        Nearest,
        Floor,
        "-3.969e-120#7",
        Greater,
        Equal,
    );
    test("-0.5", 3, Nearest, Floor, "-0.12#1", Equal, Equal);
    test("-0.5", 4, Nearest, Floor, "0.062#1-0.0i", Equal, Equal);
    test(
        "3.0+4.0i",
        3,
        Nearest,
        Floor,
        "-1.3e2#2+32.0#2i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        4,
        Nearest,
        Floor,
        "-5.1e2#2-3.8e2#2i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        Nearest,
        Floor,
        "-1.00#4+0.406#4i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        4,
        Nearest,
        Floor,
        "-0.938#4-0.562#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        Nearest,
        Floor,
        "0.750#4-0.141#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        4,
        Nearest,
        Floor,
        "-0.188#4+0.625#4i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        3,
        Nearest,
        Floor,
        "-16.0#1-16.0#1i",
        Equal,
        Equal,
    );
    test("2.0-2.0i", 4, Nearest, Floor, "-64.0#1", Equal, Equal);
    test("-1.5-1.5i", 3, Nearest, Floor, "6.0#2-8.0#2i", Less, Less);
    test("-1.5-1.5i", 4, Nearest, Floor, "-24.0#2", Less, Equal);
    test("2.5i", 3, Nearest, Floor, "-0.0-16.0#3i", Equal, Less);
    test("2.5i", 4, Nearest, Floor, "40.0#3-0.0i", Greater, Equal);
    test("-0.0-3.0i", 3, Nearest, Floor, "24.0#2i", Equal, Less);
    test(
        "-0.0-3.0i",
        4,
        Nearest,
        Floor,
        "96.0#2-0.0i",
        Greater,
        Equal,
    );
    test("Infinity+1.0i", 3, Nearest, Floor, "Infinity", Equal, Equal);
    test("Infinity+1.0i", 4, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-Infinity-1.0i",
        3,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        4,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        3,
        Nearest,
        Floor,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        4,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        4,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
}

#[test]
#[should_panic]
fn pow_u_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_u_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_u_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_u_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_u_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn pow_u_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn pow_u_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn pow_u_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn pow_u_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn pow_u_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_prec_assign(3, 10, 0);
}

#[test]
#[should_panic]
fn pow_u_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_round(3, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_u_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_round_ref(3, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_u_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_round_assign(3, Exact, Floor);
}

#[test]
#[should_panic]
fn pow_u_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_round(3, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_u_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_round_ref(3, Floor, Exact);
}

#[test]
#[should_panic]
fn pow_u_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.pow_u_round_assign(3, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_u_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.pow_u_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_u_prec_round_assign(n, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .pow_u_prec_round(n, prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the other functions for integer exponents
    let (z_alt, o_re_alt, o_im_alt) =
        x.pow_integer_prec_round_ref_ref(&Integer::from(n), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if let Ok(n) = i64::try_from(n) {
        let (z_alt, o_re_alt, o_im_alt) = x.pow_s_prec_round_ref(n, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the power of the conjugate is the conjugate of the power
    if !x.imaginary.is_nan()
        && !z.imaginary.is_nan()
        && n != 0
        && (z.imaginary != 0u32 || x.real == 0u32 || x.imaginary == 0u32)
    {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .pow_u_prec_round_ref(n, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if n < 30
        && x.real.is_finite()
        && x.imaginary.is_finite()
        && x.real
            .get_exponent()
            .is_none_or(|e| e.unsigned_abs() < 1000)
        && x.imaginary
            .get_exponent()
            .is_none_or(|e| e.unsigned_abs() < 1000)
    {
        // - agrees with an exact power, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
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
fn pow_u_prec_round_properties() {
    complex_float_pow_u_part_precs_and_rms_gen().test_properties(pow_u_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_u_prec_helper((x, n, prec_re, prec_im): (ComplexFloat, u64, u64, u64)) {
    let (z, o_re, o_im) = x.pow_u_prec_ref(n, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_u_prec_assign(n, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().pow_u_prec(n, prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.pow_u_prec_round_ref(n, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_u_prec_properties() {
    complex_float_pow_u_part_precs_gen().test_properties(pow_u_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn pow_u_round_helper((x, n, rm_re, rm_im): (ComplexFloat, u64, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.pow_u_round_ref(n, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.pow_u_round_assign(n, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().pow_u_round(n, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.pow_u_prec_round_ref(n, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn pow_u_round_properties() {
    complex_float_pow_u_rms_gen().test_properties(pow_u_round_helper);
}

#[test]
fn test_pow_u() {
    let test = |s, n: u64, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.pow_assign(n);
        for z in [x.clone().pow(n), (&x).pow(n), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", 0, "1.000000000#27");
    test(
        "0.33333333-2.7182818i",
        2,
        "-7.277944863#27-1.812187850#27i",
    );
    test(
        "0.33333333-2.7182818i",
        3,
        "-7.352018833#27+19.17944241#27i",
    );
    test("NaN", 0, "1.0#1");
    test("NaN", 2, "NaN+NaN*i");
    test("NaN", 3, "NaN+NaN*i");
    test("NaN-0.0i", 0, "1.0#1");
    test("NaN-0.0i", 2, "NaN+NaN*i");
    test("NaN-0.0i", 3, "NaN+NaN*i");
    test("NaN+NaN*i", 0, "1.0#1");
    test("NaN+NaN*i", 2, "NaN+NaN*i");
    test("NaN+NaN*i", 3, "NaN+NaN*i");
    test("1.0+NaN*i", 0, "1.0#1");
    test("1.0+NaN*i", 2, "NaN+NaN*i");
    test("1.0+NaN*i", 3, "NaN+NaN*i");
    test("NaN+1.0i", 0, "1.0#1");
    test("NaN+1.0i", 2, "NaN+NaN*i");
    test("NaN+1.0i", 3, "NaN+NaN*i");
    test("1.0+Infinity*i", 0, "1.0#1");
    test("1.0+Infinity*i", 2, "-Infinity");
    test("1.0+Infinity*i", 3, "-0.0-Infinity*i");
    test("NaN-Infinity*i", 0, "1.0#1");
    test("NaN-Infinity*i", 2, "Infinity+NaN*i");
    test("NaN-Infinity*i", 3, "Infinity+NaN*i");
    test("Infinity", 0, "1.0#1");
    test("Infinity", 2, "Infinity");
    test("Infinity", 3, "Infinity");
    test("Infinity-0.0i", 0, "1.0#1");
    test("Infinity-0.0i", 2, "Infinity-0.0i");
    test("Infinity-0.0i", 3, "Infinity-0.0i");
    test("Infinity-2.0i", 0, "1.0#1");
    test("Infinity-2.0i", 2, "Infinity-0.0i");
    test("Infinity-2.0i", 3, "Infinity-0.0i");
    test("Infinity+Infinity*i", 0, "1.0#1");
    test("Infinity+Infinity*i", 2, "Infinity*i");
    test("Infinity+Infinity*i", 3, "-Infinity+Infinity*i");
    test("Infinity+NaN*i", 0, "1.0#1");
    test("Infinity+NaN*i", 2, "Infinity+NaN*i");
    test("Infinity+NaN*i", 3, "Infinity+NaN*i");
    test("-Infinity", 0, "1.0#1");
    test("-Infinity", 2, "Infinity-0.0i");
    test("-Infinity", 3, "-Infinity");
    test("-Infinity-0.0i", 0, "1.0#1");
    test("-Infinity-0.0i", 2, "Infinity");
    test("-Infinity-0.0i", 3, "-Infinity-0.0i");
    test("-Infinity+1.0i", 0, "1.0#1");
    test("-Infinity+1.0i", 2, "Infinity-0.0i");
    test("-Infinity+1.0i", 3, "-Infinity");
    test("-Infinity-Infinity*i", 0, "1.0#1");
    test("-Infinity-Infinity*i", 2, "Infinity*i");
    test("-Infinity-Infinity*i", 3, "Infinity-Infinity*i");
    test("0.0", 0, "1.0#1");
    test("0.0", 2, "0.0");
    test("0.0", 3, "0.0");
    test("-0.0", 0, "1.0#1");
    test("-0.0", 2, "-0.0i");
    test("-0.0", 3, "-0.0");
    test("-0.0i", 0, "1.0#1");
    test("-0.0i", 2, "-0.0i");
    test("-0.0i", 3, "-0.0i");
    test("-0.0-0.0i", 0, "1.0#1");
    test("-0.0-0.0i", 2, "0.0");
    test("-0.0-0.0i", 3, "-0.0-0.0i");
    test("1.0", 0, "1.0#1");
    test("1.0", 2, "1.0#1");
    test("1.0", 3, "1.0#1");
    test("1.0-0.0i", 0, "1.0#1");
    test("1.0-0.0i", 2, "1.0#1-0.0i");
    test("1.0-0.0i", 3, "1.0#1-0.0i");
    test("-1.0", 0, "1.0#1");
    test("-1.0", 2, "1.0#1-0.0i");
    test("-1.0", 3, "-1.0#1");
    test("-1.0-0.0i", 0, "1.0#1");
    test("-1.0-0.0i", 2, "1.0#1");
    test("-1.0-0.0i", 3, "-1.0#1-0.0i");
    test("1.0i", 0, "1.0#1");
    test("1.0i", 2, "-1.0#1");
    test("1.0i", 3, "-0.0-1.0#1i");
    test("-1.0i", 0, "1.0#1");
    test("-1.0i", 2, "-1.0#1-0.0i");
    test("-1.0i", 3, "-0.0+1.0#1i");
    test("-1.0+1.0i", 0, "1.0#1");
    test("-1.0+1.0i", 2, "-2.0#1i");
    test("-1.0+1.0i", 3, "2.0#1+2.0#1i");
    test("-1.0-1.0i", 0, "1.0#1");
    test("-1.0-1.0i", 2, "2.0#1i");
    test("-1.0-1.0i", 3, "2.0#1-2.0#1i");
    test("-2.0", 0, "1.0#1");
    test("-2.0", 2, "4.0#1-0.0i");
    test("-2.0", 3, "-8.0#1");
    test("-2.0-0.0i", 0, "1.0#1");
    test("-2.0-0.0i", 2, "4.0#1");
    test("-2.0-0.0i", 3, "-8.0#1-0.0i");
    test("-3.0-0.0i", 0, "1.0#2");
    test("-3.0-0.0i", 2, "8.0#2");
    test("-3.0-0.0i", 3, "-24.0#2-0.0i");
    test("-2.0+1.0i", 0, "1.0#1");
    test("-2.0+1.0i", 2, "4.0#1-4.0#1i");
    test("-2.0+1.0i", 3, "-2.0#1+8.0#1i");
    test("2.0", 0, "1.0#1");
    test("2.0", 2, "4.0#1");
    test("2.0", 3, "8.0#1");
    test("0.5-0.5i", 0, "1.0#1");
    test("0.5-0.5i", 2, "-0.50#1i");
    test("0.5-0.5i", 3, "-0.25#1-0.25#1i");
    test("-0.5", 0, "1.0#1");
    test("-0.5", 2, "0.25#1-0.0i");
    test("-0.5", 3, "-0.12#1");
    test("3.0+4.0i", 0, "1.0#2");
    test("3.0+4.0i", 2, "-8.0#2+24.0#2i");
    test("3.0+4.0i", 3, "-1.3e2#2+48.0#2i");
    test("0.6+0.8i", 0, "1.00#4");
    test("0.6+0.8i", 2, "-0.281#4+1.00#4i");
    test("0.6+0.8i", 3, "-1.00#4+0.406#4i");
    test("-0.4+0.8i", 0, "1.00#4");
    test("-0.4+0.8i", 2, "-0.500#4-0.688#4i");
    test("-0.4+0.8i", 3, "0.750#4-0.141#4i");
}

#[allow(clippy::needless_pass_by_value)]
fn pow_u_helper((x, n): (ComplexFloat, u64)) {
    let z = (&x).pow(n);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.pow_assign(n);
    for z_alt in [x.clone().pow(n), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.pow_u_round_ref(n, Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn pow_u_properties() {
    complex_float_pow_u_pair_gen().test_properties(pow_u_helper);
}

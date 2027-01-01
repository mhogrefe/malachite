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
use malachite_base::num::exponential::traits::{TreeT, TreeTAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_pow_integer_pair_gen, complex_float_pow_integer_part_precs_gen,
    complex_float_tree_t_part_precs_and_rms_gen, complex_float_tree_t_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_nz::integer::Integer;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_tree_t_prec_round() {
    let test = |s,
                k: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.tree_t_prec_round_assign(k, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .tree_t_prec_round(k, prec_re, prec_im, rm_re, rm_im),
            x.tree_t_prec_round_ref(k, prec_re, prec_im, rm_re, rm_im),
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
        1,
        Floor,
        Ceiling,
        "0.50#1-4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        1,
        Down,
        Up,
        "0.50#1-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        1,
        Up,
        Down,
        "1.0#1-4.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-6.2724608998986204836840232903761#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-6.2724608998986204836840232903824#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        100,
        Down,
        Up,
        "0.50#1-6.2724608998986204836840232903824#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        100,
        Up,
        Down,
        "1.0#1-6.2724608998986204836840232903761#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-6.2724608998986204836840232903824#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        1,
        Floor,
        Ceiling,
        "0.83754229395741512762269836951579#100-4.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        1,
        Ceiling,
        Floor,
        "0.83754229395741512762269836951658#100-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        1,
        Down,
        Up,
        "0.83754229395741512762269836951579#100-8.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        1,
        Up,
        Down,
        "0.83754229395741512762269836951658#100-4.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        1,
        Nearest,
        Nearest,
        "0.83754229395741512762269836951658#100-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        53,
        Floor,
        Ceiling,
        "0.83754158#20-6.2724608998986202#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        53,
        Ceiling,
        Floor,
        "0.83754253#20-6.2724608998986211#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        53,
        Down,
        Up,
        "0.83754158#20-6.2724608998986211#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        53,
        Up,
        Down,
        "0.83754253#20-6.2724608998986202#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        53,
        Nearest,
        Nearest,
        "0.83754253#20-6.2724608998986202#53i",
        Greater,
        Greater,
    );
    test("NaN", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
        "1.0+Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+1.56#5i",
        Equal,
        Less,
    );
    test(
        "1.0+Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-4.75#5i",
        Equal,
        Less,
    );
    test(
        "1.0+Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+7.75#5i",
        Equal,
        Less,
    );
    test(
        "1.0+Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-11.0#5i",
        Equal,
        Less,
    );
    test(
        "1.0+Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+20.0#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+9.00#5i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-9.50#5i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+21.0#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-9.50#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-16.0#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+15.5#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-9.50#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-16.0#5i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+15.5#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+2.25#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-4.00#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+8.50#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-10.5#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+21.0#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity+NaN*i",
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
        "-Infinity",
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
        "-Infinity-6.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+6.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-13.0#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+18.0#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        0,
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
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-6.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+6.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-13.0#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+18.0#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        0,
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
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-6.50#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+6.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-13.0#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+18.0#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.812#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-7.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+5.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-13.5#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+18.0#5i",
        Equal,
        Less,
    );
    test("0.0", 0, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0.0",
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
        "0.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+6.25#5i",
        Equal,
        Less,
    );
    test(
        "0.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-6.50#5i",
        Equal,
        Less,
    );
    test(
        "0.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+18.0#5i",
        Equal,
        Less,
    );
    test("-0.0", 0, 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test(
        "-0.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "-0.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "-0.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-9.50#5i",
        Equal,
        Less,
    );
    test(
        "-0.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+15.5#5i",
        Equal,
        Less,
    );
    test("-0.0i", 0, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-6.50#5i",
        Equal,
        Less,
    );
    test("-0.0i", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-13.0#5i",
        Equal,
        Less,
    );
    test(
        "-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+12.5#5i",
        Equal,
        Less,
    );
    test(
        "-0.0-0.0i",
        0,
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
        1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "-0.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "-0.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-9.50#5i",
        Equal,
        Less,
    );
    test(
        "-0.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+15.5#5i",
        Equal,
        Less,
    );
    test(
        "1.0",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.31836#10+1.31#5i",
        Greater,
        Less,
    );
    test(
        "1.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.31836#10-1.38#5i",
        Greater,
        Less,
    );
    test(
        "1.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "2.0625#10+7.50#5i",
        Greater,
        Less,
    );
    test(
        "1.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.0625#10-7.75#5i",
        Greater,
        Less,
    );
    test(
        "1.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.0195#10+20.0#5i",
        Less,
        Less,
    );
    test(
        "1.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.31836#10-1.38#5i",
        Greater,
        Less,
    );
    test(
        "1.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "2.0625#10-7.75#5i",
        Greater,
        Less,
    );
    test(
        "1.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.31836#10+1.31#5i",
        Greater,
        Less,
    );
    test(
        "1.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.6523#10-14.0#5i",
        Less,
        Less,
    );
    test(
        "1.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.6523#10+13.5#5i",
        Less,
        Less,
    );
    test("-1.0", 0, 10, 5, Nearest, Floor, "-0.56738#10", Less, Equal);
    test(
        "-1.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.5332#10-4.50#5i",
        Less,
        Less,
    );
    test(
        "-1.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.5332#10+4.25#5i",
        Less,
        Less,
    );
    test(
        "-1.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.4023#10-11.0#5i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.8555#10+17.0#5i",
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
        "-0.56738#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.5332#10-4.50#5i",
        Less,
        Less,
    );
    test(
        "-1.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.5332#10+4.25#5i",
        Less,
        Less,
    );
    test(
        "-1.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.4023#10-11.0#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.8555#10+17.0#5i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.37451#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0898#10-2.88#5i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.8340#10+5.75#5i",
        Less,
        Less,
    );
    test(
        "1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.2461#10-9.50#5i",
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
        "2.9414#10+18.0#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.37451#10-0.594#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.8340#10-6.00#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.0898#10+2.75#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.5352#10-12.5#5i",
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
        "2.7578#10+15.5#5i",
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
        "-0.65723#10+0.312#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.98730#10-3.75#5i",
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
        "1.3438#10+5.00#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.9766#10-10.5#5i",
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
        "2.5508#10+17.0#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.65723#10-0.328#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.3438#10-5.25#5i",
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
        "0.98730#10+3.62#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.1211#10-12.0#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.4570#10+16.0#5i",
        Less,
        Less,
    );
    test(
        "-2.0",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.85254#10",
        Greater,
        Equal,
    );
    test(
        "-2.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.83398#10-4.75#5i",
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
        "0.83398#10+4.50#5i",
        Less,
        Less,
    );
    test(
        "-2.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.7031#10-11.0#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.1562#10+17.0#5i",
        Less,
        Less,
    );
    test(
        "-2.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.85254#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.83398#10-4.75#5i",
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
        "0.83398#10+4.50#5i",
        Less,
        Less,
    );
    test(
        "-2.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.7031#10-11.0#5i",
        Greater,
        Less,
    );
    test(
        "-2.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.1562#10+17.0#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-1.0508#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-3.0-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.43604#10-4.75#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.43604#10+4.50#5i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.2949#10-11.0#5i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.7500#10+17.0#5i",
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
        "-0.89062#10+0.219#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.61719#10-4.25#5i",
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
        "0.82031#10+5.00#5i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.5469#10-10.5#5i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.0703#10+17.0#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.17285#10+1.62#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.17285#10-1.69#5i",
        Less,
        Less,
    );
    test(
        "2.0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.3613#10+7.50#5i",
        Greater,
        Less,
    );
    test(
        "2.0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.3613#10-7.75#5i",
        Greater,
        Less,
    );
    test(
        "2.0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.3242#10+20.0#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.038086#10-0.750#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "2.3086#10-6.75#5i",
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
        "1.0977#10+1.75#5i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.9453#10-13.5#5i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.0586#10+14.5#5i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.35156#10",
        Greater,
        Equal,
    );
    test(
        "-0.5",
        1,
        10,
        5,
        Nearest,
        Floor,
        "2.2578#10-4.25#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "2.2578#10+4.00#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.1055#10-11.0#5i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.5508#10+17.0#5i",
        Less,
        Less,
    );
    test(
        "3.0+4.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-1.0742#10+1.31#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.58887#10-2.75#5i",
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
        "0.32031#10+6.75#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.55762#10-9.00#5i",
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
        "1.3594#10+19.0#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.16772#10+0.844#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.79590#10-2.25#5i",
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
        "1.9102#10+6.50#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.1484#10-9.00#5i",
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
        "2.9492#10+19.0#5i",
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
        "-0.43945#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.3418#10-3.25#5i",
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
        "1.8535#10+5.25#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.3906#10-10.0#5i",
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
        "3.0117#10+18.0#5i",
        Less,
        Less,
    );
    test(
        "0.25",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.35742#10",
        Greater,
        Equal,
    );
    test(
        "0.25",
        1,
        10,
        5,
        Nearest,
        Floor,
        "2.1523#10-0.0i",
        Less,
        Equal,
    );
    test(
        "0.25",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "3.4883#10+7.25#5i",
        Less,
        Less,
    );
    test(
        "0.25",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.4883#10-7.50#5i",
        Less,
        Less,
    );
    test(
        "0.25",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "4.4141#10+20.0#5i",
        Less,
        Less,
    );
    test(
        "0.25-0.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.35742#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "0.25-0.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "3.4883#10-7.50#5i",
        Less,
        Less,
    );
    test(
        "0.25-0.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "2.1523#10",
        Less,
        Equal,
    );
    test(
        "0.25-0.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "4.0547#10-14.0#5i",
        Less,
        Less,
    );
    test(
        "0.25-0.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "4.0547#10+13.5#5i",
        Less,
        Less,
    );
    test(
        "0.375+0.0625i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.61523#10+0.328#5i",
        Greater,
        Less,
    );
    test(
        "0.375+0.0625i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.3418#10-0.562#5i",
        Less,
        Less,
    );
    test(
        "0.375+0.0625i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "3.0352#10+7.25#5i",
        Greater,
        Less,
    );
    test(
        "0.375+0.0625i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.0742#10-7.75#5i",
        Less,
        Less,
    );
    test(
        "0.375+0.0625i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "3.9844#10+20.0#5i",
        Less,
        Less,
    );
    test(
        "-0.25+0.125i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.21045#10+0.0820#5i",
        Less,
        Less,
    );
    test(
        "-0.25+0.125i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "2.7891#10-3.62#5i",
        Greater,
        Less,
    );
    test(
        "-0.25+0.125i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "2.9766#10+4.50#5i",
        Greater,
        Less,
    );
    test(
        "-0.25+0.125i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "3.6562#10-10.5#5i",
        Less,
        Less,
    );
    test(
        "-0.25+0.125i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "4.1641#10+17.0#5i",
        Less,
        Less,
    );
    test(
        "20.0-3.0i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-1.9414#10-2.25#5i",
        Greater,
        Less,
    );
    test(
        "20.0-3.0i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.94238#10-8.00#5i",
        Less,
        Less,
    );
    test(
        "20.0-3.0i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.8926#10+2.38#5i",
        Less,
        Less,
    );
    test(
        "20.0-3.0i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.36621#10-14.5#5i",
        Greater,
        Less,
    );
    test(
        "20.0-3.0i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.34570#10+14.0#5i",
        Less,
        Less,
    );
    test(
        "-1000.0+0.5i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-5.2500#10+0.000412#5i",
        Less,
        Less,
    );
    test(
        "-1000.0+0.5i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-4.9141#10-5.50#5i",
        Greater,
        Less,
    );
    test(
        "-1000.0+0.5i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-4.9141#10+5.25#5i",
        Greater,
        Less,
    );
    test(
        "-1000.0+0.5i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-4.4062#10-11.5#5i",
        Greater,
        Less,
    );
    test(
        "-1000.0+0.5i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-4.0234#10+17.0#5i",
        Less,
        Less,
    );
    test("0.0", 0, 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("-0.0", 0, 20, 20, Exact, Exact, "-0.0", Equal, Equal);
    test("NaN", 0, 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        0,
        20,
        20,
        Exact,
        Exact,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_tree_t_prec() {
    let test = |s,
                k: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.tree_t_prec_assign(k, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.clone().tree_t_prec(k, prec_re, prec_im),
            x.tree_t_prec_ref(k, prec_re, prec_im),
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
        1,
        "1.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        100,
        "1.0#1-6.2724608998986204836840232903824#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        1,
        "0.83754229395741512762269836951658#100-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        53,
        "0.83754253#20-6.2724608998986202#53i",
        Greater,
        Greater,
    );
    test("NaN", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", -1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", -1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", -1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", -1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", -1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 0, 10, 5, "-Infinity+1.56#5i", Equal, Less);
    test(
        "1.0+Infinity*i",
        -1,
        10,
        5,
        "-Infinity+7.75#5i",
        Equal,
        Less,
    );
    test("NaN-Infinity*i", 0, 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", -1, 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("Infinity", 0, 10, 5, "-Infinity+3.12#5i", Equal, Less);
    test("Infinity", -1, 10, 5, "-Infinity+9.50#5i", Equal, Greater);
    test(
        "Infinity-0.0i",
        0,
        10,
        5,
        "-Infinity-3.12#5i",
        Equal,
        Greater,
    );
    test("Infinity-0.0i", -1, 10, 5, "-Infinity+3.12#5i", Equal, Less);
    test(
        "Infinity-2.0i",
        0,
        10,
        5,
        "-Infinity-3.12#5i",
        Equal,
        Greater,
    );
    test("Infinity-2.0i", -1, 10, 5, "-Infinity+3.12#5i", Equal, Less);
    test(
        "Infinity+Infinity*i",
        0,
        10,
        5,
        "-Infinity+2.38#5i",
        Equal,
        Greater,
    );
    test(
        "Infinity+Infinity*i",
        -1,
        10,
        5,
        "-Infinity+8.50#5i",
        Equal,
        Less,
    );
    test("Infinity+NaN*i", 0, 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", -1, 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 0, 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", -1, 10, 5, "-Infinity+6.25#5i", Equal, Less);
    test("-Infinity-0.0i", 0, 10, 5, "-Infinity-0.0i", Equal, Equal);
    test(
        "-Infinity-0.0i",
        -1,
        10,
        5,
        "-Infinity+6.25#5i",
        Equal,
        Less,
    );
    test("-Infinity+1.0i", 0, 10, 5, "-Infinity", Equal, Equal);
    test(
        "-Infinity+1.0i",
        -1,
        10,
        5,
        "-Infinity+6.25#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        0,
        10,
        5,
        "-Infinity-0.781#5i",
        Equal,
        Greater,
    );
    test(
        "-Infinity-Infinity*i",
        -1,
        10,
        5,
        "-Infinity+5.50#5i",
        Equal,
        Greater,
    );
    test("0.0", 0, 10, 5, "0.0", Equal, Equal);
    test("0.0", -1, 10, 5, "Infinity+6.25#5i", Equal, Less);
    test("-0.0", 0, 10, 5, "-0.0", Equal, Equal);
    test("-0.0", -1, 10, 5, "Infinity+3.12#5i", Equal, Less);
    test("-0.0i", 0, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0i", -1, 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 0, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", -1, 10, 5, "Infinity+3.12#5i", Equal, Less);
    test("1.0", 0, 10, 5, "0.31836#10+1.31#5i", Greater, Less);
    test("1.0", -1, 10, 5, "2.0625#10+7.50#5i", Greater, Less);
    test("1.0-0.0i", 0, 10, 5, "0.31836#10-1.31#5i", Greater, Greater);
    test("1.0-0.0i", -1, 10, 5, "0.31836#10+1.31#5i", Greater, Less);
    test("-1.0", 0, 10, 5, "-0.56738#10", Less, Equal);
    test("-1.0", -1, 10, 5, "1.5332#10+4.50#5i", Less, Greater);
    test("-1.0-0.0i", 0, 10, 5, "-0.56738#10-0.0i", Less, Equal);
    test("-1.0-0.0i", -1, 10, 5, "1.5332#10+4.50#5i", Less, Greater);
    test("1.0i", 0, 10, 5, "-0.37451#10+0.562#5i", Greater, Less);
    test("1.0i", -1, 10, 5, "1.8340#10+6.00#5i", Less, Greater);
    test("-1.0i", 0, 10, 5, "-0.37451#10-0.562#5i", Greater, Greater);
    test("-1.0i", -1, 10, 5, "1.0898#10+2.75#5i", Greater, Less);
    test("-1.0+1.0i", 0, 10, 5, "-0.65723#10+0.328#5i", Less, Greater);
    test(
        "-1.0+1.0i",
        -1,
        10,
        5,
        "1.3438#10+5.25#5i",
        Greater,
        Greater,
    );
    test("-1.0-1.0i", 0, 10, 5, "-0.65723#10-0.328#5i", Less, Less);
    test("-1.0-1.0i", -1, 10, 5, "0.98730#10+3.62#5i", Greater, Less);
    test("-2.0", 0, 10, 5, "-0.85254#10", Greater, Equal);
    test("-2.0", -1, 10, 5, "0.83398#10+4.50#5i", Less, Less);
    test("-2.0-0.0i", 0, 10, 5, "-0.85254#10-0.0i", Greater, Equal);
    test("-2.0-0.0i", -1, 10, 5, "0.83398#10+4.50#5i", Less, Less);
    test("-3.0-0.0i", 0, 10, 5, "-1.0508#10-0.0i", Less, Equal);
    test("-3.0-0.0i", -1, 10, 5, "0.43604#10+4.50#5i", Greater, Less);
    test("-2.0+1.0i", 0, 10, 5, "-0.89062#10+0.219#5i", Greater, Less);
    test("-2.0+1.0i", -1, 10, 5, "0.82031#10+5.00#5i", Less, Less);
    test("2.0", 0, 10, 5, "-0.17285#10+1.69#5i", Less, Greater);
    test("2.0", -1, 10, 5, "1.3613#10+7.75#5i", Greater, Greater);
    test(
        "0.5-0.5i",
        0,
        10,
        5,
        "0.038086#10-0.719#5i",
        Greater,
        Greater,
    );
    test("0.5-0.5i", -1, 10, 5, "1.0977#10+1.81#5i", Greater, Greater);
    test("-0.5", 0, 10, 5, "-0.35156#10", Greater, Equal);
    test("-0.5", -1, 10, 5, "2.2578#10+4.25#5i", Less, Greater);
    test("3.0+4.0i", 0, 10, 5, "-1.0742#10+1.31#5i", Greater, Less);
    test(
        "3.0+4.0i",
        -1,
        10,
        5,
        "0.32031#10+7.00#5i",
        Greater,
        Greater,
    );
    test("0.6+0.8i", 0, 10, 5, "-0.16772#10+0.844#5i", Less, Less);
    test("0.6+0.8i", -1, 10, 5, "1.9102#10+6.75#5i", Less, Greater);
    test(
        "-0.4+0.8i",
        0,
        10,
        5,
        "-0.43945#10+0.391#5i",
        Greater,
        Greater,
    );
    test("-0.4+0.8i", -1, 10, 5, "1.8535#10+5.50#5i", Less, Greater);
    test("0.25", 0, 10, 5, "0.35742#10", Greater, Equal);
    test("0.25", -1, 10, 5, "3.4883#10+7.50#5i", Less, Greater);
    test("0.25-0.0i", 0, 10, 5, "0.35742#10-0.0i", Greater, Equal);
    test("0.25-0.0i", -1, 10, 5, "2.1523#10", Less, Equal);
    test(
        "0.375+0.0625i",
        0,
        10,
        5,
        "0.61523#10+0.344#5i",
        Greater,
        Greater,
    );
    test(
        "0.375+0.0625i",
        -1,
        10,
        5,
        "3.0352#10+7.25#5i",
        Greater,
        Less,
    );
    test(
        "-0.25+0.125i",
        0,
        10,
        5,
        "-0.21045#10+0.0820#5i",
        Less,
        Less,
    );
    test(
        "-0.25+0.125i",
        -1,
        10,
        5,
        "2.9766#10+4.50#5i",
        Greater,
        Less,
    );
    test(
        "20.0-3.0i",
        0,
        10,
        5,
        "-1.9414#10-2.12#5i",
        Greater,
        Greater,
    );
    test("20.0-3.0i", -1, 10, 5, "-1.8926#10+2.38#5i", Less, Less);
    test(
        "-1000.0+0.5i",
        0,
        10,
        5,
        "-5.2500#10+0.000427#5i",
        Less,
        Greater,
    );
    test(
        "-1000.0+0.5i",
        -1,
        10,
        5,
        "-4.9141#10+5.50#5i",
        Greater,
        Greater,
    );
}

#[test]
fn test_tree_t_round() {
    let test = |s, k: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.tree_t_round_assign(k, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().tree_t_round(k, rm_re, rm_im),
            x.tree_t_round_ref(k, rm_re, rm_im),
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
        Floor,
        Ceiling,
        "0.8375422880#27-6.272460878#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        Ceiling,
        Floor,
        "0.8375422955#27-6.272460938#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        Down,
        Up,
        "0.8375422880#27-6.272460938#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        Up,
        Down,
        "0.8375422955#27-6.272460878#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        Nearest,
        Nearest,
        "0.8375422955#27-6.272460878#27i",
        Greater,
        Greater,
    );
    test("NaN", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 0, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 1, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        0,
        Nearest,
        Floor,
        "-Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "1.0+Infinity*i",
        1,
        Nearest,
        Floor,
        "-Infinity-8.0#1i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        0,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        1,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        0,
        Nearest,
        Floor,
        "-Infinity+2.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity",
        1,
        Nearest,
        Floor,
        "-Infinity-4.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        0,
        Nearest,
        Floor,
        "-Infinity-4.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        1,
        Nearest,
        Floor,
        "-Infinity-16.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        0,
        Nearest,
        Floor,
        "-Infinity-4.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity-2.0i",
        1,
        Nearest,
        Floor,
        "-Infinity-16.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        0,
        Nearest,
        Floor,
        "-Infinity+2.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        1,
        Nearest,
        Floor,
        "-Infinity-4.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        0,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        1,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 0, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        1,
        Nearest,
        Floor,
        "-Infinity-8.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        0,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        1,
        Nearest,
        Floor,
        "-Infinity-8.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        0,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        1,
        Nearest,
        Floor,
        "-Infinity-8.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        0,
        Nearest,
        Floor,
        "-Infinity-1.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        1,
        Nearest,
        Floor,
        "-Infinity-8.0#1i",
        Equal,
        Less,
    );
    test("0.0", 0, Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", 1, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 0, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0", 1, Nearest, Floor, "Infinity-4.0#1i", Equal, Less);
    test("-0.0i", 0, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0i", 1, Nearest, Floor, "Infinity-8.0#1i", Equal, Less);
    test("-0.0-0.0i", 0, Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        1,
        Nearest,
        Floor,
        "Infinity-4.0#1i",
        Equal,
        Less,
    );
    test("1.0", 0, Nearest, Floor, "0.25#1+1.0#1i", Less, Less);
    test("1.0", 1, Nearest, Floor, "0.25#1-2.0#1i", Less, Less);
    test("1.0-0.0i", 0, Nearest, Floor, "0.25#1-2.0#1i", Less, Less);
    test("1.0-0.0i", 1, Nearest, Floor, "2.0#1-8.0#1i", Less, Less);
    test("-1.0", 0, Nearest, Floor, "-0.50#1", Greater, Equal);
    test("-1.0", 1, Nearest, Floor, "2.0#1-8.0#1i", Greater, Less);
    test(
        "-1.0-0.0i",
        0,
        Nearest,
        Floor,
        "-0.50#1-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0-0.0i",
        1,
        Nearest,
        Floor,
        "2.0#1-8.0#1i",
        Greater,
        Less,
    );
    test("1.0i", 0, Nearest, Floor, "-0.25#1+0.50#1i", Greater, Less);
    test("1.0i", 1, Nearest, Floor, "1.0#1-4.0#1i", Less, Less);
    test("-1.0i", 0, Nearest, Floor, "-0.25#1-1.0#1i", Greater, Less);
    test("-1.0i", 1, Nearest, Floor, "2.0#1-8.0#1i", Greater, Less);
    test(
        "-1.0+1.0i",
        0,
        Nearest,
        Floor,
        "-0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        1,
        Nearest,
        Floor,
        "1.0#1-4.0#1i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        0,
        Nearest,
        Floor,
        "-0.50#1-0.50#1i",
        Greater,
        Less,
    );
    test("-1.0-1.0i", 1, Nearest, Floor, "1.0#1-8.0#1i", Less, Less);
    test("-2.0", 0, Nearest, Floor, "-1.0#1", Less, Equal);
    test("-2.0", 1, Nearest, Floor, "1.0#1-8.0#1i", Greater, Less);
    test("-2.0-0.0i", 0, Nearest, Floor, "-1.0#1-0.0i", Less, Equal);
    test(
        "-2.0-0.0i",
        1,
        Nearest,
        Floor,
        "1.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        0,
        Nearest,
        Floor,
        "-1.0#2-0.0i",
        Greater,
        Equal,
    );
    test("-3.0-0.0i", 1, Nearest, Floor, "0.38#2-6.0#2i", Less, Less);
    test("-2.0+1.0i", 0, Nearest, Floor, "-1.0#1+0.12#1i", Less, Less);
    test("-2.0+1.0i", 1, Nearest, Floor, "0.50#1-8.0#1i", Less, Less);
    test("2.0", 0, Nearest, Floor, "-0.12#1+1.0#1i", Greater, Less);
    test("2.0", 1, Nearest, Floor, "-0.12#1-2.0#1i", Greater, Less);
    test("0.5-0.5i", 0, Nearest, Floor, "0.031#1-1.0#1i", Less, Less);
    test("0.5-0.5i", 1, Nearest, Floor, "2.0#1-8.0#1i", Less, Less);
    test("-0.5", 0, Nearest, Floor, "-0.25#1", Greater, Equal);
    test("-0.5", 1, Nearest, Floor, "2.0#1-8.0#1i", Less, Less);
    test(
        "3.0+4.0i",
        0,
        Nearest,
        Floor,
        "-1.0#2+1.0#2i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        1,
        Nearest,
        Floor,
        "-0.50#2-3.0#2i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        0,
        Nearest,
        Floor,
        "-0.172#4+0.812#4i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        1,
        Nearest,
        Floor,
        "0.812#4-2.25#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        0,
        Nearest,
        Floor,
        "-0.438#4+0.375#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        1,
        Nearest,
        Floor,
        "1.38#4-3.25#4i",
        Greater,
        Less,
    );
    test("0.25", 0, Nearest, Floor, "0.25#1", Less, Equal);
    test("0.25", 1, Nearest, Floor, "2.0#1-0.0i", Less, Equal);
    test("0.25-0.0i", 0, Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test(
        "0.25-0.0i",
        1,
        Nearest,
        Floor,
        "4.0#1-8.0#1i",
        Greater,
        Less,
    );
    test(
        "0.375+0.0625i",
        0,
        Nearest,
        Floor,
        "0.50#2+0.25#2i",
        Less,
        Less,
    );
    test(
        "0.375+0.0625i",
        1,
        Nearest,
        Floor,
        "1.5#2-0.75#2i",
        Greater,
        Less,
    );
    test(
        "-0.25+0.125i",
        0,
        Nearest,
        Floor,
        "-0.25#1+0.062#1i",
        Less,
        Less,
    );
    test(
        "-0.25+0.125i",
        1,
        Nearest,
        Floor,
        "2.0#1-4.0#1i",
        Less,
        Less,
    );
    test("20.0-3.0i", 0, Nearest, Floor, "-2.0#3-2.5#3i", Less, Less);
    test("20.0-3.0i", 1, Nearest, Floor, "-1.0#3-8.0#3i", Less, Less);
    test(
        "-1000.0+0.5i",
        0,
        Nearest,
        Floor,
        "-5.250#7+0.0004196#7i",
        Less,
        Less,
    );
    test(
        "-1000.0+0.5i",
        1,
        Nearest,
        Floor,
        "-4.938#7-5.500#7i",
        Less,
        Less,
    );
}

// Branches near and beyond the limits of an `i64`. The working precision must grow with the branch.
#[test]
fn tree_t_large_branch() {
    let test = |s,
                k,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let k = Integer::from_str(k).unwrap();
        let (z, o_re, o_im) = x.tree_t_prec_round_ref(&k, prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).tree_t_prec_round({k}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, \
            {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&x),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "44.498657#20-5.7952155664616989e19#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "44.498657#20+5.7952155664616980e19#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "69.907959#20-6.2831853071795876e30#53i",
        Less,
        Less,
    );
    test(
        "2.0",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "44.812988#20-5.7952155664616989e19#53i",
        Less,
        Less,
    );
    test(
        "2.0",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "44.812988#20+5.7952155664616980e19#53i",
        Less,
        Less,
    );
    test(
        "2.0",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "70.222290#20-6.2831853071795876e30#53i",
        Greater,
        Less,
    );
    test(
        "0.2",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "47.100098#20-5.7952155664616989e19#53i",
        Greater,
        Less,
    );
    test(
        "0.2",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "47.100098#20+5.7952155664616980e19#53i",
        Greater,
        Less,
    );
    test(
        "0.2",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "72.509399#20-6.2831853071795876e30#53i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        "9223372036854775807",
        20,
        53,
        Nearest,
        Floor,
        "45.159546#20-5.7952155664616989e19#53i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        "-9223372036854775809",
        20,
        53,
        Nearest,
        Floor,
        "45.159546#20+5.7952155664616980e19#53i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        "1000000000000000000000000000000",
        20,
        53,
        Nearest,
        Floor,
        "70.568848#20-6.2831853071795876e30#53i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn tree_t_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round(&Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_ref(&Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_assign(&Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round(&Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_ref(&Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_assign(&Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round(&Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_ref(&Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_assign(&Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn tree_t_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round(&Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tree_t_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_ref(&Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tree_t_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_round_assign(&Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn tree_t_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec(&Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn tree_t_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_ref(&Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn tree_t_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_assign(&Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn tree_t_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec(&Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn tree_t_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_ref(&Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn tree_t_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_prec_assign(&Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn tree_t_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_round(&Integer::from(3), Exact, Floor);
}

#[test]
#[should_panic]
fn tree_t_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_round_ref(&Integer::from(3), Exact, Floor);
}

#[test]
#[should_panic]
fn tree_t_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_round_assign(&Integer::from(3), Exact, Floor);
}

#[test]
#[should_panic]
fn tree_t_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_round(&Integer::from(3), Floor, Exact);
}

#[test]
#[should_panic]
fn tree_t_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_round_ref(&Integer::from(3), Floor, Exact);
}

#[test]
#[should_panic]
fn tree_t_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.tree_t_round_assign(&Integer::from(3), Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn tree_t_prec_round_helper(
    (x, k, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.tree_t_prec_round_ref(&k, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.tree_t_prec_round_assign(&k, prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .tree_t_prec_round(&k, prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.imaginary.is_nan() && !z.imaginary.is_nan() {
        // - T_k(conj(x)) = conj(T_-k(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .tree_t_prec_round(&-&k, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.imaginary.is_nan() {
        // - the sign of the branch is the opposite of that of the imaginary part
        if k > 0u32 {
            assert!(z.imaginary <= 0u32);
        } else if k < 0u32 {
            assert!(z.imaginary >= 0u32);
        }
    }
    if k == 0u32 && x.imaginary == 0u32 && !x.real.tree_t0_prec_ref(1).0.is_nan() {
        // - agrees with the real function
        let (y, o) = x.real.tree_t0_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if k == -1i32
        && x.imaginary == 0u32
        && x.real > 0u32
        && x.imaginary.is_sign_negative()
        && !x.real.tree_t_minus_1_prec_ref(1).0.is_nan()
    {
        // - agrees with the real function
        let (y, o) = x.real.tree_t_minus_1_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if (x.imaginary != 0u32 || x.imaginary.is_sign_negative())
        && !(x == 0u32 && x.real.is_sign_positive())
        && !z.imaginary.is_nan()
    {
        // - agrees with `ComplexBigExponentFloat`
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).tree_t_prec_round(&k, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn tree_t_prec_round_properties() {
    complex_float_tree_t_part_precs_and_rms_gen().test_properties(tree_t_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tree_t_prec_helper((x, k, prec_re, prec_im): (ComplexFloat, Integer, u64, u64)) {
    let (z, o_re, o_im) = x.tree_t_prec_ref(&k, prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.tree_t_prec_assign(&k, prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().tree_t_prec(&k, prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.tree_t_prec_round_ref(&k, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tree_t_prec_properties() {
    complex_float_pow_integer_part_precs_gen().test_properties(tree_t_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tree_t_round_helper((x, k, rm_re, rm_im): (ComplexFloat, Integer, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.tree_t_round_ref(&k, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.tree_t_round_assign(&k, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().tree_t_round(&k, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.tree_t_prec_round_ref(&k, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn tree_t_round_properties() {
    complex_float_tree_t_rms_gen().test_properties(tree_t_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn tree_t_extreme() {
    let test = |s, k: i64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.tree_t_prec_round(k, 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).tree_t_prec_round({k}, 5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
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
        "1.0E-100000000",
        0,
        Floor,
        Ceiling,
        "1.0E-100000000",
        Less,
        Equal,
    );
    test(
        "1.0E-100000000",
        0,
        Ceiling,
        Floor,
        "1.1E-100000000",
        Greater,
        Equal,
    );
    test("1.0E-100000000", 0, Down, Up, "1.0E-100000000", Less, Equal);
    test(
        "1.0E-100000000",
        0,
        Up,
        Down,
        "1.1E-100000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-100000000",
        0,
        Nearest,
        Nearest,
        "1.0E-100000000",
        Less,
        Equal,
    );
    test("1.0E-100000000", 1, Down, Up, "1.0E+7-0.0i", Less, Equal);
    test(
        "1.0E-100000000",
        -1,
        Down,
        Up,
        "1.0E+7+6.4ai",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000",
        -9223372036854775808,
        Down,
        Up,
        "1.0E+7+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000",
        0,
        Floor,
        Ceiling,
        "-1.0E-100000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-100000000",
        0,
        Ceiling,
        Floor,
        "-f.8E-100000001",
        Greater,
        Equal,
    );
    test(
        "-1.0E-100000000",
        0,
        Down,
        Up,
        "-f.8E-100000001",
        Greater,
        Equal,
    );
    test(
        "-1.0E-100000000",
        0,
        Up,
        Down,
        "-1.0E-100000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-100000000",
        0,
        Nearest,
        Nearest,
        "-1.0E-100000000",
        Less,
        Equal,
    );
    test("-1.0E-100000000", 1, Down, Up, "1.0E+7-3.25i", Less, Less);
    test(
        "-1.0E-100000000",
        -1,
        Down,
        Up,
        "1.0E+7+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000",
        -9223372036854775808,
        Down,
        Up,
        "1.0E+7+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "-1.0E-200000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "-f.8E-200000001+f.fcE-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        0,
        Down,
        Up,
        "-f.8E-200000001+1.000E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        0,
        Up,
        Down,
        "-1.0E-200000000+f.fcE-100000001i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "-1.0E-200000000+1.000E-100000000i",
        Less,
        Greater,
    );
    test("1.0E-100000000i", 1, Down, Up, "1.0E+7-1.928i", Less, Less);
    test(
        "1.0E-100000000i",
        -1,
        Down,
        Up,
        "1.0E+7+4.b8i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "1.0E+7+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "f.8E-100000001+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        0,
        Down,
        Up,
        "f.8E-100000001+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        0,
        Up,
        Down,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        1,
        Down,
        Up,
        "1.0E+7-0.c94i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        -1,
        Down,
        Up,
        "1.0E+7+5.80i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "1.0E+7+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "0.50+1.568i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "0.54+1.560i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        0,
        Down,
        Up,
        "0.50+1.568i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        0,
        Up,
        Down,
        "0.54+1.560i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "0.50+1.568i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        1,
        Down,
        Up,
        "0.50-1.568i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        -1,
        Down,
        Up,
        "2.0+7.98i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "2c.0+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "0.50-1.560i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "0.54-1.568i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E-100000000i",
        0,
        Down,
        Up,
        "0.50-1.568i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E-100000000i",
        0,
        Up,
        Down,
        "0.54-1.560i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "0.50-1.568i",
        Less,
        Less,
    );
    test("1.0-1.0E-100000000i", 1, Down, Up, "2.0-7.98i", Less, Less);
    test(
        "1.0-1.0E-100000000i",
        -1,
        Down,
        Up,
        "0.50+1.568i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "2c.0+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "0.4+1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "0.58+2.3aE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.4+1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "0.5c+2.39E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.4+1.0E-100000000i",
        0,
        Down,
        Up,
        "0.58+2.3aE-100000000i",
        Less,
        Greater,
    );
    test(
        "0.4+1.0E-100000000i",
        0,
        Up,
        Down,
        "0.5c+2.39E-100000000i",
        Greater,
        Less,
    );
    test(
        "0.4+1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "0.5c+2.3aE-100000000i",
        Greater,
        Greater,
    );
    test(
        "0.4+1.0E-100000000i",
        1,
        Down,
        Up,
        "2.2-7.78E-100000000i",
        Less,
        Less,
    );
    test(
        "0.4+1.0E-100000000i",
        -1,
        Down,
        Up,
        "3.6+7.6ai",
        Less,
        Greater,
    );
    test(
        "0.4+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "2e.0+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "-0.4-1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "-0.36-a.d4E-100000001i",
        Less,
        Greater,
    );
    test(
        "-0.4-1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "-0.34-a.d8E-100000001i",
        Greater,
        Less,
    );
    test(
        "-0.4-1.0E-100000000i",
        0,
        Down,
        Up,
        "-0.34-a.d8E-100000001i",
        Greater,
        Less,
    );
    test(
        "-0.4-1.0E-100000000i",
        0,
        Up,
        Down,
        "-0.36-a.d4E-100000001i",
        Less,
        Greater,
    );
    test(
        "-0.4-1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "-0.34-a.d8E-100000001i",
        Greater,
        Less,
    );
    test("-0.4-1.0E-100000000i", 1, Down, Up, "3.0-4.14i", Less, Less);
    test(
        "-0.4-1.0E-100000000i",
        -1,
        Down,
        Up,
        "3.0+4.14i",
        Less,
        Greater,
    );
    test(
        "-0.4-1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "2e.0+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "0.f8+6.d0E-99999990i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "1.0+6.ceE-99999990i",
        Greater,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        0,
        Down,
        Up,
        "0.f8+6.d0E-99999990i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        0,
        Up,
        Down,
        "1.0+6.ceE-99999990i",
        Greater,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "1.0+6.ceE-99999990i",
        Greater,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        1,
        Down,
        Up,
        "1.0-6.d0E-99999990i",
        Less,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        -1,
        Down,
        Up,
        "3.0+7.78i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "2e.0+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        0,
        Floor,
        Ceiling,
        "0.f8-1.a60E-10i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        0,
        Ceiling,
        Floor,
        "1.0-1.a68E-10i",
        Greater,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        0,
        Down,
        Up,
        "0.f8-1.a68E-10i",
        Less,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        0,
        Up,
        Down,
        "1.0-1.a60E-10i",
        Greater,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        0,
        Nearest,
        Nearest,
        "1.0-1.a60E-10i",
        Greater,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        1,
        Down,
        Up,
        "3.0-7.78i",
        Less,
        Less,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        -1,
        Down,
        Up,
        "1.0+1.a68E-10i",
        Less,
        Greater,
    );
    test(
        "0.5e2d58d8b3bcdf1abadec7829055-1.0E-20i",
        -9223372036854775808,
        Down,
        Up,
        "2e.0+3.25E+16i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        0,
        Floor,
        Ceiling,
        "-1.1E+7+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000",
        0,
        Ceiling,
        Floor,
        "-1.0E+7+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000",
        0,
        Down,
        Up,
        "-1.0E+7+3.25i",
        Greater,
        Greater,
    );
    test("1.0E+100000000", 0, Up, Down, "-1.1E+7+3.24i", Less, Less);
    test(
        "1.0E+100000000",
        0,
        Nearest,
        Nearest,
        "-1.1E+7+3.24i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000",
        1,
        Down,
        Up,
        "-1.0E+7-3.25i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000",
        -1,
        Down,
        Up,
        "-1.0E+7+9.70i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000",
        -9223372036854775808,
        Down,
        Up,
        "-1.0E+7+3.25E+16i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        0,
        Floor,
        Ceiling,
        "-1.1E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        0,
        Ceiling,
        Floor,
        "-1.0E+7-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000i",
        0,
        Down,
        Up,
        "-1.0E+7-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000i",
        0,
        Up,
        Down,
        "-1.1E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        0,
        Nearest,
        Nearest,
        "-1.1E+7-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        1,
        Down,
        Up,
        "-1.0E+7-7.dci",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000i",
        -1,
        Down,
        Up,
        "-1.0E+7+4.b8i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100000000i",
        -9223372036854775808,
        Down,
        Up,
        "-1.0E+7+3.25E+16i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        0,
        Floor,
        Ceiling,
        "-1.1E+7+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        0,
        Ceiling,
        Floor,
        "-1.0E+7+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        0,
        Down,
        Up,
        "-1.0E+7+3.25i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        0,
        Up,
        Down,
        "-1.1E+7+3.24i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        0,
        Nearest,
        Nearest,
        "-1.1E+7+3.24i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        1,
        Down,
        Up,
        "-1.0E+7-3.25i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        -1,
        Down,
        Up,
        "-1.0E+7+9.70i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E-100000000i",
        -9223372036854775808,
        Down,
        Up,
        "-1.0E+7+3.25E+16i",
        Greater,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        0,
        Floor,
        Ceiling,
        "-1.1E+7-2.1ci",
        Less,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        0,
        Ceiling,
        Floor,
        "-1.0E+7-2.1di",
        Greater,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        0,
        Down,
        Up,
        "-1.0E+7-2.1di",
        Greater,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        0,
        Up,
        Down,
        "-1.1E+7-2.1ci",
        Less,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        0,
        Nearest,
        Nearest,
        "-1.1E+7-2.1ci",
        Less,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        1,
        Down,
        Up,
        "-1.0E+7-8.68i",
        Greater,
        Less,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        -1,
        Down,
        Up,
        "-1.0E+7+4.2ei",
        Greater,
        Greater,
    );
    test(
        "3.0E+100000000-5.0E+100000000i",
        -9223372036854775808,
        Down,
        Up,
        "-1.0E+7+3.25E+16i",
        Greater,
        Greater,
    );
}

#[test]
fn test_tree_t() {
    let test = |s, k: i64, out: &str| {
        let k = &Integer::from(k);
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.tree_t_assign(k);
        for z in [x.clone().tree_t(k), (&x).tree_t(k), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        0,
        "-0.8232333660#27-0.8762371615#27i",
    );
    test(
        "0.33333333-2.7182818i",
        1,
        "0.8375422955#27-6.272460878#27i",
    );
    test("NaN", 0, "NaN+NaN*i");
    test("NaN", 1, "NaN+NaN*i");
    test("NaN-0.0i", 0, "NaN+NaN*i");
    test("NaN-0.0i", 1, "NaN+NaN*i");
    test("NaN+NaN*i", 0, "NaN+NaN*i");
    test("NaN+NaN*i", 1, "NaN+NaN*i");
    test("1.0+NaN*i", 0, "NaN+NaN*i");
    test("1.0+NaN*i", 1, "NaN+NaN*i");
    test("NaN+1.0i", 0, "NaN+NaN*i");
    test("NaN+1.0i", 1, "NaN+NaN*i");
    test("1.0+Infinity*i", 0, "-Infinity+2.0#1i");
    test("1.0+Infinity*i", 1, "-Infinity-4.0#1i");
    test("NaN-Infinity*i", 0, "-Infinity+NaN*i");
    test("NaN-Infinity*i", 1, "-Infinity+NaN*i");
    test("Infinity", 0, "-Infinity+4.0#1i");
    test("Infinity", 1, "-Infinity-4.0#1i");
    test("Infinity-0.0i", 0, "-Infinity-4.0#1i");
    test("Infinity-0.0i", 1, "-Infinity-8.0#1i");
    test("Infinity-2.0i", 0, "-Infinity-4.0#1i");
    test("Infinity-2.0i", 1, "-Infinity-8.0#1i");
    test("Infinity+Infinity*i", 0, "-Infinity+2.0#1i");
    test("Infinity+Infinity*i", 1, "-Infinity-4.0#1i");
    test("Infinity+NaN*i", 0, "-Infinity+NaN*i");
    test("Infinity+NaN*i", 1, "-Infinity+NaN*i");
    test("-Infinity", 0, "-Infinity");
    test("-Infinity", 1, "-Infinity-8.0#1i");
    test("-Infinity-0.0i", 0, "-Infinity-0.0i");
    test("-Infinity-0.0i", 1, "-Infinity-8.0#1i");
    test("-Infinity+1.0i", 0, "-Infinity");
    test("-Infinity+1.0i", 1, "-Infinity-8.0#1i");
    test("-Infinity-Infinity*i", 0, "-Infinity-1.0#1i");
    test("-Infinity-Infinity*i", 1, "-Infinity-8.0#1i");
    test("0.0", 0, "0.0");
    test("0.0", 1, "Infinity-0.0i");
    test("-0.0", 0, "-0.0");
    test("-0.0", 1, "Infinity-4.0#1i");
    test("-0.0i", 0, "-0.0i");
    test("-0.0i", 1, "Infinity-8.0#1i");
    test("-0.0-0.0i", 0, "-0.0-0.0i");
    test("-0.0-0.0i", 1, "Infinity-4.0#1i");
    test("1.0", 0, "0.25#1+1.0#1i");
    test("1.0", 1, "0.25#1-1.0#1i");
    test("1.0-0.0i", 0, "0.25#1-1.0#1i");
    test("1.0-0.0i", 1, "2.0#1-8.0#1i");
    test("-1.0", 0, "-0.50#1");
    test("-1.0", 1, "2.0#1-4.0#1i");
    test("-1.0-0.0i", 0, "-0.50#1-0.0i");
    test("-1.0-0.0i", 1, "2.0#1-4.0#1i");
    test("1.0i", 0, "-0.25#1+0.50#1i");
    test("1.0i", 1, "1.0#1-2.0#1i");
    test("-1.0i", 0, "-0.25#1-0.50#1i");
    test("-1.0i", 1, "2.0#1-4.0#1i");
    test("-1.0+1.0i", 0, "-0.50#1+0.25#1i");
    test("-1.0+1.0i", 1, "1.0#1-4.0#1i");
    test("-1.0-1.0i", 0, "-0.50#1-0.25#1i");
    test("-1.0-1.0i", 1, "1.0#1-4.0#1i");
    test("-2.0", 0, "-1.0#1");
    test("-2.0", 1, "1.0#1-4.0#1i");
    test("-2.0-0.0i", 0, "-1.0#1-0.0i");
    test("-2.0-0.0i", 1, "1.0#1-4.0#1i");
    test("-3.0-0.0i", 0, "-1.0#2-0.0i");
    test("-3.0-0.0i", 1, "0.38#2-4.0#2i");
    test("-2.0+1.0i", 0, "-1.0#1+0.25#1i");
    test("-2.0+1.0i", 1, "0.50#1-4.0#1i");
    test("2.0", 0, "-0.12#1+2.0#1i");
    test("2.0", 1, "-0.12#1-2.0#1i");
    test("0.5-0.5i", 0, "0.031#1-0.50#1i");
    test("0.5-0.5i", 1, "2.0#1-8.0#1i");
    test("-0.5", 0, "-0.25#1");
    test("-0.5", 1, "2.0#1-4.0#1i");
    test("3.0+4.0i", 0, "-1.0#2+1.5#2i");
    test("3.0+4.0i", 1, "-0.50#2-3.0#2i");
    test("0.6+0.8i", 0, "-0.172#4+0.875#4i");
    test("0.6+0.8i", 1, "0.812#4-2.25#4i");
    test("-0.4+0.8i", 0, "-0.438#4+0.375#4i");
    test("-0.4+0.8i", 1, "1.38#4-3.25#4i");
    test("0.25", 0, "0.25#1");
    test("0.25", 1, "2.0#1-0.0i");
    test("0.25-0.0i", 0, "0.25#1-0.0i");
    test("0.25-0.0i", 1, "4.0#1-8.0#1i");
    test("0.375+0.0625i", 0, "0.50#2+0.38#2i");
    test("0.375+0.0625i", 1, "1.5#2-0.50#2i");
    test("-0.25+0.125i", 0, "-0.25#1+0.062#1i");
    test("-0.25+0.125i", 1, "2.0#1-4.0#1i");
    test("20.0-3.0i", 0, "-2.0#3-2.0#3i");
    test("20.0-3.0i", 1, "-1.0#3-8.0#3i");
    test("-1000.0+0.5i", 0, "-5.250#7+0.0004196#7i");
    test("-1000.0+0.5i", 1, "-4.938#7-5.438#7i");
}

#[allow(clippy::needless_pass_by_value)]
fn tree_t_helper((x, k): (ComplexFloat, Integer)) {
    let z = (&x).tree_t(&k);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.tree_t_assign(&k);
    for z_alt in [x.clone().tree_t(&k), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.tree_t_round_ref(&k, Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn tree_t_properties() {
    complex_float_pow_integer_pair_gen().test_properties(tree_t_helper);
}

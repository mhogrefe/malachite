// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_vec_pair_gen_var_1,
    complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_vec_pair_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

fn parse(xs: &[&str]) -> Vec<ComplexBigExponentFloat> {
    xs.iter()
        .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
        .collect()
}

#[test]
fn test_dot_prec_round() {
    let test = |xs: &[&str],
                ys: &[&str],
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let xs = parse(xs);
        let ys = parse(ys);
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        Floor,
        Ceiling,
        "8.0-8.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        Ceiling,
        Floor,
        "16.0-16.0i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        Down,
        Up,
        "8.0-16.0i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        Up,
        Down,
        "16.0-8.0i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        Nearest,
        Nearest,
        "8.0-8.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        Floor,
        Ceiling,
        "8.0-10.597833917i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        Ceiling,
        Floor,
        "16.0-10.597833917i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        Down,
        Up,
        "8.0-10.597833917i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        Up,
        Down,
        "16.0-10.597833917i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        Nearest,
        Nearest,
        "8.0-10.597833917i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        Floor,
        Ceiling,
        "8.275179207-8.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        Ceiling,
        Floor,
        "8.275179207-16.0i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        Down,
        Up,
        "8.275179207-16.0i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        Up,
        Down,
        "8.275179207-8.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        Nearest,
        Nearest,
        "8.275179207-8.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        Floor,
        Ceiling,
        "8.275177-10.597833917i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        Ceiling,
        Floor,
        "8.2751923-10.597833917i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        Down,
        Up,
        "8.275177-10.597833917i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        Up,
        Down,
        "8.2751923-10.597833917i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        Nearest,
        Nearest,
        "8.275177-10.597833917i",
        Less,
        Equal,
    );
    test(&[], &[], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        &["0.0"],
        &["0.0"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i"],
        &["1.0+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "2.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i"],
        &["1.0-1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "2.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0"],
        &["1.0+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["Infinity"],
        &["1.0+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity+NaN*i"],
        &["1.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0", "2.0i"],
        &["2.0", "1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "1.0"],
        &["3.0+4.0i", "5.0-10.0i"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0", "-1.0e100"],
        &["1.0", "1.0+1.0i", "1.0"],
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity"],
        &["1.0", "1.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(&[], &[], 10, 5, Floor, Nearest, "0.0", Equal, Equal);
    test(
        &["0.0"],
        &["0.0"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i"],
        &["1.0+1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "2.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i"],
        &["1.0-1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "2.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0"],
        &["1.0+1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["Infinity"],
        &["1.0+1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity+NaN*i"],
        &["1.0"],
        10,
        5,
        Floor,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0", "2.0i"],
        &["2.0", "1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "1.0"],
        &["3.0+4.0i", "5.0-10.0i"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0", "-1.0e100"],
        &["1.0", "1.0+1.0i", "1.0"],
        10,
        5,
        Floor,
        Nearest,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity"],
        &["1.0", "1.0"],
        10,
        5,
        Floor,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i"],
        &["3.0+4.0i"],
        3,
        4,
        Exact,
        Exact,
        "-5.0+10.0i",
        Equal,
        Equal,
    );
}

#[test]
fn test_dot_prec() {
    let test = |xs: &[&str],
                ys: &[&str],
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let xs = parse(xs);
        let ys = parse(ys);
        let (z, o_re, o_im) = ComplexBigExponentFloat::dot_prec(&xs, &ys, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        "8.0-8.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        "8.0-10.597833917i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        "8.275179207-8.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        "8.275177-10.597833917i",
        Less,
        Equal,
    );
    test(&[], &[], 10, 5, "0.0", Equal, Equal);
    test(&["0.0"], &["0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["1.0+1.0i"], &["1.0+1.0i"], 10, 5, "2.0i", Equal, Equal);
    test(&["1.0+1.0i"], &["1.0-1.0i"], 10, 5, "2.0", Equal, Equal);
    test(&["-0.0"], &["1.0+1.0i"], 10, 5, "0.0", Equal, Equal);
    test(
        &["Infinity"],
        &["1.0+1.0i"],
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity+NaN*i"],
        &["1.0"],
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0", "2.0i"],
        &["2.0", "1.0i"],
        10,
        5,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "1.0"],
        &["3.0+4.0i", "5.0-10.0i"],
        10,
        5,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0", "-1.0e100"],
        &["1.0", "1.0+1.0i", "1.0"],
        10,
        5,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity"],
        &["1.0", "1.0"],
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
#[should_panic]
fn dot_prec_round_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_3() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_4() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn dot_prec_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexBigExponentFloat::dot_prec(&xs, &ys, 0, 10);
}

#[test]
#[should_panic]
fn dot_prec_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexBigExponentFloat::dot_prec(&xs, &ys, 10, 0);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_length() {
    ComplexBigExponentFloat::dot_prec_round(
        &parse(&["1.0", "2.0"]),
        &parse(&["1.0"]),
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn dot_prec_fail_length() {
    ComplexBigExponentFloat::dot_prec(&parse(&["1.0", "2.0"]), &parse(&["1.0"]), 10, 10);
}

#[test]
#[should_panic]
fn dot_fail_length() {
    ComplexBigExponentFloat::dot(&parse(&["1.0", "2.0"]), &parse(&["1.0"]));
}

#[allow(clippy::needless_pass_by_value)]
fn dot_prec_round_helper(
    (xs, ys, prec_re, prec_im, rm_re, rm_im): (
        Vec<ComplexBigExponentFloat>,
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    // - rounding the exact result gives the same value
    if xs.iter().chain(&ys).all(|w| {
        big_exponent_float_exponent_is_small(&w.real)
            && big_exponent_float_exponent_is_small(&w.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::dot(&xs, &ys)
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the order does not matter
    let xs_rev: Vec<ComplexBigExponentFloat> = xs.iter().rev().cloned().collect();
    let ys_rev: Vec<ComplexBigExponentFloat> = ys.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::dot_prec_round(&xs_rev, &ys_rev, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - commutative
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::dot_prec_round(&ys, &xs, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn dot_prec_round_properties() {
    complex_big_exponent_float_vec_pair_part_precs_and_rms_gen_var_1()
        .test_properties(dot_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn dot_prec_helper(
    (xs, ys, prec_re, prec_im): (
        Vec<ComplexBigExponentFloat>,
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::dot_prec(&xs, &ys, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if xs.iter().chain(&ys).all(|w| {
        big_exponent_float_exponent_is_small(&w.real)
            && big_exponent_float_exponent_is_small(&w.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::dot(&xs, &ys)
            .round_to_prec_round(prec_re, prec_im, Nearest, Nearest);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the order does not matter
    let xs_rev: Vec<ComplexBigExponentFloat> = xs.iter().rev().cloned().collect();
    let ys_rev: Vec<ComplexBigExponentFloat> = ys.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::dot_prec(&xs_rev, &ys_rev, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - commutative
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::dot_prec(&ys, &xs, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn dot_prec_properties() {
    complex_big_exponent_float_vec_pair_part_precs_gen().test_properties(dot_prec_helper);
}

#[test]
fn test_dot() {
    let test = |xs: &[&str], ys: &[&str], out: &str| {
        let xs = parse(xs);
        let ys = parse(ys);
        let z = ComplexBigExponentFloat::dot(&xs, &ys);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        "8.275179207-10.597833917i",
    );
    test(&[], &[], "0.0");
    test(&["0.0"], &["0.0"], "0.0");
    test(&["1.0+1.0i"], &["1.0+1.0i"], "2.0i");
    test(&["1.0+1.0i"], &["1.0-1.0i"], "2.0");
    test(&["-0.0"], &["1.0+1.0i"], "0.0");
    test(&["Infinity"], &["1.0+1.0i"], "Infinity+Infinity*i");
    test(&["Infinity+NaN*i"], &["1.0"], "NaN+NaN*i");
    test(&["1.0", "2.0i"], &["2.0", "1.0i"], "0.0");
    test(&["1.0+2.0i", "1.0"], &["3.0+4.0i", "5.0-10.0i"], "0.0");
    test(
        &["1.0e100", "1.0", "-1.0e100"],
        &["1.0", "1.0+1.0i", "1.0"],
        "1.0+1.0i",
    );
    test(&["Infinity", "-Infinity"], &["1.0", "1.0"], "NaN+NaN*i");
}

#[test]
fn dot_properties() {
    complex_big_exponent_float_vec_pair_gen_var_1().test_properties(|(xs, ys)| {
        let z = ComplexBigExponentFloat::dot(&xs, &ys);
        assert!(z.is_valid());
        if xs
            .iter()
            .chain(&ys)
            .all(|w| w.real.is_finite() && w.imaginary.is_finite())
        {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(
                    &xs.iter()
                        .zip(&ys)
                        .map(|(x, y)| x * y)
                        .sum::<ComplexBigExponentFloat>()
                ),
                ComparableComplexBigExponentFloatRef(&z)
            );
        }
    });
}

fn parse_16(xs: &[&str]) -> Vec<ComplexBigExponentFloat> {
    xs.iter()
        .map(|s| ComplexBigExponentFloat::from_string_base(16, s).unwrap())
        .collect()
}

#[test]
fn dot_extreme() {
    let test = |xs: &[&str],
                ys: &[&str],
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let xs = parse_16(xs);
        let ys = parse_16(ys);
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::dot_prec_round(&xs, &ys, 10, 5, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["1.0E+10000000000000000000000", "1.0"],
        &["1.0E+10000000000000000000000-1.0i", "1.0"],
        Floor,
        Ceiling,
        "1.0E+20000000000000000000000-1.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0"],
        &["1.0E+10000000000000000000000-1.0i", "1.0"],
        Ceiling,
        Floor,
        "1.008E+20000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0"],
        &["1.0E+10000000000000000000000-1.0i", "1.0"],
        Down,
        Up,
        "1.0E+20000000000000000000000-1.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0"],
        &["1.0E+10000000000000000000000-1.0i", "1.0"],
        Up,
        Down,
        "1.008E+20000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0"],
        &["1.0E+10000000000000000000000-1.0i", "1.0"],
        Nearest,
        Nearest,
        "1.0E+20000000000000000000000-1.0E+10000000000000000000000i",
        Less,
        Equal,
    );
    test(
        &["1.0E-10000000000000000000000+1.0i"],
        &["1.0E+10000000000000000000000+1.0i"],
        Floor,
        Ceiling,
        "1.1E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-10000000000000000000000+1.0i"],
        &["1.0E+10000000000000000000000+1.0i"],
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        &["1.0E-10000000000000000000000+1.0i"],
        &["1.0E+10000000000000000000000+1.0i"],
        Down,
        Up,
        "1.1E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-10000000000000000000000+1.0i"],
        &["1.0E+10000000000000000000000+1.0i"],
        Up,
        Down,
        "1.0E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        &["1.0E-10000000000000000000000+1.0i"],
        &["1.0E+10000000000000000000000+1.0i"],
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000i",
        Equal,
        Less,
    );
}

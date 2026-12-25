// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_vec_gen_var_1,
    complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_vec_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

fn parse(xs: &[&str]) -> Vec<ComplexBigExponentFloat> {
    xs.iter()
        .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
        .collect()
}

#[test]
fn test_sum_prec_round() {
    let test = |xs: &[&str],
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let xs = parse(xs);
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Floor,
        Ceiling,
        "0.12+1.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Ceiling,
        Floor,
        "0.25+0.50i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Down,
        Up,
        "0.12+1.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Up,
        Down,
        "0.25+0.50i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Nearest,
        Nearest,
        "0.12+1.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Floor,
        Ceiling,
        "0.12+0.923310906i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Ceiling,
        Floor,
        "0.25+0.923310906i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Down,
        Up,
        "0.12+0.923310906i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Up,
        Down,
        "0.25+0.923310906i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Nearest,
        Nearest,
        "0.12+0.923310906i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Floor,
        Ceiling,
        "0.129512921+1.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Ceiling,
        Floor,
        "0.129512921+0.50i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Down,
        Up,
        "0.129512921+1.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Up,
        Down,
        "0.129512921+0.50i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Nearest,
        Nearest,
        "0.129512921+1.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Floor,
        Ceiling,
        "0.129513+0.923310906i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Ceiling,
        Floor,
        "0.12951303+0.923310906i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Down,
        Up,
        "0.129513+0.923310906i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Up,
        Down,
        "0.12951303+0.923310906i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Nearest,
        Nearest,
        "0.12951303+0.923310906i",
        Greater,
        Equal,
    );
    test(&[], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(&["0.0"], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(&["-0.0-0.0i"], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        &["-0.0-0.0i", "-0.0-0.0i"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "0.0"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "1.5-2.0i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "-1.5+2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "2.0i", "-1.5"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity*i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+1.0i",
        Equal,
        Equal,
    );
    test(
        &["NaN", "1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+1.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity+NaN*i", "1.0"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0-1.0e100i", "-1.0e100+1.0i", "1.0e100i"],
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(&[], 10, 5, Floor, Nearest, "0.0", Equal, Equal);
    test(&["0.0"], 10, 5, Floor, Nearest, "0.0", Equal, Equal);
    test(&["-0.0-0.0i"], 10, 5, Floor, Nearest, "0.0", Equal, Equal);
    test(
        &["-0.0-0.0i", "-0.0-0.0i"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "0.0"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i"],
        10,
        5,
        Floor,
        Nearest,
        "1.5-2.0i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "-1.5+2.0i"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "2.0i", "-1.5"],
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity*i"],
        10,
        5,
        Floor,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity+1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "NaN+1.0i",
        Equal,
        Equal,
    );
    test(
        &["NaN", "1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "NaN+1.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity+NaN*i", "1.0"],
        10,
        5,
        Floor,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0-1.0e100i", "-1.0e100+1.0i", "1.0e100i"],
        10,
        5,
        Floor,
        Nearest,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "1.5i"],
        3,
        4,
        Exact,
        Exact,
        "1.5-0.50i",
        Equal,
        Equal,
    );
}

#[test]
fn test_sum_prec() {
    let test = |xs: &[&str],
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let xs = parse(xs);
        let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec(&xs, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        "0.12+1.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        "0.12+0.923310906i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        "0.129512921+1.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        "0.12951303+0.923310906i",
        Greater,
        Equal,
    );
    test(&[], 10, 5, "0.0", Equal, Equal);
    test(&["0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["-0.0-0.0i"], 10, 5, "0.0", Equal, Equal);
    test(&["-0.0-0.0i", "-0.0-0.0i"], 10, 5, "0.0", Equal, Equal);
    test(&["-0.0-0.0i", "0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["1.5-2.0i"], 10, 5, "1.5-2.0i", Equal, Equal);
    test(&["1.5-2.0i", "-1.5+2.0i"], 10, 5, "0.0", Equal, Equal);
    test(&["1.5-2.0i", "2.0i", "-1.5"], 10, 5, "0.0", Equal, Equal);
    test(
        &["Infinity", "-Infinity*i"],
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity+1.0i"],
        10,
        5,
        "NaN+1.0i",
        Equal,
        Equal,
    );
    test(&["NaN", "1.0i"], 10, 5, "NaN+1.0i", Equal, Equal);
    test(
        &["Infinity+NaN*i", "1.0"],
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0-1.0e100i", "-1.0e100+1.0i", "1.0e100i"],
        10,
        5,
        "1.0+1.0i",
        Equal,
        Equal,
    );
}

#[test]
#[should_panic]
fn sum_prec_round_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexBigExponentFloat::sum_prec_round(&xs, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sum_prec_round_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexBigExponentFloat::sum_prec_round(&xs, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sum_prec_round_fail_3() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexBigExponentFloat::sum_prec_round(&xs, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sum_prec_round_fail_4() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexBigExponentFloat::sum_prec_round(&xs, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sum_prec_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexBigExponentFloat::sum_prec(&xs, 0, 10);
}

#[test]
#[should_panic]
fn sum_prec_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexBigExponentFloat::sum_prec(&xs, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sum_prec_round_helper(
    (xs, prec_re, prec_im, rm_re, rm_im): (
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    // - rounding the exact result gives the same value
    if xs.iter().all(|w| {
        big_exponent_float_exponent_is_small(&w.real)
            && big_exponent_float_exponent_is_small(&w.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = xs
            .iter()
            .sum::<ComplexBigExponentFloat>()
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
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::sum_prec_round(&xs_rev, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    match xs.len() {
        0 => assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::ZERO)
        ),
        1 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].round_to_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        2 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].add_prec_round_ref_ref(&xs[1], prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        _ => {}
    }
}

#[test]
fn sum_prec_round_properties() {
    complex_big_exponent_float_vec_part_precs_and_rms_gen_var_1()
        .test_properties(sum_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sum_prec_helper((xs, prec_re, prec_im): (Vec<ComplexBigExponentFloat>, u64, u64)) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec(&xs, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::sum_prec_round(&xs, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if xs.iter().all(|w| {
        big_exponent_float_exponent_is_small(&w.real)
            && big_exponent_float_exponent_is_small(&w.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = xs
            .iter()
            .sum::<ComplexBigExponentFloat>()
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
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sum_prec(&xs_rev, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    match xs.len() {
        0 => assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::ZERO)
        ),
        1 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].round_to_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        2 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].add_prec_round_ref_ref(&xs[1], prec_re, prec_im, Nearest, Nearest);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        _ => {}
    }
}

#[test]
fn sum_prec_properties() {
    complex_big_exponent_float_vec_part_precs_gen().test_properties(sum_prec_helper);
}

#[test]
fn test_sum() {
    let test = |xs: &[&str], out: &str| {
        let xs = parse(xs);
        for z in [
            xs.iter().sum::<ComplexBigExponentFloat>(),
            xs.into_iter().sum::<ComplexBigExponentFloat>(),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        }
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        "0.129512921+0.923310906i",
    );
    test(&[], "0.0");
    test(&["0.0"], "0.0");
    test(&["-0.0-0.0i"], "0.0");
    test(&["-0.0-0.0i", "-0.0-0.0i"], "0.0");
    test(&["-0.0-0.0i", "0.0"], "0.0");
    test(&["1.5-2.0i"], "1.5-2.0i");
    test(&["1.5-2.0i", "-1.5+2.0i"], "0.0");
    test(&["1.5-2.0i", "2.0i", "-1.5"], "0.0");
    test(&["Infinity", "-Infinity*i"], "Infinity-Infinity*i");
    test(&["Infinity", "-Infinity+1.0i"], "NaN+1.0i");
    test(&["NaN", "1.0i"], "NaN+1.0i");
    test(&["Infinity+NaN*i", "1.0"], "Infinity+NaN*i");
    test(
        &["1.0e100", "1.0-1.0e100i", "-1.0e100+1.0i", "1.0e100i"],
        "1.0+1.0i",
    );
}

#[test]
fn sum_properties() {
    complex_big_exponent_float_vec_gen_var_1().test_properties(|xs| {
        let z = xs.iter().sum::<ComplexBigExponentFloat>();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(
                &xs.iter().cloned().sum::<ComplexBigExponentFloat>()
            ),
            ComparableComplexBigExponentFloatRef(&z)
        );
    });
}

fn parse_16(xs: &[&str]) -> Vec<ComplexBigExponentFloat> {
    xs.iter()
        .map(|s| ComplexBigExponentFloat::from_string_base(16, s).unwrap())
        .collect()
}

#[test]
fn sum_extreme() {
    let test = |xs: &[&str], rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let xs = parse_16(xs);
        let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec_round(&xs, 10, 5, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["1.0E+10000000000000000000000", "1.0", "-1.0E+10000000000000000000000+1.0i"],
        Floor,
        Ceiling,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0", "-1.0E+10000000000000000000000+1.0i"],
        Ceiling,
        Floor,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0", "-1.0E+10000000000000000000000+1.0i"],
        Down,
        Up,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0", "-1.0E+10000000000000000000000+1.0i"],
        Up,
        Down,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0", "-1.0E+10000000000000000000000+1.0i"],
        Nearest,
        Nearest,
        "1.0+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0i"],
        Floor,
        Ceiling,
        "1.0E+10000000000000000000000+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0i"],
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0i"],
        Down,
        Up,
        "1.0E+10000000000000000000000+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0i"],
        Up,
        Down,
        "1.0E+10000000000000000000000+1.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+10000000000000000000000", "1.0i"],
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+1.0i",
        Equal,
        Equal,
    );
}

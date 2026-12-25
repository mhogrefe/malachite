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
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_vec_gen, complex_float_vec_part_precs_and_rms_gen_var_1,
    complex_float_vec_part_precs_gen, complex_float_vec_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

fn parse(xs: &[&str]) -> Vec<ComplexFloat> {
    xs.iter()
        .map(|s| ComplexFloat::from_str(s).unwrap())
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
        let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Floor,
        Ceiling,
        "0.12#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Ceiling,
        Floor,
        "0.25#1+0.50#1i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Down,
        Up,
        "0.12#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Up,
        Down,
        "0.25#1+0.50#1i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Nearest,
        Nearest,
        "0.12#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Floor,
        Ceiling,
        "0.12#1+0.92331090569496154785156250000000#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Ceiling,
        Floor,
        "0.25#1+0.92331090569496154785156250000000#100i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Down,
        Up,
        "0.12#1+0.92331090569496154785156250000000#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Up,
        Down,
        "0.25#1+0.92331090569496154785156250000000#100i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Nearest,
        Nearest,
        "0.12#1+0.92331090569496154785156250000000#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Floor,
        Ceiling,
        "0.12951292097568511962890625000000#100+1.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Ceiling,
        Floor,
        "0.12951292097568511962890625000000#100+0.50#1i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Down,
        Up,
        "0.12951292097568511962890625000000#100+1.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Up,
        Down,
        "0.12951292097568511962890625000000#100+0.50#1i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Nearest,
        Nearest,
        "0.12951292097568511962890625000000#100+1.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Floor,
        Ceiling,
        "0.12951279#20+0.92331090569496155#53i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Ceiling,
        Floor,
        "0.12951303#20+0.92331090569496155#53i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Down,
        Up,
        "0.12951279#20+0.92331090569496155#53i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Up,
        Down,
        "0.12951303#20+0.92331090569496155#53i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Nearest,
        Nearest,
        "0.12951303#20+0.92331090569496155#53i",
        Greater,
        Equal,
    );
    test(&[], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(&["0.0"], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        &["-0.0-0.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-0.0-0.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "0.0"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "1.5000#10-2.00#5i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "-1.5+2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "2.0i", "-1.5"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "NaN+1.00#5i",
        Equal,
        Equal,
    );
    test(
        &["NaN", "1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+1.00#5i",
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
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(&[], 10, 5, Floor, Nearest, "0.0", Equal, Equal);
    test(&["0.0"], 10, 5, Floor, Nearest, "0.0", Equal, Equal);
    test(
        &["-0.0-0.0i"],
        10,
        5,
        Floor,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-0.0-0.0i"],
        10,
        5,
        Floor,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "0.0"],
        10,
        5,
        Floor,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i"],
        10,
        5,
        Floor,
        Nearest,
        "1.5000#10-2.00#5i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "-1.5+2.0i"],
        10,
        5,
        Floor,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "2.0i", "-1.5"],
        10,
        5,
        Floor,
        Nearest,
        "-0.0",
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
        "NaN+1.00#5i",
        Equal,
        Equal,
    );
    test(
        &["NaN", "1.0i"],
        10,
        5,
        Floor,
        Nearest,
        "NaN+1.00#5i",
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
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "1.5i"],
        3,
        4,
        Exact,
        Exact,
        "1.5#3-0.500#4i",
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
        let (z, o_re, o_im) = ComplexFloat::sum_prec(&xs, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        "0.12#1+1.0#1i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        "0.12#1+0.92331090569496154785156250000000#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        "0.12951292097568511962890625000000#100+1.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        "0.12951303#20+0.92331090569496155#53i",
        Greater,
        Equal,
    );
    test(&[], 10, 5, "0.0", Equal, Equal);
    test(&["0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["-0.0-0.0i"], 10, 5, "-0.0-0.0i", Equal, Equal);
    test(
        &["-0.0-0.0i", "-0.0-0.0i"],
        10,
        5,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(&["-0.0-0.0i", "0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["1.5-2.0i"], 10, 5, "1.5000#10-2.00#5i", Equal, Equal);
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
        "NaN+1.00#5i",
        Equal,
        Equal,
    );
    test(&["NaN", "1.0i"], 10, 5, "NaN+1.00#5i", Equal, Equal);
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
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
}

#[test]
fn test_sum_round() {
    let test = |xs: &[&str], rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let xs = parse(xs);
        let (z, o_re, o_im) = ComplexFloat::sum_round(&xs, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Floor,
        Ceiling,
        "0.1295129210#27+0.9233109057#27i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Ceiling,
        Floor,
        "0.1295129210#27+0.9233109057#27i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Down,
        Up,
        "0.1295129210#27+0.9233109057#27i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Up,
        Down,
        "0.1295129210#27+0.9233109057#27i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Nearest,
        Nearest,
        "0.1295129210#27+0.9233109057#27i",
        Equal,
        Equal,
    );
    test(&[], Nearest, Floor, "0.0", Equal, Equal);
    test(&["0.0"], Nearest, Floor, "0.0", Equal, Equal);
    test(&["-0.0-0.0i"], Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test(
        &["-0.0-0.0i", "-0.0-0.0i"],
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(&["-0.0-0.0i", "0.0"], Nearest, Floor, "-0.0i", Equal, Equal);
    test(&["1.5-2.0i"], Nearest, Floor, "1.5#2-2.0#1i", Equal, Equal);
    test(
        &["1.5-2.0i", "-1.5+2.0i"],
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.5-2.0i", "2.0i", "-1.5"],
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity*i"],
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity+1.0i"],
        Nearest,
        Floor,
        "NaN+1.0#1i",
        Equal,
        Equal,
    );
    test(&["NaN", "1.0i"], Nearest, Floor, "NaN+1.0#1i", Equal, Equal);
    test(
        &["Infinity+NaN*i", "1.0"],
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0-1.0e100i", "-1.0e100+1.0i", "1.0e100i"],
        Nearest,
        Floor,
        "1.000#7+1.000#7i",
        Equal,
        Equal,
    );
}

#[test]
#[should_panic]
fn sum_prec_round_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexFloat::sum_prec_round(&xs, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sum_prec_round_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexFloat::sum_prec_round(&xs, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sum_prec_round_fail_3() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexFloat::sum_prec_round(&xs, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sum_prec_round_fail_4() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexFloat::sum_prec_round(&xs, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sum_prec_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexFloat::sum_prec(&xs, 0, 10);
}

#[test]
#[should_panic]
fn sum_prec_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    ComplexFloat::sum_prec(&xs, 10, 0);
}

#[test]
#[should_panic]
fn sum_round_fail_1() {
    let xs = parse(&["1.0e10+1.0e10i", "0.1+0.1i"]);
    ComplexFloat::sum_round(&xs, Exact, Floor);
}

#[test]
#[should_panic]
fn sum_round_fail_2() {
    let xs = parse(&["1.0e10+1.0e10i", "0.1+0.1i"]);
    ComplexFloat::sum_round(&xs, Floor, Exact);
}

// The exact result, if all the parts are finite.
fn exact_sum(xs: &[ComplexFloat]) -> Option<GaussianRational> {
    let mut sum = GaussianRational::ZERO;
    for x in xs {
        sum += GaussianRational::try_from(x).ok()?;
    }
    Some(sum)
}

#[allow(clippy::needless_pass_by_value)]
fn sum_prec_round_helper(
    (xs, prec_re, prec_im, rm_re, rm_im): (Vec<ComplexFloat>, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_sum(&xs) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sum_prec_round(
        &xs.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the order does not matter
    let xs_rev: Vec<ComplexFloat> = xs.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::sum_prec_round(&xs_rev, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    match xs.len() {
        0 => assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&ComplexFloat::ZERO)
        ),
        1 => {
            let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_complex_float_prec_round_ref(
                &xs[0], prec_re, prec_im, rm_re, rm_im,
            );
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        2 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].add_prec_round_ref_ref(&xs[1], prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        _ => {}
    }
}

#[test]
fn sum_prec_round_properties() {
    complex_float_vec_part_precs_and_rms_gen_var_1().test_properties(sum_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sum_prec_helper((xs, prec_re, prec_im): (Vec<ComplexFloat>, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::sum_prec(&xs, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::sum_prec_round(&xs, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_sum(&xs) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
            exact, prec_re, prec_im, Nearest, Nearest,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sum_prec_round(
        &xs.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        prec_re,
        prec_im,
        Nearest,
        Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the order does not matter
    let xs_rev: Vec<ComplexFloat> = xs.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::sum_prec(&xs_rev, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    match xs.len() {
        0 => assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&ComplexFloat::ZERO)
        ),
        1 => {
            let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_complex_float_prec_round_ref(
                &xs[0], prec_re, prec_im, Nearest, Nearest,
            );
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        2 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].add_prec_round_ref_ref(&xs[1], prec_re, prec_im, Nearest, Nearest);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        _ => {}
    }
}

#[test]
fn sum_prec_properties() {
    complex_float_vec_part_precs_gen().test_properties(sum_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sum_round_helper((xs, rm_re, rm_im): (Vec<ComplexFloat>, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = ComplexFloat::sum_round(&xs, rm_re, rm_im);
    assert!(z.is_valid());
    let prec_re = xs
        .iter()
        .map(|w| w.real.significant_bits())
        .max()
        .unwrap_or(1);
    let prec_im = xs
        .iter()
        .map(|w| w.imaginary.significant_bits())
        .max()
        .unwrap_or(1);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::sum_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_sum(&xs) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sum_prec_round(
        &xs.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the order does not matter
    let xs_rev: Vec<ComplexFloat> = xs.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::sum_round(&xs_rev, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    match xs.len() {
        0 => assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&ComplexFloat::ZERO)
        ),
        1 => {
            let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_complex_float_prec_round_ref(
                &xs[0], prec_re, prec_im, rm_re, rm_im,
            );
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        2 => {
            let (z_alt, o_re_alt, o_im_alt) =
                xs[0].add_prec_round_ref_ref(&xs[1], prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        _ => {}
    }
}

#[test]
fn sum_round_properties() {
    complex_float_vec_rms_gen_var_1().test_properties(sum_round_helper);
}

#[test]
fn test_sum() {
    let test = |xs: &[&str], out: &str| {
        let xs = parse(xs);
        for z in [xs.iter().sum::<ComplexFloat>(), xs.into_iter().sum::<ComplexFloat>()] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        "0.1295129210#27+0.9233109057#27i",
    );
    test(&[], "0.0");
    test(&["0.0"], "0.0");
    test(&["-0.0-0.0i"], "-0.0-0.0i");
    test(&["-0.0-0.0i", "-0.0-0.0i"], "-0.0-0.0i");
    test(&["-0.0-0.0i", "0.0"], "0.0");
    test(&["1.5-2.0i"], "1.5#2-2.0#1i");
    test(&["1.5-2.0i", "-1.5+2.0i"], "0.0");
    test(&["1.5-2.0i", "2.0i", "-1.5"], "0.0");
    test(&["Infinity", "-Infinity*i"], "Infinity-Infinity*i");
    test(&["Infinity", "-Infinity+1.0i"], "NaN+1.0#1i");
    test(&["NaN", "1.0i"], "NaN+1.0#1i");
    test(&["Infinity+NaN*i", "1.0"], "Infinity+NaN*i");
    test(
        &["1.0e100", "1.0-1.0e100i", "-1.0e100+1.0i", "1.0e100i"],
        "1.000#7+1.000#7i",
    );
}

#[test]
fn sum_properties() {
    complex_float_vec_gen().test_properties(|xs| {
        let z = xs.iter().sum::<ComplexFloat>();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&xs.iter().cloned().sum::<ComplexFloat>()),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::sum_round(&xs, Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

fn parse_16(xs: &[&str]) -> Vec<ComplexFloat> {
    xs.iter()
        .map(|s| ComplexFloat::from_string_base(16, s).unwrap())
        .collect()
}

#[test]
fn sum_extreme() {
    let test = |xs: &[&str], rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let xs = parse_16(xs);
        let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, 10, 5, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["7.0E+268435455", "7.0E+268435455", "-7.0E+268435455"],
        Floor,
        Ceiling,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455", "-7.0E+268435455"],
        Ceiling,
        Floor,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455", "-7.0E+268435455"],
        Down,
        Up,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455", "-7.0E+268435455"],
        Up,
        Down,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455", "-7.0E+268435455"],
        Nearest,
        Nearest,
        "7.00E+268435455",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455+7.0E+268435455i"],
        Floor,
        Ceiling,
        "7.feE+268435455+7.0E+268435455i",
        Less,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455+7.0E+268435455i"],
        Ceiling,
        Floor,
        "Infinity+7.0E+268435455i",
        Greater,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455+7.0E+268435455i"],
        Down,
        Up,
        "7.feE+268435455+7.0E+268435455i",
        Less,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455+7.0E+268435455i"],
        Up,
        Down,
        "Infinity+7.0E+268435455i",
        Greater,
        Equal,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455+7.0E+268435455i"],
        Nearest,
        Nearest,
        "Infinity+7.0E+268435455i",
        Greater,
        Equal,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456-1.0E-268435456i", "1.0E+268435455"],
        Floor,
        Ceiling,
        "1.000E+268435455-1.0E-268435456i",
        Less,
        Equal,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456-1.0E-268435456i", "1.0E+268435455"],
        Ceiling,
        Floor,
        "1.008E+268435455-1.0E-268435456i",
        Greater,
        Equal,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456-1.0E-268435456i", "1.0E+268435455"],
        Down,
        Up,
        "1.000E+268435455-1.0E-268435456i",
        Less,
        Equal,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456-1.0E-268435456i", "1.0E+268435455"],
        Up,
        Down,
        "1.008E+268435455-1.0E-268435456i",
        Greater,
        Equal,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456-1.0E-268435456i", "1.0E+268435455"],
        Nearest,
        Nearest,
        "1.000E+268435455-1.0E-268435456i",
        Less,
        Equal,
    );
}

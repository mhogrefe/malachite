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
    complex_float_vec_pair_gen, complex_float_vec_pair_part_precs_and_rms_gen_var_1,
    complex_float_vec_pair_part_precs_gen, complex_float_vec_pair_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

fn parse(xs: &[&str]) -> Vec<ComplexFloat> {
    xs.iter()
        .map(|s| ComplexFloat::from_str(s).unwrap())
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
            ComplexFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "8.0#1-8.0#1i",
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
        "16.0#1-16.0#1i",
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
        "8.0#1-16.0#1i",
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
        "16.0#1-8.0#1i",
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
        "8.0#1-8.0#1i",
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
        "8.0#1-10.597833916544914245605468750000#100i",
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
        "16.0#1-10.597833916544914245605468750000#100i",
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
        "8.0#1-10.597833916544914245605468750000#100i",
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
        "16.0#1-10.597833916544914245605468750000#100i",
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
        "8.0#1-10.597833916544914245605468750000#100i",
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
        "8.2751792073249816894531250000000#100-8.0#1i",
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
        "8.2751792073249816894531250000000#100-16.0#1i",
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
        "8.2751792073249816894531250000000#100-16.0#1i",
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
        "8.2751792073249816894531250000000#100-8.0#1i",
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
        "8.2751792073249816894531250000000#100-8.0#1i",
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
        "8.2751770#20-10.597833916544914#53i",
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
        "8.2751923#20-10.597833916544914#53i",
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
        "8.2751770#20-10.597833916544914#53i",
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
        "8.2751923#20-10.597833916544914#53i",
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
        "8.2751770#20-10.597833916544914#53i",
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
        "2.00#5i",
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
        "2.0000#10-0.0i",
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
        "-0.0-0.0i",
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
        "-0.0i",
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
        "1.0000#10+1.00#5i",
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
        "-0.0",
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
        "-0.0+2.00#5i",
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
        "2.0000#10",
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
        "-0.0",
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
        "-0.0",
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
        "-0.0",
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
        "1.0000#10+1.00#5i",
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
        "-5.0#3+10.0#4i",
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
        let (z, o_re, o_im) = ComplexFloat::dot_prec(&xs, &ys, prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        1,
        "8.0#1-8.0#1i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        1,
        100,
        "8.0#1-10.597833916544914245605468750000#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        100,
        1,
        "8.2751792073249816894531250000000#100-8.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        20,
        53,
        "8.2751770#20-10.597833916544914#53i",
        Less,
        Equal,
    );
    test(&[], &[], 10, 5, "0.0", Equal, Equal);
    test(&["0.0"], &["0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["1.0+1.0i"], &["1.0+1.0i"], 10, 5, "2.00#5i", Equal, Equal);
    test(
        &["1.0+1.0i"],
        &["1.0-1.0i"],
        10,
        5,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(&["-0.0"], &["1.0+1.0i"], 10, 5, "-0.0", Equal, Equal);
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
        "1.0000#10+1.00#5i",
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
fn test_dot_round() {
    let test = |xs: &[&str],
                ys: &[&str],
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let xs = parse(xs);
        let ys = parse(ys);
        let (z, o_re, o_im) = ComplexFloat::dot_round(&xs, &ys, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        Floor,
        Ceiling,
        "8.275179148#27-10.59783387#27i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        Ceiling,
        Floor,
        "8.275179267#27-10.59783399#27i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        Down,
        Up,
        "8.275179148#27-10.59783399#27i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        Up,
        Down,
        "8.275179267#27-10.59783387#27i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        Nearest,
        Nearest,
        "8.275179148#27-10.59783387#27i",
        Less,
        Greater,
    );
    test(&[], &[], Nearest, Floor, "0.0", Equal, Equal);
    test(&["0.0"], &["0.0"], Nearest, Floor, "0.0", Equal, Equal);
    test(
        &["1.0+1.0i"],
        &["1.0+1.0i"],
        Nearest,
        Floor,
        "2.0#1i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i"],
        &["1.0-1.0i"],
        Nearest,
        Floor,
        "2.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0"],
        &["1.0+1.0i"],
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity"],
        &["1.0+1.0i"],
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity+NaN*i"],
        &["1.0"],
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0", "2.0i"],
        &["2.0", "1.0i"],
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "1.0"],
        &["3.0+4.0i", "5.0-10.0i"],
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0e100", "1.0", "-1.0e100"],
        &["1.0", "1.0+1.0i", "1.0"],
        Nearest,
        Floor,
        "1.000#7+1.000#7i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "-Infinity"],
        &["1.0", "1.0"],
        Nearest,
        Floor,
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
    ComplexFloat::dot_prec_round(&xs, &ys, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_prec_round(&xs, &ys, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_3() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_prec_round(&xs, &ys, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_4() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_prec_round(&xs, &ys, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn dot_prec_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_prec(&xs, &ys, 0, 10);
}

#[test]
#[should_panic]
fn dot_prec_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_prec(&xs, &ys, 10, 0);
}

#[test]
#[should_panic]
fn dot_round_fail_1() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_round(&xs, &ys, Exact, Floor);
}

#[test]
#[should_panic]
fn dot_round_fail_2() {
    let xs = parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]);
    let ys = parse(&["1.0+2.0i", "-0.5-1.5i", "3.0i"]);
    ComplexFloat::dot_round(&xs, &ys, Floor, Exact);
}

#[test]
#[should_panic]
fn dot_prec_round_fail_length() {
    ComplexFloat::dot_prec_round(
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
    ComplexFloat::dot_prec(&parse(&["1.0", "2.0"]), &parse(&["1.0"]), 10, 10);
}

#[test]
#[should_panic]
fn dot_round_fail_length() {
    ComplexFloat::dot_round(&parse(&["1.0", "2.0"]), &parse(&["1.0"]), Floor, Floor);
}

#[test]
#[should_panic]
fn dot_fail_length() {
    ComplexFloat::dot(&parse(&["1.0", "2.0"]), &parse(&["1.0"]));
}

// The exact result, if all the parts are finite.
fn exact_dot(xs: &[ComplexFloat], ys: &[ComplexFloat]) -> Option<GaussianRational> {
    let mut sum = GaussianRational::ZERO;
    for (x, y) in xs.iter().zip(ys) {
        sum += GaussianRational::try_from(x).ok()? * GaussianRational::try_from(y).ok()?;
    }
    Some(sum)
}

#[allow(clippy::needless_pass_by_value)]
fn dot_prec_round_helper(
    (xs, ys, prec_re, prec_im, rm_re, rm_im): (
        Vec<ComplexFloat>,
        Vec<ComplexFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_dot(&xs, &ys) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::dot_prec_round(
        &xs.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        &ys.iter()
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
    let ys_rev: Vec<ComplexFloat> = ys.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::dot_prec_round(&xs_rev, &ys_rev, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - commutative
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::dot_prec_round(&ys, &xs, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn dot_prec_round_properties() {
    complex_float_vec_pair_part_precs_and_rms_gen_var_1().test_properties(dot_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn dot_prec_helper((xs, ys, prec_re, prec_im): (Vec<ComplexFloat>, Vec<ComplexFloat>, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::dot_prec(&xs, &ys, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::dot_prec_round(&xs, &ys, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_dot(&xs, &ys) {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
            exact, prec_re, prec_im, Nearest, Nearest,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::dot_prec_round(
        &xs.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        &ys.iter()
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
    let ys_rev: Vec<ComplexFloat> = ys.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_prec(&xs_rev, &ys_rev, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - commutative
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_prec(&ys, &xs, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn dot_prec_properties() {
    complex_float_vec_pair_part_precs_gen().test_properties(dot_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn dot_round_helper(
    (xs, ys, rm_re, rm_im): (
        Vec<ComplexFloat>,
        Vec<ComplexFloat>,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::dot_round(&xs, &ys, rm_re, rm_im);
    assert!(z.is_valid());
    let prec = xs
        .iter()
        .chain(&ys)
        .map(|w| max(w.real.significant_bits(), w.imaginary.significant_bits()))
        .max()
        .unwrap_or(1);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::dot_prec_round(&xs, &ys, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_dot(&xs, &ys) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec, prec, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::dot_prec_round(
        &xs.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        &ys.iter()
            .map(ComplexBigExponentFloat::from)
            .collect::<Vec<_>>(),
        prec,
        prec,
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
    let ys_rev: Vec<ComplexFloat> = ys.iter().rev().cloned().collect();
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_round(&xs_rev, &ys_rev, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - commutative
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::dot_round(&ys, &xs, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn dot_round_properties() {
    complex_float_vec_pair_rms_gen_var_1().test_properties(dot_round_helper);
}

#[test]
fn test_dot() {
    let test = |xs: &[&str], ys: &[&str], out: &str| {
        let xs = parse(xs);
        let ys = parse(ys);
        let z = ComplexFloat::dot(&xs, &ys);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        &["1.0+2.0i", "-0.5-1.5i", "3.0i"],
        "8.275179148#27-10.59783387#27i",
    );
    test(&[], &[], "0.0");
    test(&["0.0"], &["0.0"], "0.0");
    test(&["1.0+1.0i"], &["1.0+1.0i"], "2.0#1i");
    test(&["1.0+1.0i"], &["1.0-1.0i"], "2.0#1");
    test(&["-0.0"], &["1.0+1.0i"], "-0.0");
    test(&["Infinity"], &["1.0+1.0i"], "Infinity+Infinity*i");
    test(&["Infinity+NaN*i"], &["1.0"], "NaN+NaN*i");
    test(&["1.0", "2.0i"], &["2.0", "1.0i"], "0.0");
    test(&["1.0+2.0i", "1.0"], &["3.0+4.0i", "5.0-10.0i"], "0.0");
    test(
        &["1.0e100", "1.0", "-1.0e100"],
        &["1.0", "1.0+1.0i", "1.0"],
        "1.000#7+1.000#7i",
    );
    test(&["Infinity", "-Infinity"], &["1.0", "1.0"], "NaN+NaN*i");
}

#[test]
fn dot_properties() {
    complex_float_vec_pair_gen().test_properties(|(xs, ys)| {
        let z = ComplexFloat::dot(&xs, &ys);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::dot_round(&xs, &ys, Nearest, Nearest).0),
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
        let (z, o_re, o_im) = ComplexFloat::dot_prec_round(&xs, &ys, 10, 5, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["7.0E+268435455", "7.0E+268435455i"],
        &["2.0+2.0i", "2.0-2.0i"],
        Floor,
        Ceiling,
        "7.feE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455i"],
        &["2.0+2.0i", "2.0-2.0i"],
        Ceiling,
        Floor,
        "Infinity+7.cE+268435455i",
        Greater,
        Less,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455i"],
        &["2.0+2.0i", "2.0-2.0i"],
        Down,
        Up,
        "7.feE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455i"],
        &["2.0+2.0i", "2.0-2.0i"],
        Up,
        Down,
        "Infinity+7.cE+268435455i",
        Greater,
        Less,
    );
    test(
        &["7.0E+268435455", "7.0E+268435455i"],
        &["2.0+2.0i", "2.0-2.0i"],
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        &["7.0E+268435455+7.0E+268435455i"],
        &["7.0E+268435455-7.0E+268435455i"],
        Floor,
        Ceiling,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        &["7.0E+268435455+7.0E+268435455i"],
        &["7.0E+268435455-7.0E+268435455i"],
        Ceiling,
        Floor,
        "Infinity-0.0i",
        Greater,
        Equal,
    );
    test(
        &["7.0E+268435455+7.0E+268435455i"],
        &["7.0E+268435455-7.0E+268435455i"],
        Down,
        Up,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        &["7.0E+268435455+7.0E+268435455i"],
        &["7.0E+268435455-7.0E+268435455i"],
        Up,
        Down,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        &["7.0E+268435455+7.0E+268435455i"],
        &["7.0E+268435455-7.0E+268435455i"],
        Nearest,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        &["1.0E-268435456+1.0E-268435456i"],
        &["0.8"],
        Floor,
        Ceiling,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        &["1.0E-268435456+1.0E-268435456i"],
        &["0.8"],
        Ceiling,
        Floor,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        &["1.0E-268435456+1.0E-268435456i"],
        &["0.8"],
        Down,
        Up,
        "1.0E-268435456i",
        Less,
        Greater,
    );
    test(
        &["1.0E-268435456+1.0E-268435456i"],
        &["0.8"],
        Up,
        Down,
        "1.000E-268435456",
        Greater,
        Less,
    );
    test(
        &["1.0E-268435456+1.0E-268435456i"],
        &["0.8"],
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        &["1.0E-200000000"],
        &["1.0E-200000000-1.0E-200000000i"],
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        &["1.0E-200000000"],
        &["1.0E-200000000-1.0E-200000000i"],
        Ceiling,
        Floor,
        "1.000E-268435456-1.0E-268435456i",
        Greater,
        Less,
    );
    test(
        &["1.0E-200000000"],
        &["1.0E-200000000-1.0E-200000000i"],
        Down,
        Up,
        "-1.0E-268435456i",
        Less,
        Less,
    );
    test(
        &["1.0E-200000000"],
        &["1.0E-200000000-1.0E-200000000i"],
        Up,
        Down,
        "1.000E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        &["1.0E-200000000"],
        &["1.0E-200000000-1.0E-200000000i"],
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
}

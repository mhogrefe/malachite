// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_vec_gen, complex_float_vec_part_precs_and_rms_gen_var_2,
    complex_float_vec_part_precs_gen, complex_float_vec_rms_gen_var_2,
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
fn test_product_prec_round() {
    let test = |xs: &[&str],
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let (z, o_re, o_im) =
            ComplexFloat::product_prec_round(&parse(xs), prec_re, prec_im, rm_re, rm_im);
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
        "-16.0#1+16.0#1i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Ceiling,
        Floor,
        "-8.0#1+8.0#1i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Down,
        Up,
        "-8.0#1+16.0#1i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Up,
        Down,
        "-16.0#1+8.0#1i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Nearest,
        Nearest,
        "-16.0#1+8.0#1i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Floor,
        Ceiling,
        "-16.0#1+9.0312647930805382760288200920710#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Ceiling,
        Floor,
        "-8.0#1+9.0312647930805382760288200920710#100i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Down,
        Up,
        "-8.0#1+9.0312647930805382760288200920710#100i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Up,
        Down,
        "-16.0#1+9.0312647930805382760288200920710#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Nearest,
        Nearest,
        "-16.0#1+9.0312647930805382760288200920710#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Floor,
        Ceiling,
        "-13.181812288144937563523503139490#100+16.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Ceiling,
        Floor,
        "-13.181812288144937563523503139490#100+8.0#1i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Down,
        Up,
        "-13.181812288144937563523503139490#100+16.0#1i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Up,
        Down,
        "-13.181812288144937563523503139490#100+8.0#1i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Nearest,
        Nearest,
        "-13.181812288144937563523503139490#100+8.0#1i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Floor,
        Ceiling,
        "-13.181824#20+9.0312647930805383#53i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Ceiling,
        Floor,
        "-13.181808#20+9.0312647930805365#53i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Down,
        Up,
        "-13.181808#20+9.0312647930805383#53i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Up,
        Down,
        "-13.181824#20+9.0312647930805365#53i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Nearest,
        Nearest,
        "-13.181808#20+9.0312647930805383#53i",
        Greater,
        Greater,
    );
    test(&[], 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(&[], 10, 5, Floor, Up, "1.0000#10", Equal, Equal);
    test(&["NaN"], 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(&["NaN"], 10, 5, Floor, Up, "NaN", Equal, Equal);
    test(
        &["Infinity-2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.00#5i",
        Equal,
        Equal,
    );
    test(
        &["Infinity-2.0i"],
        10,
        5,
        Floor,
        Up,
        "Infinity-2.00#5i",
        Equal,
        Equal,
    );
    test(
        &["NaN", "2.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(&["NaN", "2.0"], 10, 5, Floor, Up, "NaN+NaN*i", Equal, Equal);
    test(
        &["Infinity", "0.33333333-2.7182818i", "NaN*i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "0.33333333-2.7182818i", "NaN*i"],
        10,
        5,
        Floor,
        Up,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i"],
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10-2.75#5i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i"],
        10,
        5,
        Floor,
        Up,
        "0.33301#10-2.75#5i",
        Less,
        Less,
    );
    test(&["-0.0"], 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test(&["-0.0"], 10, 5, Floor, Up, "-0.0", Equal, Equal);
    test(&["0.0-0.0i"], 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(&["0.0-0.0i"], 10, 5, Floor, Up, "-0.0i", Equal, Equal);
    test(
        &["1.0", "-1.0"],
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0", "-1.0"],
        10,
        5,
        Floor,
        Up,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        10,
        5,
        Nearest,
        Floor,
        "16.000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        10,
        5,
        Floor,
        Up,
        "16.000#10",
        Equal,
        Equal,
    );
    test(
        &["3.0+4.0i", "3.0-4.0i"],
        10,
        5,
        Nearest,
        Floor,
        "25.000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        &["3.0+4.0i", "3.0-4.0i"],
        10,
        5,
        Floor,
        Up,
        "25.000#10",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-3.0000#10+4.00#5i",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        10,
        5,
        Floor,
        Up,
        "-3.0000#10+4.00#5i",
        Equal,
        Equal,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        10,
        5,
        Nearest,
        Floor,
        "-0.99414#10+0.406#5i",
        Less,
        Less,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        10,
        5,
        Floor,
        Up,
        "-0.99414#10+0.422#5i",
        Less,
        Greater,
    );
    test(
        &["2.0", "-0.0i", "3.0+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["2.0", "-0.0i", "3.0+1.0i"],
        10,
        5,
        Floor,
        Up,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["0.0", "1.0+1.0i", "-1.0"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "1.0+1.0i", "-1.0"],
        10,
        5,
        Floor,
        Up,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-1.0i", "2.0"],
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-1.0i", "2.0"],
        10,
        5,
        Floor,
        Up,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        10,
        5,
        Floor,
        Up,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        10,
        5,
        Floor,
        Up,
        "-2.0000#10",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "1.0+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "1.0+1.0i"],
        10,
        5,
        Floor,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "0.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "0.0"],
        10,
        5,
        Floor,
        Up,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "Infinity+Infinity*i", "2.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "Infinity+Infinity*i", "2.0"],
        10,
        5,
        Floor,
        Up,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "1.0-1.0i", "Infinity+NaN*i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "1.0-1.0i", "Infinity+NaN*i"],
        10,
        5,
        Floor,
        Up,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0-1.0i", "2.0+1.0i", "-Infinity*i"],
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0-1.0i", "2.0+1.0i", "-Infinity*i"],
        10,
        5,
        Floor,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["3.0+1.0i", "Infinity+Infinity*i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["3.0+1.0i", "Infinity+Infinity*i"],
        10,
        5,
        Floor,
        Up,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["NaN", "1.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(&["NaN", "1.0"], 10, 5, Floor, Up, "NaN+NaN*i", Equal, Equal);
    test(
        &["NaN+NaN*i", "0.0"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["NaN+NaN*i", "0.0"],
        10,
        5,
        Floor,
        Up,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+NaN*i", "Infinity-2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+NaN*i", "Infinity-2.0i"],
        10,
        5,
        Floor,
        Up,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "Infinity*i", "Infinity+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "Infinity*i", "Infinity+1.0i"],
        10,
        5,
        Floor,
        Up,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "Infinity-Infinity*i"],
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "Infinity-Infinity*i"],
        10,
        5,
        Floor,
        Up,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-0.063110#10-0.117#5i",
        Less,
        Less,
    );
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        10,
        5,
        Floor,
        Up,
        "-0.063110#10-0.117#5i",
        Less,
        Less,
    );
    test(&[], 1, 1, Exact, Exact, "1.0#1", Equal, Equal);
    test(
        &["1.0+1.0i", "1.0+1.0i"],
        1,
        1,
        Exact,
        Exact,
        "2.0#1i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "0.0"],
        1,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(&["0.0"], 1, 1, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_product_prec() {
    let test = |xs: &[&str],
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let (z, o_re, o_im) = ComplexFloat::product_prec(&parse(xs), prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        "-16.0#1+8.0#1i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        "-16.0#1+9.0312647930805382760288200920710#100i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        "-13.181812288144937563523503139490#100+8.0#1i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        "-13.181808#20+9.0312647930805383#53i",
        Greater,
        Greater,
    );
    test(&[], 10, 5, "1.0000#10", Equal, Equal);
    test(&["NaN"], 10, 5, "NaN", Equal, Equal);
    test(&["Infinity-2.0i"], 10, 5, "Infinity-2.00#5i", Equal, Equal);
    test(&["NaN", "2.0"], 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        &["Infinity", "0.33333333-2.7182818i", "NaN*i"],
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i"],
        10,
        5,
        "0.33350#10-2.75#5i",
        Greater,
        Less,
    );
    test(&["-0.0"], 10, 5, "-0.0", Equal, Equal);
    test(&["0.0-0.0i"], 10, 5, "-0.0i", Equal, Equal);
    test(&["1.0", "-1.0"], 10, 5, "-1.0000#10", Equal, Equal);
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        10,
        5,
        "16.000#10",
        Equal,
        Equal,
    );
    test(&["3.0+4.0i", "3.0-4.0i"], 10, 5, "25.000#10", Equal, Equal);
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        10,
        5,
        "-3.0000#10+4.00#5i",
        Equal,
        Equal,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        10,
        5,
        "-0.99414#10+0.422#5i",
        Less,
        Greater,
    );
    test(&["2.0", "-0.0i", "3.0+1.0i"], 10, 5, "0.0", Equal, Equal);
    test(&["0.0", "1.0+1.0i", "-1.0"], 10, 5, "-0.0", Equal, Equal);
    test(&["-0.0-0.0i", "-1.0i", "2.0"], 10, 5, "-0.0", Equal, Equal);
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        10,
        5,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        10,
        5,
        "-2.0000#10",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "1.0+1.0i"],
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(&["Infinity", "0.0"], 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        &["1.0+1.0i", "Infinity+Infinity*i", "2.0"],
        10,
        5,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "1.0-1.0i", "Infinity+NaN*i"],
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0-1.0i", "2.0+1.0i", "-Infinity*i"],
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["3.0+1.0i", "Infinity+Infinity*i"],
        10,
        5,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(&["NaN", "1.0"], 10, 5, "NaN+NaN*i", Equal, Equal);
    test(&["NaN+NaN*i", "0.0"], 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        &["1.0+NaN*i", "Infinity-2.0i"],
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "Infinity*i", "Infinity+1.0i"],
        10,
        5,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "Infinity-Infinity*i"],
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        10,
        5,
        "-0.063110#10-0.117#5i",
        Less,
        Less,
    );
}

#[test]
fn test_product_round() {
    let test = |xs: &[&str], rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let (z, o_re, o_im) = ComplexFloat::product_round(&parse(xs), rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Floor,
        Ceiling,
        "-13.18181241#27+9.031264901#27i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Ceiling,
        Floor,
        "-13.18181229#27+9.031264782#27i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Down,
        Up,
        "-13.18181229#27+9.031264901#27i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Up,
        Down,
        "-13.18181241#27+9.031264782#27i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        Nearest,
        Nearest,
        "-13.18181229#27+9.031264782#27i",
        Greater,
        Less,
    );
    test(&[], Nearest, Floor, "1.0#1", Equal, Equal);
    test(&[], Floor, Up, "1.0#1", Equal, Equal);
    test(&["NaN"], Nearest, Floor, "NaN", Equal, Equal);
    test(&["NaN"], Floor, Up, "NaN", Equal, Equal);
    test(
        &["Infinity-2.0i"],
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Equal,
    );
    test(
        &["Infinity-2.0i"],
        Floor,
        Up,
        "Infinity-2.0#1i",
        Equal,
        Equal,
    );
    test(&["NaN", "2.0"], Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(&["NaN", "2.0"], Floor, Up, "NaN+NaN*i", Equal, Equal);
    test(
        &["Infinity", "0.33333333-2.7182818i", "NaN*i"],
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "0.33333333-2.7182818i", "NaN*i"],
        Floor,
        Up,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i"],
        Nearest,
        Floor,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i"],
        Floor,
        Up,
        "0.3333333284#27-2.718281806#27i",
        Equal,
        Equal,
    );
    test(&["-0.0"], Nearest, Floor, "-0.0", Equal, Equal);
    test(&["-0.0"], Floor, Up, "-0.0", Equal, Equal);
    test(&["0.0-0.0i"], Nearest, Floor, "-0.0i", Equal, Equal);
    test(&["0.0-0.0i"], Floor, Up, "-0.0i", Equal, Equal);
    test(
        &["1.0", "-1.0"],
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(&["1.0", "-1.0"], Floor, Up, "-1.0#1", Equal, Equal);
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        Nearest,
        Floor,
        "16.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        Floor,
        Up,
        "16.0#1",
        Equal,
        Equal,
    );
    test(
        &["3.0+4.0i", "3.0-4.0i"],
        Nearest,
        Floor,
        "24.0#2-0.0i",
        Less,
        Equal,
    );
    test(&["3.0+4.0i", "3.0-4.0i"], Floor, Up, "24.0#2", Less, Equal);
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        Nearest,
        Floor,
        "-4.0#1+4.0#1i",
        Less,
        Equal,
    );
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        Floor,
        Up,
        "-4.0#1+4.0#1i",
        Less,
        Equal,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        Nearest,
        Floor,
        "-1.00#4+0.406#4i",
        Less,
        Less,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        Floor,
        Up,
        "-1.00#4+0.438#4i",
        Less,
        Greater,
    );
    test(
        &["2.0", "-0.0i", "3.0+1.0i"],
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["2.0", "-0.0i", "3.0+1.0i"],
        Floor,
        Up,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["0.0", "1.0+1.0i", "-1.0"],
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "1.0+1.0i", "-1.0"],
        Floor,
        Up,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-1.0i", "2.0"],
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-1.0i", "2.0"],
        Floor,
        Up,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        Floor,
        Up,
        "-1.0#1",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        Nearest,
        Floor,
        "-2.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        Floor,
        Up,
        "-2.0#1",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "1.0+1.0i"],
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "1.0+1.0i"],
        Floor,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "0.0"],
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(&["Infinity", "0.0"], Floor, Up, "NaN+NaN*i", Equal, Equal);
    test(
        &["1.0+1.0i", "Infinity+Infinity*i", "2.0"],
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "Infinity+Infinity*i", "2.0"],
        Floor,
        Up,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "1.0-1.0i", "Infinity+NaN*i"],
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+1.0i", "1.0-1.0i", "Infinity+NaN*i"],
        Floor,
        Up,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0-1.0i", "2.0+1.0i", "-Infinity*i"],
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["1.0-1.0i", "2.0+1.0i", "-Infinity*i"],
        Floor,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["3.0+1.0i", "Infinity+Infinity*i"],
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["3.0+1.0i", "Infinity+Infinity*i"],
        Floor,
        Up,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(&["NaN", "1.0"], Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(&["NaN", "1.0"], Floor, Up, "NaN+NaN*i", Equal, Equal);
    test(
        &["NaN+NaN*i", "0.0"],
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(&["NaN+NaN*i", "0.0"], Floor, Up, "NaN+NaN*i", Equal, Equal);
    test(
        &["1.0+NaN*i", "Infinity-2.0i"],
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["1.0+NaN*i", "Infinity-2.0i"],
        Floor,
        Up,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "Infinity*i", "Infinity+1.0i"],
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["Infinity", "Infinity*i", "Infinity+1.0i"],
        Floor,
        Up,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "Infinity-Infinity*i"],
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.0", "Infinity-Infinity*i"],
        Floor,
        Up,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        Nearest,
        Floor,
        "-0.0625#4-0.117#4i",
        Greater,
        Less,
    );
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        Floor,
        Up,
        "-0.0703#4-0.117#4i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn product_prec_round_fail_1() {
    ComplexFloat::product_prec_round(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn product_prec_round_fail_2() {
    ComplexFloat::product_prec_round(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn product_prec_round_fail_3() {
    ComplexFloat::product_prec_round(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn product_prec_round_fail_4() {
    ComplexFloat::product_prec_round(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn product_prec_fail_1() {
    ComplexFloat::product_prec(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn product_prec_fail_2() {
    ComplexFloat::product_prec(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn product_round_fail_1() {
    ComplexFloat::product_round(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn product_round_fail_2() {
    ComplexFloat::product_round(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        Floor,
        Exact,
    );
}

fn exact_product(xs: &[ComplexFloat]) -> Option<GaussianRational> {
    let mut product = GaussianRational::ONE;
    for x in xs {
        product *= GaussianRational::try_from(x).ok()?;
    }
    Some(product)
}

#[allow(clippy::needless_pass_by_value)]
fn product_prec_round_helper(
    (xs, prec_re, prec_im, rm_re, rm_im): (Vec<ComplexFloat>, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::product_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    // - rounding the exact result gives the same value, except for the signs of zeros
    if let Some(exact) = exact_product(&xs) {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_gaussian_rational_prec_round(exact, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    if xs
        .iter()
        .all(|x| x.real.is_finite() && x.imaginary.is_finite())
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::product_prec_round(
            &xs.iter()
                .map(ComplexBigExponentFloat::from)
                .collect::<Vec<_>>(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with multiplying from left to right, if that is exact or gives an infinity or a NaN
    if let Some((last, init)) = xs.split_last() {
        let bits = xs
            .iter()
            .map(|x| x.real.significant_bits() + x.imaginary.significant_bits())
            .sum::<u64>()
            + 1;
        let mut product = ComplexFloat::ONE;
        let mut exact = true;
        for (i, x) in init.iter().enumerate() {
            product = if i == 0 {
                x.clone()
            } else {
                let (p, o_re, o_im) = product.mul_prec_ref_ref(x, bits, bits);
                exact &= o_re == Equal && o_im == Equal;
                p
            };
        }
        if exact {
            let (z_alt, o_re_alt, o_im_alt) = if init.is_empty() {
                ComplexFloat::from_complex_float_prec_round_ref(
                    last, prec_re, prec_im, rm_re, rm_im,
                )
            } else {
                product.mul_prec_round_ref_ref(last, prec_re, prec_im, rm_re, rm_im)
            };
            assert_eq!(
                ComparableComplexFloatRef(&z_alt),
                ComparableComplexFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn product_prec_round_properties() {
    complex_float_vec_part_precs_and_rms_gen_var_2().test_properties(product_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn product_prec_helper((xs, prec_re, prec_im): (Vec<ComplexFloat>, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::product_prec(&xs, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::product_prec_round(&xs, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn product_prec_properties() {
    complex_float_vec_part_precs_gen().test_properties(product_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn product_round_helper((xs, rm_re, rm_im): (Vec<ComplexFloat>, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = ComplexFloat::product_round(&xs, rm_re, rm_im);
    assert!(z.is_valid());
    let prec = xs
        .iter()
        .map(|x| max(x.real.significant_bits(), x.imaginary.significant_bits()))
        .max()
        .unwrap_or(1);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::product_prec_round(&xs, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn product_round_properties() {
    complex_float_vec_rms_gen_var_2().test_properties(product_round_helper);
}

#[test]
fn test_product() {
    let test = |xs: &[&str], out: &str| {
        let xs = parse(xs);
        let z = xs.iter().product::<ComplexFloat>();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let z = xs.into_iter().product::<ComplexFloat>();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        "-13.18181229#27+9.031264782#27i",
    );
    test(&[], "1.0#1");
    test(&["NaN"], "NaN");
    test(&["Infinity-2.0i"], "Infinity-2.0#1i");
    test(&["NaN", "2.0"], "NaN+NaN*i");
    test(&["Infinity", "0.33333333-2.7182818i", "NaN*i"], "NaN+NaN*i");
    test(
        &["0.33333333-2.7182818i"],
        "0.3333333284#27-2.718281806#27i",
    );
    test(&["-0.0"], "-0.0");
    test(&["0.0-0.0i"], "-0.0i");
    test(&["1.0", "-1.0"], "-1.0#1");
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        "16.0#1",
    );
    test(&["3.0+4.0i", "3.0-4.0i"], "24.0#2");
    test(&["1.0+2.0i", "2.0-1.0i", "1.0i"], "-4.0#1+4.0#1i");
    test(&["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"], "-1.00#4+0.406#4i");
    test(&["2.0", "-0.0i", "3.0+1.0i"], "0.0");
    test(&["0.0", "1.0+1.0i", "-1.0"], "-0.0");
    test(&["-0.0-0.0i", "-1.0i", "2.0"], "-0.0");
    test(&["1.0-0.0i", "-1.0-0.0i", "1.0"], "-1.0#1");
    test(&["-1.0", "1.0+1.0i", "1.0-1.0i"], "-2.0#1");
    test(&["Infinity", "1.0+1.0i"], "Infinity+Infinity*i");
    test(&["Infinity", "0.0"], "NaN+NaN*i");
    test(
        &["1.0+1.0i", "Infinity+Infinity*i", "2.0"],
        "NaN+Infinity*i",
    );
    test(
        &["1.0+1.0i", "1.0-1.0i", "Infinity+NaN*i"],
        "Infinity+NaN*i",
    );
    test(
        &["1.0-1.0i", "2.0+1.0i", "-Infinity*i"],
        "-Infinity-Infinity*i",
    );
    test(&["3.0+1.0i", "Infinity+Infinity*i"], "NaN+Infinity*i");
    test(&["NaN", "1.0"], "NaN+NaN*i");
    test(&["NaN+NaN*i", "0.0"], "NaN+NaN*i");
    test(&["1.0+NaN*i", "Infinity-2.0i"], "Infinity+NaN*i");
    test(
        &["Infinity", "Infinity*i", "Infinity+1.0i"],
        "NaN+Infinity*i",
    );
    test(&["0.0", "Infinity-Infinity*i"], "NaN+NaN*i");
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        "-0.0625#4-0.117#4i",
    );
}

#[test]
fn product_properties() {
    complex_float_vec_gen().test_properties(|xs| {
        let z = xs.iter().product::<ComplexFloat>();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&xs.iter().cloned().product::<ComplexFloat>()),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::product_round(&xs, Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

// Products that need too much memory when they are computed exactly, or that are close to a number
// with few bits, and other values that need care.
#[test]
fn product_extreme() {
    let test = |xs: &[&str], rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let xs: Vec<ComplexFloat> = xs
            .iter()
            .map(|s| ComplexFloat::from_string_base(16, s).unwrap())
            .collect();
        let (z, o_re, o_im) = ComplexFloat::product_prec_round(&xs, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["1.0+1.0E-100000000i", "1.0+1.0E-100000000i", "1.0+1.0E-100000000i"],
        Floor,
        Ceiling,
        "0.f8+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-100000000i", "1.0+1.0E-100000000i", "1.0+1.0E-100000000i"],
        Ceiling,
        Floor,
        "1.0+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        &["1.0+1.0E-100000000i", "1.0+1.0E-100000000i", "1.0+1.0E-100000000i"],
        Down,
        Up,
        "0.f8+3.00E-100000000i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-100000000i", "1.0+1.0E-100000000i", "1.0+1.0E-100000000i"],
        Up,
        Down,
        "1.0+2.ffE-100000000i",
        Greater,
        Less,
    );
    test(
        &["1.0+1.0E-100000000i", "1.0+1.0E-100000000i", "1.0+1.0E-100000000i"],
        Nearest,
        Nearest,
        "1.0+3.00E-100000000i",
        Greater,
        Greater,
    );
    test(
        &[
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
        ],
        Floor,
        Ceiling,
        "0.f8-3.ffE-100000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
        ],
        Ceiling,
        Floor,
        "1.0-4.00E-100000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
        ],
        Down,
        Up,
        "0.f8-4.00E-100000000i",
        Less,
        Less,
    );
    test(
        &[
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
        ],
        Up,
        Down,
        "1.0-3.ffE-100000000i",
        Greater,
        Greater,
    );
    test(
        &[
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
            "1.0E-100000000+1.0i",
        ],
        Nearest,
        Nearest,
        "1.0-4.00E-100000000i",
        Greater,
        Less,
    );
    test(
        &["1.0E+200000000+1.0i", "1.0E+200000000+1.0i", "1.0E+200000000+1.0i"],
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        &["1.0E+200000000+1.0i", "1.0E+200000000+1.0i", "1.0E+200000000+1.0i"],
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        &["1.0E+200000000+1.0i", "1.0E+200000000+1.0i", "1.0E+200000000+1.0i"],
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        &["1.0E+200000000+1.0i", "1.0E+200000000+1.0i", "1.0E+200000000+1.0i"],
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        &["1.0E+200000000+1.0i", "1.0E+200000000+1.0i", "1.0E+200000000+1.0i"],
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        &["1.0E+200000000", "1.0E-200000000", "1.0+1.0i"],
        Floor,
        Ceiling,
        "1.0+1.000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "1.0E-200000000", "1.0+1.0i"],
        Ceiling,
        Floor,
        "1.0+1.000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "1.0E-200000000", "1.0+1.0i"],
        Down,
        Up,
        "1.0+1.000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "1.0E-200000000", "1.0+1.0i"],
        Up,
        Down,
        "1.0+1.000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "1.0E-200000000", "1.0+1.0i"],
        Nearest,
        Nearest,
        "1.0+1.000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E-200000000+1.0E-200000000i", "1.0E-200000000+1.0E-200000000i"],
        Floor,
        Ceiling,
        "-0.0+1.000E-268435456i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-200000000+1.0E-200000000i", "1.0E-200000000+1.0E-200000000i"],
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Less,
    );
    test(
        &["1.0E-200000000+1.0E-200000000i", "1.0E-200000000+1.0E-200000000i"],
        Down,
        Up,
        "1.000E-268435456i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-200000000+1.0E-200000000i", "1.0E-200000000+1.0E-200000000i"],
        Up,
        Down,
        "0.0",
        Equal,
        Less,
    );
    test(
        &["1.0E-200000000+1.0E-200000000i", "1.0E-200000000+1.0E-200000000i"],
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Less,
    );
    test(
        &["1.0E+200000000", "-1.0E+200000000i", "1.0E-200000000", "3.0"],
        Floor,
        Ceiling,
        "-3.00E+200000000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "-1.0E+200000000i", "1.0E-200000000", "3.0"],
        Ceiling,
        Floor,
        "-3.00E+200000000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "-1.0E+200000000i", "1.0E-200000000", "3.0"],
        Down,
        Up,
        "-3.00E+200000000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "-1.0E+200000000i", "1.0E-200000000", "3.0"],
        Up,
        Down,
        "-3.00E+200000000i",
        Equal,
        Equal,
    );
    test(
        &["1.0E+200000000", "-1.0E+200000000i", "1.0E-200000000", "3.0"],
        Nearest,
        Nearest,
        "-3.00E+200000000i",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "1.0+1.0i", "0.8"],
        Floor,
        Ceiling,
        "3.8E+268435455+3.80E+268435455i",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "1.0+1.0i", "0.8"],
        Ceiling,
        Floor,
        "3.8E+268435455+3.80E+268435455i",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "1.0+1.0i", "0.8"],
        Down,
        Up,
        "3.8E+268435455+3.80E+268435455i",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "1.0+1.0i", "0.8"],
        Up,
        Down,
        "3.8E+268435455+3.80E+268435455i",
        Equal,
        Equal,
    );
    test(
        &["7.0E+268435455", "1.0+1.0i", "0.8"],
        Nearest,
        Nearest,
        "3.8E+268435455+3.80E+268435455i",
        Equal,
        Equal,
    );
    test(
        &["1.0E-268435456", "-1.0i", "0.8"],
        Floor,
        Ceiling,
        "-0.0i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-268435456", "-1.0i", "0.8"],
        Ceiling,
        Floor,
        "-1.000E-268435456i",
        Equal,
        Less,
    );
    test(
        &["1.0E-268435456", "-1.0i", "0.8"],
        Down,
        Up,
        "-1.000E-268435456i",
        Equal,
        Less,
    );
    test(
        &["1.0E-268435456", "-1.0i", "0.8"],
        Up,
        Down,
        "-0.0i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-268435456", "-1.0i", "0.8"],
        Nearest,
        Nearest,
        "-0.0i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456i", "3.0-0.0i"],
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456i", "3.0-0.0i"],
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Less,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456i", "3.0-0.0i"],
        Down,
        Up,
        "1.000E-268435456i",
        Equal,
        Greater,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456i", "3.0-0.0i"],
        Up,
        Down,
        "0.0",
        Equal,
        Less,
    );
    test(
        &["1.0E-268435456", "1.0E-268435456i", "3.0-0.0i"],
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Less,
    );
}

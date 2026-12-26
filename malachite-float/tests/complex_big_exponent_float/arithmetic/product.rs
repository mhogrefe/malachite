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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_vec_gen_var_1,
    complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2,
    complex_big_exponent_float_vec_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

fn parse(xs: &[&str]) -> Vec<ComplexBigExponentFloat> {
    xs.iter()
        .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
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
            ComplexBigExponentFloat::product_prec_round(&parse(xs), prec_re, prec_im, rm_re, rm_im);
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
        "-16.0+16.0i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Ceiling,
        Floor,
        "-8.0+8.0i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Down,
        Up,
        "-8.0+16.0i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Up,
        Down,
        "-16.0+8.0i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        Nearest,
        Nearest,
        "-16.0+8.0i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Floor,
        Ceiling,
        "-16.0+9.031264793080538276028820i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Ceiling,
        Floor,
        "-8.0+9.031264793080538276028820i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Down,
        Up,
        "-8.0+9.031264793080538276028820i",
        Greater,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Up,
        Down,
        "-16.0+9.031264793080538276028820i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        Nearest,
        Nearest,
        "-16.0+9.031264793080538276028820i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Floor,
        Ceiling,
        "-13.18181228814493756352350+16.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Ceiling,
        Floor,
        "-13.18181228814493756352350+8.0i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Down,
        Up,
        "-13.18181228814493756352350+16.0i",
        Equal,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Up,
        Down,
        "-13.18181228814493756352350+8.0i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        Nearest,
        Nearest,
        "-13.18181228814493756352350+8.0i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Floor,
        Ceiling,
        "-13.18182+9.031264793080538i",
        Less,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Ceiling,
        Floor,
        "-13.181808+9.0312647930805365i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Down,
        Up,
        "-13.181808+9.031264793080538i",
        Greater,
        Greater,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Up,
        Down,
        "-13.18182+9.0312647930805365i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        Nearest,
        Nearest,
        "-13.181808+9.031264793080538i",
        Greater,
        Greater,
    );
    test(&[], 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(&[], 10, 5, Floor, Up, "1.0", Equal, Equal);
    test(&["NaN"], 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(&["NaN"], 10, 5, Floor, Up, "NaN", Equal, Equal);
    test(
        &["Infinity-2.0i"],
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.0i",
        Equal,
        Equal,
    );
    test(
        &["Infinity-2.0i"],
        10,
        5,
        Floor,
        Up,
        "Infinity-2.0i",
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
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(
        &["0.33333333-2.7182818i"],
        10,
        5,
        Floor,
        Up,
        "0.3330-2.75i",
        Less,
        Less,
    );
    test(&["-0.0"], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(&["-0.0"], 10, 5, Floor, Up, "0.0", Equal, Equal);
    test(&["0.0-0.0i"], 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(&["0.0-0.0i"], 10, 5, Floor, Up, "0.0", Equal, Equal);
    test(
        &["1.0", "-1.0"],
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test(&["1.0", "-1.0"], 10, 5, Floor, Up, "-1.0", Equal, Equal);
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        10,
        5,
        Nearest,
        Floor,
        "16.0",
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
        "16.0",
        Equal,
        Equal,
    );
    test(
        &["3.0+4.0i", "3.0-4.0i"],
        10,
        5,
        Nearest,
        Floor,
        "25.0",
        Equal,
        Equal,
    );
    test(
        &["3.0+4.0i", "3.0-4.0i"],
        10,
        5,
        Floor,
        Up,
        "25.0",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-3.0+4.0i",
        Equal,
        Equal,
    );
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        10,
        5,
        Floor,
        Up,
        "-3.0+4.0i",
        Equal,
        Equal,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        10,
        5,
        Nearest,
        Floor,
        "-0.9941+0.406i",
        Less,
        Less,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        10,
        5,
        Floor,
        Up,
        "-0.9941+0.422i",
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
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["0.0", "1.0+1.0i", "-1.0"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["0.0", "1.0+1.0i", "-1.0"],
        10,
        5,
        Floor,
        Up,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-1.0i", "2.0"],
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["-0.0-0.0i", "-1.0i", "2.0"],
        10,
        5,
        Floor,
        Up,
        "0.0",
        Equal,
        Equal,
    );
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        10,
        5,
        Nearest,
        Floor,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        10,
        5,
        Floor,
        Up,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        10,
        5,
        Nearest,
        Floor,
        "-2.0",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        10,
        5,
        Floor,
        Up,
        "-2.0",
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
        "-0.063110-0.117i",
        Less,
        Less,
    );
    test(
        &["0.1+0.2i", "0.3-0.4i", "0.5+0.6i", "-0.7+0.8i", "0.9+1.0i"],
        10,
        5,
        Floor,
        Up,
        "-0.063110-0.117i",
        Less,
        Less,
    );
    test(&[], 1, 1, Exact, Exact, "1.0", Equal, Equal);
    test(
        &["1.0+1.0i", "1.0+1.0i"],
        1,
        1,
        Exact,
        Exact,
        "2.0i",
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
        let (z, o_re, o_im) = ComplexBigExponentFloat::product_prec(&parse(xs), prec_re, prec_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        1,
        "-16.0+8.0i",
        Less,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        1,
        100,
        "-16.0+9.031264793080538276028820i",
        Less,
        Equal,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        100,
        1,
        "-13.18181228814493756352350+8.0i",
        Equal,
        Less,
    );
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        20,
        53,
        "-13.181808+9.031264793080538i",
        Greater,
        Greater,
    );
    test(&[], 10, 5, "1.0", Equal, Equal);
    test(&["NaN"], 10, 5, "NaN", Equal, Equal);
    test(&["Infinity-2.0i"], 10, 5, "Infinity-2.0i", Equal, Equal);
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
        "0.33350-2.75i",
        Greater,
        Less,
    );
    test(&["-0.0"], 10, 5, "0.0", Equal, Equal);
    test(&["0.0-0.0i"], 10, 5, "0.0", Equal, Equal);
    test(&["1.0", "-1.0"], 10, 5, "-1.0", Equal, Equal);
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        10,
        5,
        "16.0",
        Equal,
        Equal,
    );
    test(&["3.0+4.0i", "3.0-4.0i"], 10, 5, "25.0", Equal, Equal);
    test(
        &["1.0+2.0i", "2.0-1.0i", "1.0i"],
        10,
        5,
        "-3.0+4.0i",
        Equal,
        Equal,
    );
    test(
        &["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"],
        10,
        5,
        "-0.9941+0.422i",
        Less,
        Greater,
    );
    test(&["2.0", "-0.0i", "3.0+1.0i"], 10, 5, "0.0", Equal, Equal);
    test(&["0.0", "1.0+1.0i", "-1.0"], 10, 5, "0.0", Equal, Equal);
    test(&["-0.0-0.0i", "-1.0i", "2.0"], 10, 5, "0.0", Equal, Equal);
    test(
        &["1.0-0.0i", "-1.0-0.0i", "1.0"],
        10,
        5,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        &["-1.0", "1.0+1.0i", "1.0-1.0i"],
        10,
        5,
        "-2.0",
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
        "-0.063110-0.117i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn product_prec_round_fail_1() {
    ComplexBigExponentFloat::product_prec_round(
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
    ComplexBigExponentFloat::product_prec_round(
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
    ComplexBigExponentFloat::product_prec_round(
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
    ComplexBigExponentFloat::product_prec_round(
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
    ComplexBigExponentFloat::product_prec(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn product_prec_fail_2() {
    ComplexBigExponentFloat::product_prec(
        &parse(&["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]),
        10,
        0,
    );
}

fn exact_product(xs: &[ComplexBigExponentFloat]) -> Option<GaussianRational> {
    let mut product = GaussianRational::ONE;
    for x in xs {
        product *= GaussianRational::try_from(x).ok()?;
    }
    Some(product)
}

#[allow(clippy::needless_pass_by_value)]
fn product_prec_round_helper(
    (xs, prec_re, prec_im, rm_re, rm_im): (
        Vec<ComplexBigExponentFloat>,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::product_prec_round(&xs, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    // - rounding the exact result gives the same value, except for the signs of zeros
    if xs.iter().all(|x| {
        big_exponent_float_exponent_is_small(&x.real)
            && big_exponent_float_exponent_is_small(&x.imaginary)
    }) && let Some(exact) = exact_product(&xs)
    {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                exact, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with multiplying from left to right, if that is exact or gives an infinity or a NaN
    if let Some((last, init)) = xs.split_last()
        && xs.iter().all(|x| {
            big_exponent_float_exponent_is_small(&x.real)
                && big_exponent_float_exponent_is_small(&x.imaginary)
        })
    {
        let bits = xs
            .iter()
            .map(|x| x.real.significant_bits() + x.imaginary.significant_bits())
            .sum::<u64>()
            + 1;
        let mut product = ComplexBigExponentFloat::ONE;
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
                last.clone()
                    .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
            } else {
                product.mul_prec_round_ref_ref(last, prec_re, prec_im, rm_re, rm_im)
            };
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn product_prec_round_properties() {
    complex_big_exponent_float_vec_part_precs_and_rms_gen_var_2()
        .test_properties(product_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn product_prec_helper((xs, prec_re, prec_im): (Vec<ComplexBigExponentFloat>, u64, u64)) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::product_prec(&xs, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::product_prec_round(&xs, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn product_prec_properties() {
    complex_big_exponent_float_vec_part_precs_gen().test_properties(product_prec_helper);
}

#[test]
fn test_product() {
    let test = |xs: &[&str], out: &str| {
        let xs = parse(xs);
        let z = xs.iter().product::<ComplexBigExponentFloat>();
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let z = xs.into_iter().product::<ComplexBigExponentFloat>();
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        &["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"],
        "-13.18181228814493756352350+9.031264793080538276028820i",
    );
    test(&[], "1.0");
    test(&["NaN"], "NaN");
    test(&["Infinity-2.0i"], "Infinity-2.0i");
    test(&["NaN", "2.0"], "NaN+NaN*i");
    test(&["Infinity", "0.33333333-2.7182818i", "NaN*i"], "NaN+NaN*i");
    test(&["0.33333333-2.7182818i"], "0.333333328-2.71828181i");
    test(&["-0.0"], "0.0");
    test(&["0.0-0.0i"], "0.0");
    test(&["1.0", "-1.0"], "-1.0");
    test(
        &[
            "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i", "1.0+1.0i",
            "1.0+1.0i",
        ],
        "16.0",
    );
    test(&["3.0+4.0i", "3.0-4.0i"], "25.0");
    test(&["1.0+2.0i", "2.0-1.0i", "1.0i"], "-3.0+4.0i");
    test(&["0.6+0.8i", "0.6+0.8i", "0.6+0.8i"], "-0.99365+0.41577i");
    test(&["2.0", "-0.0i", "3.0+1.0i"], "0.0");
    test(&["0.0", "1.0+1.0i", "-1.0"], "0.0");
    test(&["-0.0-0.0i", "-1.0i", "2.0"], "0.0");
    test(&["1.0-0.0i", "-1.0-0.0i", "1.0"], "-1.0");
    test(&["-1.0", "1.0+1.0i", "1.0-1.0i"], "-2.0");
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
        "-0.06308293-0.1156743i",
    );
}

#[test]
fn product_properties() {
    complex_big_exponent_float_vec_gen_var_1().test_properties(|xs| {
        let z = xs.iter().product::<ComplexBigExponentFloat>();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(
                &xs.iter().cloned().product::<ComplexBigExponentFloat>()
            ),
            ComparableComplexBigExponentFloatRef(&z)
        );
        // - rounding the exact product
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::product_prec_round(&xs, 10, 20, Nearest, Floor);
        let (z, o_re, o_im) = z.round_to_prec_round(10, 20, Nearest, Floor);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    });
}

// Products that need too much memory when they are computed exactly, or that are close to a number
// with few bits, and other values that need care.
#[test]
fn product_extreme() {
    let test = |xs: &[&str], rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let xs: Vec<ComplexBigExponentFloat> = xs
            .iter()
            .map(|s| ComplexBigExponentFloat::from_string_base(16, s).unwrap())
            .collect();
        let (z, o_re, o_im) = ComplexBigExponentFloat::product_prec_round(&xs, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
        ],
        Floor,
        Ceiling,
        "0.f8+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
        ],
        Ceiling,
        Floor,
        "1.0+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
        ],
        Down,
        Up,
        "0.f8+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
        ],
        Up,
        Down,
        "1.0+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
            "1.0+1.0E-10000000000000000000000i",
        ],
        Nearest,
        Nearest,
        "1.0+3.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-10000000000000000000000i",
            "2.0+1.0E-10000000000000000000000i",
        ],
        Floor,
        Ceiling,
        "2.0+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-10000000000000000000000i",
            "2.0+1.0E-10000000000000000000000i",
        ],
        Ceiling,
        Floor,
        "2.2+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-10000000000000000000000i",
            "2.0+1.0E-10000000000000000000000i",
        ],
        Down,
        Up,
        "2.0+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-10000000000000000000000i",
            "2.0+1.0E-10000000000000000000000i",
        ],
        Up,
        Down,
        "2.2+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-10000000000000000000000i",
            "2.0+1.0E-10000000000000000000000i",
        ],
        Nearest,
        Nearest,
        "2.0+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        &[
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
        ],
        Floor,
        Ceiling,
        "0.f8-3.ffE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
        ],
        Ceiling,
        Floor,
        "1.0-4.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
        ],
        Down,
        Up,
        "0.f8-4.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        &[
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
        ],
        Up,
        Down,
        "1.0-3.ffE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        &[
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
            "1.0E-10000000000000000000000+1.0i",
        ],
        Nearest,
        Nearest,
        "1.0-4.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &["1.0E+10000000000000000000000+1.0i", "1.0E-10000000000000000000000+1.0i", "1.0+1.0i"],
        Floor,
        Ceiling,
        "-1.1E+10000000000000000000000+1.008E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &["1.0E+10000000000000000000000+1.0i", "1.0E-10000000000000000000000+1.0i", "1.0+1.0i"],
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &["1.0E+10000000000000000000000+1.0i", "1.0E-10000000000000000000000+1.0i", "1.0+1.0i"],
        Down,
        Up,
        "-1.0E+10000000000000000000000+1.008E+10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        &["1.0E+10000000000000000000000+1.0i", "1.0E-10000000000000000000000+1.0i", "1.0+1.0i"],
        Up,
        Down,
        "-1.1E+10000000000000000000000+1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        &["1.0E+10000000000000000000000+1.0i", "1.0E-10000000000000000000000+1.0i", "1.0+1.0i"],
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-310000000000000000000000i",
            "1.0+1.0E-710000000000000000000000i",
            "1.0+1.0E-1510000000000000000000000i",
            "1.0-1.0E-3110000000000000000000000i",
        ],
        Floor,
        Ceiling,
        "1.0+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-310000000000000000000000i",
            "1.0+1.0E-710000000000000000000000i",
            "1.0+1.0E-1510000000000000000000000i",
            "1.0-1.0E-3110000000000000000000000i",
        ],
        Ceiling,
        Floor,
        "1.1+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-310000000000000000000000i",
            "1.0+1.0E-710000000000000000000000i",
            "1.0+1.0E-1510000000000000000000000i",
            "1.0-1.0E-3110000000000000000000000i",
        ],
        Down,
        Up,
        "1.0+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-310000000000000000000000i",
            "1.0+1.0E-710000000000000000000000i",
            "1.0+1.0E-1510000000000000000000000i",
            "1.0-1.0E-3110000000000000000000000i",
        ],
        Up,
        Down,
        "1.1+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        &[
            "1.0+1.0E-10000000000000000000000i",
            "1.0-1.0E-310000000000000000000000i",
            "1.0+1.0E-710000000000000000000000i",
            "1.0+1.0E-1510000000000000000000000i",
            "1.0-1.0E-3110000000000000000000000i",
        ],
        Nearest,
        Nearest,
        "1.0+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-30i", "1.0+1.0E-30i", "1.0+1.0E-30i"],
        Floor,
        Ceiling,
        "0.f8+3.0E-30i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-30i", "1.0+1.0E-30i", "1.0+1.0E-30i"],
        Ceiling,
        Floor,
        "1.0+2.ffE-30i",
        Greater,
        Less,
    );
    test(
        &["1.0+1.0E-30i", "1.0+1.0E-30i", "1.0+1.0E-30i"],
        Down,
        Up,
        "0.f8+3.0E-30i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-30i", "1.0+1.0E-30i", "1.0+1.0E-30i"],
        Up,
        Down,
        "1.0+2.ffE-30i",
        Greater,
        Less,
    );
    test(
        &["1.0+1.0E-30i", "1.0+1.0E-30i", "1.0+1.0E-30i"],
        Nearest,
        Nearest,
        "1.0+3.0E-30i",
        Greater,
        Greater,
    );
    test(
        &["1.0+1.0E-5i", "1.0-1.0E-9i", "1.0+1.0E-11i", "1.0+1.0E-13i", "1.0-1.0E-15i"],
        Floor,
        Ceiling,
        "1.0+0.00001i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-5i", "1.0-1.0E-9i", "1.0+1.0E-11i", "1.0+1.0E-13i", "1.0-1.0E-15i"],
        Ceiling,
        Floor,
        "1.1+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        &["1.0+1.0E-5i", "1.0-1.0E-9i", "1.0+1.0E-11i", "1.0+1.0E-13i", "1.0-1.0E-15i"],
        Down,
        Up,
        "1.0+0.00001i",
        Less,
        Greater,
    );
    test(
        &["1.0+1.0E-5i", "1.0-1.0E-9i", "1.0+1.0E-11i", "1.0+1.0E-13i", "1.0-1.0E-15i"],
        Up,
        Down,
        "1.1+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        &["1.0+1.0E-5i", "1.0-1.0E-9i", "1.0+1.0E-11i", "1.0+1.0E-13i", "1.0-1.0E-15i"],
        Nearest,
        Nearest,
        "1.0+0.00001i",
        Less,
        Greater,
    );
    test(
        &["3.8+1.7ai"; 50],
        Floor,
        Ceiling,
        "8.8E+23+1.16E+24i",
        Less,
        Greater,
    );
    test(
        &["3.8+1.7ai"; 50],
        Ceiling,
        Floor,
        "9.0E+23+1.158E+24i",
        Greater,
        Less,
    );
    test(
        &["3.8+1.7ai"; 50],
        Down,
        Up,
        "8.8E+23+1.16E+24i",
        Less,
        Greater,
    );
    test(
        &["3.8+1.7ai"; 50],
        Up,
        Down,
        "9.0E+23+1.158E+24i",
        Greater,
        Less,
    );
    test(
        &["3.8+1.7ai"; 50],
        Nearest,
        Nearest,
        "8.8E+23+1.16E+24i",
        Less,
        Greater,
    );
    test(
        &[
            "1.0+1.0E-100i",
            "1.0+1.0E-200i",
            "1.0+1.0E-400i",
            "1.0+1.0E-800i",
            "1.0+1.0E-1600i",
            "1.0+1.0E-3200i",
            "1.0+1.0E-6400i",
            "1.0+1.0E-12800i",
            "1.0-1.0E-100i",
            "1.0-1.0E-200i",
            "1.0-1.0E-400i",
            "1.0-1.0E-800i",
            "1.0-1.0E-1600i",
            "1.0-1.0E-3200i",
            "1.0-1.0E-6400i",
            "1.0-1.0E-12800i",
        ],
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        &[
            "1.0+1.0E-100i",
            "1.0+1.0E-200i",
            "1.0+1.0E-400i",
            "1.0+1.0E-800i",
            "1.0+1.0E-1600i",
            "1.0+1.0E-3200i",
            "1.0+1.0E-6400i",
            "1.0+1.0E-12800i",
            "1.0-1.0E-100i",
            "1.0-1.0E-200i",
            "1.0-1.0E-400i",
            "1.0-1.0E-800i",
            "1.0-1.0E-1600i",
            "1.0-1.0E-3200i",
            "1.0-1.0E-6400i",
            "1.0-1.0E-12800i",
        ],
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Equal,
    );
    test(
        &[
            "1.0+1.0E-100i",
            "1.0+1.0E-200i",
            "1.0+1.0E-400i",
            "1.0+1.0E-800i",
            "1.0+1.0E-1600i",
            "1.0+1.0E-3200i",
            "1.0+1.0E-6400i",
            "1.0+1.0E-12800i",
            "1.0-1.0E-100i",
            "1.0-1.0E-200i",
            "1.0-1.0E-400i",
            "1.0-1.0E-800i",
            "1.0-1.0E-1600i",
            "1.0-1.0E-3200i",
            "1.0-1.0E-6400i",
            "1.0-1.0E-12800i",
        ],
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        &[
            "1.0+1.0E-100i",
            "1.0+1.0E-200i",
            "1.0+1.0E-400i",
            "1.0+1.0E-800i",
            "1.0+1.0E-1600i",
            "1.0+1.0E-3200i",
            "1.0+1.0E-6400i",
            "1.0+1.0E-12800i",
            "1.0-1.0E-100i",
            "1.0-1.0E-200i",
            "1.0-1.0E-400i",
            "1.0-1.0E-800i",
            "1.0-1.0E-1600i",
            "1.0-1.0E-3200i",
            "1.0-1.0E-6400i",
            "1.0-1.0E-12800i",
        ],
        Up,
        Down,
        "1.1",
        Greater,
        Equal,
    );
    test(
        &[
            "1.0+1.0E-100i",
            "1.0+1.0E-200i",
            "1.0+1.0E-400i",
            "1.0+1.0E-800i",
            "1.0+1.0E-1600i",
            "1.0+1.0E-3200i",
            "1.0+1.0E-6400i",
            "1.0+1.0E-12800i",
            "1.0-1.0E-100i",
            "1.0-1.0E-200i",
            "1.0-1.0E-400i",
            "1.0-1.0E-800i",
            "1.0-1.0E-1600i",
            "1.0-1.0E-3200i",
            "1.0-1.0E-6400i",
            "1.0-1.0E-12800i",
        ],
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
}

// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_float_base_part_precs_gen,
    gaussian_rational_log_base_float_base_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_gaussian_rational_float_base_prec_round() {
    let test = |s,
                base,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let base = Float::from_str(base).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
                &x, &base, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
                x, &base, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Floor,
        Ceiling,
        "-0.25#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Ceiling,
        Floor,
        "-0.12#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Down,
        Up,
        "-0.12#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Up,
        Down,
        "-0.25#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Nearest,
        Nearest,
        "-0.25#1-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Floor,
        Ceiling,
        "-0.25#1-0.83053634370848199809564524787357#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Ceiling,
        Floor,
        "-0.12#1-0.83053634370848199809564524787436#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Down,
        Up,
        "-0.12#1-0.83053634370848199809564524787436#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Up,
        Down,
        "-0.25#1-0.83053634370848199809564524787357#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Nearest,
        Nearest,
        "-0.25#1-0.83053634370848199809564524787436#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Floor,
        Ceiling,
        "-0.20523205677122036778329535064780#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Ceiling,
        Floor,
        "-0.20523205677122036778329535064760#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Down,
        Up,
        "-0.20523205677122036778329535064760#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Up,
        Down,
        "-0.20523205677122036778329535064780#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Nearest,
        Nearest,
        "-0.20523205677122036778329535064780#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.20532#10-0.83053589#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Ceiling,
        Floor,
        "-0.20508#10-0.83053684#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Down,
        Up,
        "-0.20508#10-0.83053684#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Up,
        Down,
        "-0.20532#10-0.83053589#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.20532#10-0.83053589#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Floor,
        Ceiling,
        "-0.20523205677122036778329535064780#100-0.83053634370848199809564524787357#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Ceiling,
        Floor,
        "-0.20523205677122036778329535064760#100-0.83053634370848199809564524787436#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Down,
        Up,
        "-0.20523205677122036778329535064760#100-0.83053634370848199809564524787436#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Up,
        Down,
        "-0.20523205677122036778329535064780#100-0.83053634370848199809564524787357#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Nearest,
        Nearest,
        "-0.20523205677122036778329535064780#100-0.83053634370848199809564524787436#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "3.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.17139#10-0.69270325#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "3.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.17114#10-0.69270325#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.27148#10-1.0979080#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.27148#10-1.0979099#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.27100#10+1.0979099#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.27148#10+1.0979099#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.75",
        10,
        20,
        Floor,
        Ceiling,
        "0.65332#10+2.6453285#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.75",
        10,
        20,
        Nearest,
        Nearest,
        "0.65332#10+2.6453247#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "10.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.081787#10-0.33050346#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "10.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.081665#10-0.33050346#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e30",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0027237#10-0.011016741#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e30",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0027237#10-0.011016741#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e-30",
        10,
        20,
        Floor,
        Ceiling,
        "0.0027199#10+0.011016548#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e-30",
        10,
        20,
        Nearest,
        Nearest,
        "0.0027237#10+0.011016533#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "1.000001",
        10,
        20,
        Floor,
        Ceiling,
        "-1.9738e5#10-797980.00#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.000001",
        10,
        20,
        Nearest,
        Nearest,
        "-1.9712e5#10-797980.00#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "-0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "-0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "NaN",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "NaN",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "25/4",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "25/4",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "8",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-3.0000#10",
        Equal,
        Equal,
    );
    test(
        "8",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-3.0000#10",
        Equal,
        Equal,
    );
    test(
        "8",
        "0.25",
        10,
        20,
        Floor,
        Ceiling,
        "-1.5000#10",
        Equal,
        Equal,
    );
    test(
        "8",
        "0.25",
        10,
        20,
        Nearest,
        Nearest,
        "-1.5000#10",
        Equal,
        Equal,
    );
    test(
        "3+4i",
        "25.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test(
        "3+4i",
        "25.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test(
        "3/5+4i/5",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.3378029#20i",
        Equal,
        Greater,
    );
    test(
        "3/5+4i/5",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.3378048#20i",
        Equal,
        Less,
    );
    test(
        "0",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "0",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test("0", "0.5", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal);
    test(
        "0", "0.5", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test("1", "2.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", "2.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", "0.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", "0.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-1",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "3.4286003#20i",
        Equal,
        Greater,
    );
    test(
        "-1",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-1",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-4.5323563#20i",
        Equal,
        Greater,
    );
    test(
        "-1",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-4.5323639#20i",
        Equal,
        Less,
    );
    test(
        "2",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.75586#10",
        Less,
        Equal,
    );
    test(
        "2",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684#10",
        Greater,
        Equal,
    );
    test(
        "2",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "2",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-2",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.75586#10+3.4286003#20i",
        Less,
        Greater,
    );
    test(
        "-2",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684#10+3.4285965#20i",
        Greater,
        Less,
    );
    test(
        "-2",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10-4.5323563#20i",
        Equal,
        Greater,
    );
    test(
        "-2",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10-4.5323639#20i",
        Equal,
        Less,
    );
    test(
        "i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.7143002#20i",
        Equal,
        Greater,
    );
    test(
        "i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.7142982#20i",
        Equal,
        Less,
    );
    test(
        "i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-2.2661781#20i",
        Equal,
        Greater,
    );
    test(
        "i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-2.2661819#20i",
        Equal,
        Less,
    );
    test(
        "-i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "-i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "-i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "2.2661819#20i",
        Equal,
        Greater,
    );
    test(
        "-i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "2.2661819#20i",
        Equal,
        Greater,
    );
    test(
        "3/5+4i/5",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.0120106#20i",
        Equal,
        Greater,
    );
    test(
        "3/5+4i/5",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.0120106#20i",
        Equal,
        Greater,
    );
    test(
        "-1+i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.37793#10+2.5714493#20i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842#10+2.5714493#20i",
        Greater,
        Greater,
    );
    test(
        "-1+i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50000#10-3.3992691#20i",
        Equal,
        Greater,
    );
    test(
        "-1+i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50000#10-3.3992691#20i",
        Equal,
        Greater,
    );
    test(
        "1/3",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.1992#10",
        Less,
        Equal,
    );
    test(
        "1/3",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.1992#10",
        Less,
        Equal,
    );
    test(
        "1/3",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.5840#10",
        Less,
        Equal,
    );
    test(
        "1/3",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.5859#10",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.1992#10+3.4286003#20i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.1992#10+3.4285965#20i",
        Less,
        Less,
    );
    test(
        "-1/3",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.5840#10-4.5323563#20i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.5859#10-4.5323639#20i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.2539#10-0.11531878#20i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.2559#10-0.11531889#20i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.6602#10+0.15244341#20i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.6602#10+0.15244317#20i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-75.750#10",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-75.625#10",
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "100.00#10",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "100.00#10",
        Equal,
        Equal,
    );
    test(
        "1+i/10000000000",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "5.4528e-21#10+1.0913570e-10#20i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "5.4594e-21#10+1.0913570e-10#20i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-7.2262e-21#10-1.4426949e-10#20i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-7.2130e-21#10-1.4426949e-10#20i",
        Greater,
        Greater,
    );
    test("0", "0.0", 10, 20, Floor, Ceiling, "NaN", Equal, Equal);
    test("0", "0.0", 10, 20, Nearest, Nearest, "NaN", Equal, Equal);
    test("0", "Infinity", 10, 20, Floor, Ceiling, "NaN", Equal, Equal);
    test(
        "0", "Infinity", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test("1/3", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/3", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1/3", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "1/3", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("2", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test(
        "2", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("-1", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-1", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-1", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("-3/2", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-3/2", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-3/2", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-3/2", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "25/4",
        "2.5",
        10,
        20,
        Exact,
        Exact,
        "2.0000#10",
        Equal,
        Equal,
    );
    test("8", "0.5", 10, 20, Exact, Exact, "-3.0000#10", Equal, Equal);
}

#[test]
fn test_log_base_gaussian_rational_float_base_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let base = Float::from_str(base).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::log_base_gaussian_rational_float_base_prec_ref(
                    &x, &base, prec_re, prec_im,
                ),
                ComplexFloat::log_base_gaussian_rational_float_base_prec(
                    x, &base, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", "2.5", 1, 1, "-0.25#1-1.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        "-0.25#1-0.83053634370848199809564524787436#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        "-0.20523205677122036778329535064780#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        "-0.20523205677122036778329535064780#100-0.83053634370848199809564524787436#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "3.0",
        10,
        20,
        "-0.17114#10-0.69270325#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.0",
        10,
        20,
        "-0.27148#10-1.0979099#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "0.5",
        10,
        20,
        "0.27148#10+1.0979099#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.75",
        10,
        20,
        "0.65332#10+2.6453247#20i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "10.0",
        10,
        20,
        "-0.081665#10-0.33050346#20i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e30",
        10,
        20,
        "-0.0027237#10-0.011016741#20i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e-30",
        10,
        20,
        "0.0027237#10+0.011016533#20i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "1.000001",
        10,
        20,
        "-1.9712e5#10-797980.00#20i",
        Greater,
        Greater,
    );
    test("3/5-4i/7", "0.0", 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", "-0.0", 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("3/5-4i/7", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("3/5-4i/7", "-Infinity", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("3/5-4i/7", "NaN", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("25/4", "2.5", 10, 20, "2.0000#10", Equal, Equal);
    test("8", "0.5", 10, 20, "-3.0000#10", Equal, Equal);
    test("8", "0.25", 10, 20, "-1.5000#10", Equal, Equal);
    test(
        "3+4i",
        "25.0",
        10,
        20,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test("3/5+4i/5", "0.5", 10, 20, "-1.3378048#20i", Equal, Less);
    test("0", "2.5", 10, 20, "-Infinity", Equal, Equal);
    test("0", "0.5", 10, 20, "Infinity", Equal, Equal);
    test("1", "2.5", 10, 20, "0.0", Equal, Equal);
    test("1", "0.5", 10, 20, "0.0", Equal, Equal);
    test("-1", "2.5", 10, 20, "3.4285965#20i", Equal, Less);
    test("-1", "0.5", 10, 20, "-4.5323639#20i", Equal, Less);
    test("2", "2.5", 10, 20, "0.75684#10", Greater, Equal);
    test("2", "0.5", 10, 20, "-1.0000#10", Equal, Equal);
    test(
        "-2",
        "2.5",
        10,
        20,
        "0.75684#10+3.4285965#20i",
        Greater,
        Less,
    );
    test("-2", "0.5", 10, 20, "-1.0000#10-4.5323639#20i", Equal, Less);
    test("i", "2.5", 10, 20, "1.7142982#20i", Equal, Less);
    test("i", "0.5", 10, 20, "-2.2661819#20i", Equal, Less);
    test("-i", "2.5", 10, 20, "-1.7142982#20i", Equal, Greater);
    test("-i", "0.5", 10, 20, "2.2661819#20i", Equal, Greater);
    test("3/5+4i/5", "2.5", 10, 20, "1.0120106#20i", Equal, Greater);
    test(
        "-1+i",
        "2.5",
        10,
        20,
        "0.37842#10+2.5714493#20i",
        Greater,
        Greater,
    );
    test(
        "-1+i",
        "0.5",
        10,
        20,
        "-0.50000#10-3.3992691#20i",
        Equal,
        Greater,
    );
    test("1/3", "2.5", 10, 20, "-1.1992#10", Less, Equal);
    test("1/3", "0.5", 10, 20, "1.5859#10", Greater, Equal);
    test(
        "-1/3",
        "2.5",
        10,
        20,
        "-1.1992#10+3.4285965#20i",
        Less,
        Less,
    );
    test(
        "-1/3",
        "0.5",
        10,
        20,
        "1.5859#10-4.5323639#20i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        "2.5",
        10,
        20,
        "1.2559#10-0.11531889#20i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        "0.5",
        10,
        20,
        "-1.6602#10+0.15244317#20i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        "2.5",
        10,
        20,
        "-75.625#10",
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "0.5",
        10,
        20,
        "100.00#10",
        Equal,
        Equal,
    );
    test(
        "1+i/10000000000",
        "2.5",
        10,
        20,
        "5.4594e-21#10+1.0913570e-10#20i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        "0.5",
        10,
        20,
        "-7.2130e-21#10-1.4426949e-10#20i",
        Greater,
        Greater,
    );
    test("0", "0.0", 10, 20, "NaN", Equal, Equal);
    test("0", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("1/3", "0.0", 10, 20, "0.0", Equal, Equal);
    test("1/3", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("2", "0.0", 10, 20, "0.0", Equal, Equal);
    test("2", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-1", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-1", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-1/2-i/3", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-1/2-i/3", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-3/2", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-3/2", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("0", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("0", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_ref_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_ref_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_fail_3() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_ref_fail_3() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_fail_4() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_round_ref_fail_4() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_ref_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_gaussian_rational_float_base_prec_ref_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    ComplexFloat::log_base_gaussian_rational_float_base_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_gaussian_rational_float_base_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
        &x, &base, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
            x.clone(),
            &base,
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
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 && base.is_finite() && base != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_gaussian_rational_float_base_prec_round(
                (&x).conjugate(),
                &base,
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
    // - agrees with `log_base_gaussian_rational`, if the base is a `u64` greater than 1
    if let Ok(b) = u64::try_from(&base)
        && b > 1
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::log_base_gaussian_rational_prec_round_ref(
            &x, b, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `log_base_gaussian_rational_rational_base`, if the base is finite and greater
    //   than 1
    if base.is_finite() && base > 1u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_gaussian_rational_rational_base_prec_round_ref(
                &x,
                &Rational::exact_from(&base),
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
    }
    // - agrees with `log_base_power_of_2_gaussian_rational` for a base of 1/4, except for the signs
    //   of zeros
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
            &x,
            &Float::from_str("0.25").unwrap(),
            prec_re,
            prec_im,
            Floor,
            Ceiling,
        );
    let (z_alt_2, o_re_alt_2, o_im_alt_2) =
        ComplexFloat::log_base_power_of_2_gaussian_rational_prec_round_ref(
            &x, -2, prec_re, prec_im, Floor, Ceiling,
        );
    if !z_alt.real.is_nan() && !z_alt.imaginary.is_nan() {
        assert_eq!(z_alt, z_alt_2);
    }
    assert_eq!(o_re_alt, o_re_alt_2);
    assert_eq!(o_im_alt, o_im_alt_2);
    // - a base that is not positive, or is 1, or is NaN, gives NaNs
    if base.is_nan() || base < 0u32 || base == 1u32 {
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
    }
    // - agrees with the function of a `ComplexFloat`, if x can be converted to one
    if let Ok(y) = ComplexFloat::try_from(&x)
        && base.is_finite()
        && base > 0u32
        && base != 1u32
    {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_float_base_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_gaussian_rational_float_base_prec_round_properties() {
    gaussian_rational_log_base_float_base_part_precs_and_rms_gen()
        .test_properties(log_base_gaussian_rational_float_base_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_gaussian_rational_float_base_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, Float, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::log_base_gaussian_rational_float_base_prec_ref(&x, &base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::log_base_gaussian_rational_float_base_prec(
        x.clone(),
        &base,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_gaussian_rational_float_base_prec_round_ref(
            &x, &base, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_gaussian_rational_float_base_prec_properties() {
    gaussian_rational_float_base_part_precs_gen()
        .test_properties(log_base_gaussian_rational_float_base_prec_helper);
}

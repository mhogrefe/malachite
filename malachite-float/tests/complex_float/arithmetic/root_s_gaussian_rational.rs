// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_root_s_part_precs_and_rms_gen, gaussian_rational_signed_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_root_s_gaussian_rational_prec_round() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::root_s_gaussian_rational_prec_round(
                x.clone(),
                n,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::root_s_gaussian_rational_prec_round_ref(
                &x, n, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Down,
        Up,
        "0.50#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Up,
        Down,
        "1.0#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1+0.25#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1+0.33203384927190667015578028488588#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1+0.33203384927190667015578028488548#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Down,
        Up,
        "0.50#1+0.33203384927190667015578028488588#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Up,
        Down,
        "1.0#1+0.33203384927190667015578028488548#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1+0.33203384927190667015578028488548#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Floor,
        Ceiling,
        "0.63333761655033230907917834572331#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Ceiling,
        Floor,
        "0.63333761655033230907917834572410#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Down,
        Up,
        "0.63333761655033230907917834572331#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Up,
        Down,
        "0.63333761655033230907917834572410#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Nearest,
        Nearest,
        "0.63333761655033230907917834572410#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Floor,
        Ceiling,
        "0.63333702#20+0.33203384927190671#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Ceiling,
        Floor,
        "0.63333797#20+0.33203384927190666#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Down,
        Up,
        "0.63333702#20+0.33203384927190671#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Up,
        Down,
        "0.63333797#20+0.33203384927190666#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Nearest,
        Nearest,
        "0.63333797#20+0.33203384927190666#53i",
        Greater,
        Less,
    );
    test("0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("0", -2, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("0", -3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 2, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", -1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", -2, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", -3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 10, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test("-1", 2, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "-1",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test("-1", -1, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test("-1", -2, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "-1",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.95117#10+0.297#5i",
        Greater,
        Less,
    );
    test("-1+i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1+i",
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
        "-1+i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.45508#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "-1+i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "-1+i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.32178#10-0.781#5i",
        Less,
        Less,
    );
    test(
        "-1+i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.62988#10-0.656#5i",
        Less,
        Less,
    );
    test(
        "-1+i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0059#10+0.234#5i",
        Less,
        Less,
    );
    test("3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3", 1, 10, 5, Nearest, Floor, "3.0000#10", Equal, Equal);
    test("3", 2, 10, 5, Nearest, Floor, "1.7324#10", Greater, Equal);
    test("3", 3, 10, 5, Nearest, Floor, "1.4414#10", Less, Equal);
    test("3", -1, 10, 5, Nearest, Floor, "0.33350#10", Greater, Equal);
    test("3", -2, 10, 5, Nearest, Floor, "0.57715#10", Less, Equal);
    test("3", -3, 10, 5, Nearest, Floor, "0.69336#10", Less, Equal);
    test("3", 10, 10, 5, Nearest, Floor, "1.1152#10", Less, Equal);
    test("-3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-3", 1, 10, 5, Nearest, Floor, "-3.0000#10", Equal, Equal);
    test("-3", 2, 10, 5, Nearest, Floor, "1.69#5i", Equal, Less);
    test(
        "-3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.72070#10+1.19#5i",
        Less,
        Less,
    );
    test("-3", -1, 10, 5, Nearest, Floor, "-0.33350#10", Less, Equal);
    test("-3", -2, 10, 5, Nearest, Floor, "-0.594#5i", Equal, Less);
    test(
        "-3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.34668#10-0.625#5i",
        Less,
        Less,
    );
    test(
        "-3",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0605#10+0.344#5i",
        Less,
        Less,
    );
    test("-8", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8", 1, 10, 5, Nearest, Floor, "-8.0000#10", Equal, Equal);
    test("-8", 2, 10, 5, Nearest, Floor, "2.75#5i", Equal, Less);
    test(
        "-8",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.69#5i",
        Equal,
        Less,
    );
    test("-8", -1, 10, 5, Nearest, Floor, "-0.12500#10", Equal, Equal);
    test("-8", -2, 10, 5, Nearest, Floor, "-0.359#5i", Equal, Less);
    test(
        "-8",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10-0.438#5i",
        Equal,
        Less,
    );
    test(
        "-8",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.1699#10+0.375#5i",
        Less,
        Less,
    );
    test("8/27", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.29639#10",
        Greater,
        Equal,
    );
    test("8/27", 2, 10, 5, Nearest, Floor, "0.54395#10", Less, Equal);
    test(
        "8/27",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.66699#10",
        Greater,
        Equal,
    );
    test("8/27", -1, 10, 5, Nearest, Floor, "3.3750#10", Equal, Equal);
    test(
        "8/27",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.8379#10",
        Greater,
        Equal,
    );
    test("8/27", -3, 10, 5, Nearest, Floor, "1.5000#10", Equal, Equal);
    test(
        "8/27",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.88574#10",
        Greater,
        Equal,
    );
    test("-8/27", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.29639#10",
        Less,
        Equal,
    );
    test("-8/27", 2, 10, 5, Nearest, Floor, "0.531#5i", Equal, Less);
    test(
        "-8/27",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "-8/27",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-3.3750#10",
        Equal,
        Equal,
    );
    test("-8/27", -2, 10, 5, Nearest, Floor, "-1.88#5i", Equal, Less);
    test(
        "-8/27",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.75000#10-1.31#5i",
        Equal,
        Less,
    );
    test(
        "-8/27",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.84180#10+0.266#5i",
        Less,
        Less,
    );
    test("i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test("i", -1, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test(
        "i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.98730#10+0.156#5i",
        Less,
        Less,
    );
    test("-8i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8i", 1, 10, 5, Nearest, Floor, "-8.00#5i", Equal, Equal);
    test(
        "-8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10-2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.7324#10-1.00#5i",
        Greater,
        Equal,
    );
    test("-8i", -1, 10, 5, Nearest, Floor, "0.125#5i", Equal, Equal);
    test(
        "-8i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10+0.250#5i",
        Equal,
        Equal,
    );
    test(
        "-8i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.43311#10+0.250#5i",
        Greater,
        Equal,
    );
    test(
        "-8i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.2168#10-0.195#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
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
        "1/2+i/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.328#5i",
        Equal,
        Less,
    );
    test(
        "1/2+i/3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.74219#10+0.219#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.82812#10+0.164#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.3848#10-0.938#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.2344#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.1621#10-0.234#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.94824#10+0.0547#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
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
        "-7/5-i/9",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.4004#10-0.113#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.046936#10-1.19#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.58496#10-0.969#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.70996#10+0.0547#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.033386#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.46680#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.98633#10-0.312#5i",
        Less,
        Less,
    );
    test("-2+2i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-2+2i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.64355#10+1.50#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.25000#10-0.250#5i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.22754#10-0.562#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0781#10+0.250#5i",
        Less,
        Less,
    );
    test("3/4-i", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "3/4-i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.75000#10-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "3/4-i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "3/4-i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0254#10-0.328#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.47998#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.79980#10+0.391#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.88477#10+0.281#5i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "1.0176#10-0.0977#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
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
        "1/1000003+i/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0002e-6#10+0.141#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.26709#10+0.266#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.45264#10+0.250#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.000048995#10-7.00#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "1.8711#10-1.88#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "1.6562#10-0.969#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.81348#10+0.125#5i",
        Greater,
        Less,
    );
    test(
        "-3+4i",
        2,
        20,
        20,
        Exact,
        Exact,
        "1.0000000#20+2.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "-1/4",
        -2,
        20,
        20,
        Exact,
        Exact,
        "-2.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "i",
        -1,
        20,
        20,
        Exact,
        Exact,
        "-1.0000000#20i",
        Equal,
        Equal,
    );
}

#[test]
fn test_root_s_gaussian_rational_prec() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::root_s_gaussian_rational_prec(x.clone(), n, prec_re, prec_im),
            ComplexFloat::root_s_gaussian_rational_prec_ref(&x, n, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", -3, 1, 1, "0.50#1+0.25#1i", Less, Less);
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        "0.50#1+0.33203384927190667015578028488548#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        "0.63333761655033230907917834572410#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        "0.63333797#20+0.33203384927190666#53i",
        Greater,
        Less,
    );
    test("0", -2, 10, 5, "Infinity", Equal, Equal);
    test("0", -3, 10, 5, "Infinity", Equal, Equal);
    test("1", -2, 10, 5, "1.0000#10", Equal, Equal);
    test("1", -3, 10, 5, "1.0000#10", Equal, Equal);
    test("-1", -2, 10, 5, "-1.00#5i", Equal, Equal);
    test("-1", -3, 10, 5, "0.50000#10-0.875#5i", Equal, Less);
    test("-1+i", -2, 10, 5, "0.32178#10-0.781#5i", Less, Less);
    test("-1+i", -3, 10, 5, "0.62988#10-0.625#5i", Less, Greater);
    test("3", -2, 10, 5, "0.57715#10", Less, Equal);
    test("3", -3, 10, 5, "0.69336#10", Less, Equal);
    test("-3", -2, 10, 5, "-0.562#5i", Equal, Greater);
    test("-3", -3, 10, 5, "0.34668#10-0.594#5i", Less, Greater);
    test("-8", -2, 10, 5, "-0.359#5i", Equal, Less);
    test("-8", -3, 10, 5, "0.25000#10-0.438#5i", Equal, Less);
    test("8/27", -2, 10, 5, "1.8379#10", Greater, Equal);
    test("8/27", -3, 10, 5, "1.5000#10", Equal, Equal);
    test("-8/27", -2, 10, 5, "-1.81#5i", Equal, Greater);
    test("-8/27", -3, 10, 5, "0.75000#10-1.31#5i", Equal, Less);
    test("i", -2, 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("i", -3, 10, 5, "0.86621#10-0.500#5i", Greater, Equal);
    test("-8i", -2, 10, 5, "0.25000#10+0.250#5i", Equal, Equal);
    test("-8i", -3, 10, 5, "0.43311#10+0.250#5i", Greater, Equal);
    test("1/2+i/3", -2, 10, 5, "1.2344#10-0.375#5i", Less, Less);
    test("1/2+i/3", -3, 10, 5, "1.1621#10-0.234#5i", Less, Less);
    test("-7/5-i/9", -2, 10, 5, "0.033386#10+0.844#5i", Less, Greater);
    test("-7/5-i/9", -3, 10, 5, "0.46680#10+0.750#5i", Greater, Less);
    test("-2+2i", -2, 10, 5, "0.22754#10-0.562#5i", Less, Less);
    test("-2+2i", -3, 10, 5, "0.50000#10-0.500#5i", Equal, Equal);
    test("3/4-i", -2, 10, 5, "0.79980#10+0.406#5i", Less, Greater);
    test("3/4-i", -3, 10, 5, "0.88477#10+0.281#5i", Greater, Less);
    test(
        "1/1000003+i/7",
        -2,
        10,
        5,
        "1.8711#10-1.88#5i",
        Greater,
        Less,
    );
    test("1/1000003+i/7", -3, 10, 5, "1.6562#10-0.969#5i", Less, Less);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round(x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round(x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round(x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round(x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec(x, 3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_ref(&x, 3, 0, 10);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec(x, 3, 10, 0);
}

#[test]
#[should_panic]
fn root_s_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::root_s_gaussian_rational_prec_ref(&x, 3, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_gaussian_rational_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::root_s_gaussian_rational_prec_round_ref(
        &x, n, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::root_s_gaussian_rational_prec_round(
        x.clone(),
        n,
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
    if n == 0 {
        // - the 0th root is NaN
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
        assert_eq!(o_re, Equal);
        assert_eq!(o_im, Equal);
        return;
    }
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
            &x,
            &GaussianRational::from(Rational::from_signeds(1, n)),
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
    if o_re == Equal
        && o_im == Equal
        && z.real.is_finite()
        && z.imaginary.is_finite()
        && n > 0
        && n < 30
    {
        // - an exact root can be raised to the power of n
        assert_eq!(GaussianRational::try_from(&z).unwrap().pow(n), x);
    }
    if z.imaginary != 0u32 && !z.imaginary.is_nan() && !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::root_s_gaussian_rational_prec_round(
            (&x).conjugate(),
            n,
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.root_s_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt.real.is_nan(), z.real.is_nan());
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, z);
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn root_s_gaussian_rational_prec_round_properties() {
    gaussian_rational_root_s_part_precs_and_rms_gen()
        .test_properties(root_s_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn root_s_gaussian_rational_prec_helper(
    (x, n, prec_re, prec_im): (GaussianRational, i64, u64, u64),
) {
    let (z, o_re, o_im) = ComplexFloat::root_s_gaussian_rational_prec_ref(&x, n, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::root_s_gaussian_rational_prec(x.clone(), n, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::root_s_gaussian_rational_prec_round_ref(
        &x, n, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn root_s_gaussian_rational_prec_properties() {
    gaussian_rational_signed_part_precs_gen().test_properties(root_s_gaussian_rational_prec_helper);
}

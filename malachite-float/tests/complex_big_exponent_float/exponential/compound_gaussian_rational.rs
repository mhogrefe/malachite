// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_compound_part_precs_and_rms_gen, gaussian_rational_signed_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_compound_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::compound_gaussian_rational_prec_round(
                x.clone(),
                n,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(
                &x, n, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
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
        "-0.062-0.0039i",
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
        "-0.031-0.0078i",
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
        "-0.031-0.0078i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Up,
        Down,
        "-0.062-0.0039i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        1,
        Nearest,
        Nearest,
        "-0.031-0.0078i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Floor,
        Ceiling,
        "-0.062-0.0072183928951308391967005566189598i",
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
        "-0.031-0.007218392895130839196700556618966i",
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
        "-0.031-0.007218392895130839196700556618966i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Up,
        Down,
        "-0.062-0.0072183928951308391967005566189598i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        Nearest,
        Nearest,
        "-0.031-0.007218392895130839196700556618966i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Floor,
        Ceiling,
        "-0.03543110083384411837041128305507-0.0039i",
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
        "-0.035431100833844118370411283055019-0.0078i",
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
        "-0.035431100833844118370411283055019-0.0078i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Up,
        Down,
        "-0.03543110083384411837041128305507-0.0039i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        Nearest,
        Nearest,
        "-0.03543110083384411837041128305507-0.0078i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Floor,
        Ceiling,
        "-0.03543115-0.0072183928951308389i",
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
        "-0.035431087-0.0072183928951308398i",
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
        "-0.035431087-0.0072183928951308398i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Up,
        Down,
        "-0.03543115-0.0072183928951308389i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        Nearest,
        Nearest,
        "-0.035431087-0.0072183928951308389i",
        Greater,
        Greater,
    );
    test("0", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", -1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", -2, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", -3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 10, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 1, 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("1", 2, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Floor, "8.0", Equal, Equal);
    test("1", -1, 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("1", -2, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("1", -3, 10, 5, Nearest, Floor, "0.12", Equal, Equal);
    test("1", 10, 10, 5, Nearest, Floor, "1.0e3", Equal, Equal);
    test("-1", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", -1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1", -2, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1", -3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1+i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1+i", 1, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1+i", 2, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1+i", 3, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-1+i", -1, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-1+i", -2, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1+i", -3, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1+i", 10, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("3", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("3", 1, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("3", 2, 10, 5, Nearest, Floor, "16.0", Equal, Equal);
    test("3", 3, 10, 5, Nearest, Floor, "64.0", Equal, Equal);
    test("3", -1, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("3", -2, 10, 5, Nearest, Floor, "0.062", Equal, Equal);
    test("3", -3, 10, 5, Nearest, Floor, "0.016", Equal, Equal);
    test("3", 10, 10, 5, Nearest, Floor, "1.0e6", Equal, Equal);
    test("-3", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-3", 1, 10, 5, Nearest, Floor, "-2.0", Equal, Equal);
    test("-3", 2, 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test("-3", 3, 10, 5, Nearest, Floor, "-8.0", Equal, Equal);
    test("-3", -1, 10, 5, Nearest, Floor, "-0.50", Equal, Equal);
    test("-3", -2, 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("-3", -3, 10, 5, Nearest, Floor, "-0.12", Equal, Equal);
    test("-3", 10, 10, 5, Nearest, Floor, "1.0e3", Equal, Equal);
    test("-8", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-8", 1, 10, 5, Nearest, Floor, "-7.0", Equal, Equal);
    test("-8", 2, 10, 5, Nearest, Floor, "49.0", Equal, Equal);
    test("-8", 3, 10, 5, Nearest, Floor, "-343.0", Equal, Equal);
    test("-8", -1, 10, 5, Nearest, Floor, "-0.14282", Greater, Equal);
    test("-8", -2, 10, 5, Nearest, Floor, "0.020416", Greater, Equal);
    test("-8", -3, 10, 5, Nearest, Floor, "-0.002914", Greater, Equal);
    test("-8", 10, 10, 5, Nearest, Floor, "2.8259e8", Greater, Equal);
    test("8/27", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("8/27", 1, 10, 5, Nearest, Floor, "1.297", Greater, Equal);
    test("8/27", 2, 10, 5, Nearest, Floor, "1.680", Less, Equal);
    test("8/27", 3, 10, 5, Nearest, Floor, "2.180", Greater, Equal);
    test("8/27", -1, 10, 5, Nearest, Floor, "0.7715", Greater, Equal);
    test("8/27", -2, 10, 5, Nearest, Floor, "0.59473", Less, Equal);
    test("8/27", -3, 10, 5, Nearest, Floor, "0.4590", Less, Equal);
    test("8/27", 10, 10, 5, Nearest, Floor, "13.391", Less, Equal);
    test("-8/27", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-8/27", 1, 10, 5, Nearest, Floor, "0.70410", Greater, Equal);
    test("-8/27", 2, 10, 5, Nearest, Floor, "0.4951", Less, Equal);
    test("-8/27", 3, 10, 5, Nearest, Floor, "0.3486", Greater, Equal);
    test("-8/27", -1, 10, 5, Nearest, Floor, "1.422", Greater, Equal);
    test("-8/27", -2, 10, 5, Nearest, Floor, "2.0195", Greater, Equal);
    test("-8/27", -3, 10, 5, Nearest, Floor, "2.8711", Greater, Equal);
    test("-8/27", 10, 10, 5, Nearest, Floor, "0.0298", Greater, Equal);
    test("i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("i", 1, 10, 5, Nearest, Floor, "1.0+1.0i", Equal, Equal);
    test("i", 2, 10, 5, Nearest, Floor, "2.0i", Equal, Equal);
    test("i", 3, 10, 5, Nearest, Floor, "-2.0+2.0i", Equal, Equal);
    test("i", -1, 10, 5, Nearest, Floor, "0.50-0.50i", Equal, Equal);
    test("i", -2, 10, 5, Nearest, Floor, "-0.50i", Equal, Equal);
    test("i", -3, 10, 5, Nearest, Floor, "-0.25-0.25i", Equal, Equal);
    test("i", 10, 10, 5, Nearest, Floor, "32.0i", Equal, Equal);
    test("-8i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-8i", 1, 10, 5, Nearest, Floor, "1.0-8.0i", Equal, Equal);
    test("-8i", 2, 10, 5, Nearest, Floor, "-63.0-16.0i", Equal, Equal);
    test(
        "-8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-191.0+480.0i",
        Equal,
        Less,
    );
    test(
        "-8i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.0154+0.121i",
        Less,
        Less,
    );
    test(
        "-8i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.014908+0.00378i",
        Greater,
        Less,
    );
    test(
        "-8i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.00069523-0.00183i",
        Greater,
        Less,
    );
    test(
        "-8i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-3.7277e8-1.14e9i",
        Greater,
        Less,
    );
    test("1/2+i/3", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1/2+i/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.5+0.328i",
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
        "2.141+1.0i",
        Greater,
        Equal,
    );
    test(
        "1/2+i/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "2.88+2.12i",
        Equal,
        Less,
    );
    test(
        "1/2+i/3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.63574-0.148i",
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
        "0.3838-0.180i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.21851-0.172i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-42.38+58.0i",
        Greater,
        Less,
    );
    test("-7/5-i/9", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-7/5-i/9",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.39990-0.113i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.14771+0.0859i",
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
        "-0.04919-0.0527i",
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
        "-2.320+0.62i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "4.969-3.0i",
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
        "-9.6094+10.0i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-0.00013804+0.000061i",
        Greater,
        Less,
    );
    test("-2+2i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-2+2i", 1, 10, 5, Nearest, Floor, "-1.0+2.0i", Equal, Equal);
    test("-2+2i", 2, 10, 5, Nearest, Floor, "-3.0-4.0i", Equal, Equal);
    test("-2+2i", 3, 10, 5, Nearest, Floor, "11.0-2.0i", Equal, Equal);
    test(
        "-2+2i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.19995-0.406i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-0.12000+0.16i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.088013+0.016i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "237.0+3.1e3i",
        Equal,
        Less,
    );
    test("3/4-i", 0, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("3/4-i", 1, 10, 5, Nearest, Floor, "1.8-1.0i", Equal, Equal);
    test("3/4-i", 2, 10, 5, Nearest, Floor, "2.06-3.5i", Equal, Equal);
    test("3/4-i", 3, 10, 5, Nearest, Floor, "0.11-8.50i", Equal, Less);
    test(
        "3/4-i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.4307+0.242i",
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
        "0.12+0.211i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.0016308+0.121i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "510.0+960.0i",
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
        "1.0",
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
        "1.0+0.141i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        2,
        10,
        5,
        Nearest,
        Floor,
        "0.97949+0.281i",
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
        "0.93848+0.422i",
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
        "0.9805-0.141i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.94043-0.281i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "0.88379-0.406i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.16724+1.06i",
        Less,
        Less,
    );
    test("1+3i", 2, 20, 20, Exact, Exact, "-5.0+12.0i", Equal, Equal);
    test("i", 5, 20, 20, Exact, Exact, "-4.0-4.0i", Equal, Equal);
    test("-1+2i", -1, 20, 20, Exact, Exact, "-0.50i", Equal, Equal);
    test("-3", 3, 20, 20, Exact, Exact, "-8.0", Equal, Equal);
    test("1/3", 0, 20, 20, Exact, Exact, "1.0", Equal, Equal);
}

#[test]
fn test_compound_gaussian_rational_prec() {
    let test = |s,
                n: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::compound_gaussian_rational_prec(
                x.clone(),
                n,
                prec_re,
                prec_im,
            ),
            ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(&x, n, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", -3, 1, 1, "-0.031-0.0078i", Greater, Less);
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        "-0.031-0.007218392895130839196700556618966i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        "-0.03543110083384411837041128305507-0.0078i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        "-0.035431087-0.0072183928951308389i",
        Greater,
        Greater,
    );
    test("0", -2, 10, 5, "1.0", Equal, Equal);
    test("0", -3, 10, 5, "1.0", Equal, Equal);
    test("1", -2, 10, 5, "0.25", Equal, Equal);
    test("1", -3, 10, 5, "0.12", Equal, Equal);
    test("-1", -2, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1", -3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1+i", -2, 10, 5, "-1.0", Equal, Equal);
    test("-1+i", -3, 10, 5, "1.0i", Equal, Equal);
    test("3", -2, 10, 5, "0.062", Equal, Equal);
    test("3", -3, 10, 5, "0.016", Equal, Equal);
    test("-3", -2, 10, 5, "0.25", Equal, Equal);
    test("-3", -3, 10, 5, "-0.12", Equal, Equal);
    test("-8", -2, 10, 5, "0.020416", Greater, Equal);
    test("-8", -3, 10, 5, "-0.002914", Greater, Equal);
    test("8/27", -2, 10, 5, "0.59473", Less, Equal);
    test("8/27", -3, 10, 5, "0.4590", Less, Equal);
    test("-8/27", -2, 10, 5, "2.0195", Greater, Equal);
    test("-8/27", -3, 10, 5, "2.8711", Greater, Equal);
    test("i", -2, 10, 5, "-0.50i", Equal, Equal);
    test("i", -3, 10, 5, "-0.25-0.25i", Equal, Equal);
    test("-8i", -2, 10, 5, "-0.014908+0.00378i", Greater, Less);
    test("-8i", -3, 10, 5, "-0.00069523-0.00177i", Greater, Greater);
    test("1/2+i/3", -2, 10, 5, "0.3838-0.180i", Greater, Less);
    test("1/2+i/3", -3, 10, 5, "0.21851-0.172i", Greater, Less);
    test("-7/5-i/9", -2, 10, 5, "4.969-3.0i", Less, Less);
    test("-7/5-i/9", -3, 10, 5, "-9.6094+10.0i", Less, Less);
    test("-2+2i", -2, 10, 5, "-0.12000+0.16i", Greater, Less);
    test("-2+2i", -3, 10, 5, "0.088013+0.016i", Greater, Less);
    test("3/4-i", -2, 10, 5, "0.12+0.211i", Greater, Less);
    test("3/4-i", -3, 10, 5, "0.0016308+0.121i", Less, Less);
    test("1/1000003+i/7", -2, 10, 5, "0.94043-0.281i", Less, Less);
    test("1/1000003+i/7", -3, 10, 5, "0.88379-0.406i", Greater, Less);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round(x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round(x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round(x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round(x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec(x, 3, 0, 10);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(&x, 3, 0, 10);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec(x, 3, 10, 0);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(&x, 3, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn compound_gaussian_rational_prec_round_helper(
    (x, n, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        i64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(
        &x, n, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::compound_gaussian_rational_prec_round(
            x.clone(),
            n,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if n.unsigned_abs() < 30 && (n >= 0 || x != -1i32) {
        // - agrees with an exact power
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from_gaussian_rational_prec_round(
                (&x + GaussianRational::ONE).pow(n),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::compound_gaussian_rational_prec_round(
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
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.compound_prec_round(n, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt.real.is_nan(), z.real.is_nan());
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, z);
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn compound_gaussian_rational_prec_round_properties() {
    gaussian_rational_compound_part_precs_and_rms_gen()
        .test_properties(compound_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn compound_gaussian_rational_prec_helper(
    (x, n, prec_re, prec_im): (GaussianRational, i64, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::compound_gaussian_rational_prec_ref(&x, n, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::compound_gaussian_rational_prec(x.clone(), n, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::compound_gaussian_rational_prec_round_ref(
            &x, n, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn compound_gaussian_rational_prec_properties() {
    gaussian_rational_signed_part_precs_gen()
        .test_properties(compound_gaussian_rational_prec_helper);
}

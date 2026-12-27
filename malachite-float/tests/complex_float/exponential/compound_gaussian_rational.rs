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
use malachite_float::test_util::generators::{
    gaussian_rational_compound_part_precs_and_rms_gen, gaussian_rational_signed_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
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
            ComplexFloat::compound_gaussian_rational_prec_round(
                x.clone(),
                n,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::compound_gaussian_rational_prec_round_ref(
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
        "-0.062#1-0.0039#1i",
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
        "-0.031#1-0.0078#1i",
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
        "-0.031#1-0.0078#1i",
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
        "-0.062#1-0.0039#1i",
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
        "-0.031#1-0.0078#1i",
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
        "-0.062#1-0.0072183928951308391967005566189598#100i",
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
        "-0.031#1-0.0072183928951308391967005566189659#100i",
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
        "-0.031#1-0.0072183928951308391967005566189659#100i",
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
        "-0.062#1-0.0072183928951308391967005566189598#100i",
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
        "-0.031#1-0.0072183928951308391967005566189659#100i",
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
        "-0.035431100833844118370411283055068#100-0.0039#1i",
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
        "-0.035431100833844118370411283055019#100-0.0078#1i",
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
        "-0.035431100833844118370411283055019#100-0.0078#1i",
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
        "-0.035431100833844118370411283055068#100-0.0039#1i",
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
        "-0.035431100833844118370411283055068#100-0.0078#1i",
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
        "-0.035431147#20-0.0072183928951308389#53i",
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
        "-0.035431087#20-0.0072183928951308398#53i",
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
        "-0.035431087#20-0.0072183928951308398#53i",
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
        "-0.035431147#20-0.0072183928951308389#53i",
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
        "-0.035431087#20-0.0072183928951308389#53i",
        Greater,
        Greater,
    );
    test("0", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 2, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", -1, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", -2, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", -3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("0", 10, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 1, 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test("1", 2, 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Floor, "8.0000#10", Equal, Equal);
    test("1", -1, 10, 5, Nearest, Floor, "0.50000#10", Equal, Equal);
    test("1", -2, 10, 5, Nearest, Floor, "0.25000#10", Equal, Equal);
    test("1", -3, 10, 5, Nearest, Floor, "0.12500#10", Equal, Equal);
    test("1", 10, 10, 5, Nearest, Floor, "1024.0#10", Equal, Equal);
    test("-1", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1", 1, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 2, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", -1, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-1", -2, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-1", -3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("-1", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1+i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1+i", 1, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test("-1+i", 2, 10, 5, Nearest, Floor, "-1.0000#10", Equal, Equal);
    test("-1+i", 3, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test("-1+i", -1, 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test(
        "-1+i",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("-1+i", -3, 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "-1+i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("3", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("3", 1, 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test("3", 2, 10, 5, Nearest, Floor, "16.000#10", Equal, Equal);
    test("3", 3, 10, 5, Nearest, Floor, "64.000#10", Equal, Equal);
    test("3", -1, 10, 5, Nearest, Floor, "0.25000#10", Equal, Equal);
    test("3", -2, 10, 5, Nearest, Floor, "0.062500#10", Equal, Equal);
    test("3", -3, 10, 5, Nearest, Floor, "0.015625#10", Equal, Equal);
    test("3", 10, 10, 5, Nearest, Floor, "1.0486e6#10", Equal, Equal);
    test("-3", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-3", 1, 10, 5, Nearest, Floor, "-2.0000#10", Equal, Equal);
    test("-3", 2, 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test("-3", 3, 10, 5, Nearest, Floor, "-8.0000#10", Equal, Equal);
    test("-3", -1, 10, 5, Nearest, Floor, "-0.50000#10", Equal, Equal);
    test("-3", -2, 10, 5, Nearest, Floor, "0.25000#10", Equal, Equal);
    test("-3", -3, 10, 5, Nearest, Floor, "-0.12500#10", Equal, Equal);
    test("-3", 10, 10, 5, Nearest, Floor, "1024.0#10", Equal, Equal);
    test("-8", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-8", 1, 10, 5, Nearest, Floor, "-7.0000#10", Equal, Equal);
    test("-8", 2, 10, 5, Nearest, Floor, "49.000#10", Equal, Equal);
    test("-8", 3, 10, 5, Nearest, Floor, "-343.00#10", Equal, Equal);
    test(
        "-8",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.14282#10",
        Greater,
        Equal,
    );
    test(
        "-8",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "0.020416#10",
        Greater,
        Equal,
    );
    test(
        "-8",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0029144#10",
        Greater,
        Equal,
    );
    test(
        "-8",
        10,
        10,
        5,
        Nearest,
        Floor,
        "2.8259e8#10",
        Greater,
        Equal,
    );
    test("8/27", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.2969#10",
        Greater,
        Equal,
    );
    test("8/27", 2, 10, 5, Nearest, Floor, "1.6797#10", Less, Equal);
    test(
        "8/27",
        3,
        10,
        5,
        Nearest,
        Floor,
        "2.1797#10",
        Greater,
        Equal,
    );
    test(
        "8/27",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.77148#10",
        Greater,
        Equal,
    );
    test("8/27", -2, 10, 5, Nearest, Floor, "0.59473#10", Less, Equal);
    test("8/27", -3, 10, 5, Nearest, Floor, "0.45898#10", Less, Equal);
    test("8/27", 10, 10, 5, Nearest, Floor, "13.391#10", Less, Equal);
    test("-8/27", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.70410#10",
        Greater,
        Equal,
    );
    test("-8/27", 2, 10, 5, Nearest, Floor, "0.49512#10", Less, Equal);
    test(
        "-8/27",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.34863#10",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.4219#10",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        -2,
        10,
        5,
        Nearest,
        Floor,
        "2.0195#10",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "2.8711#10",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.029785#10",
        Greater,
        Equal,
    );
    test("i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test("i", 2, 10, 5, Nearest, Floor, "2.00#5i", Equal, Equal);
    test(
        "i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-2.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test("i", -2, 10, 5, Nearest, Floor, "-0.500#5i", Equal, Equal);
    test(
        "i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.25000#10-0.250#5i",
        Equal,
        Equal,
    );
    test("i", 10, 10, 5, Nearest, Floor, "32.0#5i", Equal, Equal);
    test("-8i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-8.00#5i",
        Equal,
        Equal,
    );
    test(
        "-8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-63.000#10-16.0#5i",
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
        "-191.00#10+480.0#5i",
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
        "0.015381#10+0.121#5i",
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
        "-0.014908#10+0.00378#5i",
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
        "-0.00069523#10-0.00183#5i",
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
        "-3.7277e8#10-1.14e9#5i",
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
        "1.0000#10",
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
        "1.5000#10+0.328#5i",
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
        "2.1406#10+1.00#5i",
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
        "2.8750#10+2.12#5i",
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
        "0.63574#10-0.148#5i",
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
        "0.38379#10-0.180#5i",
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
        "0.21851#10-0.172#5i",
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
        "-42.375#10+58.0#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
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
        "-0.39990#10-0.113#5i",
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
        "0.14771#10+0.0859#5i",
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
        "-0.049194#10-0.0527#5i",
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
        "-2.3203#10+0.625#5i",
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
        "4.9688#10-3.00#5i",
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
        "-9.6094#10+10.0#5i",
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
        "-0.00013804#10+0.0000610#5i",
        Greater,
        Less,
    );
    test("-2+2i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-2+2i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10+2.00#5i",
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
        "-3.0000#10-4.00#5i",
        Equal,
        Equal,
    );
    test(
        "-2+2i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "11.000#10-2.00#5i",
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
        "-0.19995#10-0.406#5i",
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
        "-0.12000#10+0.156#5i",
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
        "0.088013#10+0.0156#5i",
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
        "237.00#10+3.07e3#5i",
        Equal,
        Less,
    );
    test("3/4-i", 0, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "3/4-i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.7500#10-1.00#5i",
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
        "2.0625#10-3.50#5i",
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
        "0.10938#10-8.50#5i",
        Equal,
        Less,
    );
    test(
        "3/4-i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.43066#10+0.242#5i",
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
        "0.12500#10+0.211#5i",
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
        "0.0016308#10+0.121#5i",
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
        "510.00#10+960.0#5i",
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
        "1.0000#10",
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
        "1.0000#10+0.141#5i",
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
        "0.97949#10+0.281#5i",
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
        "0.93848#10+0.422#5i",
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
        "0.98047#10-0.141#5i",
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
        "0.94043#10-0.281#5i",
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
        "0.88379#10-0.406#5i",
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
        "0.16724#10+1.06#5i",
        Less,
        Less,
    );
    test(
        "1+3i",
        2,
        20,
        20,
        Exact,
        Exact,
        "-5.0000000#20+12.000000#20i",
        Equal,
        Equal,
    );
    test(
        "i",
        5,
        20,
        20,
        Exact,
        Exact,
        "-4.0000000#20-4.0000000#20i",
        Equal,
        Equal,
    );
    test(
        "-1+2i",
        -1,
        20,
        20,
        Exact,
        Exact,
        "-0.50000000#20i",
        Equal,
        Equal,
    );
    test("-3", 3, 20, 20, Exact, Exact, "-8.0000000#20", Equal, Equal);
    test("1/3", 0, 20, 20, Exact, Exact, "1.0000000#20", Equal, Equal);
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
            ComplexFloat::compound_gaussian_rational_prec(x.clone(), n, prec_re, prec_im),
            ComplexFloat::compound_gaussian_rational_prec_ref(&x, n, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", -3, 1, 1, "-0.031#1-0.0078#1i", Greater, Less);
    test(
        "1/3-19i/7",
        -3,
        1,
        100,
        "-0.031#1-0.0072183928951308391967005566189659#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        100,
        1,
        "-0.035431100833844118370411283055068#100-0.0078#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        -3,
        20,
        53,
        "-0.035431087#20-0.0072183928951308389#53i",
        Greater,
        Greater,
    );
    test("0", -2, 10, 5, "1.0000#10", Equal, Equal);
    test("0", -3, 10, 5, "1.0000#10", Equal, Equal);
    test("1", -2, 10, 5, "0.25000#10", Equal, Equal);
    test("1", -3, 10, 5, "0.12500#10", Equal, Equal);
    test("-1", -2, 10, 5, "Infinity", Equal, Equal);
    test("-1", -3, 10, 5, "Infinity", Equal, Equal);
    test("-1+i", -2, 10, 5, "-1.0000#10", Equal, Equal);
    test("-1+i", -3, 10, 5, "1.00#5i", Equal, Equal);
    test("3", -2, 10, 5, "0.062500#10", Equal, Equal);
    test("3", -3, 10, 5, "0.015625#10", Equal, Equal);
    test("-3", -2, 10, 5, "0.25000#10", Equal, Equal);
    test("-3", -3, 10, 5, "-0.12500#10", Equal, Equal);
    test("-8", -2, 10, 5, "0.020416#10", Greater, Equal);
    test("-8", -3, 10, 5, "-0.0029144#10", Greater, Equal);
    test("8/27", -2, 10, 5, "0.59473#10", Less, Equal);
    test("8/27", -3, 10, 5, "0.45898#10", Less, Equal);
    test("-8/27", -2, 10, 5, "2.0195#10", Greater, Equal);
    test("-8/27", -3, 10, 5, "2.8711#10", Greater, Equal);
    test("i", -2, 10, 5, "-0.500#5i", Equal, Equal);
    test("i", -3, 10, 5, "-0.25000#10-0.250#5i", Equal, Equal);
    test("-8i", -2, 10, 5, "-0.014908#10+0.00378#5i", Greater, Less);
    test(
        "-8i",
        -3,
        10,
        5,
        "-0.00069523#10-0.00177#5i",
        Greater,
        Greater,
    );
    test("1/2+i/3", -2, 10, 5, "0.38379#10-0.180#5i", Greater, Less);
    test("1/2+i/3", -3, 10, 5, "0.21851#10-0.172#5i", Greater, Less);
    test("-7/5-i/9", -2, 10, 5, "4.9688#10-3.00#5i", Less, Less);
    test("-7/5-i/9", -3, 10, 5, "-9.6094#10+10.0#5i", Less, Less);
    test("-2+2i", -2, 10, 5, "-0.12000#10+0.156#5i", Greater, Less);
    test("-2+2i", -3, 10, 5, "0.088013#10+0.0156#5i", Greater, Less);
    test("3/4-i", -2, 10, 5, "0.12500#10+0.211#5i", Greater, Less);
    test("3/4-i", -3, 10, 5, "0.0016308#10+0.121#5i", Less, Less);
    test(
        "1/1000003+i/7",
        -2,
        10,
        5,
        "0.94043#10-0.281#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        -3,
        10,
        5,
        "0.88379#10-0.406#5i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round(x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round(x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round(x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round(x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_round_ref(&x, 3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec(x, 3, 0, 10);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_ref(&x, 3, 0, 10);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec(x, 3, 10, 0);
}

#[test]
#[should_panic]
fn compound_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::compound_gaussian_rational_prec_ref(&x, 3, 10, 0);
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
    let (z, o_re, o_im) = ComplexFloat::compound_gaussian_rational_prec_round_ref(
        &x, n, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::compound_gaussian_rational_prec_round(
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
    if n.unsigned_abs() < 30 && (n >= 0 || x != -1i32) {
        // - agrees with an exact power
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::compound_gaussian_rational_prec_round(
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
        ComplexFloat::compound_gaussian_rational_prec_ref(&x, n, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::compound_gaussian_rational_prec(x.clone(), n, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::compound_gaussian_rational_prec_round_ref(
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
fn compound_gaussian_rational_prec_properties() {
    gaussian_rational_signed_part_precs_gen()
        .test_properties(compound_gaussian_rational_prec_helper);
}

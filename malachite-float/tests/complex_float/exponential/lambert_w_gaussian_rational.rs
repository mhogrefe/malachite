// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_lambert_w_part_precs_and_rms_gen,
    gaussian_rational_pow_integer_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_nz::integer::Integer;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_lambert_w_gaussian_rational_prec_round() {
    let test = |s,
                k: i64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::lambert_w_gaussian_rational_prec_round(
                x.clone(),
                k,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
                &x, k, prec_re, prec_im, rm_re, rm_im,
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
        1,
        1,
        1,
        Floor,
        Ceiling,
        "-0.25#1+4.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Ceiling,
        Floor,
        "-0.12#1+2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Down,
        Up,
        "-0.12#1+4.0#1i",
        Greater,
        Greater,
    );
    test("1/3-19i/7", 1, 1, 1, Up, Down, "-0.25#1+2.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Nearest,
        Nearest,
        "-0.12#1+4.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Floor,
        Ceiling,
        "-0.25#1+3.2132447270310258403664643355384#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Ceiling,
        Floor,
        "-0.12#1+3.2132447270310258403664643355352#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Down,
        Up,
        "-0.12#1+3.2132447270310258403664643355384#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Up,
        Down,
        "-0.25#1+3.2132447270310258403664643355352#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        Nearest,
        Nearest,
        "-0.12#1+3.2132447270310258403664643355384#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Floor,
        Ceiling,
        "-0.16254577770673867016404517280740#100+4.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Ceiling,
        Floor,
        "-0.16254577770673867016404517280720#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Down,
        Up,
        "-0.16254577770673867016404517280720#100+4.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Up,
        Down,
        "-0.16254577770673867016404517280740#100+2.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        Nearest,
        Nearest,
        "-0.16254577770673867016404517280720#100+4.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Floor,
        Ceiling,
        "-0.16254592#20+3.2132447270310260#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Ceiling,
        Floor,
        "-0.16254568#20+3.2132447270310256#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Down,
        Up,
        "-0.16254568#20+3.2132447270310260#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Up,
        Down,
        "-0.16254592#20+3.2132447270310256#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        Nearest,
        Nearest,
        "-0.16254568#20+3.2132447270310260#53i",
        Greater,
        Greater,
    );
    test("-1/3", 0, 10, 5, Nearest, Floor, "-0.61914#10", Less, Equal);
    test(
        "-1/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.1914#10+7.25#5i",
        Less,
        Less,
    );
    test(
        "-1/3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5117#10",
        Greater,
        Equal,
    );
    test(
        "-1/3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.7656#10+13.5#5i",
        Less,
        Less,
    );
    test(
        "-1/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-3.7656#10-14.0#5i",
        Less,
        Less,
    );
    test(
        "-4/11",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.85547#10",
        Less,
        Equal,
    );
    test(
        "-4/11",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.1016#10+7.25#5i",
        Less,
        Less,
    );
    test(
        "-4/11",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.1602#10",
        Less,
        Equal,
    );
    test(
        "-4/11",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.6758#10+13.5#5i",
        Greater,
        Less,
    );
    test(
        "-4/11",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-3.6758#10-14.0#5i",
        Greater,
        Less,
    );
    test(
        "-7/19",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.99902#10+0.0527#5i",
        Less,
        Less,
    );
    test(
        "-7/19",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.0859#10+7.25#5i",
        Greater,
        Less,
    );
    test(
        "-7/19",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.99902#10-0.0547#5i",
        Less,
        Less,
    );
    test(
        "-7/19",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.6641#10+13.5#5i",
        Less,
        Less,
    );
    test(
        "-7/19",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-3.6641#10-14.0#5i",
        Less,
        Less,
    );
    test(
        "-4/11+i/1000",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.85449#10+0.0156#5i",
        Less,
        Less,
    );
    test(
        "-4/11+i/1000",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.1016#10+7.25#5i",
        Less,
        Less,
    );
    test(
        "-4/11+i/1000",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.1621#10-0.0205#5i",
        Less,
        Less,
    );
    test(
        "-4/11+i/1000",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.6758#10+13.5#5i",
        Less,
        Less,
    );
    test(
        "-4/11+i/1000",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-3.6758#10-14.0#5i",
        Greater,
        Less,
    );
    test("0", 0, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "0",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+3.12#5i",
        Equal,
        Less,
    );
    test(
        "0",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-3.25#5i",
        Equal,
        Less,
    );
    test(
        "0",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+9.00#5i",
        Equal,
        Less,
    );
    test(
        "0",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-16.0#5i",
        Equal,
        Less,
    );
    test("1", 0, 10, 5, Nearest, Floor, "0.56738#10", Greater, Equal);
    test(
        "1",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5332#10+4.25#5i",
        Greater,
        Less,
    );
    test(
        "1",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5332#10-4.50#5i",
        Greater,
        Less,
    );
    test(
        "1",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.4023#10+10.5#5i",
        Less,
        Less,
    );
    test(
        "1",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-2.8555#10-18.0#5i",
        Less,
        Less,
    );
    test(
        "-1",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.31836#10+1.31#5i",
        Less,
        Less,
    );
    test(
        "-1",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.0625#10+7.50#5i",
        Less,
        Less,
    );
    test(
        "-1",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.31836#10-1.38#5i",
        Less,
        Less,
    );
    test(
        "-1",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.6523#10+13.5#5i",
        Greater,
        Less,
    );
    test(
        "-1",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-2.6523#10-14.0#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.27295#10+1.00#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.6035#10+6.75#5i",
        Less,
        Less,
    );
    test(
        "-1+i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.44141#10-2.25#5i",
        Less,
        Less,
    );
    test(
        "-1+i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.2461#10+13.0#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-2.3594#10-15.0#5i",
        Less,
        Less,
    );
    test("3", 0, 10, 5, Nearest, Floor, "1.0508#10", Greater, Equal);
    test(
        "3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.43604#10+4.50#5i",
        Less,
        Less,
    );
    test(
        "3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-0.43604#10-4.75#5i",
        Less,
        Less,
    );
    test(
        "3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.2949#10+10.5#5i",
        Greater,
        Less,
    );
    test(
        "3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-1.7500#10-18.0#5i",
        Greater,
        Less,
    );
    test(
        "-3",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.46680#10+1.81#5i",
        Less,
        Less,
    );
    test(
        "-3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.95410#10+7.50#5i",
        Greater,
        Less,
    );
    test(
        "-3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.46680#10-1.88#5i",
        Less,
        Less,
    );
    test(
        "-3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.5488#10+14.0#5i",
        Less,
        Less,
    );
    test(
        "-3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-1.5488#10-14.5#5i",
        Less,
        Less,
    );
    test(
        "-8",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.1992#10+2.00#5i",
        Less,
        Less,
    );
    test(
        "-8",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.018127#10+7.75#5i",
        Greater,
        Less,
    );
    test(
        "-8",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "1.1992#10-2.12#5i",
        Less,
        Less,
    );
    test(
        "-8",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.56738#10+14.0#5i",
        Less,
        Less,
    );
    test(
        "-8",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.56738#10-14.5#5i",
        Less,
        Less,
    );
    test("8/27", 0, 10, 5, Nearest, Floor, "0.23438#10", Less, Equal);
    test(
        "8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.8242#10+4.00#5i",
        Less,
        Less,
    );
    test(
        "8/27",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-2.8242#10-4.25#5i",
        Less,
        Less,
    );
    test(
        "8/27",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.6367#10+10.5#5i",
        Greater,
        Less,
    );
    test(
        "8/27",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-4.0781#10-18.0#5i",
        Greater,
        Less,
    );
    test(
        "-8/27",
        0,
        10,
        5,
        Nearest,
        Floor,
        "-0.47754#10",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.3125#10+7.25#5i",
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
        "-1.8086#10",
        Greater,
        Equal,
    );
    test(
        "-8/27",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.8828#10+13.5#5i",
        Greater,
        Less,
    );
    test(
        "-8/27",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-3.8828#10-14.0#5i",
        Greater,
        Less,
    );
    test(
        "i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.37451#10+0.562#5i",
        Less,
        Less,
    );
    test(
        "i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.8340#10+5.75#5i",
        Greater,
        Less,
    );
    test(
        "i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0898#10-2.88#5i",
        Less,
        Less,
    );
    test(
        "i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.5352#10+12.0#5i",
        Greater,
        Less,
    );
    test(
        "i",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-2.7578#10-16.0#5i",
        Greater,
        Less,
    );
    test(
        "-8i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "1.4961#10-1.00#5i",
        Greater,
        Less,
    );
    test(
        "-8i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.83105#10+3.38#5i",
        Less,
        Less,
    );
    test(
        "-8i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.23486#10-6.50#5i",
        Less,
        Less,
    );
    test(
        "-8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.16211#10+9.00#5i",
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
        "-0.85547#10-19.0#5i",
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
        "0.37646#10+0.164#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-2.1875#10+4.75#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.9238#10-3.75#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.9688#10+11.0#5i",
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
        "-3.3320#10-17.0#5i",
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
        "-0.041443#10-1.50#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.11768#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.7070#10-7.75#5i",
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
        "-1.7285#10+7.50#5i",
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
        "-2.6758#10-21.0#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.67480#10+1.25#5i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.90625#10+6.75#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "0.15405#10-2.50#5i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.5508#10+13.0#5i",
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
        "-1.6621#10-15.0#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.58789#10-0.375#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.0703#10+3.38#5i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-1.4941#10-5.50#5i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.0859#10+9.50#5i",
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
        "-2.6797#10-19.0#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        0,
        10,
        5,
        Nearest,
        Floor,
        "0.019379#10+0.133#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.8750#10+5.50#5i",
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
        "-3.3203#10-2.25#5i",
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
        "-4.5156#10+12.0#5i",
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
        "-4.7266#10-15.5#5i",
        Less,
        Less,
    );
    test("0", 0, 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_lambert_w_gaussian_rational_prec() {
    let test = |s,
                k: i64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let k = &Integer::from(k);
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::lambert_w_gaussian_rational_prec(x.clone(), k, prec_re, prec_im),
            ComplexFloat::lambert_w_gaussian_rational_prec_ref(&x, k, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", 1, 1, 1, "-0.12#1+4.0#1i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        "-0.12#1+3.2132447270310258403664643355384#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        "-0.16254577770673867016404517280720#100+4.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        "-0.16254568#20+3.2132447270310260#53i",
        Greater,
        Greater,
    );
    test("-1/3", -1, 10, 5, "-1.5117#10", Greater, Equal);
    test("-1/3", 2, 10, 5, "-3.7656#10+14.0#5i", Less, Greater);
    test("-4/11", -1, 10, 5, "-1.1602#10", Less, Equal);
    test("-4/11", 2, 10, 5, "-3.6758#10+14.0#5i", Greater, Greater);
    test("-7/19", -1, 10, 5, "-0.99902#10-0.0547#5i", Less, Less);
    test("-7/19", 2, 10, 5, "-3.6641#10+14.0#5i", Less, Greater);
    test(
        "-4/11+i/1000",
        -1,
        10,
        5,
        "-1.1621#10-0.0195#5i",
        Less,
        Greater,
    );
    test(
        "-4/11+i/1000",
        2,
        10,
        5,
        "-3.6758#10+14.0#5i",
        Less,
        Greater,
    );
    test("0", -1, 10, 5, "-Infinity-3.12#5i", Equal, Greater);
    test("0", 2, 10, 5, "-Infinity+9.50#5i", Equal, Greater);
    test("1", -1, 10, 5, "-1.5332#10-4.50#5i", Greater, Less);
    test("1", 2, 10, 5, "-2.4023#10+11.0#5i", Less, Greater);
    test("-1", -1, 10, 5, "-0.31836#10-1.31#5i", Less, Greater);
    test("-1", 2, 10, 5, "-2.6523#10+14.0#5i", Greater, Greater);
    test("-1+i", -1, 10, 5, "-0.44141#10-2.12#5i", Less, Greater);
    test("-1+i", 2, 10, 5, "-2.2461#10+13.0#5i", Greater, Less);
    test("3", -1, 10, 5, "-0.43604#10-4.50#5i", Less, Greater);
    test("3", 2, 10, 5, "-1.2949#10+11.0#5i", Greater, Greater);
    test("-3", -1, 10, 5, "0.46680#10-1.81#5i", Less, Greater);
    test("-3", 2, 10, 5, "-1.5488#10+14.0#5i", Less, Less);
    test("-8", -1, 10, 5, "1.1992#10-2.12#5i", Less, Less);
    test("-8", 2, 10, 5, "-0.56738#10+14.0#5i", Less, Less);
    test("8/27", -1, 10, 5, "-2.8242#10-4.00#5i", Less, Greater);
    test("8/27", 2, 10, 5, "-3.6367#10+10.5#5i", Greater, Less);
    test("-8/27", -1, 10, 5, "-1.8086#10", Greater, Equal);
    test("-8/27", 2, 10, 5, "-3.8828#10+14.0#5i", Greater, Greater);
    test("i", -1, 10, 5, "-1.0898#10-2.75#5i", Less, Greater);
    test("i", 2, 10, 5, "-2.5352#10+12.5#5i", Greater, Greater);
    test("-8i", -1, 10, 5, "0.23486#10-6.25#5i", Less, Greater);
    test("-8i", 2, 10, 5, "-0.16211#10+9.50#5i", Greater, Greater);
    test("1/2+i/3", -1, 10, 5, "-1.9238#10-3.62#5i", Greater, Greater);
    test("1/2+i/3", 2, 10, 5, "-2.9688#10+11.5#5i", Greater, Greater);
    test(
        "-7/5-i/9",
        -1,
        10,
        5,
        "-1.7070#10-7.50#5i",
        Greater,
        Greater,
    );
    test("-7/5-i/9", 2, 10, 5, "-1.7285#10+7.75#5i", Less, Greater);
    test("-2+2i", -1, 10, 5, "0.15405#10-2.38#5i", Greater, Greater);
    test("-2+2i", 2, 10, 5, "-1.5508#10+13.0#5i", Less, Less);
    test("3/4-i", -1, 10, 5, "-1.4941#10-5.25#5i", Greater, Greater);
    test("3/4-i", 2, 10, 5, "-2.0859#10+10.0#5i", Greater, Greater);
    test(
        "1/1000003+i/7",
        -1,
        10,
        5,
        "-3.3203#10-2.12#5i",
        Less,
        Greater,
    );
    test("1/1000003+i/7", 2, 10, 5, "-4.5156#10+12.0#5i", Less, Less);
}

// Branches near and beyond the limits of an `i64`. The working precision must grow with the branch.
#[test]
fn lambert_w_gaussian_rational_large_branch() {
    let test = |s,
                k,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let k = Integer::from_str(k).unwrap();
        let (z, o_re, o_im) = ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
            &x, &k, prec_re, prec_im, rm_re, rm_im,
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "22/7",
        "9223372036854775807",
        20,
        100,
        Floor,
        Ceiling,
        "-44.361023+57952155664616982731.220626821916i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "9223372036854775807",
        10,
        5,
        Nearest,
        Nearest,
        "-44.375+5.76e19i",
        Less,
        Less,
    );
    test(
        "22/7",
        "9223372036854775808",
        20,
        100,
        Floor,
        Ceiling,
        "-44.361023+57952155664616982737.503812129144i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "9223372036854775808",
        10,
        5,
        Nearest,
        Nearest,
        "-44.375+5.76e19i",
        Less,
        Less,
    );
    test(
        "22/7",
        "-9223372036854775809",
        20,
        100,
        Floor,
        Ceiling,
        "-44.361023-57952155664616982743.786997436255i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "-9223372036854775809",
        10,
        5,
        Nearest,
        Nearest,
        "-44.375-5.76e19i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "1000000000000000000000000000000",
        20,
        100,
        Floor,
        Ceiling,
        "-69.770386+6283185307179586476925286766560.0i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-69.750+6.34e30i",
        Greater,
        Greater,
    );
    test(
        "22/7",
        "-1000000000000000000000000000000",
        20,
        100,
        Floor,
        Ceiling,
        "-69.770386-6283185307179586476925286766552.0i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "-1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-69.750-6.34e30i",
        Greater,
        Less,
    );
    test(
        "22/7",
        "1942668892225729070919461906823518906642406839052139521251812409738904285205208498176",
        20,
        100,
        Floor,
        Ceiling,
        "-194.77417+1.2206148640347544487951092331471e85i",
        Less,
        Greater,
    );
    test(
        "22/7",
        "1942668892225729070919461906823518906642406839052139521251812409738904285205208498176",
        10,
        5,
        Nearest,
        Nearest,
        "-194.75+1.21e85i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        "9223372036854775807",
        20,
        100,
        Floor,
        Ceiling,
        "-44.500183+57952155664616982729.772025665850i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        "9223372036854775807",
        10,
        5,
        Nearest,
        Nearest,
        "-44.500+5.76e19i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        "9223372036854775808",
        20,
        100,
        Floor,
        Ceiling,
        "-44.500183+57952155664616982736.055210973020i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        "9223372036854775808",
        10,
        5,
        Nearest,
        Nearest,
        "-44.500+5.76e19i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        "-9223372036854775809",
        20,
        100,
        Floor,
        Ceiling,
        "-44.500183-57952155664616982745.235598592320i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        "-9223372036854775809",
        10,
        5,
        Nearest,
        Nearest,
        "-44.500-5.76e19i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        "1000000000000000000000000000000",
        20,
        100,
        Floor,
        Ceiling,
        "-69.909424+6283185307179586476925286766560.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        "1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-69.875+6.34e30i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        "-1000000000000000000000000000000",
        20,
        100,
        Floor,
        Ceiling,
        "-69.909424-6283185307179586476925286766552.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        "-1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-69.875-6.34e30i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        "1942668892225729070919461906823518906642406839052139521251812409738904285205208498176",
        20,
        100,
        Floor,
        Ceiling,
        "-194.91309+1.2206148640347544487951092331471e85i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        "1942668892225729070919461906823518906642406839052139521251812409738904285205208498176",
        10,
        5,
        Nearest,
        Nearest,
        "-195.00+1.21e85i",
        Less,
        Less,
    );
    test(
        "-1/3",
        "9223372036854775807",
        20,
        100,
        Floor,
        Ceiling,
        "-46.604797+57952155664616982734.362219475501i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "9223372036854775807",
        10,
        5,
        Nearest,
        Nearest,
        "-46.625+5.76e19i",
        Less,
        Less,
    );
    test(
        "-1/3",
        "9223372036854775808",
        20,
        100,
        Floor,
        Ceiling,
        "-46.604797+57952155664616982740.645404782728i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "9223372036854775808",
        10,
        5,
        Nearest,
        Nearest,
        "-46.625+5.76e19i",
        Less,
        Less,
    );
    test(
        "-1/3",
        "-9223372036854775809",
        20,
        100,
        Floor,
        Ceiling,
        "-46.604797-57952155664616982740.645404782670i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "-9223372036854775809",
        10,
        5,
        Nearest,
        Nearest,
        "-46.625-5.76e19i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "1000000000000000000000000000000",
        20,
        100,
        Floor,
        Ceiling,
        "-72.014160+6283185307179586476925286766568.0i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-72.000+6.34e30i",
        Greater,
        Greater,
    );
    test(
        "-1/3",
        "-1000000000000000000000000000000",
        20,
        100,
        Floor,
        Ceiling,
        "-72.014160-6283185307179586476925286766552.0i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "-1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-72.000-6.34e30i",
        Greater,
        Less,
    );
    test(
        "-1/3",
        "1942668892225729070919461906823518906642406839052139521251812409738904285205208498176",
        20,
        100,
        Floor,
        Ceiling,
        "-197.01782+1.2206148640347544487951092331471e85i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        "1942668892225729070919461906823518906642406839052139521251812409738904285205208498176",
        10,
        5,
        Nearest,
        Nearest,
        "-197.00+1.21e85i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round(x, &Integer::from(3), 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round(x, &Integer::from(3), 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round(x, &Integer::from(3), 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round(x, &Integer::from(3), 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x,
        &Integer::from(3),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec(x, &Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_ref(&x, &Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec(x, &Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::lambert_w_gaussian_rational_prec_ref(&x, &Integer::from(3), 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn lambert_w_gaussian_rational_prec_round_helper(
    (x, k, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        Integer,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x, &k, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::lambert_w_gaussian_rational_prec_round(
        x.clone(),
        &k,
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
    if !x.is_real() {
        // - W_k(conj(x)) = conj(W_-k(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::lambert_w_gaussian_rational_prec_round(
            x.clone().conjugate(),
            &-&k,
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.imaginary.is_nan() {
        // - the sign of the branch is that of the imaginary part
        if k > 0u32 {
            assert!(z.imaginary >= 0u32);
        } else if k < 0u32 {
            assert!(z.imaginary <= 0u32);
        }
    }
    if k == 0u32 && x.is_real() && !Float::lambert_w0_rational_prec(x.real(), 1).0.is_nan() {
        // - agrees with the real function
        let (y, o) = Float::lambert_w0_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if k == -1i32
        && x.is_real()
        && x.real() < 0u32
        && !Float::lambert_w_minus_1_rational_prec(x.real(), 1)
            .0
            .is_nan()
    {
        // - agrees with the real function
        let (y, o) = Float::lambert_w_minus_1_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            y.lambert_w_prec_round(&k, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn lambert_w_gaussian_rational_prec_round_properties() {
    gaussian_rational_lambert_w_part_precs_and_rms_gen()
        .test_properties(lambert_w_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn lambert_w_gaussian_rational_prec_helper(
    (x, k, prec_re, prec_im): (GaussianRational, Integer, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::lambert_w_gaussian_rational_prec_ref(&x, &k, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::lambert_w_gaussian_rational_prec(x.clone(), &k, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x, &k, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn lambert_w_gaussian_rational_prec_properties() {
    gaussian_rational_pow_integer_part_precs_gen()
        .test_properties(lambert_w_gaussian_rational_prec_helper);
}

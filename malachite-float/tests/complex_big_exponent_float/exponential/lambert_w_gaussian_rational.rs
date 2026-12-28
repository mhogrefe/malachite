// Copyright © 2026 Mikhail Hogrefe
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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_lambert_w_part_precs_and_rms_gen,
    gaussian_rational_pow_integer_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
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
            ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
                x.clone(),
                k,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
                &x, k, prec_re, prec_im, rm_re, rm_im,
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
        1,
        1,
        1,
        Floor,
        Ceiling,
        "-0.25+4.0i",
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
        "-0.12+2.0i",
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
        "-0.12+4.0i",
        Greater,
        Greater,
    );
    test("1/3-19i/7", 1, 1, 1, Up, Down, "-0.25+2.0i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        1,
        Nearest,
        Nearest,
        "-0.12+4.0i",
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
        "-0.25+3.213244727031025840366464335538i",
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
        "-0.12+3.2132447270310258403664643355352i",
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
        "-0.12+3.213244727031025840366464335538i",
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
        "-0.25+3.2132447270310258403664643355352i",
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
        "-0.12+3.213244727031025840366464335538i",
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
        "-0.16254577770673867016404517280740+4.0i",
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
        "-0.1625457777067386701640451728072+2.0i",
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
        "-0.1625457777067386701640451728072+4.0i",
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
        "-0.16254577770673867016404517280740+2.0i",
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
        "-0.1625457777067386701640451728072+4.0i",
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
        "-0.16254592+3.2132447270310260i",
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
        "-0.1625457+3.2132447270310256i",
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
        "-0.1625457+3.2132447270310260i",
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
        "-0.16254592+3.2132447270310256i",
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
        "-0.1625457+3.2132447270310260i",
        Greater,
        Greater,
    );
    test("-1/3", 0, 10, 5, Nearest, Floor, "-0.6191", Less, Equal);
    test(
        "-1/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.1914+7.25i",
        Less,
        Less,
    );
    test("-1/3", -1, 10, 5, Nearest, Floor, "-1.512", Greater, Equal);
    test("-1/3", 2, 10, 5, Nearest, Floor, "-3.766+13.5i", Less, Less);
    test(
        "-1/3",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-3.766-14.0i",
        Less,
        Less,
    );
    test("-4/11", 0, 10, 5, Nearest, Floor, "-0.8555", Less, Equal);
    test(
        "-4/11",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.102+7.25i",
        Less,
        Less,
    );
    test("-4/11", -1, 10, 5, Nearest, Floor, "-1.160", Less, Equal);
    test(
        "-4/11",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.6758+13.5i",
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
        "-3.6758-14.0i",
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
        "-0.99902+0.0527i",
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
        "-3.086+7.25i",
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
        "-0.99902-0.055i",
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
        "-3.664+13.5i",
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
        "-3.664-14.0i",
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
        "-0.85449+0.016i",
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
        "-3.102+7.25i",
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
        "-1.1621-0.0205i",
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
        "-3.6758+13.5i",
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
        "-3.6758-14.0i",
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
        "-Infinity+3.12i",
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
        "-Infinity-3.25i",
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
        "-Infinity+9.00i",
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
        "-Infinity-16.0i",
        Equal,
        Less,
    );
    test("1", 0, 10, 5, Nearest, Floor, "0.56738", Greater, Equal);
    test(
        "1",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.5332+4.25i",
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
        "-1.5332-4.50i",
        Greater,
        Less,
    );
    test("1", 2, 10, 5, Nearest, Floor, "-2.4023+10.5i", Less, Less);
    test("1", -3, 10, 5, Nearest, Floor, "-2.8555-18.0i", Less, Less);
    test("-1", 0, 10, 5, Nearest, Floor, "-0.3184+1.31i", Less, Less);
    test("-1", 1, 10, 5, Nearest, Floor, "-2.06+7.50i", Less, Less);
    test("-1", -1, 10, 5, Nearest, Floor, "-0.3184-1.38i", Less, Less);
    test(
        "-1",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.6523+13.5i",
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
        "-2.6523-14.0i",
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
        "0.27295+1.0i",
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
        "-1.6035+6.75i",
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
        "-0.4414-2.25i",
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
        "-2.2461+13.0i",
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
        "-2.359-15.0i",
        Less,
        Less,
    );
    test("3", 0, 10, 5, Nearest, Floor, "1.051", Greater, Equal);
    test("3", 1, 10, 5, Nearest, Floor, "-0.43604+4.50i", Less, Less);
    test("3", -1, 10, 5, Nearest, Floor, "-0.43604-4.75i", Less, Less);
    test(
        "3",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-1.2949+10.5i",
        Greater,
        Less,
    );
    test("3", -3, 10, 5, Nearest, Floor, "-1.8-18.0i", Greater, Less);
    test("-3", 0, 10, 5, Nearest, Floor, "0.4668+1.81i", Less, Less);
    test(
        "-3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.95410+7.50i",
        Greater,
        Less,
    );
    test("-3", -1, 10, 5, Nearest, Floor, "0.4668-1.88i", Less, Less);
    test("-3", 2, 10, 5, Nearest, Floor, "-1.5488+14.0i", Less, Less);
    test("-3", -3, 10, 5, Nearest, Floor, "-1.5488-14.5i", Less, Less);
    test("-8", 0, 10, 5, Nearest, Floor, "1.199+2.0i", Less, Less);
    test(
        "-8",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.01813+7.75i",
        Greater,
        Less,
    );
    test("-8", -1, 10, 5, Nearest, Floor, "1.199-2.12i", Less, Less);
    test("-8", 2, 10, 5, Nearest, Floor, "-0.56738+14.0i", Less, Less);
    test(
        "-8",
        -3,
        10,
        5,
        Nearest,
        Floor,
        "-0.56738-14.5i",
        Less,
        Less,
    );
    test("8/27", 0, 10, 5, Nearest, Floor, "0.234", Less, Equal);
    test("8/27", 1, 10, 5, Nearest, Floor, "-2.8242+4.0i", Less, Less);
    test(
        "8/27",
        -1,
        10,
        5,
        Nearest,
        Floor,
        "-2.8242-4.25i",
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
        "-3.6367+10.5i",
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
        "-4.078-18.0i",
        Greater,
        Less,
    );
    test("-8/27", 0, 10, 5, Nearest, Floor, "-0.4775", Greater, Equal);
    test(
        "-8/27",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-3.31+7.25i",
        Greater,
        Less,
    );
    test("-8/27", -1, 10, 5, Nearest, Floor, "-1.809", Greater, Equal);
    test(
        "-8/27",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-3.883+13.5i",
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
        "-3.883-14.0i",
        Greater,
        Less,
    );
    test("i", 0, 10, 5, Nearest, Floor, "0.37451+0.562i", Less, Less);
    test(
        "i",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-1.8340+5.75i",
        Greater,
        Less,
    );
    test("i", -1, 10, 5, Nearest, Floor, "-1.090-2.88i", Less, Less);
    test(
        "i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-2.5352+12.0i",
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
        "-2.758-16.0i",
        Greater,
        Less,
    );
    test("-8i", 0, 10, 5, Nearest, Floor, "1.496-1.0i", Greater, Less);
    test("-8i", 1, 10, 5, Nearest, Floor, "0.83105+3.38i", Less, Less);
    test("-8i", -1, 10, 5, Nearest, Floor, "0.2349-6.50i", Less, Less);
    test(
        "-8i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "-0.1621+9.00i",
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
        "-0.8555-19.0i",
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
        "0.37646+0.164i",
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
        "-2.19+4.75i",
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
        "-1.9238-3.75i",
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
        "-2.969+11.0i",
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
        "-3.3320-17.0i",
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
        "-0.041443-1.5i",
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
        "-0.1177+1.56i",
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
        "-1.707-7.75i",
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
        "-1.7285+7.50i",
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
        "-2.6758-21.0i",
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
        "0.67480+1.2i",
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
        "-0.906+6.75i",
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
        "0.15405-2.5i",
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
        "-1.551+13.0i",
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
        "-1.6621-15.0i",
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
        "0.5879-0.38i",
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
        "-1.070+3.38i",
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
        "-1.4941-5.50i",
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
        "-2.086+9.50i",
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
        "-2.680-19.0i",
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
        "0.019379+0.133i",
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
        "-3.88+5.50i",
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
        "-3.320-2.25i",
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
        "-4.516+12.0i",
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
        "-4.7266-15.5i",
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
            ComplexBigExponentFloat::lambert_w_gaussian_rational_prec(
                x.clone(),
                k,
                prec_re,
                prec_im,
            ),
            ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_ref(&x, k, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", 1, 1, 1, "-0.12+4.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        100,
        "-0.12+3.213244727031025840366464335538i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        1,
        "-0.1625457777067386701640451728072+4.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        20,
        53,
        "-0.1625457+3.2132447270310260i",
        Greater,
        Greater,
    );
    test("-1/3", -1, 10, 5, "-1.512", Greater, Equal);
    test("-1/3", 2, 10, 5, "-3.766+14.0i", Less, Greater);
    test("-4/11", -1, 10, 5, "-1.160", Less, Equal);
    test("-4/11", 2, 10, 5, "-3.6758+14.0i", Greater, Greater);
    test("-7/19", -1, 10, 5, "-0.99902-0.055i", Less, Less);
    test("-7/19", 2, 10, 5, "-3.664+14.0i", Less, Greater);
    test("-4/11+i/1000", -1, 10, 5, "-1.1621-0.020i", Less, Greater);
    test("-4/11+i/1000", 2, 10, 5, "-3.6758+14.0i", Less, Greater);
    test("0", -1, 10, 5, "-Infinity-3.12i", Equal, Greater);
    test("0", 2, 10, 5, "-Infinity+9.50i", Equal, Greater);
    test("1", -1, 10, 5, "-1.5332-4.50i", Greater, Less);
    test("1", 2, 10, 5, "-2.4023+11.0i", Less, Greater);
    test("-1", -1, 10, 5, "-0.3184-1.31i", Less, Greater);
    test("-1", 2, 10, 5, "-2.6523+14.0i", Greater, Greater);
    test("-1+i", -1, 10, 5, "-0.4414-2.12i", Less, Greater);
    test("-1+i", 2, 10, 5, "-2.2461+13.0i", Greater, Less);
    test("3", -1, 10, 5, "-0.43604-4.50i", Less, Greater);
    test("3", 2, 10, 5, "-1.2949+11.0i", Greater, Greater);
    test("-3", -1, 10, 5, "0.4668-1.81i", Less, Greater);
    test("-3", 2, 10, 5, "-1.5488+14.0i", Less, Less);
    test("-8", -1, 10, 5, "1.199-2.12i", Less, Less);
    test("-8", 2, 10, 5, "-0.56738+14.0i", Less, Less);
    test("8/27", -1, 10, 5, "-2.8242-4.0i", Less, Greater);
    test("8/27", 2, 10, 5, "-3.6367+10.5i", Greater, Less);
    test("-8/27", -1, 10, 5, "-1.809", Greater, Equal);
    test("-8/27", 2, 10, 5, "-3.883+14.0i", Greater, Greater);
    test("i", -1, 10, 5, "-1.090-2.75i", Less, Greater);
    test("i", 2, 10, 5, "-2.5352+12.5i", Greater, Greater);
    test("-8i", -1, 10, 5, "0.2349-6.25i", Less, Greater);
    test("-8i", 2, 10, 5, "-0.1621+9.50i", Greater, Greater);
    test("1/2+i/3", -1, 10, 5, "-1.9238-3.62i", Greater, Greater);
    test("1/2+i/3", 2, 10, 5, "-2.969+11.5i", Greater, Greater);
    test("-7/5-i/9", -1, 10, 5, "-1.707-7.50i", Greater, Greater);
    test("-7/5-i/9", 2, 10, 5, "-1.7285+7.75i", Less, Greater);
    test("-2+2i", -1, 10, 5, "0.15405-2.38i", Greater, Greater);
    test("-2+2i", 2, 10, 5, "-1.551+13.0i", Less, Less);
    test("3/4-i", -1, 10, 5, "-1.4941-5.25i", Greater, Greater);
    test("3/4-i", 2, 10, 5, "-2.086+10.0i", Greater, Greater);
    test("1/1000003+i/7", -1, 10, 5, "-3.320-2.12i", Less, Greater);
    test("1/1000003+i/7", 2, 10, 5, "-4.516+12.0i", Less, Less);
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
        let (z, o_re, o_im) = ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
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
        "-44.38+5.76e19i",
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
        "-44.361023+57952155664616982737.50381212914i",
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
        "-44.38+5.76e19i",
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
        "-44.38-5.76e19i",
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
        "-69.75+6.3e30i",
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
        "-69.75-6.3e30i",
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
        "-44.500183+57952155664616982729.77202566585i",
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
        "-44.50+5.76e19i",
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
        "-44.500183+57952155664616982736.05521097302i",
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
        "-44.50+5.76e19i",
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
        "-44.500183-57952155664616982745.23559859232i",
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
        "-44.50-5.76e19i",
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
        "-69.90942+6283185307179586476925286766560.0i",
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
        "-69.875+6.3e30i",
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
        "-69.90942-6283185307179586476925286766552.0i",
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
        "-69.875-6.3e30i",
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
        "-194.9131+1.2206148640347544487951092331471e85i",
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
        "-195.0+1.21e85i",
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
        "-46.62+5.76e19i",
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
        "-46.604797+57952155664616982740.64540478273i",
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
        "-46.62+5.76e19i",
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
        "-46.62-5.76e19i",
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
        "-72.01416+6283185307179586476925286766568.0i",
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
        "-72.0+6.3e30i",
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
        "-72.01416-6283185307179586476925286766552.0i",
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
        "-72.0-6.3e30i",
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
        "-197.0+1.21e85i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
        x,
        &Integer::from(3),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec(x, &Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_ref(&x, &Integer::from(3), 0, 10);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec(x, &Integer::from(3), 10, 0);
}

#[test]
#[should_panic]
fn lambert_w_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_ref(&x, &Integer::from(3), 10, 0);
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
    let (z, o_re, o_im) = ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
        &x, &k, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
            x.clone(),
            &k,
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
    if !x.is_real() {
        // - W_k(conj(x)) = conj(W_-k(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round(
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
    if k == 0u32
        && x.is_real()
        && !BigExponentFloat::lambert_w0_rational_prec(x.real(), 1)
            .0
            .is_nan()
    {
        // - agrees with the real function
        let (y, o) = BigExponentFloat::lambert_w0_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if k == -1i32
        && x.is_real()
        && x.real() < 0u32
        && !BigExponentFloat::lambert_w_minus_1_rational_prec(x.real(), 1)
            .0
            .is_nan()
    {
        // - agrees with the real function
        let (y, o) =
            BigExponentFloat::lambert_w_minus_1_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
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
        ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_ref(&x, &k, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::lambert_w_gaussian_rational_prec(x.clone(), &k, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::lambert_w_gaussian_rational_prec_round_ref(
            &x, &k, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn lambert_w_gaussian_rational_prec_properties() {
    gaussian_rational_pow_integer_part_precs_gen()
        .test_properties(lambert_w_gaussian_rational_prec_helper);
}

// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_cosh_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cos_gaussian_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50+0.50i",
        Less,
        Greater,
    );
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "1.0+0.25i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "0.50+0.50i", Less, Greater);
    test("3/5-4i/7", 1, 1, Up, Down, "1.0+0.25i", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0+0.25i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50+0.3405011023184846850987607208876i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0+0.34050110231848468509876072088719i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50+0.3405011023184846850987607208876i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0+0.34050110231848468509876072088719i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+0.3405011023184846850987607208876i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.96379105971246791186495065203332+0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.9637910597124679118649506520341+0.25i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.96379105971246791186495065203332+0.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.9637910597124679118649506520341+0.25i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.96379105971246791186495065203332+0.25i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.963791+0.34050110231848474i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.96379185+0.34050110231848468i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.963791+0.34050110231848474i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.96379185+0.34050110231848468i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.963791+0.34050110231848468i",
        Less,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "1.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "1.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "1.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "0.54004", Less, Equal);
    test("1", 10, 5, Ceiling, Floor, "0.5410", Greater, Equal);
    test("1", 10, 5, Down, Up, "0.54004", Less, Equal);
    test("1", 10, 5, Up, Down, "0.5410", Greater, Equal);
    test("1", 10, 5, Nearest, Nearest, "0.54004", Less, Equal);
    test("-1", 10, 5, Floor, Ceiling, "0.54004", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "0.5410", Greater, Equal);
    test("-1", 10, 5, Down, Up, "0.54004", Less, Equal);
    test("-1", 10, 5, Up, Down, "0.5410", Greater, Equal);
    test("-1", 10, 5, Nearest, Nearest, "0.54004", Less, Equal);
    test("i", 10, 5, Floor, Ceiling, "1.543", Less, Equal);
    test("i", 10, 5, Ceiling, Floor, "1.5449", Greater, Equal);
    test("i", 10, 5, Down, Up, "1.543", Less, Equal);
    test("i", 10, 5, Up, Down, "1.5449", Greater, Equal);
    test("i", 10, 5, Nearest, Nearest, "1.543", Less, Equal);
    test("-1+i", 10, 5, Floor, Ceiling, "0.83301+1.0i", Less, Greater);
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "0.8340+0.969i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "0.83301+1.0i", Less, Greater);
    test("-1+i", 10, 5, Up, Down, "0.8340+0.969i", Greater, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.8340+1.0i",
        Greater,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "0.83301-0.969i",
        Less,
        Greater,
    );
    test("-1-i", 10, 5, Ceiling, Floor, "0.8340-1.0i", Greater, Less);
    test("-1-i", 10, 5, Down, Up, "0.83301-1.0i", Less, Less);
    test("-1-i", 10, 5, Up, Down, "0.8340-0.969i", Greater, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "0.8340-1.0i",
        Greater,
        Less,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.41650", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-0.4160", Greater, Equal);
    test("-2", 10, 5, Down, Up, "-0.4160", Greater, Equal);
    test("-2", 10, 5, Up, Down, "-0.41650", Less, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-0.4160", Greater, Equal);
    test("2", 10, 5, Floor, Ceiling, "-0.41650", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "-0.4160", Greater, Equal);
    test("2", 10, 5, Down, Up, "-0.4160", Greater, Equal);
    test("2", 10, 5, Up, Down, "-0.41650", Less, Equal);
    test("2", 10, 5, Nearest, Nearest, "-0.4160", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "1.1035-0.50i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "1.105-0.531i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "1.1035-0.531i", Less, Less);
    test("3/5+4i/5", 10, 5, Up, Down, "1.105-0.50i", Greater, Greater);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "1.1035-0.50i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "1.230+0.359i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "1.2324+0.344i",
        Greater,
        Less,
    );
    test("-2/5+4i/5", 10, 5, Down, Up, "1.230+0.359i", Less, Greater);
    test("-2/5+4i/5", 10, 5, Up, Down, "1.2324+0.344i", Greater, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "1.2324+0.344i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.039-0.88i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.039001-0.906i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "-0.039001-0.906i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Up, Down, "-0.039-0.88i", Less, Greater);
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.039-0.88i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "0.94434", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "0.9453", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "0.94434", Less, Equal);
    test("1/3", 10, 5, Up, Down, "0.9453", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "0.9453", Greater, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "0.94434", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "0.9453", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "0.94434", Less, Equal);
    test("-1/3", 10, 5, Up, Down, "0.9453", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "0.9453", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "0.23511", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "0.2354", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "0.23511", Less, Equal);
    test("-4/3", 10, 5, Up, Down, "0.2354", Greater, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "0.2354", Greater, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0566-0.00043i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-1.055-0.000443i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Down,
        Up,
        "-1.055-0.000443i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "-1.0566-0.00043i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0566-0.00043i",
        Less,
        Greater,
    );
    test("i/10000000000", 10, 5, Floor, Ceiling, "1.0", Less, Equal);
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020",
        Greater,
        Equal,
    );
    test("i/10000000000", 10, 5, Down, Up, "1.0", Less, Equal);
    test("i/10000000000", 10, 5, Up, Down, "1.0020", Greater, Equal);
    test("i/10000000000", 10, 5, Nearest, Nearest, "1.0", Less, Equal);
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.54004-8.37e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.5410-8.7e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.54004-8.7e-11i",
        Less,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "0.5410-8.37e-11i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.54004-8.37e-11i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020",
        Greater,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0020",
        Greater,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.54004-6.41e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "0.5410-6.66e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.54004-6.66e-31i",
        Less,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "0.5410-6.41e-31i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.54004-6.66e-31i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-1.051-0.031i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "-1.051-0.031i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-1.051-0.031i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-1.051-0.031i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.1035-0.50i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.105-0.531i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "1.1035-0.531i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "1.105-0.50i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.1035-0.50i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-0.9902-1.11e-31i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-0.98926-1.17e-31i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-0.98926-1.17e-31i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-0.9902-1.11e-31i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-0.9902-1.11e-31i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.0-3.28e-46i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020-3.39e-46i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "1.0-3.39e-46i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0020-3.28e-46i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-3.28e-46i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-9.72e-61i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-1.01e-60i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "0.99902-1.01e-60i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0-9.72e-61i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-1.01e-60i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020",
        Greater,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0020",
        Greater,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.0-1.9e-60i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020-1.94e-60i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.0-1.94e-60i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0020-1.9e-60i",
        Greater,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-1.9e-60i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-8.81e-13i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Down,
        Up,
        "0.99902-9.1e-13i",
        Less,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.0-8.81e-13i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-9.1e-13i",
        Greater,
        Less,
    );
    test("3/4", 10, 5, Floor, Ceiling, "0.73145", Less, Equal);
    test("3/4", 10, 5, Ceiling, Floor, "0.7324", Greater, Equal);
    test("3/4", 10, 5, Down, Up, "0.73145", Less, Equal);
    test("3/4", 10, 5, Up, Down, "0.7324", Greater, Equal);
    test("3/4", 10, 5, Nearest, Nearest, "0.73145", Less, Equal);
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-1.76e-12i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-1.8e-12i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Down,
        Up,
        "0.99902-1.8e-12i",
        Less,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.0-1.76e-12i",
        Greater,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-1.8e-12i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-9.66e-13i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Down,
        Up,
        "0.99902-9.66e-13i",
        Less,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.0-9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-9.82e-11i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-1.0e-10i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Down,
        Up,
        "0.99902-1.0e-10i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Up,
        Down,
        "1.0-9.82e-11i",
        Greater,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-1.0e-10i",
        Greater,
        Less,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.97559-0.0303i",
        Less,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Ceiling,
        Floor,
        "0.9766-0.031i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, Down, Up, "0.97559-0.031i", Less, Less);
    test(
        "1/4+i/8",
        10,
        5,
        Up,
        Down,
        "0.9766-0.0303i",
        Greater,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.9766-0.031i",
        Greater,
        Less,
    );
    test("0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("1/3", 10, 1, Floor, Exact, "0.94434", Less, Equal);
}

#[test]
fn test_cos_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cos_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::cos_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "1.0+0.25i", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0+0.3405011023184846850987607208876i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.96379105971246791186495065203332+0.25i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.963791+0.34050110231848468i",
        Less,
        Less,
    );
    test("0", 10, 5, "1.0", Equal, Equal);
    test("1", 10, 5, "0.54004", Less, Equal);
    test("-1", 10, 5, "0.54004", Less, Equal);
    test("i", 10, 5, "1.543", Less, Equal);
    test("-1+i", 10, 5, "0.8340+1.0i", Greater, Greater);
    test("-1-i", 10, 5, "0.8340-1.0i", Greater, Less);
    test("-2", 10, 5, "-0.4160", Greater, Equal);
    test("2", 10, 5, "-0.4160", Greater, Equal);
    test("3/5+4i/5", 10, 5, "1.1035-0.50i", Less, Greater);
    test("-2/5+4i/5", 10, 5, "1.2324+0.344i", Greater, Less);
    test("-8/5-4i/5", 10, 5, "-0.039-0.88i", Less, Greater);
    test("1/3", 10, 5, "0.9453", Greater, Equal);
    test("-1/3", 10, 5, "0.9453", Greater, Equal);
    test("-4/3", 10, 5, "0.2354", Greater, Equal);
    test("22/7-i/3", 10, 5, "-1.0566-0.00043i", Less, Greater);
    test("i/10000000000", 10, 5, "1.0", Less, Equal);
    test("1+i/10000000000", 10, 5, "0.54004-8.37e-11i", Less, Greater);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "0.54004-6.66e-31i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.0527-0.0303i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "1.1035-0.50i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "-0.9902-1.11e-31i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "1.0-3.28e-46i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "1.0-1.01e-60i",
        Greater,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "1.0-1.9e-60i",
        Less,
        Greater,
    );
    test("1/1048576+i/1048576", 10, 5, "1.0-9.1e-13i", Greater, Less);
    test("3/4", 10, 5, "0.73145", Less, Equal);
    test("1/524288+i/1048576", 10, 5, "1.0-1.8e-12i", Greater, Less);
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "1.0-9.1e-13i",
        Greater,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "1.0-1.0e-10i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, "0.9766-0.031i", Greater, Less);
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn cos_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::cos_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn cos_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
        x.clone(),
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
    // - f(conj(x)) = conj(f(x))
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cos_gaussian_rational_prec_round(
        (&x).conjugate(),
        prec_re,
        prec_im,
        rm_re,
        -rm_im,
    );
    assert_eq!(z_alt, (&z).conjugate());
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) = y.cos_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cos_gaussian_rational_prec_round_properties() {
    gaussian_rational_cosh_part_precs_and_rms_gen()
        .test_properties(cos_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cos_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cos_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cos_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cos_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(cos_gaussian_rational_prec_helper);
}

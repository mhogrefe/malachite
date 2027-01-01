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
    gaussian_rational_part_precs_gen, gaussian_rational_tanh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_coth_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 1, 1, Floor, Ceiling, "1.0+1.0i", Less, Greater);
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "2.0+0.50i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "1.0+1.0i", Less, Greater);
    test("3/5-4i/7", 1, 1, Up, Down, "2.0+0.50i", Greater, Less);
    test("3/5-4i/7", 1, 1, Nearest, Nearest, "1.0+0.50i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0+0.65189491430518209211705336054391i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0+0.6518949143051820921170533605431i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "1.0+0.65189491430518209211705336054391i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "2.0+0.6518949143051820921170533605431i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+0.65189491430518209211705336054391i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.0815403381658724736087243462997+1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.081540338165872473608724346301+0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "1.0815403381658724736087243462997+1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "1.081540338165872473608724346301+0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.0815403381658724736087243462997+0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.081539+0.65189491430518209i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.0815411+0.65189491430518198i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "1.081539+0.65189491430518209i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "1.0815411+0.65189491430518198i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.0815411+0.65189491430518209i",
        Greater,
        Greater,
    );
    test("0", 10, 5, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", 10, 5, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0", 10, 5, Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "1.31", Less, Equal);
    test("1", 10, 5, Ceiling, Floor, "1.3145", Greater, Equal);
    test("1", 10, 5, Down, Up, "1.31", Less, Equal);
    test("1", 10, 5, Up, Down, "1.3145", Greater, Equal);
    test("1", 10, 5, Nearest, Nearest, "1.31", Less, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-1.3145", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-1.31", Greater, Equal);
    test("-1", 10, 5, Down, Up, "-1.31", Greater, Equal);
    test("-1", 10, 5, Up, Down, "-1.3145", Less, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-1.31", Greater, Equal);
    test("i", 10, 5, Floor, Ceiling, "-0.62i", Equal, Greater);
    test("i", 10, 5, Ceiling, Floor, "-0.656i", Equal, Less);
    test("i", 10, 5, Down, Up, "-0.656i", Equal, Less);
    test("i", 10, 5, Up, Down, "-0.62i", Equal, Greater);
    test("i", 10, 5, Nearest, Nearest, "-0.656i", Equal, Less);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.86816-0.211i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.8672-0.22i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "-0.8672-0.22i", Greater, Less);
    test("-1+i", 10, 5, Up, Down, "-0.86816-0.211i", Less, Greater);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.86816-0.22i",
        Less,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.86816+0.22i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.8672+0.211i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "-0.8672+0.22i", Greater, Greater);
    test("-1-i", 10, 5, Up, Down, "-0.86816+0.211i", Less, Less);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.86816+0.22i",
        Less,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-1.039", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-1.0371", Greater, Equal);
    test("-2", 10, 5, Down, Up, "-1.0371", Greater, Equal);
    test("-2", 10, 5, Up, Down, "-1.039", Less, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-1.0371", Greater, Equal);
    test("2", 10, 5, Floor, Ceiling, "1.0371", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "1.039", Greater, Equal);
    test("2", 10, 5, Down, Up, "1.0371", Less, Equal);
    test("2", 10, 5, Up, Down, "1.039", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "1.0371", Less, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.8203-0.531i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.82129-0.562i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "0.8203-0.562i", Less, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Up,
        Down,
        "0.82129-0.531i",
        Greater,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.8203-0.531i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.6504-0.719i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.64941-0.75i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.64941-0.75i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Up,
        Down,
        "-0.6504-0.719i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.64941-0.719i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.99512+0.0820i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.9941+0.078i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "-0.9941+0.0820i",
        Greater,
        Greater,
    );
    test("-8/5-4i/5", 10, 5, Up, Down, "-0.99512+0.078i", Less, Less);
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.9941+0.0820i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "3.109", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "3.1133", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "3.109", Less, Equal);
    test("1/3", 10, 5, Up, Down, "3.1133", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "3.109", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-3.1133", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-3.109", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-3.109", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-3.1133", Less, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "-3.109", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "-1.1504", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-1.148", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-1.148", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-1.1504", Less, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "-1.148", Greater, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.0020+0.00232i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.004+0.00220i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Down,
        Up,
        "1.0020+0.00232i",
        Less,
        Greater,
    );
    test("22/7-i/3", 10, 5, Up, Down, "1.004+0.00220i", Greater, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.0020+0.00232i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-9.66e9i",
        Equal,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-1.02e10i",
        Equal,
        Less,
    );
    test("i/10000000000", 10, 5, Down, Up, "-1.02e10i", Equal, Less);
    test("i/10000000000", 10, 5, Up, Down, "-9.66e9i", Equal, Greater);
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-1.02e10i",
        Equal,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.31-6.91e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.3145-7.3e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "1.31-7.3e-11i",
        Less,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.3145-6.91e-11i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.31-7.3e-11i",
        Less,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.3e30i",
        Equal,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.23e30i",
        Equal,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.3e30i",
        Equal,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.23e30i",
        Equal,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.3e30i",
        Equal,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.31-5.67e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.3145-5.9e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.31-5.9e-31i",
        Less,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.3145-5.67e-31i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.31-5.67e-31i",
        Less,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.2701e30",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.3e30",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.3e30",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.2701e30",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.3e30",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020+7.30e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "1.0020+7.30e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0020-7.30e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-1.0020-7.30e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.8203-0.531i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.82129-0.562i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.8203-0.562i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.82129-0.531i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.8203-0.531i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.004-7.7e-33i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0059-8.09e-33i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.004-8.09e-33i",
        Less,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0059-7.7e-33i",
        Greater,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0059-7.7e-33i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.3330-9.9e14i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.33350-1.02e15i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "0.3330-1.02e15i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "0.33350-9.9e14i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.33350-9.9e14i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "4.9951e29-4.95e29i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "5.001e29-5.15e29i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "4.9951e29-5.15e29i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "5.001e29-4.95e29i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "5.001e29-4.95e29i",
        Greater,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.85e30i",
        Equal,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-3.01e30i",
        Equal,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "-3.01e30i",
        Equal,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "-2.85e30i",
        Equal,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-3.01e30i",
        Equal,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.2673e29-3.76e29i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.269e29-4.0e29i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.2673e29-4.0e29i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.269e29-3.76e29i",
        Greater,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.2673e29-3.76e29i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "5.2e5-5.08e5i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "5.2531e5-5.2e5i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Down,
        Up,
        "5.2e5-5.2e5i",
        Less,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Up,
        Down,
        "5.2531e5-5.08e5i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "5.2e5-5.2e5i",
        Less,
        Less,
    );
    test("3/4", 10, 5, Floor, Ceiling, "1.574", Less, Equal);
    test("3/4", 10, 5, Ceiling, Floor, "1.5762", Greater, Equal);
    test("3/4", 10, 5, Down, Up, "1.574", Less, Equal);
    test("3/4", 10, 5, Up, Down, "1.5762", Greater, Equal);
    test("3/4", 10, 5, Nearest, Nearest, "1.574", Less, Equal);
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "4.1933e5-2.05e5i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "4.198e5-2.13e5i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Down,
        Up,
        "4.1933e5-2.13e5i",
        Less,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Up,
        Down,
        "4.198e5-2.05e5i",
        Greater,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "4.1933e5-2.13e5i",
        Less,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "5.2e5-5.08e5i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "5.2531e5-5.2e5i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Down,
        Up,
        "5.2e5-5.2e5i",
        Less,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Up,
        Down,
        "5.2531e5-5.08e5i",
        Greater,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "5.2e5-5.2e5i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "5.670e4-3.17e4i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Ceiling,
        Floor,
        "56768.0-3.3e4i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Down,
        Up,
        "5.670e4-3.3e4i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Up,
        Down,
        "56768.0-3.17e4i",
        Greater,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "56768.0-3.3e4i",
        Greater,
        Less,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "3.281-1.5i",
        Less,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Ceiling,
        Floor,
        "3.2852-1.56i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, Down, Up, "3.281-1.56i", Less, Less);
    test("1/4+i/8", 10, 5, Up, Down, "3.2852-1.5i", Greater, Greater);
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "3.2852-1.56i",
        Greater,
        Less,
    );
    test(
        "9/26843545600+12i/26843545600",
        10,
        5,
        Floor,
        Ceiling,
        "1.1e9-1.41e9i",
        Less,
        Greater,
    );
    test(
        "9/26843545600+12i/26843545600",
        10,
        5,
        Ceiling,
        Floor,
        "1.0758e9-1.48e9i",
        Greater,
        Less,
    );
    test(
        "9/26843545600+12i/26843545600",
        10,
        5,
        Down,
        Up,
        "1.1e9-1.48e9i",
        Less,
        Less,
    );
    test(
        "9/26843545600+12i/26843545600",
        10,
        5,
        Up,
        Down,
        "1.0758e9-1.41e9i",
        Greater,
        Greater,
    );
    test(
        "9/26843545600+12i/26843545600",
        10,
        5,
        Nearest,
        Nearest,
        "1.1e9-1.41e9i",
        Less,
        Greater,
    );
    test(
        "12/26843545600-9i/26843545600",
        10,
        5,
        Floor,
        Ceiling,
        "1.430e9+1.1e9i",
        Less,
        Greater,
    );
    test(
        "12/26843545600-9i/26843545600",
        10,
        5,
        Ceiling,
        Floor,
        "1.4324e9+1.04e9i",
        Greater,
        Less,
    );
    test(
        "12/26843545600-9i/26843545600",
        10,
        5,
        Down,
        Up,
        "1.430e9+1.1e9i",
        Less,
        Greater,
    );
    test(
        "12/26843545600-9i/26843545600",
        10,
        5,
        Up,
        Down,
        "1.4324e9+1.04e9i",
        Greater,
        Less,
    );
    test(
        "12/26843545600-9i/26843545600",
        10,
        5,
        Nearest,
        Nearest,
        "1.4324e9+1.1e9i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+3i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.0483e5-3.11e5i",
        Less,
        Greater,
    );
    test(
        "1/1048576+3i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.050e5-3.3e5i",
        Greater,
        Less,
    );
    test(
        "1/1048576+3i/1048576",
        10,
        5,
        Down,
        Up,
        "1.0483e5-3.3e5i",
        Less,
        Less,
    );
    test(
        "1/1048576+3i/1048576",
        10,
        5,
        Up,
        Down,
        "1.050e5-3.11e5i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+3i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0483e5-3.11e5i",
        Less,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("1/3", 10, 1, Floor, Exact, "3.109", Less, Equal);
}

#[test]
fn test_coth_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::coth_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::coth_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "1.0+0.50i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0+0.65189491430518209211705336054391i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "1.0815403381658724736087243462997+0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "1.0815411+0.65189491430518209i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, "1.31", Less, Equal);
    test("-1", 10, 5, "-1.31", Greater, Equal);
    test("i", 10, 5, "-0.656i", Equal, Less);
    test("-1+i", 10, 5, "-0.86816-0.22i", Less, Less);
    test("-1-i", 10, 5, "-0.86816+0.22i", Less, Greater);
    test("-2", 10, 5, "-1.0371", Greater, Equal);
    test("2", 10, 5, "1.0371", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.8203-0.531i", Less, Greater);
    test("-2/5+4i/5", 10, 5, "-0.64941-0.719i", Greater, Greater);
    test("-8/5-4i/5", 10, 5, "-0.9941+0.0820i", Greater, Greater);
    test("1/3", 10, 5, "3.109", Less, Equal);
    test("-1/3", 10, 5, "-3.109", Greater, Equal);
    test("-4/3", 10, 5, "-1.148", Greater, Equal);
    test("22/7-i/3", 10, 5, "1.0020+0.00232i", Less, Greater);
    test("i/10000000000", 10, 5, "-1.02e10i", Equal, Less);
    test("1+i/10000000000", 10, 5, "1.31-7.3e-11i", Less, Less);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "1.3e30i",
        Equal,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.31-5.67e-31i",
        Less,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-1.3e30",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.8203-0.531i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "1.0059-7.7e-33i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "0.33350-9.9e14i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "5.001e29-4.95e29i",
        Greater,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "-3.01e30i",
        Equal,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "1.2673e29-3.76e29i",
        Less,
        Greater,
    );
    test("1/1048576+i/1048576", 10, 5, "5.2e5-5.2e5i", Less, Less);
    test("3/4", 10, 5, "1.574", Less, Equal);
    test("1/524288+i/1048576", 10, 5, "4.1933e5-2.13e5i", Less, Less);
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "5.2e5-5.2e5i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "56768.0-3.3e4i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, "3.2852-1.56i", Greater, Less);
    test(
        "9/26843545600+12i/26843545600",
        10,
        5,
        "1.1e9-1.41e9i",
        Less,
        Greater,
    );
    test(
        "12/26843545600-9i/26843545600",
        10,
        5,
        "1.4324e9+1.1e9i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+3i/1048576",
        10,
        5,
        "1.0483e5-3.11e5i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn coth_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::coth_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn coth_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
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
    if x == 0u32 {
        return;
    }
    // - f(conj(x)) = conj(f(x))
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::coth_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = y.coth_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn coth_gaussian_rational_prec_round_properties() {
    gaussian_rational_tanh_part_precs_and_rms_gen()
        .test_properties(coth_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn coth_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::coth_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::coth_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::coth_gaussian_rational_prec_round_ref(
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
fn coth_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(coth_gaussian_rational_prec_helper);
}

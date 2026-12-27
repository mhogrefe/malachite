// Copyright © 2026 Mikhail Hogrefe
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
fn test_tanh_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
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
        "0.50-0.25i",
        Less,
        Greater,
    );
    test("3/5-4i/7", 1, 1, Ceiling, Floor, "1.0-0.50i", Greater, Less);
    test("3/5-4i/7", 1, 1, Down, Up, "0.50-0.50i", Less, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "1.0-0.25i", Greater, Greater);
    test("3/5-4i/7", 1, 1, Nearest, Nearest, "0.50-0.50i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.4087893348416536506003311370528i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.40878933484165365060033113705318i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50-0.40878933484165365060033113705318i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0-0.4087893348416536506003311370528i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.4087893348416536506003311370528i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.6782107756040360525179631626146-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.67821077560403605251796316261543-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.6782107756040360525179631626146-0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.67821077560403605251796316261543-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.67821077560403605251796316261543-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.67821026-0.40878933484165364i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.6782112-0.40878933484165370i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.67821026-0.40878933484165370i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.6782112-0.40878933484165364i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.6782112-0.40878933484165364i",
        Greater,
        Greater,
    );
    test("0", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "0.76074", Less, Equal);
    test("1", 10, 5, Ceiling, Floor, "0.7617", Greater, Equal);
    test("1", 10, 5, Down, Up, "0.76074", Less, Equal);
    test("1", 10, 5, Up, Down, "0.7617", Greater, Equal);
    test("1", 10, 5, Nearest, Nearest, "0.7617", Greater, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-0.7617", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-0.76074", Greater, Equal);
    test("-1", 10, 5, Down, Up, "-0.76074", Greater, Equal);
    test("-1", 10, 5, Up, Down, "-0.7617", Less, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-0.7617", Less, Equal);
    test("i", 10, 5, Floor, Ceiling, "1.56i", Equal, Greater);
    test("i", 10, 5, Ceiling, Floor, "1.5i", Equal, Less);
    test("i", 10, 5, Down, Up, "1.56i", Equal, Greater);
    test("i", 10, 5, Up, Down, "1.5i", Equal, Less);
    test("i", 10, 5, Nearest, Nearest, "1.56i", Equal, Greater);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0840+0.281i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.082+0.266i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "-1.082+0.281i", Greater, Greater);
    test("-1+i", 10, 5, Up, Down, "-1.0840+0.266i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0840+0.266i",
        Less,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0840-0.266i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.082-0.281i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "-1.082-0.281i", Greater, Less);
    test("-1-i", 10, 5, Up, Down, "-1.0840-0.266i", Less, Greater);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0840-0.266i",
        Less,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.9648", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-0.96387", Greater, Equal);
    test("-2", 10, 5, Down, Up, "-0.96387", Greater, Equal);
    test("-2", 10, 5, Up, Down, "-0.9648", Less, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-0.96387", Greater, Equal);
    test("2", 10, 5, Floor, Ceiling, "0.96387", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "0.9648", Greater, Equal);
    test("2", 10, 5, Down, Up, "0.96387", Less, Equal);
    test("2", 10, 5, Up, Down, "0.9648", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "0.96387", Less, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.84668+0.562i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.8477+0.531i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "0.84668+0.562i", Less, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "0.8477+0.531i", Greater, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.8477+0.562i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.6797+0.781i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.67871+0.75i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.67871+0.781i",
        Greater,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Up, Down, "-0.6797+0.75i", Less, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.67871+0.75i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0-0.078i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902-0.0820i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "-0.99902-0.0820i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Up, Down, "-1.0-0.078i", Less, Greater);
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.99902-0.0820i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Floor, Ceiling, "0.3213", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "0.32178", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "0.3213", Less, Equal);
    test("1/3", 10, 5, Up, Down, "0.32178", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "0.3213", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-0.32178", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-0.3213", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.3213", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.32178", Less, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "-0.3213", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "-0.87012", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-0.8691", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-0.8691", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-0.87012", Less, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "-0.87012", Less, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.99707-0.00220i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "0.9980-0.00232i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "0.99707-0.00232i", Less, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "0.9980-0.00220i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.99707-0.00232i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.0e-10i",
        Equal,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "9.82e-11i",
        Equal,
        Less,
    );
    test("i/10000000000", 10, 5, Down, Up, "1.0e-10i", Equal, Greater);
    test("i/10000000000", 10, 5, Up, Down, "9.82e-11i", Equal, Less);
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.82e-11i",
        Equal,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.76074+4.4e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.7617+4.18e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.76074+4.4e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "0.7617+4.18e-11i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.7617+4.18e-11i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9e-31i",
        Equal,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-8.38e-31i",
        Equal,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-8.38e-31i",
        Equal,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-7.9e-31i",
        Equal,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31i",
        Equal,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.76074+3.33e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "0.7617+3.20e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.76074+3.33e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "0.7617+3.20e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.7617+3.33e-31i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-7.8809e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-7.8809e-31",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-7.9e-31",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902-7.30e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "0.99902-7.63e-868588963806503655302257837834i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "1.0-7.30e-868588963806503655302257837834i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902+7.30e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-0.99902+7.63e-868588963806503655302257837834i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-1.0+7.30e-868588963806503655302257837834i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.84668+0.562i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.8477+0.531i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.84668+0.562i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.8477+0.531i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.8477+0.562i",
        Greater,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.9941+8.09e-33i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "0.99512+7.7e-33i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.9941+8.09e-33i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "0.99512+7.7e-33i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.99512+7.7e-33i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.3319e-31+1.05e-15i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "3.336e-31+9.99e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "3.3319e-31+1.05e-15i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "3.336e-31+9.99e-16i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.3319e-31+9.99e-16i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "9.9994e-31+1.04e-30i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.001e-30+9.9e-31i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "9.9994e-31+1.04e-30i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "1.001e-30+9.9e-31i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.9994e-31+9.9e-31i",
        Less,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.5e-31i",
        Equal,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "3.5e-31i",
        Equal,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.9e-31+2.47e-30i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "7.9040e-31+2.4e-30i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "7.9e-31+2.47e-30i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "7.9040e-31+2.4e-30i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.9e-31+2.4e-30i",
        Less,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "9.5554e-7+9.24e-7i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Down,
        Up,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Up,
        Down,
        "9.5554e-7+9.24e-7i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test("3/4", 10, 5, Floor, Ceiling, "0.6348", Less, Equal);
    test("3/4", 10, 5, Ceiling, Floor, "0.63574", Greater, Equal);
    test("3/4", 10, 5, Down, Up, "0.6348", Less, Equal);
    test("3/4", 10, 5, Up, Down, "0.63574", Greater, Equal);
    test("3/4", 10, 5, Nearest, Nearest, "0.6348", Less, Equal);
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.9055e-6+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.9e-6+9.24e-7i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Down,
        Up,
        "1.9055e-6+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.9e-6+9.24e-7i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.9e-6+9.5e-7i",
        Greater,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "9.5554e-7+9.24e-7i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Down,
        Up,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Up,
        Down,
        "9.5554e-7+9.24e-7i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.00001320+7.6e-6i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Ceiling,
        Floor,
        "0.000013217+7.39e-6i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Down,
        Up,
        "0.00001320+7.6e-6i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Up,
        Down,
        "0.000013217+7.39e-6i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "0.000013217+7.6e-6i",
        Greater,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.2485+0.121i",
        Less,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Ceiling,
        Floor,
        "0.24878+0.117i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, Down, Up, "0.2485+0.121i", Less, Greater);
    test("1/4+i/8", 10, 5, Up, Down, "0.24878+0.117i", Greater, Less);
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.2485+0.117i",
        Less,
        Less,
    );
    test("0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("1/3", 10, 1, Floor, Exact, "0.3213", Less, Equal);
}

#[test]
fn test_tanh_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::tanh_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.50-0.50i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50-0.4087893348416536506003311370528i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.67821077560403605251796316261543-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.6782112-0.40878933484165364i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "0.7617", Greater, Equal);
    test("-1", 10, 5, "-0.7617", Less, Equal);
    test("i", 10, 5, "1.56i", Equal, Greater);
    test("-1+i", 10, 5, "-1.0840+0.266i", Less, Less);
    test("-1-i", 10, 5, "-1.0840-0.266i", Less, Greater);
    test("-2", 10, 5, "-0.96387", Greater, Equal);
    test("2", 10, 5, "0.96387", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.8477+0.562i", Greater, Greater);
    test("-2/5+4i/5", 10, 5, "-0.67871+0.75i", Greater, Less);
    test("-8/5-4i/5", 10, 5, "-0.99902-0.0820i", Greater, Less);
    test("1/3", 10, 5, "0.3213", Less, Equal);
    test("-1/3", 10, 5, "-0.3213", Greater, Equal);
    test("-4/3", 10, 5, "-0.87012", Less, Equal);
    test("22/7-i/3", 10, 5, "0.99707-0.00232i", Less, Less);
    test("i/10000000000", 10, 5, "9.82e-11i", Equal, Less);
    test("1+i/10000000000", 10, 5, "0.7617+4.18e-11i", Greater, Less);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31i",
        Equal,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "0.7617+3.33e-31i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "1.0-7.63e-868588963806503655302257837834i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.0+7.63e-868588963806503655302257837834i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.8477+0.562i",
        Greater,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.99512+7.7e-33i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "3.3319e-31+9.99e-16i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "9.9994e-31+9.9e-31i",
        Less,
        Less,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "3.33e-31i",
        Equal,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "7.9e-31+2.4e-30i",
        Less,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test("3/4", 10, 5, "0.6348", Less, Equal);
    test(
        "1/524288+i/1048576",
        10,
        5,
        "1.9e-6+9.5e-7i",
        Greater,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "0.000013217+7.6e-6i",
        Greater,
        Greater,
    );
    test("1/4+i/8", 10, 5, "0.2485+0.117i", Less, Less);
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn tanh_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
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
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = y.tanh_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn tanh_gaussian_rational_prec_round_properties() {
    gaussian_rational_tanh_part_precs_and_rms_gen()
        .test_properties(tanh_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn tanh_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::tanh_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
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
fn tanh_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(tanh_gaussian_rational_prec_helper);
}

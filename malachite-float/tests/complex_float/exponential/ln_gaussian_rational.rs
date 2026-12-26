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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_5, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_gaussian_rational_prec_round() {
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
            ComplexFloat::ln_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::ln_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "-0.25#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "-0.12#1-1.0#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "-0.12#1-1.0#1i", Greater, Less);
    test("3/5-4i/7", 1, 1, Up, Down, "-0.25#1-0.50#1i", Less, Greater);
    test(
        "3/5-4i/7",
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
        1,
        100,
        Floor,
        Ceiling,
        "-0.25#1-0.76101275422472977260717583362052#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "-0.12#1-0.76101275422472977260717583362131#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "-0.12#1-0.76101275422472977260717583362131#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "-0.25#1-0.76101275422472977260717583362052#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "-0.25#1-0.76101275422472977260717583362052#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "-0.18805223150293965252284004430751#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "-0.18805223150293965252284004430731#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "-0.18805223150293965252284004430731#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "-0.18805223150293965252284004430751#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "-0.18805223150293965252284004430751#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "-0.18805242#20-0.76101275422472969#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "-0.18805218#20-0.76101275422472980#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "-0.18805218#20-0.76101275422472980#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "-0.18805242#20-0.76101275422472969#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "-0.18805218#20-0.76101275422472980#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "-Infinity", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "-Infinity", Equal, Equal);
    test("0", 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("0", 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("1", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "3.25#5i", Equal, Greater);
    test("-1", 10, 5, Ceiling, Floor, "3.12#5i", Equal, Less);
    test("-1", 10, 5, Down, Up, "3.25#5i", Equal, Greater);
    test("-1", 10, 5, Up, Down, "3.12#5i", Equal, Less);
    test("-1", 10, 5, Nearest, Nearest, "3.12#5i", Equal, Less);
    test("i", 10, 5, Floor, Ceiling, "1.62#5i", Equal, Greater);
    test("i", 10, 5, Ceiling, Floor, "1.56#5i", Equal, Less);
    test("i", 10, 5, Down, Up, "1.62#5i", Equal, Greater);
    test("i", 10, 5, Up, Down, "1.56#5i", Equal, Less);
    test("i", 10, 5, Nearest, Nearest, "1.56#5i", Equal, Less);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "0.34619#10+2.38#5i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "0.34668#10+2.25#5i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "0.34619#10+2.38#5i", Less, Greater);
    test("-1+i", 10, 5, Up, Down, "0.34668#10+2.25#5i", Greater, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.34668#10+2.38#5i",
        Greater,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "0.34619#10-2.25#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "0.34668#10-2.38#5i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "0.34619#10-2.38#5i", Less, Less);
    test(
        "-1-i",
        10,
        5,
        Up,
        Down,
        "0.34668#10-2.25#5i",
        Greater,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "0.34668#10-2.38#5i",
        Greater,
        Less,
    );
    test(
        "-2",
        10,
        5,
        Floor,
        Ceiling,
        "0.69238#10+3.25#5i",
        Less,
        Greater,
    );
    test(
        "-2",
        10,
        5,
        Ceiling,
        Floor,
        "0.69336#10+3.12#5i",
        Greater,
        Less,
    );
    test("-2", 10, 5, Down, Up, "0.69238#10+3.25#5i", Less, Greater);
    test("-2", 10, 5, Up, Down, "0.69336#10+3.12#5i", Greater, Less);
    test(
        "-2",
        10,
        5,
        Nearest,
        Nearest,
        "0.69336#10+3.12#5i",
        Greater,
        Less,
    );
    test("2", 10, 5, Floor, Ceiling, "0.69238#10", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "0.69336#10", Greater, Equal);
    test("2", 10, 5, Down, Up, "0.69238#10", Less, Equal);
    test("2", 10, 5, Up, Down, "0.69336#10", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "0.69336#10", Greater, Equal);
    test(
        "3/5+4i/5", 10, 5, Floor, Ceiling, "0.938#5i", Equal, Greater,
    );
    test("3/5+4i/5", 10, 5, Ceiling, Floor, "0.906#5i", Equal, Less);
    test("3/5+4i/5", 10, 5, Down, Up, "0.938#5i", Equal, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "0.906#5i", Equal, Less);
    test(
        "3/5+4i/5", 10, 5, Nearest, Nearest, "0.938#5i", Equal, Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.11157#10+2.12#5i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.11145#10+2.00#5i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.11145#10+2.12#5i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Up,
        Down,
        "-0.11157#10+2.00#5i",
        Less,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.11157#10+2.00#5i",
        Less,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.58105#10-2.62#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.58203#10-2.75#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "0.58105#10-2.75#5i",
        Less,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "0.58203#10-2.62#5i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.58203#10-2.62#5i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "-1.0996#10", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "-1.0977#10", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "-1.0977#10", Greater, Equal);
    test("1/3", 10, 5, Up, Down, "-1.0996#10", Less, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "-1.0977#10", Greater, Equal);
    test(
        "-1/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0996#10+3.25#5i",
        Less,
        Greater,
    );
    test(
        "-1/3",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0977#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-1/3",
        10,
        5,
        Down,
        Up,
        "-1.0977#10+3.25#5i",
        Greater,
        Greater,
    );
    test("-1/3", 10, 5, Up, Down, "-1.0996#10+3.12#5i", Less, Less);
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0977#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-4/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.28760#10+3.25#5i",
        Less,
        Greater,
    );
    test(
        "-4/3",
        10,
        5,
        Ceiling,
        Floor,
        "0.28809#10+3.12#5i",
        Greater,
        Less,
    );
    test("-4/3", 10, 5, Down, Up, "0.28760#10+3.25#5i", Less, Greater);
    test("-4/3", 10, 5, Up, Down, "0.28809#10+3.12#5i", Greater, Less);
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.28760#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.1504#10-0.105#5i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.1523#10-0.109#5i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Down,
        Up,
        "1.1504#10-0.109#5i",
        Less,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "1.1523#10-0.105#5i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.1504#10-0.105#5i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-23.031#10+1.62#5i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-23.000#10+1.56#5i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-23.000#10+1.62#5i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-23.031#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-23.031#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "4.9962e-21#10+1.02e-10#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "5.0028e-21#10+9.82e-11#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "4.9962e-21#10+1.02e-10#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "5.0028e-21#10+9.82e-11#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "5.0028e-21#10+9.82e-11#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-69.375#10-1.56#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-69.250#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-69.250#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-69.375#10-1.56#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-69.375#10-1.56#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "3.1085e-61#10+7.89e-31#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "3.1115e-61#10+7.64e-31#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "3.1085e-61#10+7.89e-31#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "3.1115e-61#10+7.64e-31#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "3.1115e-61#10+7.89e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-69.375#10+3.25#5i",
        Less,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-69.250#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-69.250#10+3.25#5i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-69.375#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-69.375#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "69.000#10-3.33e-31#5i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "69.125#10-3.45e-31#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "69.000#10-3.45e-31#5i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "69.125#10-3.33e-31#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "69.125#10-3.33e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "69.000#10+3.25#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "69.125#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "69.000#10+3.25#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "69.125#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "69.125#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.3988e-9#10+0.938#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.4006e-9#10+0.906#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "1.3988e-9#10+0.938#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "1.4006e-9#10+0.906#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.4006e-9#10+0.938#5i",
        Greater,
        Greater,
    );
    test("0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("1", 1, 1, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_ln_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::ln_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::ln_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "-0.25#1-1.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "-0.25#1-0.76101275422472977260717583362052#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "-0.18805223150293965252284004430751#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "-0.18805218#20-0.76101275422472980#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, "-Infinity", Equal, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "3.12#5i", Equal, Less);
    test("i", 10, 5, "1.56#5i", Equal, Less);
    test("-1+i", 10, 5, "0.34668#10+2.38#5i", Greater, Greater);
    test("-1-i", 10, 5, "0.34668#10-2.38#5i", Greater, Less);
    test("-2", 10, 5, "0.69336#10+3.12#5i", Greater, Less);
    test("2", 10, 5, "0.69336#10", Greater, Equal);
    test("3/5+4i/5", 10, 5, "0.938#5i", Equal, Greater);
    test("-2/5+4i/5", 10, 5, "-0.11157#10+2.00#5i", Less, Less);
    test("-8/5-4i/5", 10, 5, "0.58203#10-2.62#5i", Greater, Greater);
    test("1/3", 10, 5, "-1.0977#10", Greater, Equal);
    test("-1/3", 10, 5, "-1.0977#10+3.12#5i", Greater, Less);
    test("-4/3", 10, 5, "0.28760#10+3.12#5i", Less, Less);
    test("22/7-i/3", 10, 5, "1.1504#10-0.105#5i", Less, Greater);
    test("i/10000000000", 10, 5, "-23.031#10+1.56#5i", Less, Less);
    test(
        "1+i/10000000000",
        10,
        5,
        "5.0028e-21#10+9.82e-11#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-69.375#10-1.56#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "3.1115e-61#10+7.89e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-69.375#10+3.12#5i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "69.125#10-3.33e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "69.125#10+3.12#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "1.4006e-9#10+0.938#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::ln_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::ln_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_fail_1() {
    ComplexFloat::ln_gaussian_rational_prec(GaussianRational::from_str("3/5-4i/7").unwrap(), 0, 10);
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::ln_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_fail_2() {
    ComplexFloat::ln_gaussian_rational_prec(GaussianRational::from_str("3/5-4i/7").unwrap(), 10, 0);
}

#[test]
#[should_panic]
fn ln_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::ln_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::ln_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::ln_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::ln_gaussian_rational_prec_round(
            (&x).conjugate(),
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
    // - agrees with the function of a `ComplexFloat`, if x can be converted to one
    if let Ok(y) = ComplexFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) = y.ln_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::ln_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn ln_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_5()
        .test_properties(ln_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::ln_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::ln_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::ln_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn ln_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(ln_gaussian_rational_prec_helper);
}

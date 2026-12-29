// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Two;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_unsigned_base_part_precs_gen,
    gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_unsigned_pow_x_minus_1_gaussian_rational_prec_round() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
                base, &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
                base, x, prec_re, prec_im, rm_re, rm_im,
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
        3,
        1,
        1,
        Floor,
        Ceiling,
        "0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7", 3, 1, 1, Ceiling, Floor, "1.0-2.0i", Greater, Less,
    );
    test("3/5-4i/7", 3, 1, 1, Down, Up, "0.50-2.0i", Less, Less);
    test("3/5-4i/7", 3, 1, 1, Up, Down, "1.0-1.0i", Greater, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "0.50-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "1.0-1.1354510574815103404947008422044i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Down,
        Up,
        "0.50-1.1354510574815103404947008422044i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Up,
        Down,
        "1.0-1.135451057481510340494700842203i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "0.50-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "0.5645905901898655732327598613704-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "0.56459059018986557323275986137121-2.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Down,
        Up,
        "0.5645905901898655732327598613704-2.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Up,
        Down,
        "0.56459059018986557323275986137121-1.0i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "0.5645905901898655732327598613704-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.5645-1.1354504i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Ceiling,
        Floor,
        "0.56543-1.135452i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Down,
        Up,
        "0.5645-1.135452i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Up,
        Down,
        "0.56543-1.1354504i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.5645-1.1354504i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Floor,
        Ceiling,
        "0.5645905901898655732327598613704-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Ceiling,
        Floor,
        "0.56459059018986557323275986137121-1.1354510574815103404947008422044i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Down,
        Up,
        "0.5645905901898655732327598613704-1.1354510574815103404947008422044i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Up,
        Down,
        "0.56459059018986557323275986137121-1.135451057481510340494700842203i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Nearest,
        Nearest,
        "0.5645905901898655732327598613704-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        Floor,
        Ceiling,
        "0.39795-0.5847759i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        Nearest,
        Nearest,
        "0.398-0.58477688i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.6133-1.635464i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.6133-1.6354656i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        Floor,
        Ceiling,
        "0.42334-2.881638i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        Nearest,
        Nearest,
        "0.42334-2.8816414i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        Floor,
        Ceiling,
        "0.004333-3.852303i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        Nearest,
        Nearest,
        "0.004333-3.852303i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        Floor,
        Ceiling,
        "-3.2227-6.874680i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        Nearest,
        Nearest,
        "-3.2227-6.874680i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        Floor,
        Ceiling,
        "-14.84-7.738007i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        Nearest,
        Nearest,
        "-14.828-7.7380142i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        Floor,
        Ceiling,
        "-44.75+45.511780i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        Nearest,
        Nearest,
        "-44.688+45.511780i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "3.5380e11-7.7963330e10i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "3.543e11-7.796346e10i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test(
        "3/5-4i/7", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal,
    );
    test("3/5-4i/7", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", 3, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 3, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", 4, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 4, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 3, 10, 20, Floor, Ceiling, "2.0", Equal, Equal);
    test("1", 3, 10, 20, Nearest, Nearest, "2.0", Equal, Equal);
    test("1", 4, 10, 20, Floor, Ceiling, "3.0", Equal, Equal);
    test("1", 4, 10, 20, Nearest, Nearest, "3.0", Equal, Equal);
    test("-1", 3, 10, 20, Floor, Ceiling, "-0.66699", Less, Equal);
    test("-1", 3, 10, 20, Nearest, Nearest, "-0.66699", Less, Equal);
    test("-1", 4, 10, 20, Floor, Ceiling, "-0.75", Equal, Equal);
    test("-1", 4, 10, 20, Nearest, Nearest, "-0.75", Equal, Equal);
    test("2", 3, 10, 20, Floor, Ceiling, "8.0", Equal, Equal);
    test("2", 3, 10, 20, Nearest, Nearest, "8.0", Equal, Equal);
    test("2", 4, 10, 20, Floor, Ceiling, "15.0", Equal, Equal);
    test("2", 4, 10, 20, Nearest, Nearest, "15.0", Equal, Equal);
    test("-3", 3, 10, 20, Floor, Ceiling, "-0.96387", Less, Equal);
    test("-3", 3, 10, 20, Nearest, Nearest, "-0.9629", Greater, Equal);
    test("-3", 4, 10, 20, Floor, Ceiling, "-0.984", Equal, Equal);
    test("-3", 4, 10, 20, Nearest, Nearest, "-0.984", Equal, Equal);
    test("1/2", 3, 10, 20, Floor, Ceiling, "0.73145", Less, Equal);
    test("1/2", 3, 10, 20, Nearest, Nearest, "0.7324", Greater, Equal);
    test("1/2", 4, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("1/2", 4, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1/2", 3, 10, 20, Floor, Ceiling, "-0.4229", Less, Equal);
    test("-1/2", 3, 10, 20, Nearest, Nearest, "-0.4229", Less, Equal);
    test("-1/2", 4, 10, 20, Floor, Ceiling, "-0.50", Equal, Equal);
    test("-1/2", 4, 10, 20, Nearest, Nearest, "-0.50", Equal, Equal);
    test("3/2", 3, 10, 20, Floor, Ceiling, "4.1953", Less, Equal);
    test("3/2", 3, 10, 20, Nearest, Nearest, "4.1953", Less, Equal);
    test("3/2", 4, 10, 20, Floor, Ceiling, "7.0", Equal, Equal);
    test("3/2", 4, 10, 20, Nearest, Nearest, "7.0", Equal, Equal);
    test("2/3", 3, 10, 20, Floor, Ceiling, "1.0801", Less, Equal);
    test("2/3", 3, 10, 20, Nearest, Nearest, "1.0801", Less, Equal);
    test("2/3", 4, 10, 20, Floor, Ceiling, "1.520", Less, Equal);
    test("2/3", 4, 10, 20, Nearest, Nearest, "1.520", Less, Equal);
    test("-1/3", 3, 10, 20, Floor, Ceiling, "-0.3066", Less, Equal);
    test("-1/3", 3, 10, 20, Nearest, Nearest, "-0.3066", Less, Equal);
    test("-1/3", 4, 10, 20, Floor, Ceiling, "-0.3701", Less, Equal);
    test("-1/3", 4, 10, 20, Nearest, Nearest, "-0.3701", Less, Equal);
    test(
        "i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.54590+0.8905773i",
        Less,
        Greater,
    );
    test(
        "i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.5449+0.8905773i",
        Greater,
        Greater,
    );
    test(
        "i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.81738+0.9830284i",
        Less,
        Greater,
    );
    test(
        "i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.8164+0.98302746i",
        Greater,
        Less,
    );
    test(
        "-i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.54590-0.89057636i",
        Less,
        Greater,
    );
    test(
        "-i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.5449-0.8905773i",
        Greater,
        Less,
    );
    test(
        "-i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.81738-0.98302746i",
        Less,
        Greater,
    );
    test(
        "-i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.8164-0.98302746i",
        Greater,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.2124+1.542526i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.21216+1.5425243i",
        Greater,
        Less,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.63379+1.966057i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.6328+1.9660549i",
        Greater,
        Less,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "3.255e9+1.24853e9i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "3.255e9+1.24853e9i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "9.835e11+4.901925e11i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "9.8462e11+4.9019198e11i",
        Greater,
        Less,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0+1.728010e-48i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0+1.728010e-48i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0+6.117401e-61i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0+6.1173949e-61i",
        Less,
        Less,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0020+1.571909e-48i",
        Less,
        Greater,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0+1.571909e-48i",
        Greater,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0020+2.2445593e-61i",
        Less,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0+2.2445593e-61i",
        Greater,
        Greater,
    );
    test("-100", 3, 10, 20, Floor, Ceiling, "-1.0", Less, Equal);
    test("-100", 3, 10, 20, Nearest, Nearest, "-1.0", Less, Equal);
    test("-100", 4, 10, 20, Floor, Ceiling, "-1.0", Less, Equal);
    test("-100", 4, 10, 20, Nearest, Nearest, "-1.0", Less, Equal);
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "8.659e-31",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "8.659e-31",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1.0924e-30",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.094e-30",
        Greater,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-3.756e-61+8.666534e-31i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-3.756e-61+8.6665192e-31i",
        Less,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-5.980e-61+1.093594e-30i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-5.980e-61+1.0935927e-30i",
        Less,
        Less,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "241.75+2.105966e-28i",
        Less,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "242.0+2.105966e-28i",
        Greater,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1022.0+1.119840e-27i",
        Less,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1023.0+1.1198389e-27i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-0.88965-9.629462e-32i",
        Less,
        Greater,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-0.8887-9.6294710e-32i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-0.93848-6.8349542e-32i",
        Less,
        Greater,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-0.938-6.8349542e-32i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.44189+1.2499300e-30i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.4424+1.2499e-30i",
        Greater,
        Less,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.58691+1.735973e-30i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.58691+1.7359701e-30i",
        Less,
        Less,
    );
    test("0", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("1", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("1", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-1", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("2", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-3", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-3", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1/2", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("1/2", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("1/2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1/2", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test(
        "-1/2",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1/2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1/2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("3/2", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("3/2", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("3/2", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3/2", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2/3", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("2/3", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("2/3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2/3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-1/3", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test(
        "-1/3",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1/3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-1/3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("i", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("i", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-i", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-i", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-100+i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-100+i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-100+i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-100+i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-100+2i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-100+2i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-100+2i", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-100+2i", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-100", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test(
        "-100",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-100", 1, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-100", 1, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0+1.6943289e-18i",
        Less,
        Greater,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0+1.6943289e-18i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "-1.0-8.6171847e-11i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "-1.0-8.6171847e-11i",
        Less,
        Greater,
    );
    test("3/2", 4, 10, 20, Exact, Exact, "7.0", Equal, Equal);
    test("5", 3, 10, 20, Exact, Exact, "242.0", Equal, Equal);
    test("-3", 2, 10, 20, Exact, Exact, "-0.88", Equal, Equal);
}

#[test]
fn test_unsigned_pow_x_minus_1_gaussian_rational_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
                base, &x, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
                base, x, prec_re, prec_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "0.50-1.0i", Less, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "0.50-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "0.5645905901898655732327598613704-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        "0.5645905901898655732327598613704-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test("3/5-4i/7", 2, 10, 20, "0.398-0.58477688i", Greater, Less);
    test("3/5-4i/7", 4, 10, 20, "0.6133-1.6354656i", Less, Less);
    test("3/5-4i/7", 7, 10, 20, "0.42334-2.8816414i", Less, Less);
    test("3/5-4i/7", 10, 10, 20, "0.004333-3.852303i", Less, Greater);
    test("3/5-4i/7", 27, 10, 20, "-3.2227-6.874680i", Less, Greater);
    test("3/5-4i/7", 100, 10, 20, "-14.828-7.7380142i", Greater, Less);
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        "-44.688+45.511780i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        "3.543e11-7.796346e10i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 20, "-1.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, "0.0", Equal, Equal);
    test("0", 3, 10, 20, "0.0", Equal, Equal);
    test("0", 4, 10, 20, "0.0", Equal, Equal);
    test("1", 3, 10, 20, "2.0", Equal, Equal);
    test("1", 4, 10, 20, "3.0", Equal, Equal);
    test("-1", 3, 10, 20, "-0.66699", Less, Equal);
    test("-1", 4, 10, 20, "-0.75", Equal, Equal);
    test("2", 3, 10, 20, "8.0", Equal, Equal);
    test("2", 4, 10, 20, "15.0", Equal, Equal);
    test("-3", 3, 10, 20, "-0.9629", Greater, Equal);
    test("-3", 4, 10, 20, "-0.984", Equal, Equal);
    test("1/2", 3, 10, 20, "0.7324", Greater, Equal);
    test("1/2", 4, 10, 20, "1.0", Equal, Equal);
    test("-1/2", 3, 10, 20, "-0.4229", Less, Equal);
    test("-1/2", 4, 10, 20, "-0.50", Equal, Equal);
    test("3/2", 3, 10, 20, "4.1953", Less, Equal);
    test("3/2", 4, 10, 20, "7.0", Equal, Equal);
    test("2/3", 3, 10, 20, "1.0801", Less, Equal);
    test("2/3", 4, 10, 20, "1.520", Less, Equal);
    test("-1/3", 3, 10, 20, "-0.3066", Less, Equal);
    test("-1/3", 4, 10, 20, "-0.3701", Less, Equal);
    test("i", 3, 10, 20, "-0.5449+0.8905773i", Greater, Greater);
    test("i", 4, 10, 20, "-0.8164+0.98302746i", Greater, Less);
    test("-i", 3, 10, 20, "-0.5449-0.8905773i", Greater, Less);
    test("-i", 4, 10, 20, "-0.8164-0.98302746i", Greater, Greater);
    test("1/2+i", 3, 10, 20, "-0.21216+1.5425243i", Greater, Less);
    test("1/2+i", 4, 10, 20, "-0.6328+1.9660549i", Greater, Less);
    test("20+i/3", 3, 10, 20, "3.255e9+1.24853e9i", Less, Greater);
    test(
        "20+i/3",
        4,
        10,
        20,
        "9.8462e11+4.9019198e11i",
        Greater,
        Less,
    );
    test("-100+i", 3, 10, 20, "-1.0+1.728010e-48i", Less, Greater);
    test("-100+i", 4, 10, 20, "-1.0+6.1173949e-61i", Less, Less);
    test("-100+2i", 3, 10, 20, "-1.0+1.571909e-48i", Greater, Greater);
    test(
        "-100+2i",
        4,
        10,
        20,
        "-1.0+2.2445593e-61i",
        Greater,
        Greater,
    );
    test("-100", 3, 10, 20, "-1.0", Less, Equal);
    test("-100", 4, 10, 20, "-1.0", Less, Equal);
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        "8.659e-31",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        "1.094e-30",
        Greater,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        "-3.756e-61+8.6665192e-31i",
        Less,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        "-5.980e-61+1.0935927e-30i",
        Less,
        Less,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        "242.0+2.105966e-28i",
        Greater,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        "1023.0+1.1198389e-27i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        "-0.8887-9.6294710e-32i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        "-0.938-6.8349542e-32i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        "0.4424+1.2499e-30i",
        Greater,
        Less,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        "0.58691+1.7359701e-30i",
        Less,
        Less,
    );
    test("0", 0, 10, 20, "0.0", Equal, Equal);
    test("0", 1, 10, 20, "0.0", Equal, Equal);
    test("1", 0, 10, 20, "-1.0", Equal, Equal);
    test("1", 1, 10, 20, "0.0", Equal, Equal);
    test("-1", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 20, "0.0", Equal, Equal);
    test("2", 0, 10, 20, "-1.0", Equal, Equal);
    test("2", 1, 10, 20, "0.0", Equal, Equal);
    test("-3", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-3", 1, 10, 20, "0.0", Equal, Equal);
    test("1/2", 0, 10, 20, "-1.0", Equal, Equal);
    test("1/2", 1, 10, 20, "0.0", Equal, Equal);
    test("-1/2", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-1/2", 1, 10, 20, "0.0", Equal, Equal);
    test("3/2", 0, 10, 20, "-1.0", Equal, Equal);
    test("3/2", 1, 10, 20, "0.0", Equal, Equal);
    test("2/3", 0, 10, 20, "-1.0", Equal, Equal);
    test("2/3", 1, 10, 20, "0.0", Equal, Equal);
    test("-1/3", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-1/3", 1, 10, 20, "0.0", Equal, Equal);
    test("i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 20, "0.0", Equal, Equal);
    test("-i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-i", 1, 10, 20, "0.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, "-1.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, "0.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, "-1.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, "0.0", Equal, Equal);
    test("-100+i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-100+i", 1, 10, 20, "0.0", Equal, Equal);
    test("-100+2i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-100+2i", 1, 10, 20, "0.0", Equal, Equal);
    test("-100", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-100", 1, 10, 20, "0.0", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        "-1.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        "-1.0+1.6943289e-18i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        "-1.0-8.6171847e-11i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_5() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_5() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_fail_6() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref_fail_6() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_ref_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
            base, &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
            base,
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
    // - the result for the conjugate is the conjugate of the result
    if base > 1 && x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
                base,
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `power_of_2_x_minus_1_gaussian_rational`, if the base is 2
    if base == 2 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `power_of_10_x_minus_1_gaussian_rational`, if the base is 10
    if base == 10 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the power of the square of the base is the power of the base with twice the exponent
    if base > 1 && base < 0x1_0000_0000 && true && rm_re != Exact && rm_im != Exact {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
                base * base,
                &x,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        let (z_alt_2, o_re_alt_2, o_im_alt_2) =
            ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round(
                base,
                &x * GaussianRational::TWO,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z_alt_2);
        assert_eq!(o_re_alt, o_re_alt_2);
        assert_eq!(o_im_alt, o_im_alt_2);
    }
    // - the imaginary part is that of the power
    let (z_alt, _, o_im_alt) =
        ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
            base, &x, prec_re, prec_im, Floor, rm_im,
        );
    assert_eq!(
        ComparableBigExponentFloatRef(&z_alt.imaginary),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_pow_x_minus_1_part_precs_and_rms_gen()
        .test_properties(unsigned_pow_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, u64, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_ref(
            base, &x, prec_re, prec_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec(
            base,
            x.clone(),
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::unsigned_pow_x_minus_1_gaussian_rational_prec_round_ref(
            base, &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn unsigned_pow_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_base_part_precs_gen()
        .test_properties(unsigned_pow_x_minus_1_gaussian_rational_prec_helper);
}

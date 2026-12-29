// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    gaussian_rational_big_exponent_float_base_part_precs_gen,
    gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen,
};
use malachite_float::{
    BigExponentFloat, ComplexBigExponentFloat as Complex, ComplexBigExponentFloat,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round() {
    let test = |s,
                base,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let base = BigExponentFloat::from_str(base).unwrap();
        for (z, o_re, o_im) in [
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x, &base, prec_re, prec_im, rm_re, rm_im,
            ),
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
                x, &base, prec_re, prec_im, rm_re, rm_im,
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
        "2.5",
        1,
        1,
        Floor,
        Ceiling,
        "0.50-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Ceiling,
        Floor,
        "1.0-0.50i",
        Greater,
        Less,
    );
    test("3/5-4i/7", "2.5", 1, 1, Down, Up, "0.50-0.50i", Less, Less);
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Up,
        Down,
        "1.0-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.37436146464025884220007723050354i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.3743614646402588422000772305039i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Down,
        Up,
        "0.50-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Up,
        Down,
        "1.0-0.37436146464025884220007723050354i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Floor,
        Ceiling,
        "0.57844921044355630398624689949-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Ceiling,
        Floor,
        "0.57844921044355630398624689949258-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Down,
        Up,
        "0.57844921044355630398624689949-0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Up,
        Down,
        "0.57844921044355630398624689949258-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        Nearest,
        Nearest,
        "0.57844921044355630398624689949-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.578-0.3743610i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Ceiling,
        Floor,
        "0.57910-0.37436152i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Down,
        Up,
        "0.578-0.37436152i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Up,
        Down,
        "0.57910-0.3743610i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.578-0.37436152i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Floor,
        Ceiling,
        "0.57844921044355630398624689949-0.37436146464025884220007723050354i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Ceiling,
        Floor,
        "0.57844921044355630398624689949258-0.3743614646402588422000772305039i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Down,
        Up,
        "0.57844921044355630398624689949-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Up,
        Down,
        "0.57844921044355630398624689949258-0.37436146464025884220007723050354i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        Nearest,
        Nearest,
        "0.57844921044355630398624689949-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "3.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.4824-0.31223345i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "3.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.4824-0.3122339i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.76465-0.4948788i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.76465-0.4948788i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.766+0.49487925i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.76465+0.4948788i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "0.75",
        10,
        20,
        Floor,
        Ceiling,
        "-1.84+1.1923733i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.75",
        10,
        20,
        Nearest,
        Nearest,
        "-1.8418+1.192371i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "10.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.2300-0.14897323i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "10.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.23022-0.1489735i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "1.0e30",
        10,
        20,
        Floor,
        Ceiling,
        "0.0076675-0.0049657598i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e30",
        10,
        20,
        Nearest,
        Nearest,
        "0.007675-0.0049657598i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e-30",
        10,
        20,
        Floor,
        Ceiling,
        "-0.007675+0.0049656704i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e-30",
        10,
        20,
        Nearest,
        Nearest,
        "-0.007675+0.00496566i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "1.000001",
        10,
        20,
        Floor,
        Ceiling,
        "5.550e5-359686.50i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.000001",
        10,
        20,
        Nearest,
        Nearest,
        "5.5603e5-359687.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "-0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "-0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "3/5-4i/7",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "-Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "NaN",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3/5-4i/7",
        "NaN",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("21/4", "2.5", 10, 20, Floor, Ceiling, "2.0", Equal, Equal);
    test("21/4", "2.5", 10, 20, Nearest, Nearest, "2.0", Equal, Equal);
    test("7", "0.5", 10, 20, Floor, Ceiling, "-3.0", Equal, Equal);
    test("7", "0.5", 10, 20, Nearest, Nearest, "-3.0", Equal, Equal);
    test("7", "0.25", 10, 20, Floor, Ceiling, "-1.5", Equal, Equal);
    test("7", "0.25", 10, 20, Nearest, Nearest, "-1.5", Equal, Equal);
    test(
        "2+4i",
        "25.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.50+0.28808069i",
        Equal,
        Greater,
    );
    test(
        "2+4i",
        "25.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.50+0.28808069i",
        Equal,
        Greater,
    );
    test(
        "-2/5+4i/5",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.337803i",
        Equal,
        Greater,
    );
    test(
        "-2/5+4i/5",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.3378048i",
        Equal,
        Less,
    );
    test("0", "2.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", "2.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", "0.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", "0.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", "2.5", 10, 20, Floor, Ceiling, "0.7559", Less, Equal);
    test(
        "1", "2.5", 10, 20, Nearest, Nearest, "0.75684", Greater, Equal,
    );
    test("1", "0.5", 10, 20, Floor, Ceiling, "-1.0", Equal, Equal);
    test("1", "0.5", 10, 20, Nearest, Nearest, "-1.0", Equal, Equal);
    test(
        "-1",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1", "0.5", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "-1", "0.5", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test("2", "2.5", 10, 20, Floor, Ceiling, "1.1973", Less, Equal);
    test(
        "2", "2.5", 10, 20, Nearest, Nearest, "1.199", Greater, Equal,
    );
    test("2", "0.5", 10, 20, Floor, Ceiling, "-1.586", Less, Equal);
    test("2", "0.5", 10, 20, Nearest, Nearest, "-1.586", Less, Equal);
    test(
        "-2",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "3.4286003i",
        Equal,
        Greater,
    );
    test(
        "-2",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "3.428596i",
        Equal,
        Less,
    );
    test(
        "-2",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-4.5323563i",
        Equal,
        Greater,
    );
    test(
        "-2",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-4.532364i",
        Equal,
        Less,
    );
    test(
        "i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.3779+0.85715008i",
        Less,
        Greater,
    );
    test(
        "i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842+0.8571491i",
        Greater,
        Less,
    );
    test(
        "i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50-1.1330891i",
        Equal,
        Greater,
    );
    test(
        "i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50-1.133091i",
        Equal,
        Less,
    );
    test(
        "-i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.3779-0.8571491i",
        Less,
        Greater,
    );
    test(
        "-i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842-0.8571491i",
        Greater,
        Greater,
    );
    test(
        "-i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50+1.133091i",
        Equal,
        Greater,
    );
    test(
        "-i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50+1.133091i",
        Equal,
        Greater,
    );
    test(
        "3/5+4i/5",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.63379+0.50600529i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.6348+0.50600529i",
        Greater,
        Greater,
    );
    test(
        "3/5+4i/5",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.8398-0.6689014i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.83887-0.66890240i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.7143002i",
        Equal,
        Greater,
    );
    test(
        "-1+i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.714298i",
        Equal,
        Less,
    );
    test(
        "-1+i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-2.2661781i",
        Equal,
        Greater,
    );
    test(
        "-1+i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-2.266182i",
        Equal,
        Less,
    );
    test("1/3", "2.5", 10, 20, Floor, Ceiling, "0.3135", Less, Equal);
    test(
        "1/3", "2.5", 10, 20, Nearest, Nearest, "0.31396", Greater, Equal,
    );
    test("1/3", "0.5", 10, 20, Floor, Ceiling, "-0.4150", Less, Equal);
    test(
        "1/3", "0.5", 10, 20, Nearest, Nearest, "-0.4150", Less, Equal,
    );
    test(
        "-1/3", "2.5", 10, 20, Floor, Ceiling, "-0.44287", Less, Equal,
    );
    test(
        "-1/3", "2.5", 10, 20, Nearest, Nearest, "-0.4424", Greater, Equal,
    );
    test(
        "-1/3", "0.5", 10, 20, Floor, Ceiling, "0.58496", Less, Equal,
    );
    test(
        "-1/3", "0.5", 10, 20, Nearest, Nearest, "0.58496", Less, Equal,
    );
    test(
        "22/7-i/3",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.555-0.08762145i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.555-0.087621570i",
        Less,
        Less,
    );
    test(
        "22/7-i/3",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-2.0586+0.11583i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-2.055+0.11582935i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "8.597e-31",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "8.6128e-31",
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.1386e-30",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.1386e-30",
        Less,
        Equal,
    );
    test(
        "1+i/10000000000",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.7559+5.4567850e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684+5.4567850e-11i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0020-7.213474e-11i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0-7.213474e-11i",
        Greater,
        Greater,
    );
    test("0", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test(
        "0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("1/3", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/3", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1/3", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "1/3", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("2", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test(
        "2", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("-1", "0.0", 10, 20, Floor, Ceiling, "NaN", Equal, Equal);
    test("-1", "0.0", 10, 20, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "-1", "Infinity", 10, 20, Floor, Ceiling, "NaN", Equal, Equal,
    );
    test(
        "-1", "Infinity", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "-1/2-i/3", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-1/2-i/3", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test("-3/2", "0.0", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-3/2", "0.0", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-3/2", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "-3/2", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("21/4", "2.5", 10, 20, Exact, Exact, "2.0", Equal, Equal);
    test("7", "0.5", 10, 20, Exact, Exact, "-3.0", Equal, Equal);
}

#[test]
fn test_log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let base = BigExponentFloat::from_str(base).unwrap();
            for (z, o_re, o_im) in [
                Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
                    &x, &base, prec_re, prec_im,
                ),
                Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
                    x, &base, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", "2.5", 1, 1, "0.50-0.25i", Less, Greater);
    test(
        "3/5-4i/7",
        "2.5",
        1,
        100,
        "0.50-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        1,
        "0.57844921044355630398624689949-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "2.5",
        100,
        100,
        "0.57844921044355630398624689949-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test("3/5-4i/7", "3.0", 10, 20, "0.4824-0.3122339i", Less, Less);
    test(
        "3/5-4i/7",
        "2.0",
        10,
        20,
        "0.76465-0.4948788i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "0.5",
        10,
        20,
        "-0.76465+0.4948788i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "0.75",
        10,
        20,
        "-1.8418+1.192371i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "10.0",
        10,
        20,
        "0.23022-0.1489735i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "1.0e30",
        10,
        20,
        "0.007675-0.0049657598i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1.0e-30",
        10,
        20,
        "-0.007675+0.00496566i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "1.000001",
        10,
        20,
        "5.5603e5-359687.0i",
        Greater,
        Less,
    );
    test("3/5-4i/7", "0.0", 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", "-0.0", 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("3/5-4i/7", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("3/5-4i/7", "-Infinity", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("3/5-4i/7", "NaN", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("21/4", "2.5", 10, 20, "2.0", Equal, Equal);
    test("7", "0.5", 10, 20, "-3.0", Equal, Equal);
    test("7", "0.25", 10, 20, "-1.5", Equal, Equal);
    test("2+4i", "25.0", 10, 20, "0.50+0.28808069i", Equal, Greater);
    test("-2/5+4i/5", "0.5", 10, 20, "-1.3378048i", Equal, Less);
    test("0", "2.5", 10, 20, "0.0", Equal, Equal);
    test("0", "0.5", 10, 20, "0.0", Equal, Equal);
    test("1", "2.5", 10, 20, "0.75684", Greater, Equal);
    test("1", "0.5", 10, 20, "-1.0", Equal, Equal);
    test("-1", "2.5", 10, 20, "-Infinity", Equal, Equal);
    test("-1", "0.5", 10, 20, "Infinity", Equal, Equal);
    test("2", "2.5", 10, 20, "1.199", Greater, Equal);
    test("2", "0.5", 10, 20, "-1.586", Less, Equal);
    test("-2", "2.5", 10, 20, "3.428596i", Equal, Less);
    test("-2", "0.5", 10, 20, "-4.532364i", Equal, Less);
    test("i", "2.5", 10, 20, "0.37842+0.8571491i", Greater, Less);
    test("i", "0.5", 10, 20, "-0.50-1.133091i", Equal, Less);
    test("-i", "2.5", 10, 20, "0.37842-0.8571491i", Greater, Greater);
    test("-i", "0.5", 10, 20, "-0.50+1.133091i", Equal, Greater);
    test(
        "3/5+4i/5",
        "2.5",
        10,
        20,
        "0.6348+0.50600529i",
        Greater,
        Greater,
    );
    test(
        "3/5+4i/5",
        "0.5",
        10,
        20,
        "-0.83887-0.66890240i",
        Greater,
        Less,
    );
    test("-1+i", "2.5", 10, 20, "1.714298i", Equal, Less);
    test("-1+i", "0.5", 10, 20, "-2.266182i", Equal, Less);
    test("1/3", "2.5", 10, 20, "0.31396", Greater, Equal);
    test("1/3", "0.5", 10, 20, "-0.4150", Less, Equal);
    test("-1/3", "2.5", 10, 20, "-0.4424", Greater, Equal);
    test("-1/3", "0.5", 10, 20, "0.58496", Less, Equal);
    test("22/7-i/3", "2.5", 10, 20, "1.555-0.087621570i", Less, Less);
    test(
        "22/7-i/3",
        "0.5",
        10,
        20,
        "-2.055+0.11582935i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        "2.5",
        10,
        20,
        "8.6128e-31",
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "0.5",
        10,
        20,
        "-1.1386e-30",
        Less,
        Equal,
    );
    test(
        "1+i/10000000000",
        "2.5",
        10,
        20,
        "0.75684+5.4567850e-11i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        "0.5",
        10,
        20,
        "-1.0-7.213474e-11i",
        Greater,
        Greater,
    );
    test("0", "0.0", 10, 20, "0.0", Equal, Equal);
    test("0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("1/3", "0.0", 10, 20, "0.0", Equal, Equal);
    test("1/3", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("2", "0.0", 10, 20, "0.0", Equal, Equal);
    test("2", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-1", "0.0", 10, 20, "NaN", Equal, Equal);
    test("-1", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("-1/2-i/3", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-1/2-i/3", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-3/2", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-3/2", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("0", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("0", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_fail_3() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref_fail_3() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_fail_4() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref_fail_4() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref_fail_1() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref_fail_2() {
    let base = BigExponentFloat::from_str("2.5").unwrap();
    Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        BigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
            &x, &base, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
            x.clone(),
            &base,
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
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round(
                (&x).conjugate(),
                &base,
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
    // - agrees with `log_base_1_plus_x_gaussian_rational`, if the base is a `u64` greater than 1
    if big_exponent_float_exponent_is_small(&base)
        && let Ok(b) = u64::try_from(&base)
        && b > 1
    {
        let (z_alt, o_re_alt, o_im_alt) =
            Complex::log_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x, b, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `log_base_rational_base_1_plus_x_gaussian_rational`, if the base is finite and
    //   greater than 1
    if base.is_finite() && big_exponent_float_exponent_is_small(&base) && base > 1u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x,
                &Rational::exact_from(&base),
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
    }
    // - agrees with `log_base_power_of_2_1_plus_x_gaussian_rational` for a base of 1/4, except for
    //   the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) =
        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
            &x,
            &BigExponentFloat::from_str("0.25").unwrap(),
            prec_re,
            prec_im,
            Floor,
            Ceiling,
        );
    let (z_alt_2, o_re_alt_2, o_im_alt_2) =
        Complex::log_base_power_of_2_1_plus_x_gaussian_rational_prec_round_ref(
            &x, -2, prec_re, prec_im, Floor, Ceiling,
        );
    if !z_alt.real.is_nan() && !z_alt.imaginary.is_nan() {
        assert_eq!(z_alt, z_alt_2);
    }
    assert_eq!(o_re_alt, o_re_alt_2);
    assert_eq!(o_im_alt, o_im_alt_2);
    // - a base that is not positive, or is 1, or is NaN, gives NaNs
    if base.is_nan() || base < 0u32 || base == 1u32 {
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
    }
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x)
        && base.is_finite()
        && base > 0u32
        && base != 1u32
    {
        let (z_alt, o_re_alt, o_im_alt) = y.log_base_big_exponent_float_base_1_plus_x_prec_round(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_properties() {
    gaussian_rational_log_base_big_exponent_float_base_1_plus_x_part_precs_and_rms_gen()
        .test_properties(
            log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_helper,
        );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, BigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) =
        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_ref(
            &x, &base, prec_re, prec_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec(
            x.clone(),
            &base,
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
        Complex::log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_round_ref(
            &x, &base, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_properties() {
    gaussian_rational_big_exponent_float_base_part_precs_gen()
        .test_properties(log_base_big_exponent_float_base_1_plus_x_gaussian_rational_prec_helper);
}

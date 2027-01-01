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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
    gaussian_rational_rational_base_part_precs_gen,
};
use malachite_float::{ComplexBigExponentFloat as Complex, ComplexBigExponentFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_rational_base_1_plus_x_gaussian_rational_prec_round() {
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
        let base = Rational::from_str(base).unwrap();
        for (z, o_re, o_im) in [
            Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
                &x, &base, prec_re, prec_im, rm_re, rm_im,
            ),
            Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
        "5/2",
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
        "5/2",
        1,
        1,
        Ceiling,
        Floor,
        "1.0-0.50i",
        Greater,
        Less,
    );
    test("3/5-4i/7", "5/2", 1, 1, Down, Up, "0.50-0.50i", Less, Less);
    test(
        "3/5-4i/7",
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "3",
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
        "3",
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
        "2",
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
        "2",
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
        "10",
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
        "10",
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
        "1000001/1000000",
        10,
        20,
        Floor,
        Ceiling,
        "5.2941e5-343024.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1000001/1000000",
        10,
        20,
        Nearest,
        Nearest,
        "5.304e5-343024.0i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1267650600228229401496703205376",
        10,
        20,
        Floor,
        Ceiling,
        "0.007645-0.0049487874i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1267650600228229401496703205376",
        10,
        20,
        Nearest,
        Nearest,
        "0.007645-0.0049487874i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.8418-1.192371i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.8418-1.192371i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1000000000000000000000000000000/3",
        10,
        20,
        Floor,
        Ceiling,
        "0.0077896-0.0050460324i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1000000000000000000000000000000/3",
        10,
        20,
        Nearest,
        Nearest,
        "0.007797-0.0050460324i",
        Greater,
        Greater,
    );
    test("21/4", "5/2", 10, 20, Floor, Ceiling, "2.0", Equal, Equal);
    test("21/4", "5/2", 10, 20, Nearest, Nearest, "2.0", Equal, Equal);
    test("7", "4", 10, 20, Floor, Ceiling, "1.5", Equal, Equal);
    test("7", "4", 10, 20, Nearest, Nearest, "1.5", Equal, Equal);
    test(
        "2+4i",
        "25",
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
        "25",
        10,
        20,
        Nearest,
        Nearest,
        "0.50+0.28808069i",
        Equal,
        Greater,
    );
    test("-5/9", "3/2", 10, 20, Floor, Ceiling, "-2.0", Equal, Equal);
    test(
        "-5/9", "3/2", 10, 20, Nearest, Nearest, "-2.0", Equal, Equal,
    );
    test(
        "2+4i",
        "125",
        10,
        20,
        Floor,
        Ceiling,
        "0.3330+0.1920538i",
        Less,
        Greater,
    );
    test(
        "2+4i",
        "125",
        10,
        20,
        Nearest,
        Nearest,
        "0.33350+0.19205356i",
        Greater,
        Less,
    );
    test("0", "5/2", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", "5/2", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0", "4/3", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", "4/3", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", "5/2", 10, 20, Floor, Ceiling, "0.7559", Less, Equal);
    test(
        "1", "5/2", 10, 20, Nearest, Nearest, "0.75684", Greater, Equal,
    );
    test("1", "4/3", 10, 20, Floor, Ceiling, "2.406", Less, Equal);
    test(
        "1", "4/3", 10, 20, Nearest, Nearest, "2.4102", Greater, Equal,
    );
    test(
        "-1",
        "5/2",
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
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1",
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test("2", "5/2", 10, 20, Floor, Ceiling, "1.1973", Less, Equal);
    test(
        "2", "5/2", 10, 20, Nearest, Nearest, "1.199", Greater, Equal,
    );
    test("2", "4/3", 10, 20, Floor, Ceiling, "3.8164", Less, Equal);
    test(
        "2", "4/3", 10, 20, Nearest, Nearest, "3.820", Greater, Equal,
    );
    test(
        "-2",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "10.920364i",
        Equal,
        Greater,
    );
    test(
        "-2",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "10.920364i",
        Equal,
        Greater,
    );
    test(
        "i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.203+2.7300911i",
        Less,
        Greater,
    );
    test(
        "i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051+2.7300911i",
        Greater,
        Greater,
    );
    test(
        "-i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.203-2.730087i",
        Less,
        Greater,
    );
    test(
        "-i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051-2.7300911i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.0195+1.611668i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.023+1.6116657i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "5.4601822i",
        Equal,
        Greater,
    );
    test(
        "-1+i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "5.4601822i",
        Equal,
        Greater,
    );
    test("1/3", "5/2", 10, 20, Floor, Ceiling, "0.3135", Less, Equal);
    test(
        "1/3", "5/2", 10, 20, Nearest, Nearest, "0.31396", Greater, Equal,
    );
    test("1/3", "4/3", 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("1/3", "4/3", 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "-1/3", "5/2", 10, 20, Floor, Ceiling, "-0.44287", Less, Equal,
    );
    test(
        "-1/3", "5/2", 10, 20, Nearest, Nearest, "-0.4424", Greater, Equal,
    );
    test("-1/3", "4/3", 10, 20, Floor, Ceiling, "-1.410", Less, Equal);
    test(
        "-1/3", "4/3", 10, 20, Nearest, Nearest, "-1.410", Less, Equal,
    );
    test(
        "22/7-i/3",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "4.9453-0.2790813i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "4.953-0.27908182i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.7394e-30",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.743e-30",
        Greater,
        Equal,
    );
    test(
        "1+i/10000000000",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.406+1.738032e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.4102+1.7380297e-10i",
        Greater,
        Less,
    );
    test("21/4", "5/2", 10, 20, Exact, Exact, "2.0", Equal, Equal);
    test("7", "4", 10, 20, Exact, Exact, "1.5", Equal, Equal);
}

#[test]
fn test_log_base_rational_base_1_plus_x_gaussian_rational_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let base = Rational::from_str(base).unwrap();
            for (z, o_re, o_im) in [
                Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
                    &x, &base, prec_re, prec_im,
                ),
                Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
                    x, &base, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", "5/2", 1, 1, "0.50-0.25i", Less, Greater);
    test(
        "3/5-4i/7",
        "5/2",
        1,
        100,
        "0.50-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        "5/2",
        100,
        1,
        "0.57844921044355630398624689949-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        "5/2",
        100,
        100,
        "0.57844921044355630398624689949-0.3743614646402588422000772305039i",
        Less,
        Less,
    );
    test("3/5-4i/7", "3", 10, 20, "0.4824-0.3122339i", Less, Less);
    test("3/5-4i/7", "2", 10, 20, "0.76465-0.4948788i", Less, Greater);
    test(
        "3/5-4i/7",
        "10",
        10,
        20,
        "0.23022-0.1489735i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        "1000001/1000000",
        10,
        20,
        "5.304e5-343024.0i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        "1267650600228229401496703205376",
        10,
        20,
        "0.007645-0.0049487874i",
        Less,
        Greater,
    );
    test("3/5-4i/7", "4/3", 10, 20, "1.8418-1.192371i", Less, Greater);
    test(
        "3/5-4i/7",
        "1000000000000000000000000000000/3",
        10,
        20,
        "0.007797-0.0050460324i",
        Greater,
        Greater,
    );
    test("21/4", "5/2", 10, 20, "2.0", Equal, Equal);
    test("7", "4", 10, 20, "1.5", Equal, Equal);
    test("2+4i", "25", 10, 20, "0.50+0.28808069i", Equal, Greater);
    test("-5/9", "3/2", 10, 20, "-2.0", Equal, Equal);
    test("2+4i", "125", 10, 20, "0.33350+0.19205356i", Greater, Less);
    test("0", "5/2", 10, 20, "0.0", Equal, Equal);
    test("0", "4/3", 10, 20, "0.0", Equal, Equal);
    test("1", "5/2", 10, 20, "0.75684", Greater, Equal);
    test("1", "4/3", 10, 20, "2.4102", Greater, Equal);
    test("-1", "5/2", 10, 20, "-Infinity", Equal, Equal);
    test("-1", "4/3", 10, 20, "-Infinity", Equal, Equal);
    test("2", "5/2", 10, 20, "1.199", Greater, Equal);
    test("2", "4/3", 10, 20, "3.820", Greater, Equal);
    test("-2", "5/2", 10, 20, "3.428596i", Equal, Less);
    test("-2", "4/3", 10, 20, "10.920364i", Equal, Greater);
    test("i", "5/2", 10, 20, "0.37842+0.8571491i", Greater, Less);
    test("i", "4/3", 10, 20, "1.2051+2.7300911i", Greater, Greater);
    test("-i", "5/2", 10, 20, "0.37842-0.8571491i", Greater, Greater);
    test("-i", "4/3", 10, 20, "1.2051-2.7300911i", Greater, Less);
    test(
        "3/5+4i/5",
        "5/2",
        10,
        20,
        "0.6348+0.50600529i",
        Greater,
        Greater,
    );
    test("3/5+4i/5", "4/3", 10, 20, "2.023+1.6116657i", Greater, Less);
    test("-1+i", "5/2", 10, 20, "1.714298i", Equal, Less);
    test("-1+i", "4/3", 10, 20, "5.4601822i", Equal, Greater);
    test("1/3", "5/2", 10, 20, "0.31396", Greater, Equal);
    test("1/3", "4/3", 10, 20, "1.0", Equal, Equal);
    test("-1/3", "5/2", 10, 20, "-0.4424", Greater, Equal);
    test("-1/3", "4/3", 10, 20, "-1.410", Less, Equal);
    test("22/7-i/3", "5/2", 10, 20, "1.555-0.087621570i", Less, Less);
    test(
        "22/7-i/3",
        "4/3",
        10,
        20,
        "4.953-0.27908182i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        "5/2",
        10,
        20,
        "8.6128e-31",
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        "4/3",
        10,
        20,
        "2.743e-30",
        Greater,
        Equal,
    );
    test(
        "1+i/10000000000",
        "5/2",
        10,
        20,
        "0.75684+5.4567850e-11i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        "4/3",
        10,
        20,
        "2.4102+1.7380297e-10i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_5() {
    let base = Rational::from_str("1").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_5() {
    let base = Rational::from_str("1").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_fail_3() {
    let base = Rational::from_str("1").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_ref_fail_3() {
    let base = Rational::from_str("1").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_ref_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_7() {
    let base = Rational::from_str("0").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_7() {
    let base = Rational::from_str("0").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_fail_5() {
    let base = Rational::from_str("0").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_ref_fail_5() {
    let base = Rational::from_str("0").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_ref_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        &base,
        10,
        10,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
        &x, &base, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
            Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
    if let Ok(b) = u64::try_from(&base)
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
    // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_round_properties() {
    gaussian_rational_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
        .test_properties(log_base_rational_base_1_plus_x_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, Rational, u64, u64),
) {
    let (z, o_re, o_im) = Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_ref(
        &x, &base, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec(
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
        Complex::log_base_rational_base_1_plus_x_gaussian_rational_prec_round_ref(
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
fn log_base_rational_base_1_plus_x_gaussian_rational_prec_properties() {
    gaussian_rational_rational_base_part_precs_gen()
        .test_properties(log_base_rational_base_1_plus_x_gaussian_rational_prec_helper);
}

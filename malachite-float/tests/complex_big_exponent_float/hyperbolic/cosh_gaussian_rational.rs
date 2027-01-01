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
fn test_cosh_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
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
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.34432403928322628826091999858105i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.3443240392832262882609199985814i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50-0.3443240392832262882609199985814i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0-0.34432403928322628826091999858105i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-0.3443240392832262882609199985814i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.99712942655123990902802593513820-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.9971294265512399090280259351390-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.99712942655123990902802593513820-0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.9971294265512399090280259351390-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.99712942655123990902802593513820-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.99712849-0.34432403928322625i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.9971294-0.34432403928322630i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.99712849-0.34432403928322630i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.9971294-0.34432403928322625i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.9971294-0.34432403928322630i",
        Greater,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "1.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "1.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "1.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "1.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "1.543", Less, Equal);
    test("1", 10, 5, Ceiling, Floor, "1.5449", Greater, Equal);
    test("1", 10, 5, Down, Up, "1.543", Less, Equal);
    test("1", 10, 5, Up, Down, "1.5449", Greater, Equal);
    test("1", 10, 5, Nearest, Nearest, "1.543", Less, Equal);
    test("-1", 10, 5, Floor, Ceiling, "1.543", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "1.5449", Greater, Equal);
    test("-1", 10, 5, Down, Up, "1.543", Less, Equal);
    test("-1", 10, 5, Up, Down, "1.5449", Greater, Equal);
    test("-1", 10, 5, Nearest, Nearest, "1.543", Less, Equal);
    test("i", 10, 5, Floor, Ceiling, "0.54004", Less, Equal);
    test("i", 10, 5, Ceiling, Floor, "0.5410", Greater, Equal);
    test("i", 10, 5, Down, Up, "0.54004", Less, Equal);
    test("i", 10, 5, Up, Down, "0.5410", Greater, Equal);
    test("i", 10, 5, Nearest, Nearest, "0.54004", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "0.83301-0.969i",
        Less,
        Greater,
    );
    test("-1+i", 10, 5, Ceiling, Floor, "0.8340-1.0i", Greater, Less);
    test("-1+i", 10, 5, Down, Up, "0.83301-1.0i", Less, Less);
    test("-1+i", 10, 5, Up, Down, "0.8340-0.969i", Greater, Greater);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.8340-1.0i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Floor, Ceiling, "0.83301+1.0i", Less, Greater);
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "0.8340+0.969i",
        Greater,
        Less,
    );
    test("-1-i", 10, 5, Down, Up, "0.83301+1.0i", Less, Greater);
    test("-1-i", 10, 5, Up, Down, "0.8340+0.969i", Greater, Less);
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "0.8340+1.0i",
        Greater,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "3.7617", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "3.766", Greater, Equal);
    test("-2", 10, 5, Down, Up, "3.7617", Less, Equal);
    test("-2", 10, 5, Up, Down, "3.766", Greater, Equal);
    test("-2", 10, 5, Nearest, Nearest, "3.7617", Less, Equal);
    test("2", 10, 5, Floor, Ceiling, "3.7617", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "3.766", Greater, Equal);
    test("2", 10, 5, Down, Up, "3.7617", Less, Equal);
    test("2", 10, 5, Up, Down, "3.766", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "3.7617", Less, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.82520+0.469i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.8262+0.453i",
        Greater,
        Less,
    );
    test("3/5+4i/5", 10, 5, Down, Up, "0.82520+0.469i", Less, Greater);
    test("3/5+4i/5", 10, 5, Up, Down, "0.8262+0.453i", Greater, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.8262+0.453i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.75293-0.281i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.7539-0.297i",
        Greater,
        Less,
    );
    test("-2/5+4i/5", 10, 5, Down, Up, "0.75293-0.297i", Less, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Up,
        Down,
        "0.7539-0.281i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.75293-0.297i",
        Less,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "1.7949+1.8i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "1.797+1.69i",
        Greater,
        Less,
    );
    test("-8/5-4i/5", 10, 5, Down, Up, "1.7949+1.8i", Less, Greater);
    test("-8/5-4i/5", 10, 5, Up, Down, "1.797+1.69i", Greater, Less);
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "1.7949+1.69i",
        Less,
        Less,
    );
    test("1/3", 10, 5, Floor, Ceiling, "1.055", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "1.0566", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "1.055", Less, Equal);
    test("1/3", 10, 5, Up, Down, "1.0566", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "1.0566", Greater, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "1.055", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "1.0566", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "1.055", Less, Equal);
    test("-1/3", 10, 5, Up, Down, "1.0566", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "1.0566", Greater, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "2.0273", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "2.031", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "2.0273", Less, Equal);
    test("-4/3", 10, 5, Up, Down, "2.031", Greater, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "2.0273", Less, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "10.953-3.75i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "10.97-3.88i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "10.953-3.88i", Less, Less);
    test("22/7-i/3", 10, 5, Up, Down, "10.97-3.75i", Greater, Greater);
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "10.97-3.75i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test("i/10000000000", 10, 5, Down, Up, "0.99902", Less, Equal);
    test("i/10000000000", 10, 5, Up, Down, "1.0", Greater, Equal);
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.543+1.24e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.5449+1.2e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "1.543+1.24e-10i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.5449+1.2e-10i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.543+1.2e-10i",
        Less,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0",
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
        Greater,
        Equal,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.543+9.37e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.5449+8.87e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.543+9.37e-31i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.5449+8.87e-31i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.543+9.37e-31i",
        Less,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0020",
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
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.9011e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.903e434294481903251827651128918916-6.8e434294481903251827651128918915i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "1.9011e434294481903251827651128918916-6.8e434294481903251827651128918915i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.9011e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.903e434294481903251827651128918916-6.8e434294481903251827651128918915i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "1.9011e434294481903251827651128918916-6.8e434294481903251827651128918915i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.82520+0.469i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.8262+0.453i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.82520+0.469i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.8262+0.453i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.8262+0.453i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "10.06+8.28e-30i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "10.078+7.9e-30i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "10.06+8.28e-30i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "10.078+7.9e-30i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "10.06+7.9e-30i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+3.39e-46i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+3.28e-46i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "0.99902+3.39e-46i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0+3.28e-46i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+3.28e-46i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+1.01e-60i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+9.72e-61i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "0.99902+1.01e-60i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0+9.72e-61i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+1.01e-60i",
        Greater,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "0.99902",
        Less,
        Equal,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "1.0",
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
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+1.9e-60i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+1.79e-60i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902+1.9e-60i",
        Less,
        Greater,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0+1.79e-60i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+1.9e-60i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.0+8.81e-13i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Down,
        Up,
        "0.99902+9.1e-13i",
        Less,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.0+8.81e-13i",
        Greater,
        Less,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    test("3/4", 10, 5, Floor, Ceiling, "1.293", Less, Equal);
    test("3/4", 10, 5, Ceiling, Floor, "1.2949", Greater, Equal);
    test("3/4", 10, 5, Down, Up, "1.293", Less, Equal);
    test("3/4", 10, 5, Up, Down, "1.2949", Greater, Equal);
    test("3/4", 10, 5, Nearest, Nearest, "1.2949", Greater, Equal);
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.0+1.93e-12i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020+1.8e-12i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Down,
        Up,
        "1.0+1.93e-12i",
        Less,
        Greater,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.0020+1.8e-12i",
        Greater,
        Less,
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+1.8e-12i",
        Less,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.0+9.66e-13i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Down,
        Up,
        "1.0+9.66e-13i",
        Less,
        Greater,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Up,
        Down,
        "1.0020+9.1e-13i",
        Greater,
        Less,
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+9.1e-13i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "1.0+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Ceiling,
        Floor,
        "1.0020+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Down,
        Up,
        "1.0+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Up,
        Down,
        "1.0020+9.82e-11i",
        Greater,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "1.0+1.0e-10i",
        Less,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "1.0215+0.0332i",
        Less,
        Greater,
    );
    test(
        "1/4+i/8",
        10,
        5,
        Ceiling,
        Floor,
        "1.023+0.031i",
        Greater,
        Less,
    );
    test("1/4+i/8", 10, 5, Down, Up, "1.0215+0.0332i", Less, Greater);
    test("1/4+i/8", 10, 5, Up, Down, "1.023+0.031i", Greater, Less);
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "1.023+0.031i",
        Greater,
        Less,
    );
    test("0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("1/3", 10, 1, Floor, Exact, "1.055", Less, Equal);
}

#[test]
fn test_cosh_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::cosh_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "1.0-0.25i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0-0.3443240392832262882609199985814i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.99712942655123990902802593513820-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.9971294-0.34432403928322630i",
        Greater,
        Less,
    );
    test("0", 10, 5, "1.0", Equal, Equal);
    test("1", 10, 5, "1.543", Less, Equal);
    test("-1", 10, 5, "1.543", Less, Equal);
    test("i", 10, 5, "0.54004", Less, Equal);
    test("-1+i", 10, 5, "0.8340-1.0i", Greater, Less);
    test("-1-i", 10, 5, "0.8340+1.0i", Greater, Greater);
    test("-2", 10, 5, "3.7617", Less, Equal);
    test("2", 10, 5, "3.7617", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.8262+0.453i", Greater, Less);
    test("-2/5+4i/5", 10, 5, "0.75293-0.297i", Less, Less);
    test("-8/5-4i/5", 10, 5, "1.7949+1.69i", Less, Less);
    test("1/3", 10, 5, "1.0566", Greater, Equal);
    test("-1/3", 10, 5, "1.0566", Greater, Equal);
    test("-4/3", 10, 5, "2.0273", Less, Equal);
    test("22/7-i/3", 10, 5, "10.97-3.75i", Greater, Greater);
    test("i/10000000000", 10, 5, "1.0", Greater, Equal);
    test("1+i/10000000000", 10, 5, "1.543+1.2e-10i", Less, Less);
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.543+9.37e-31i",
        Less,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.8262+0.453i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "10.06+7.9e-30i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "1.0+3.28e-46i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "1.0+1.01e-60i",
        Greater,
        Greater,
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "1.0+1.9e-60i",
        Greater,
        Greater,
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "1.0+9.1e-13i",
        Greater,
        Greater,
    );
    test("3/4", 10, 5, "1.2949", Greater, Equal);
    test("1/524288+i/1048576", 10, 5, "1.0+1.8e-12i", Less, Less);
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "1.0+9.1e-13i",
        Less,
        Less,
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "1.0+1.0e-10i",
        Less,
        Greater,
    );
    test("1/4+i/8", 10, 5, "1.023+0.031i", Greater, Less);
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn cosh_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::cosh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn cosh_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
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
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cosh_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = y.cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cosh_gaussian_rational_prec_round_properties() {
    gaussian_rational_cosh_part_precs_and_rms_gen()
        .test_properties(cosh_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cosh_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cosh_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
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
fn cosh_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(cosh_gaussian_rational_prec_helper);
}

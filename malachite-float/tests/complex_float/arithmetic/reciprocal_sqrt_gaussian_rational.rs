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
    gaussian_rational_part_precs_and_rms_gen_var_7, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_reciprocal_sqrt_gaussian_rational_prec_round() {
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
            ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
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
        "1.0#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1+0.25#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "1.0#1+0.50#1i", Less, Greater);
    test("3/5-4i/7", 1, 1, Up, Down, "2.0#1+0.25#1i", Greater, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1+0.40800550228273214086671229596993#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1+0.40800550228273214086671229596954#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "1.0#1+0.40800550228273214086671229596993#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "2.0#1+0.40800550228273214086671229596954#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1+0.40800550228273214086671229596993#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.0200137557068303521667807399240#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.0200137557068303521667807399256#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "1.0200137557068303521667807399240#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "1.0200137557068303521667807399256#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.0200137557068303521667807399240#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.0200119#20+0.40800550228273219#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.0200138#20+0.40800550228273214#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "1.0200119#20+0.40800550228273219#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "1.0200138#20+0.40800550228273214#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.0200138#20+0.40800550228273214#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "Infinity+NaN*i", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "Infinity+NaN*i", Equal, Equal);
    test("0", 10, 5, Down, Up, "Infinity+NaN*i", Equal, Equal);
    test("0", 10, 5, Up, Down, "Infinity+NaN*i", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "Infinity+NaN*i", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Down, Up, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Up, Down, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-1.00#5i", Equal, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-1.00#5i", Equal, Equal);
    test("-1", 10, 5, Down, Up, "-1.00#5i", Equal, Equal);
    test("-1", 10, 5, Up, Down, "-1.00#5i", Equal, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-1.00#5i", Equal, Equal);
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "0.70703#10-0.688#5i",
        Less,
        Greater,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Floor,
        "0.70801#10-0.719#5i",
        Greater,
        Less,
    );
    test("i", 10, 5, Down, Up, "0.70703#10-0.719#5i", Less, Less);
    test(
        "i",
        10,
        5,
        Up,
        Down,
        "0.70801#10-0.688#5i",
        Greater,
        Greater,
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "0.32178#10-0.750#5i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "0.32227#10-0.781#5i",
        Greater,
        Less,
    );
    test("-1+i", 10, 5, Down, Up, "0.32178#10-0.781#5i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Up,
        Down,
        "0.32227#10-0.750#5i",
        Greater,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.32178#10-0.781#5i",
        Less,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "0.32178#10+0.781#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "0.32227#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Down,
        Up,
        "0.32178#10+0.781#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Up,
        Down,
        "0.32227#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "0.32178#10+0.781#5i",
        Less,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.688#5i", Equal, Greater);
    test("-2", 10, 5, Ceiling, Floor, "-0.719#5i", Equal, Less);
    test("-2", 10, 5, Down, Up, "-0.719#5i", Equal, Less);
    test("-2", 10, 5, Up, Down, "-0.688#5i", Equal, Greater);
    test("-2", 10, 5, Nearest, Nearest, "-0.719#5i", Equal, Less);
    test("2", 10, 5, Floor, Ceiling, "0.70703#10", Less, Equal);
    test("2", 10, 5, Ceiling, Floor, "0.70801#10", Greater, Equal);
    test("2", 10, 5, Down, Up, "0.70703#10", Less, Equal);
    test("2", 10, 5, Up, Down, "0.70801#10", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "0.70703#10", Less, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.89355#10-0.438#5i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.89453#10-0.453#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Down,
        Up,
        "0.89355#10-0.453#5i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Up,
        Down,
        "0.89453#10-0.438#5i",
        Greater,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.89453#10-0.453#5i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.55566#10-0.875#5i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.55664#10-0.906#5i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "0.55566#10-0.906#5i",
        Less,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Up,
        Down,
        "0.55664#10-0.875#5i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.55566#10-0.906#5i",
        Less,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.17163#10+0.750#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.17188#10+0.719#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "0.17163#10+0.750#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "0.17188#10+0.719#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.17188#10+0.719#5i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Floor, Ceiling, "1.7305#10", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "1.7324#10", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "1.7305#10", Less, Equal);
    test("1/3", 10, 5, Up, Down, "1.7324#10", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "1.7324#10", Greater, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-1.69#5i", Equal, Greater);
    test("-1/3", 10, 5, Ceiling, Floor, "-1.75#5i", Equal, Less);
    test("-1/3", 10, 5, Down, Up, "-1.75#5i", Equal, Less);
    test("-1/3", 10, 5, Up, Down, "-1.69#5i", Equal, Greater);
    test("-1/3", 10, 5, Nearest, Nearest, "-1.75#5i", Equal, Less);
    test("-4/3", 10, 5, Floor, Ceiling, "-0.844#5i", Equal, Greater);
    test("-4/3", 10, 5, Ceiling, Floor, "-0.875#5i", Equal, Less);
    test("-4/3", 10, 5, Down, Up, "-0.875#5i", Equal, Less);
    test("-4/3", 10, 5, Up, Down, "-0.844#5i", Equal, Greater);
    test("-4/3", 10, 5, Nearest, Nearest, "-0.875#5i", Equal, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.56152#10+0.0303#5i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "0.56250#10+0.0293#5i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Down,
        Up,
        "0.56152#10+0.0303#5i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "0.56250#10+0.0293#5i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.56152#10+0.0293#5i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "70656.0#10-6.96e4#5i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "70784.0#10-7.37e4#5i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "70656.0#10-7.37e4#5i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "70784.0#10-6.96e4#5i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "70656.0#10-6.96e4#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902#10-4.91e-11#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0000#10-5.09e-11#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.99902#10-5.09e-11#5i",
        Less,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.0000#10-4.91e-11#5i",
        Greater,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-4.91e-11#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.9605e14#10+8.09e14#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "7.9715e14#10+7.74e14#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "7.9605e14#10+8.09e14#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "7.9715e14#10+7.74e14#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.9605e14#10+8.09e14#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902#10-3.82e-31#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0000#10-3.94e-31#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902#10-3.94e-31#5i",
        Less,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0000#10-3.82e-31#5i",
        Greater,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-3.94e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.13e15#5i",
        Equal,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.13e15#5i",
        Equal,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.13e15#5i",
        Equal,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.13e15#5i",
        Equal,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.13e15#5i",
        Equal,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "9.9920e-16#10+1.70e-46#5i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.0009e-15#10+1.64e-46#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "9.9920e-16#10+1.70e-46#5i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "1.0009e-15#10+1.64e-46#5i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "9.9920e-16#10+1.64e-46#5i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.6661e-46#10-9.99e-16#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "1.6678e-46#10-1.05e-15#5i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "1.6661e-46#10-1.05e-15#5i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "1.6678e-46#10-9.99e-16#5i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.6661e-46#10-9.99e-16#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.89355#10-0.438#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.89453#10-0.453#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.89355#10-0.453#5i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.89453#10-0.438#5i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.89453#10-0.453#5i",
        Greater,
        Less,
    );
    test("4/9", 10, 5, Floor, Ceiling, "1.5000#10", Equal, Equal);
    test("4/9", 10, 5, Ceiling, Floor, "1.5000#10", Equal, Equal);
    test("4/9", 10, 5, Down, Up, "1.5000#10", Equal, Equal);
    test("4/9", 10, 5, Up, Down, "1.5000#10", Equal, Equal);
    test("4/9", 10, 5, Nearest, Nearest, "1.5000#10", Equal, Equal);
    test(
        "2i",
        10,
        5,
        Floor,
        Ceiling,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "2i",
        10,
        5,
        Ceiling,
        Floor,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test("2i", 10, 5, Down, Up, "0.50000#10-0.500#5i", Equal, Equal);
    test("2i", 10, 5, Up, Down, "0.50000#10-0.500#5i", Equal, Equal);
    test(
        "2i",
        10,
        5,
        Nearest,
        Nearest,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "-3/25-4i/25",
        10,
        5,
        Floor,
        Ceiling,
        "1.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/25-4i/25",
        10,
        5,
        Ceiling,
        Floor,
        "1.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/25-4i/25",
        10,
        5,
        Down,
        Up,
        "1.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/25-4i/25",
        10,
        5,
        Up,
        Down,
        "1.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/25-4i/25",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10+2.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3+4i",
        10,
        5,
        Floor,
        Ceiling,
        "0.19995#10-0.391#5i",
        Less,
        Greater,
    );
    test(
        "-3+4i",
        10,
        5,
        Ceiling,
        Floor,
        "0.20020#10-0.406#5i",
        Greater,
        Less,
    );
    test("-3+4i", 10, 5, Down, Up, "0.19995#10-0.406#5i", Less, Less);
    test(
        "-3+4i",
        10,
        5,
        Up,
        Down,
        "0.20020#10-0.391#5i",
        Greater,
        Greater,
    );
    test(
        "-3+4i",
        10,
        5,
        Nearest,
        Nearest,
        "0.19995#10-0.406#5i",
        Less,
        Less,
    );
    test("-1/16", 10, 5, Floor, Ceiling, "-4.00#5i", Equal, Equal);
    test("-1/16", 10, 5, Ceiling, Floor, "-4.00#5i", Equal, Equal);
    test("-1/16", 10, 5, Down, Up, "-4.00#5i", Equal, Equal);
    test("-1/16", 10, 5, Up, Down, "-4.00#5i", Equal, Equal);
    test("-1/16", 10, 5, Nearest, Nearest, "-4.00#5i", Equal, Equal);
    test("0", 1, 1, Exact, Exact, "Infinity+NaN*i", Equal, Equal);
    test("-1", 1, 1, Exact, Exact, "-1.0#1i", Equal, Equal);
}

#[test]
fn test_reciprocal_sqrt_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::reciprocal_sqrt_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "1.0#1+0.50#1i", Less, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0#1+0.40800550228273214086671229596993#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "1.0200137557068303521667807399240#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "1.0200138#20+0.40800550228273214#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "-1.00#5i", Equal, Equal);
    test("i", 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("-1+i", 10, 5, "0.32178#10-0.781#5i", Less, Less);
    test("-1-i", 10, 5, "0.32178#10+0.781#5i", Less, Greater);
    test("-2", 10, 5, "-0.719#5i", Equal, Less);
    test("2", 10, 5, "0.70703#10", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.89453#10-0.453#5i", Greater, Less);
    test("-2/5+4i/5", 10, 5, "0.55566#10-0.906#5i", Less, Less);
    test("-8/5-4i/5", 10, 5, "0.17188#10+0.719#5i", Greater, Less);
    test("1/3", 10, 5, "1.7324#10", Greater, Equal);
    test("-1/3", 10, 5, "-1.75#5i", Equal, Less);
    test("-4/3", 10, 5, "-0.875#5i", Equal, Less);
    test("22/7-i/3", 10, 5, "0.56152#10+0.0293#5i", Less, Less);
    test(
        "i/10000000000",
        10,
        5,
        "70656.0#10-6.96e4#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "1.0000#10-4.91e-11#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "7.9605e14#10+8.09e14#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.0000#10-3.94e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-1.13e15#5i",
        Equal,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "9.9920e-16#10+1.64e-46#5i",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "1.6661e-46#10-9.99e-16#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.89453#10-0.453#5i",
        Greater,
        Less,
    );
    test("4/9", 10, 5, "1.5000#10", Equal, Equal);
    test("2i", 10, 5, "0.50000#10-0.500#5i", Equal, Equal);
    test("-3/25-4i/25", 10, 5, "1.0000#10+2.00#5i", Equal, Equal);
    test("-3+4i", 10, 5, "0.19995#10-0.406#5i", Less, Less);
    test("-1/16", 10, 5, "-4.00#5i", Equal, Equal);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_fail_1() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_fail_2() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn reciprocal_sqrt_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
        x.clone(),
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
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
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
    // - agrees with the function of a `ComplexFloat`, if x can be converted to one and is nonzero,
    //   except for the signs of zeros
    if let Ok(y) = ComplexFloat::try_from(&x)
        && y != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) =
            y.reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`, if x is nonzero
    if x != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn reciprocal_sqrt_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_7()
        .test_properties(reciprocal_sqrt_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::reciprocal_sqrt_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn reciprocal_sqrt_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(reciprocal_sqrt_gaussian_rational_prec_helper);
}

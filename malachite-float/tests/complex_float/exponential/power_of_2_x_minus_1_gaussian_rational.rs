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
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_4, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_power_of_2_x_minus_1_gaussian_rational_prec_round() {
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
            ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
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
        "0.25#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.50#1-1.0#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.25#1-1.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "0.50#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.25#1-0.58477646528931074148978213127598#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.50#1-0.58477646528931074148978213127677#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.25#1-0.58477646528931074148978213127677#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "0.50#1-0.58477646528931074148978213127598#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1-0.58477646528931074148978213127598#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.39836804727432525925288522552114#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.39836804727432525925288522552153#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.39836804727432525925288522552114#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.39836804727432525925288522552153#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.39836804727432525925288522552114#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.39836788#20-0.58477646528931071#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.39836836#20-0.58477646528931082#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.39836788#20-0.58477646528931082#53i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.39836836#20-0.58477646528931071#53i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.39836788#20-0.58477646528931071#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Down, Up, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Up, Down, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-0.50000#10", Equal, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-0.50000#10", Equal, Equal);
    test("-1", 10, 5, Down, Up, "-0.50000#10", Equal, Equal);
    test("-1", 10, 5, Up, Down, "-0.50000#10", Equal, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-0.50000#10", Equal, Equal);
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.23096#10+0.656#5i",
        Less,
        Greater,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.23071#10+0.625#5i",
        Greater,
        Less,
    );
    test(
        "i",
        10,
        5,
        Down,
        Up,
        "-0.23071#10+0.656#5i",
        Greater,
        Greater,
    );
    test("i", 10, 5, Up, Down, "-0.23096#10+0.625#5i", Less, Less);
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.23071#10+0.625#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.61621#10+0.328#5i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.61523#10+0.312#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        10,
        5,
        Down,
        Up,
        "-0.61523#10+0.328#5i",
        Greater,
        Greater,
    );
    test("-1+i", 10, 5, Up, Down, "-0.61621#10+0.312#5i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.61523#10+0.312#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.61621#10-0.312#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-0.61523#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Down,
        Up,
        "-0.61523#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Up,
        Down,
        "-0.61621#10-0.312#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.61523#10-0.312#5i",
        Greater,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.75000#10", Equal, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-0.75000#10", Equal, Equal);
    test("-2", 10, 5, Down, Up, "-0.75000#10", Equal, Equal);
    test("-2", 10, 5, Up, Down, "-0.75000#10", Equal, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-0.75000#10", Equal, Equal);
    test("2", 10, 5, Floor, Ceiling, "3.0000#10", Equal, Equal);
    test("2", 10, 5, Ceiling, Floor, "3.0000#10", Equal, Equal);
    test("2", 10, 5, Down, Up, "3.0000#10", Equal, Equal);
    test("2", 10, 5, Up, Down, "3.0000#10", Equal, Equal);
    test("2", 10, 5, Nearest, Nearest, "3.0000#10", Equal, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "0.28906#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Down,
        Up,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Up,
        Down,
        "0.28906#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.35596#10+0.406#5i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.35547#10+0.391#5i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-0.35547#10+0.406#5i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Up,
        Down,
        "-0.35596#10+0.391#5i",
        Less,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.35547#10+0.406#5i",
        Greater,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.71973#10-0.172#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-0.71875#10-0.180#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "-0.71875#10-0.180#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "-0.71973#10-0.172#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.71973#10-0.172#5i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Floor, Ceiling, "0.25977#10", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "0.26025#10", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "0.25977#10", Less, Equal);
    test("1/3", 10, 5, Up, Down, "0.26025#10", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "0.25977#10", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-0.20654#10", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-0.20630#10", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.20630#10", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.20654#10", Less, Equal);
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.20630#10",
        Greater,
        Equal,
    );
    test("-4/3", 10, 5, Floor, Ceiling, "-0.60352#10", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-0.60254#10", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-0.60254#10", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-0.60352#10", Less, Equal);
    test("-4/3", 10, 5, Nearest, Nearest, "-0.60352#10", Less, Equal);
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "7.5938#10-2.00#5i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "7.6016#10-2.12#5i",
        Greater,
        Less,
    );
    test("22/7-i/3", 10, 5, Down, Up, "7.5938#10-2.12#5i", Less, Less);
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "7.6016#10-2.00#5i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "7.6016#10-2.00#5i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.4054e-21#10+7.28e-11#5i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.4021e-21#10+6.91e-11#5i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-2.4021e-21#10+7.28e-11#5i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-2.4054e-21#10+6.91e-11#5i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.4021e-21#10+6.91e-11#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902#10+1.46e-10#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "1.0000#10+1.38e-10#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.99902#10+1.46e-10#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "1.0000#10+1.38e-10#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10+1.38e-10#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.4950e-61#10-5.42e-31#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.4935e-61#10-5.67e-31#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.4935e-61#10-5.67e-31#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.4950e-61#10-5.42e-31#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.4950e-61#10-5.42e-31#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.99902#10+1.13e-30#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "1.0000#10+1.08e-30#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.99902#10+1.13e-30#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.0000#10+1.08e-30#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10+1.08e-30#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-5.4696e-31#10",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-5.4619e-31#10",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-5.4619e-31#10",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-5.4696e-31#10",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-5.4696e-31#10",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "2.0965e323228496#10-2.03e323228496#5i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "2.0965e323228496#10-Infinity*i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "Infinity-2.03e323228496#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0000#10+2.38e-323228497#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Ceiling,
        Floor,
        "-0.99902#10",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "-0.99902#10+2.38e-323228497#5i",
        Greater,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "-1.0000#10",
        Less,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "0.28906#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.28906#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test("5", 10, 5, Floor, Ceiling, "31.000#10", Equal, Equal);
    test("5", 10, 5, Ceiling, Floor, "31.000#10", Equal, Equal);
    test("5", 10, 5, Down, Up, "31.000#10", Equal, Equal);
    test("5", 10, 5, Up, Down, "31.000#10", Equal, Equal);
    test("5", 10, 5, Nearest, Nearest, "31.000#10", Equal, Equal);
    test("-3", 10, 5, Floor, Ceiling, "-0.87500#10", Equal, Equal);
    test("-3", 10, 5, Ceiling, Floor, "-0.87500#10", Equal, Equal);
    test("-3", 10, 5, Down, Up, "-0.87500#10", Equal, Equal);
    test("-3", 10, 5, Up, Down, "-0.87500#10", Equal, Equal);
    test("-3", 10, 5, Nearest, Nearest, "-0.87500#10", Equal, Equal);
    test("1/2", 10, 5, Floor, Ceiling, "0.41406#10", Less, Equal);
    test("1/2", 10, 5, Ceiling, Floor, "0.41455#10", Greater, Equal);
    test("1/2", 10, 5, Down, Up, "0.41406#10", Less, Equal);
    test("1/2", 10, 5, Up, Down, "0.41455#10", Greater, Equal);
    test("1/2", 10, 5, Nearest, Nearest, "0.41406#10", Less, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "6.9922#10+4.54e-30#5i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "7.0000#10+4.34e-30#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "6.9922#10+4.54e-30#5i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "7.0000#10+4.34e-30#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.0000#10+4.34e-30#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-0.50098#10+1.17e-31#5i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-0.50000#10+1.11e-31#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "-0.50000#10+1.17e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "-0.50098#10+1.11e-31#5i",
        Less,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-0.50000#10+1.17e-31#5i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-9.1843e-33#10+6.94e-16#5i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-9.1722e-33#10+6.66e-16#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-9.1722e-33#10+6.94e-16#5i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-9.1843e-33#10+6.66e-16#5i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-9.1722e-33#10+6.94e-16#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.4036e-31#10+6.94e-16#5i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.3997e-31#10+6.66e-16#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-2.3997e-31#10+6.94e-16#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-2.4036e-31#10+6.66e-16#5i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.4036e-31#10+6.94e-16#5i",
        Less,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("3", 10, 1, Exact, Exact, "7.0000#10", Equal, Equal);
}

#[test]
fn test_power_of_2_x_minus_1_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.50#1-0.50#1i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50#1-0.58477646528931074148978213127598#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.39836804727432525925288522552114#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.39836788#20-0.58477646528931071#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "-0.50000#10", Equal, Equal);
    test("i", 10, 5, "-0.23071#10+0.625#5i", Greater, Less);
    test("-1+i", 10, 5, "-0.61523#10+0.312#5i", Greater, Less);
    test("-1-i", 10, 5, "-0.61523#10-0.312#5i", Greater, Greater);
    test("-2", 10, 5, "-0.75000#10", Equal, Equal);
    test("2", 10, 5, "3.0000#10", Equal, Equal);
    test("3/5+4i/5", 10, 5, "0.28857#10+0.812#5i", Less, Greater);
    test("-2/5+4i/5", 10, 5, "-0.35547#10+0.406#5i", Greater, Greater);
    test("-8/5-4i/5", 10, 5, "-0.71973#10-0.172#5i", Less, Greater);
    test("1/3", 10, 5, "0.25977#10", Less, Equal);
    test("-1/3", 10, 5, "-0.20630#10", Greater, Equal);
    test("-4/3", 10, 5, "-0.60352#10", Less, Equal);
    test("22/7-i/3", 10, 5, "7.6016#10-2.00#5i", Greater, Greater);
    test(
        "i/10000000000",
        10,
        5,
        "-2.4021e-21#10+6.91e-11#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "1.0000#10+1.38e-10#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-1.4950e-61#10-5.42e-31#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.0000#10+1.08e-30#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-5.4696e-31#10",
        Less,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.0000#10",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.28857#10+0.812#5i",
        Less,
        Greater,
    );
    test("5", 10, 5, "31.000#10", Equal, Equal);
    test("-3", 10, 5, "-0.87500#10", Equal, Equal);
    test("1/2", 10, 5, "0.41406#10", Less, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "7.0000#10+4.34e-30#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        "-0.50000#10+1.17e-31#5i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-9.1722e-33#10+6.94e-16#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-2.4036e-31#10+6.94e-16#5i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn power_of_2_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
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
            ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) =
            y.power_of_2_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_2_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(power_of_2_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_x_minus_1_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_2_x_minus_1_gaussian_rational_prec_round_ref(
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
fn power_of_2_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(power_of_2_x_minus_1_gaussian_rational_prec_helper);
}

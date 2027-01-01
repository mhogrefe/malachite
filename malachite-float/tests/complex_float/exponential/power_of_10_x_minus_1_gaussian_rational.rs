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
fn test_power_of_10_x_minus_1_gaussian_rational_prec_round() {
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
            ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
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
        "0.0039#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.0078#1-4.0#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.0039#1-4.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "0.0078#1-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.0039#1-4.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.0039#1-3.8523034077018041640141314042887#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.0078#1-3.8523034077018041640141314042918#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.0039#1-3.8523034077018041640141314042918#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "0.0078#1-3.8523034077018041640141314042887#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.0039#1-3.8523034077018041640141314042918#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.0043357902714619770236121101144638#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.0043357902714619770236121101144699#100-4.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.0043357902714619770236121101144638#100-4.0#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.0043357902714619770236121101144699#100-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.0043357902714619770236121101144699#100-4.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.0043357834#20-3.8523034077018039#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.0043357909#20-3.8523034077018043#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.0043357834#20-3.8523034077018043#53i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.0043357909#20-3.8523034077018039#53i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.0043357909#20-3.8523034077018043#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, Floor, Ceiling, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Floor, Ceiling, "9.0000#10", Equal, Equal);
    test("1", 10, 5, Ceiling, Floor, "9.0000#10", Equal, Equal);
    test("1", 10, 5, Down, Up, "9.0000#10", Equal, Equal);
    test("1", 10, 5, Up, Down, "9.0000#10", Equal, Equal);
    test("1", 10, 5, Nearest, Nearest, "9.0000#10", Equal, Equal);
    test("-1", 10, 5, Floor, Ceiling, "-0.90039#10", Less, Equal);
    test("-1", 10, 5, Ceiling, Floor, "-0.89941#10", Greater, Equal);
    test("-1", 10, 5, Down, Up, "-0.89941#10", Greater, Equal);
    test("-1", 10, 5, Up, Down, "-0.90039#10", Less, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-0.90039#10", Less, Equal);
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.6699#10+0.750#5i",
        Less,
        Greater,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.6680#10+0.719#5i",
        Greater,
        Less,
    );
    test(
        "i",
        10,
        5,
        Down,
        Up,
        "-1.6680#10+0.750#5i",
        Greater,
        Greater,
    );
    test("i", 10, 5, Up, Down, "-1.6699#10+0.719#5i", Less, Less);
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.6680#10+0.750#5i",
        Greater,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0684#10+0.0781#5i",
        Less,
        Greater,
    );
    test(
        "-1+i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0664#10+0.0742#5i",
        Greater,
        Less,
    );
    test(
        "-1+i",
        10,
        5,
        Down,
        Up,
        "-1.0664#10+0.0781#5i",
        Greater,
        Greater,
    );
    test("-1+i", 10, 5, Up, Down, "-1.0684#10+0.0742#5i", Less, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0664#10+0.0742#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0684#10-0.0742#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0664#10-0.0781#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Down,
        Up,
        "-1.0664#10-0.0781#5i",
        Greater,
        Less,
    );
    test(
        "-1-i",
        10,
        5,
        Up,
        Down,
        "-1.0684#10-0.0742#5i",
        Less,
        Greater,
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0664#10-0.0742#5i",
        Greater,
        Greater,
    );
    test("-2", 10, 5, Floor, Ceiling, "-0.99023#10", Less, Equal);
    test("-2", 10, 5, Ceiling, Floor, "-0.98926#10", Greater, Equal);
    test("-2", 10, 5, Down, Up, "-0.98926#10", Greater, Equal);
    test("-2", 10, 5, Up, Down, "-0.99023#10", Less, Equal);
    test("-2", 10, 5, Nearest, Nearest, "-0.99023#10", Less, Equal);
    test("2", 10, 5, Floor, Ceiling, "99.000#10", Equal, Equal);
    test("2", 10, 5, Ceiling, Floor, "99.000#10", Equal, Equal);
    test("2", 10, 5, Down, Up, "99.000#10", Equal, Equal);
    test("2", 10, 5, Up, Down, "99.000#10", Equal, Equal);
    test("2", 10, 5, Nearest, Nearest, "99.000#10", Equal, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-2.0703#10+3.88#5i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-2.0664#10+3.75#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-2.0664#10+3.88#5i",
        Greater,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Up,
        Down,
        "-2.0703#10+3.75#5i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-2.0664#10+3.88#5i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.1074#10+0.391#5i",
        Less,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-1.1055#10+0.375#5i",
        Greater,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Down,
        Up,
        "-1.1055#10+0.391#5i",
        Greater,
        Greater,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Up,
        Down,
        "-1.1074#10+0.375#5i",
        Less,
        Less,
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.1074#10+0.391#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.0078#10-0.0234#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Ceiling,
        Floor,
        "-1.0059#10-0.0244#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Down,
        Up,
        "-1.0059#10-0.0244#5i",
        Greater,
        Less,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Up,
        Down,
        "-1.0078#10-0.0234#5i",
        Less,
        Greater,
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0059#10-0.0244#5i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Floor, Ceiling, "1.1543#10", Less, Equal);
    test("1/3", 10, 5, Ceiling, Floor, "1.1562#10", Greater, Equal);
    test("1/3", 10, 5, Down, Up, "1.1543#10", Less, Equal);
    test("1/3", 10, 5, Up, Down, "1.1562#10", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "1.1543#10", Less, Equal);
    test("-1/3", 10, 5, Floor, Ceiling, "-0.53613#10", Less, Equal);
    test("-1/3", 10, 5, Ceiling, Floor, "-0.53516#10", Greater, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.53516#10", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.53613#10", Less, Equal);
    test("-1/3", 10, 5, Nearest, Nearest, "-0.53613#10", Less, Equal);
    test("-4/3", 10, 5, Floor, Ceiling, "-0.95410#10", Less, Equal);
    test("-4/3", 10, 5, Ceiling, Floor, "-0.95312#10", Greater, Equal);
    test("-4/3", 10, 5, Down, Up, "-0.95312#10", Greater, Equal);
    test("-4/3", 10, 5, Up, Down, "-0.95410#10", Less, Equal);
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.95312#10",
        Greater,
        Equal,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "998.00#10-960.0#5i",
        Less,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Ceiling,
        Floor,
        "999.00#10-992.0#5i",
        Greater,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Down,
        Up,
        "998.00#10-992.0#5i",
        Less,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "999.00#10-960.0#5i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "999.00#10-960.0#5i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.6523e-20#10+2.33e-10#5i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.6496e-20#10+2.26e-10#5i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "-2.6496e-20#10+2.33e-10#5i",
        Greater,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "-2.6523e-20#10+2.26e-10#5i",
        Less,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.6523e-20#10+2.33e-10#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "8.9844#10+2.33e-9#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Ceiling,
        Floor,
        "9.0000#10+2.21e-9#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "8.9844#10+2.33e-9#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "9.0000#10+2.21e-9#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.0000#10+2.33e-9#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.6506e-60#10-1.77e-30#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.6481e-60#10-1.87e-30#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.6481e-60#10-1.87e-30#5i",
        Greater,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.6506e-60#10-1.77e-30#5i",
        Less,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.6506e-60#10-1.77e-30#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "8.9844#10+1.89e-29#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "9.0000#10+1.81e-29#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "8.9844#10+1.89e-29#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "9.0000#10+1.81e-29#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "9.0000#10+1.81e-29#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-1.8181e-30#10",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "-1.8150e-30#10",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-1.8150e-30#10",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-1.8181e-30#10",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-1.8150e-30#10",
        Greater,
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
        "-2.0703#10+3.88#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.0664#10+3.75#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "-2.0664#10+3.88#5i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "-2.0703#10+3.75#5i",
        Less,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.0664#10+3.88#5i",
        Greater,
        Greater,
    );
    test("5", 10, 5, Floor, Ceiling, "99968.0#10", Less, Equal);
    test("5", 10, 5, Ceiling, Floor, "1.0010e5#10", Greater, Equal);
    test("5", 10, 5, Down, Up, "99968.0#10", Less, Equal);
    test("5", 10, 5, Up, Down, "1.0010e5#10", Greater, Equal);
    test("5", 10, 5, Nearest, Nearest, "99968.0#10", Less, Equal);
    test("-3", 10, 5, Floor, Ceiling, "-0.99902#10", Less, Equal);
    test("-3", 10, 5, Ceiling, Floor, "-0.99805#10", Greater, Equal);
    test("-3", 10, 5, Down, Up, "-0.99805#10", Greater, Equal);
    test("-3", 10, 5, Up, Down, "-0.99902#10", Less, Equal);
    test("-3", 10, 5, Nearest, Nearest, "-0.99902#10", Less, Equal);
    test("1/2", 10, 5, Floor, Ceiling, "2.1602#10", Less, Equal);
    test("1/2", 10, 5, Ceiling, Floor, "2.1641#10", Greater, Equal);
    test("1/2", 10, 5, Down, Up, "2.1602#10", Less, Equal);
    test("1/2", 10, 5, Up, Down, "2.1641#10", Greater, Equal);
    test("1/2", 10, 5, Nearest, Nearest, "2.1641#10", Greater, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "998.00#10+1.82e-27#5i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Ceiling,
        Floor,
        "999.00#10+1.72e-27#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "998.00#10+1.82e-27#5i",
        Less,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "999.00#10+1.72e-27#5i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "999.00#10+1.82e-27#5i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-0.90039#10+7.70e-32#5i",
        Less,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-0.89941#10+7.40e-32#5i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Down,
        Up,
        "-0.89941#10+7.70e-32#5i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Up,
        Down,
        "-0.90039#10+7.40e-32#5i",
        Less,
        Less,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-0.90039#10+7.70e-32#5i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-1.8859e-30#10+2.33e-15#5i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-1.8828e-30#10+2.22e-15#5i",
        Greater,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-1.8828e-30#10+2.33e-15#5i",
        Greater,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-1.8859e-30#10+2.22e-15#5i",
        Less,
        Less,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-1.8828e-30#10+2.33e-15#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "-2.6532e-30#10+2.33e-15#5i",
        Less,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Ceiling,
        Floor,
        "-2.6501e-30#10+2.22e-15#5i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Down,
        Up,
        "-2.6501e-30#10+2.33e-15#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Up,
        Down,
        "-2.6532e-30#10+2.22e-15#5i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "-2.6501e-30#10+2.33e-15#5i",
        Greater,
        Greater,
    );
    test("0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("3", 10, 1, Exact, Exact, "999.00#10", Equal, Equal);
}

#[test]
fn test_power_of_10_x_minus_1_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.0039#1-4.0#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.0039#1-3.8523034077018041640141314042918#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.0043357902714619770236121101144699#100-4.0#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.0043357909#20-3.8523034077018043#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "9.0000#10", Equal, Equal);
    test("-1", 10, 5, "-0.90039#10", Less, Equal);
    test("i", 10, 5, "-1.6680#10+0.750#5i", Greater, Greater);
    test("-1+i", 10, 5, "-1.0664#10+0.0742#5i", Greater, Less);
    test("-1-i", 10, 5, "-1.0664#10-0.0742#5i", Greater, Greater);
    test("-2", 10, 5, "-0.99023#10", Less, Equal);
    test("2", 10, 5, "99.000#10", Equal, Equal);
    test("3/5+4i/5", 10, 5, "-2.0664#10+3.88#5i", Greater, Greater);
    test("-2/5+4i/5", 10, 5, "-1.1074#10+0.391#5i", Less, Greater);
    test("-8/5-4i/5", 10, 5, "-1.0059#10-0.0244#5i", Greater, Less);
    test("1/3", 10, 5, "1.1543#10", Less, Equal);
    test("-1/3", 10, 5, "-0.53613#10", Less, Equal);
    test("-4/3", 10, 5, "-0.95312#10", Greater, Equal);
    test("22/7-i/3", 10, 5, "999.00#10-960.0#5i", Greater, Greater);
    test(
        "i/10000000000",
        10,
        5,
        "-2.6523e-20#10+2.33e-10#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "9.0000#10+2.33e-9#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-1.6506e-60#10-1.77e-30#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "9.0000#10+1.81e-29#5i",
        Greater,
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-1.8150e-30#10",
        Greater,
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
        "-2.0664#10+3.88#5i",
        Greater,
        Greater,
    );
    test("5", 10, 5, "99968.0#10", Less, Equal);
    test("-3", 10, 5, "-0.99902#10", Less, Equal);
    test("1/2", 10, 5, "2.1641#10", Greater, Equal);
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "999.00#10+1.82e-27#5i",
        Greater,
        Greater,
    );
    test(
        "-1+i/3000000000000000000000000000000",
        10,
        5,
        "-0.90039#10+7.70e-32#5i",
        Less,
        Greater,
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-1.8828e-30#10+2.33e-15#5i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "-2.6501e-30#10+2.33e-15#5i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_fail_1() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_fail_2() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn power_of_10_x_minus_1_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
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
            ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round(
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
            y.power_of_10_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_10_x_minus_1_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_4()
        .test_properties(power_of_10_x_minus_1_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_10_x_minus_1_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_10_x_minus_1_gaussian_rational_prec_round_ref(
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
fn power_of_10_x_minus_1_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(power_of_10_x_minus_1_gaussian_rational_prec_helper);
}

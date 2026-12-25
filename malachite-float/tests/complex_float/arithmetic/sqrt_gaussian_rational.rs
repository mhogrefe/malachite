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
    gaussian_rational_part_precs_and_rms_gen_var_3, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sqrt_gaussian_rational_prec_round() {
    let test = |x: &str,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::sqrt_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexFloat::sqrt_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im),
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
        "0.50#1-0.25#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-0.50#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.50#1-0.50#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "1.0#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-0.33806170189140663100384733094611#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-0.33806170189140663100384733094651#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50#1-0.33806170189140663100384733094651#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0#1-0.33806170189140663100384733094611#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-0.33806170189140663100384733094651#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.84515425472851657750961832736528#100-0.25#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.84515425472851657750961832736607#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.84515425472851657750961832736528#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.84515425472851657750961832736607#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.84515425472851657750961832736607#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.84515381#20-0.33806170189140661#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.84515476#20-0.33806170189140666#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.84515381#20-0.33806170189140666#53i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.84515476#20-0.33806170189140661#53i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.84515381#20-0.33806170189140661#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("1", 10, 5, Ceiling, Nearest, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test("-1", 10, 5, Ceiling, Nearest, "1.00#5i", Equal, Equal);
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.70801#10+0.719#5i",
        Greater,
        Greater,
    );
    test(
        "-i",
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.70801#10-0.719#5i",
        Greater,
        Less,
    );
    test("2", 10, 5, Nearest, Floor, "1.4141#10", Less, Equal);
    test("2", 10, 5, Ceiling, Nearest, "1.4160#10", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.89453#10+0.438#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "0.89453#10+0.453#5i",
        Greater,
        Greater,
    );
    test(
        "-3/4+i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/4+i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.50000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-3/4-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.50000#10-1.00#5i",
        Equal,
        Equal,
    );
    test("4/9", 10, 5, Nearest, Floor, "0.66699#10", Greater, Equal);
    test("4/9", 10, 5, Ceiling, Nearest, "0.66699#10", Greater, Equal);
    test("-4/9", 10, 5, Nearest, Floor, "0.656#5i", Equal, Less);
    test("-4/9", 10, 5, Ceiling, Nearest, "0.656#5i", Equal, Less);
    test(
        "-4i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.47119#10-0.484#5i",
        Less,
        Less,
    );
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.47168#10-0.469#5i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.57715#10", Less, Equal);
    test("1/3", 10, 5, Ceiling, Nearest, "0.57812#10", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "0.562#5i", Equal, Less);
    test("-1/3", 10, 5, Ceiling, Nearest, "0.562#5i", Equal, Less);
    test(
        "2i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.57715#10+0.562#5i",
        Less,
        Less,
    );
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.57812#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.26270#10+0.625#5i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.26318#10+0.625#5i",
        Greater,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.26270#10-0.656#5i",
        Less,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.26318#10-0.625#5i",
        Greater,
        Greater,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "9.4844#10-7.75#5i",
        Less,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "9.5000#10-7.50#5i",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.40820#10-0.422#5i",
        Less,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.40869#10-0.406#5i",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "8.6634e-41#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "8.6634e-41#10+0.562#5i",
        Greater,
        Less,
    );
    // - the real part is close to 3/2, and cmp_sqrt_part(a, b, &t, is_u) is Less, Equal, or Greater
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1",
        Less,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1",
        Greater,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "1.0#1",
        Less,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "2.0#1",
        Greater,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1",
        Greater,
        Equal,
    );
    test("9/4", 1, 1, Floor, Ceiling, "1.0#1", Less, Equal);
    test("9/4", 1, 1, Ceiling, Floor, "2.0#1", Greater, Equal);
    test("9/4", 1, 1, Down, Up, "1.0#1", Less, Equal);
    test("9/4", 1, 1, Up, Down, "2.0#1", Greater, Equal);
    test("9/4", 1, 1, Nearest, Nearest, "2.0#1", Greater, Equal);
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1",
        Less,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1",
        Greater,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "1.0#1",
        Less,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "2.0#1",
        Greater,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1",
        Less,
        Equal,
    );
    // - the imaginary part is close to 3/2
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "2.0#1i",
        Equal,
        Greater,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1i",
        Equal,
        Less,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "2.0#1i",
        Equal,
        Greater,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "1.0#1i",
        Equal,
        Less,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1i",
        Equal,
        Greater,
    );
    test("-9/4", 1, 1, Floor, Ceiling, "2.0#1i", Equal, Greater);
    test("-9/4", 1, 1, Ceiling, Floor, "1.0#1i", Equal, Less);
    test("-9/4", 1, 1, Down, Up, "2.0#1i", Equal, Greater);
    test("-9/4", 1, 1, Up, Down, "1.0#1i", Equal, Less);
    test("-9/4", 1, 1, Nearest, Nearest, "2.0#1i", Equal, Greater);
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "2.0#1i",
        Equal,
        Greater,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1i",
        Equal,
        Less,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "2.0#1i",
        Equal,
        Greater,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "1.0#1i",
        Equal,
        Less,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1i",
        Equal,
        Less,
    );
    // - both parts are close to 3/2
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Down,
        Up,
        "1.0#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Up,
        Down,
        "2.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1+1.0#1i",
        Greater,
        Less,
    );
    test("9i/2", 1, 1, Floor, Ceiling, "1.0#1+2.0#1i", Less, Greater);
    test("9i/2", 1, 1, Ceiling, Floor, "2.0#1+1.0#1i", Greater, Less);
    test("9i/2", 1, 1, Down, Up, "1.0#1+2.0#1i", Less, Greater);
    test("9i/2", 1, 1, Up, Down, "2.0#1+1.0#1i", Greater, Less);
    test(
        "9i/2",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1+2.0#1i",
        Greater,
        Greater,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Down,
        Up,
        "1.0#1+2.0#1i",
        Less,
        Greater,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Up,
        Down,
        "2.0#1+1.0#1i",
        Greater,
        Less,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1+2.0#1i",
        Less,
        Greater,
    );
    test("-3/4+i", 1, 1, Exact, Exact, "0.50#1+1.0#1i", Equal, Equal);
}

#[test]
fn test_sqrt_gaussian_rational_prec() {
    let test =
        |x: &str, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(x).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::sqrt_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::sqrt_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "1.0#1-0.25#1i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "1.0#1-0.33806170189140663100384733094651#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.84515425472851657750961832736607#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.84515381#20-0.33806170189140661#53i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "1.00#5i", Equal, Equal);
    test("i", 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("-i", 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("2", 10, 5, "1.4141#10", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.89453#10+0.453#5i", Greater, Greater);
    test("-3/4+i", 10, 5, "0.50000#10+1.00#5i", Equal, Equal);
    test("-3/4-i", 10, 5, "0.50000#10-1.00#5i", Equal, Equal);
    test("4/9", 10, 5, "0.66699#10", Greater, Equal);
    test("-4/9", 10, 5, "0.656#5i", Equal, Less);
    test("-4i/9", 10, 5, "0.47119#10-0.469#5i", Less, Greater);
    test("1/3", 10, 5, "0.57715#10", Less, Equal);
    test("-1/3", 10, 5, "0.562#5i", Equal, Less);
    test("2i/3", 10, 5, "0.57715#10+0.562#5i", Less, Less);
    test("-1/3+i/3", 10, 5, "0.26270#10+0.625#5i", Less, Less);
    test("-1/3-i/3", 10, 5, "0.26270#10-0.625#5i", Less, Greater);
    test("100/3-1000i/7", 10, 5, "9.4844#10-7.50#5i", Less, Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.40820#10-0.406#5i",
        Less,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "8.6634e-41#10+0.562#5i",
        Greater,
        Less,
    );
    // - the real part is close to 3/2, and cmp_sqrt_part(a, b, &t, is_u) is Less, Equal, or Greater
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        "2.0#1",
        Greater,
        Equal,
    );
    test("9/4", 1, 1, "2.0#1", Greater, Equal);
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        "1.0#1",
        Less,
        Equal,
    );
    // - the imaginary part is close to 3/2
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        "2.0#1i",
        Equal,
        Greater,
    );
    test("-9/4", 1, 1, "2.0#1i", Equal, Greater);
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        "1.0#1i",
        Equal,
        Less,
    );
    // - both parts are close to 3/2
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        "2.0#1+1.0#1i",
        Greater,
        Less,
    );
    test("9i/2", 1, 1, "2.0#1+2.0#1i", Greater, Greater);
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        "1.0#1+2.0#1i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::sqrt_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::sqrt_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_fail_1() {
    ComplexFloat::sqrt_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::sqrt_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_fail_2() {
    ComplexFloat::sqrt_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::sqrt_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::sqrt_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::sqrt_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if z.real.is_finite() && z.real != 0u32 && z.imaginary.is_finite() && z.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::sqrt_gaussian_rational_prec_round(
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
}

#[test]
fn sqrt_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_3()
        .test_properties(sqrt_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::sqrt_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::sqrt_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::sqrt_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sqrt_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(sqrt_gaussian_rational_prec_helper);
}

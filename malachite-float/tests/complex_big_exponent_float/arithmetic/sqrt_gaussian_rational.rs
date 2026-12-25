// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_3, gaussian_rational_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

// Checks a part of the result by rounding a lower and an upper bound.
fn check_part(
    part: &BigExponentFloat,
    o: Ordering,
    (lower, o_lower): (BigExponentFloat, Ordering),
    (upper, o_upper): (BigExponentFloat, Ordering),
) {
    assert!(*part >= lower);
    assert!(*part <= upper);
    if lower == upper && o_lower == o_upper {
        assert_eq!(o, o_lower);
    }
}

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
            ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
        "0.50-0.3380617018914066310038473309i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.33806170189140663100384733094651i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50-0.33806170189140663100384733094651i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0-0.3380617018914066310038473309i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-0.33806170189140663100384733094651i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.84515425472851657750961832737-0.25i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.84515425472851657750961832736607-0.50i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.84515425472851657750961832737-0.50i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.84515425472851657750961832736607-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.84515425472851657750961832736607-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.845154-0.33806170189140661i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.84515476-0.33806170189140666i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.845154-0.33806170189140666i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.84515476-0.33806170189140661i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.845154-0.33806170189140661i",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("0", 10, 5, Ceiling, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 10, 5, Ceiling, Nearest, "1.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1", 10, 5, Ceiling, Nearest, "1.0i", Equal, Equal);
    test("i", 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test(
        "i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.70801+0.719i",
        Greater,
        Greater,
    );
    test("-i", 10, 5, Nearest, Floor, "0.7070-0.719i", Less, Less);
    test(
        "-i",
        10,
        5,
        Ceiling,
        Nearest,
        "0.70801-0.719i",
        Greater,
        Less,
    );
    test("2", 10, 5, Nearest, Floor, "1.414", Less, Equal);
    test("2", 10, 5, Ceiling, Nearest, "1.4160", Greater, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.8945+0.44i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Ceiling,
        Nearest,
        "0.8945+0.453i",
        Greater,
        Greater,
    );
    test("-3/4+i", 10, 5, Nearest, Floor, "0.50+1.0i", Equal, Equal);
    test("-3/4+i", 10, 5, Ceiling, Nearest, "0.50+1.0i", Equal, Equal);
    test("-3/4-i", 10, 5, Nearest, Floor, "0.50-1.0i", Equal, Equal);
    test("-3/4-i", 10, 5, Ceiling, Nearest, "0.50-1.0i", Equal, Equal);
    test("4/9", 10, 5, Nearest, Floor, "0.66699", Greater, Equal);
    test("4/9", 10, 5, Ceiling, Nearest, "0.66699", Greater, Equal);
    test("-4/9", 10, 5, Nearest, Floor, "0.656i", Equal, Less);
    test("-4/9", 10, 5, Ceiling, Nearest, "0.656i", Equal, Less);
    test("-4i/9", 10, 5, Nearest, Floor, "0.47119-0.484i", Less, Less);
    test(
        "-4i/9",
        10,
        5,
        Ceiling,
        Nearest,
        "0.4717-0.469i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.57715", Less, Equal);
    test("1/3", 10, 5, Ceiling, Nearest, "0.578", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "0.562i", Equal, Less);
    test("-1/3", 10, 5, Ceiling, Nearest, "0.562i", Equal, Less);
    test("2i/3", 10, 5, Nearest, Floor, "0.57715+0.562i", Less, Less);
    test(
        "2i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.578+0.562i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.2627+0.62i",
        Less,
        Less,
    );
    test(
        "-1/3+i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.26318+0.62i",
        Greater,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.2627-0.656i",
        Less,
        Less,
    );
    test(
        "-1/3-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.26318-0.62i",
        Greater,
        Greater,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Nearest,
        Floor,
        "9.4844-7.75i",
        Less,
        Less,
    );
    test(
        "100/3-1000i/7",
        10,
        5,
        Ceiling,
        Nearest,
        "9.50-7.50i",
        Greater,
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.4082-0.422i",
        Less,
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        Ceiling,
        Nearest,
        "0.40869-0.406i",
        Greater,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "8.663e-41+0.562i",
        Greater,
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        Ceiling,
        Nearest,
        "8.663e-41+0.562i",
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
        "1.0",
        Less,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "2.0",
        Greater,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "2.0",
        Greater,
        Equal,
    );
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "2.0",
        Greater,
        Equal,
    );
    test("9/4", 1, 1, Floor, Ceiling, "1.0", Less, Equal);
    test("9/4", 1, 1, Ceiling, Floor, "2.0", Greater, Equal);
    test("9/4", 1, 1, Down, Up, "1.0", Less, Equal);
    test("9/4", 1, 1, Up, Down, "2.0", Greater, Equal);
    test("9/4", 1, 1, Nearest, Nearest, "2.0", Greater, Equal);
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "2.0",
        Greater,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "2.0",
        Greater,
        Equal,
    );
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "1.0",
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
        "2.0i",
        Equal,
        Greater,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "1.0i",
        Equal,
        Less,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "2.0i",
        Equal,
        Greater,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "1.0i",
        Equal,
        Less,
    );
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "2.0i",
        Equal,
        Greater,
    );
    test("-9/4", 1, 1, Floor, Ceiling, "2.0i", Equal, Greater);
    test("-9/4", 1, 1, Ceiling, Floor, "1.0i", Equal, Less);
    test("-9/4", 1, 1, Down, Up, "2.0i", Equal, Greater);
    test("-9/4", 1, 1, Up, Down, "1.0i", Equal, Less);
    test("-9/4", 1, 1, Nearest, Nearest, "2.0i", Equal, Greater);
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "2.0i",
        Equal,
        Greater,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Ceiling,
        Floor,
        "1.0i",
        Equal,
        Less,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Down,
        Up,
        "2.0i",
        Equal,
        Greater,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Up,
        Down,
        "1.0i",
        Equal,
        Less,
    );
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        Nearest,
        Nearest,
        "1.0i",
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
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Ceiling,
        Floor,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Down,
        Up,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Up,
        Down,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Nearest,
        Nearest,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test("9i/2", 1, 1, Floor, Ceiling, "1.0+2.0i", Less, Greater);
    test("9i/2", 1, 1, Ceiling, Floor, "2.0+1.0i", Greater, Less);
    test("9i/2", 1, 1, Down, Up, "1.0+2.0i", Less, Greater);
    test("9i/2", 1, 1, Up, Down, "2.0+1.0i", Greater, Less);
    test("9i/2", 1, 1, Nearest, Nearest, "2.0+2.0i", Greater, Greater);
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Floor,
        Ceiling,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Ceiling,
        Floor,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Down,
        Up,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Up,
        Down,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        Nearest,
        Nearest,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test("-3/4+i", 1, 1, Exact, Exact, "0.50+1.0i", Equal, Equal);
}

#[test]
fn test_sqrt_gaussian_rational_prec() {
    let test =
        |x: &str, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(x).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::sqrt_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::sqrt_gaussian_rational_prec(x, prec_re, prec_im),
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
        "1.0-0.33806170189140663100384733094651i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.84515425472851657750961832736607-0.25i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.845154-0.33806170189140661i",
        Less,
        Greater,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("-1", 10, 5, "1.0i", Equal, Equal);
    test("i", 10, 5, "0.7070+0.719i", Less, Greater);
    test("-i", 10, 5, "0.7070-0.719i", Less, Less);
    test("2", 10, 5, "1.414", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.8945+0.453i", Greater, Greater);
    test("-3/4+i", 10, 5, "0.50+1.0i", Equal, Equal);
    test("-3/4-i", 10, 5, "0.50-1.0i", Equal, Equal);
    test("4/9", 10, 5, "0.66699", Greater, Equal);
    test("-4/9", 10, 5, "0.656i", Equal, Less);
    test("-4i/9", 10, 5, "0.47119-0.469i", Less, Greater);
    test("1/3", 10, 5, "0.57715", Less, Equal);
    test("-1/3", 10, 5, "0.562i", Equal, Less);
    test("2i/3", 10, 5, "0.57715+0.562i", Less, Less);
    test("-1/3+i/3", 10, 5, "0.2627+0.62i", Less, Less);
    test("-1/3-i/3", 10, 5, "0.2627-0.62i", Less, Greater);
    test("100/3-1000i/7", 10, 5, "9.4844-7.50i", Less, Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        5,
        "0.4082-0.406i",
        Less,
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        5,
        "8.663e-41+0.562i",
        Greater,
        Less,
    );
    // - the real part is close to 3/2, and cmp_sqrt_part(a, b, &t, is_u) is Less, Equal, or Greater
    test(
        "67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        "2.0",
        Greater,
        Equal,
    );
    test("9/4", 1, 1, "2.0", Greater, Equal);
    test(
        "67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        "1.0",
        Less,
        Equal,
    );
    // - the imaginary part is close to 3/2
    test(
        "-67500000000000000000000000000000000000001/30000000000000000000000000000000000000000",
        1,
        1,
        "2.0i",
        Equal,
        Greater,
    );
    test("-9/4", 1, 1, "2.0i", Equal, Greater);
    test(
        "-67499999999999999999999999999999999999999/30000000000000000000000000000000000000000",
        1,
        1,
        "1.0i",
        Equal,
        Less,
    );
    // - both parts are close to 3/2
    test(
        "1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test("9i/2", 1, 1, "2.0+2.0i", Greater, Greater);
    test(
        "-1/30000000000000000000000000000000000000000+9i/2",
        1,
        1,
        "1.0+2.0i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn sqrt_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::sqrt_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
    // - the parts are the square roots of (|x| + a) / 2 and (|x| - a) / 2
    let a = x.real();
    let bound = |negative: bool, prec: u64, rm: RoundingMode, bound_rm: RoundingMode| {
        // The bounds may be inexact even if the square root is exact.
        let rm = if rm == Exact { Nearest } else { rm };
        let abs =
            ComplexBigExponentFloat::abs_gaussian_rational_prec_round_ref(&x, prec + 300, bound_rm)
                .0;
        let abs = Rational::exact_from(&abs);
        let square = (if negative { abs - &a } else { abs + &a }) >> 1u32;
        BigExponentFloat::sqrt_rational_prec_round(
            if square < 0u32 {
                Rational::ZERO
            } else {
                square
            },
            prec,
            rm,
        )
    };
    check_part(
        &z.real,
        o_re,
        bound(false, prec_re, rm_re, Floor),
        bound(false, prec_re, rm_re, Ceiling),
    );
    let (imaginary, o, rm) = if z.imaginary < 0u32 {
        (-&z.imaginary, o_im.reverse(), -rm_im)
    } else {
        (z.imaginary.clone(), o_im, rm_im)
    };
    check_part(
        &imaginary,
        o,
        bound(true, prec_im, rm, Floor),
        bound(true, prec_im, rm, Ceiling),
    );
    assert_eq!(z.imaginary < 0u32, x.imaginary() < 0u32);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm_re != Exact && rm_im != Exact {
        let (z_1, o_re_1, o_im_1) = ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
            &y_exact, prec_re, prec_im, rm_re, rm_im,
        );
        let (z_2, o_re_2, o_im_2) = y_float.sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_1),
            ComparableComplexBigExponentFloatRef(&z_2)
        );
        assert_eq!(o_re_1, o_re_2);
        assert_eq!(o_im_1, o_im_2);
    }
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round(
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
}

#[test]
fn sqrt_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_3()
        .test_properties(sqrt_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::sqrt_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::sqrt_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::sqrt_gaussian_rational_prec_round_ref(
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
fn sqrt_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(sqrt_gaussian_rational_prec_helper);
}

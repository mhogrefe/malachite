// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen,
    gaussian_rational_pair_power_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_ln_beta_gaussian_rational_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        let (z, o_re, o_im) = ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        );
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref({}, {}, {prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            x,
            y,
            z
        );
        assert!(z.is_valid());
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - general arguments
    test(
        "-2/3+i/5", "1/3+i/7", 1, 1, Floor, Ceiling, "1.0-1.0i", Less, Greater,
    );
    test(
        "-2/3+i/5", "1/3+i/7", 1, 1, Ceiling, Floor, "2.0-2.0i", Greater, Less,
    );
    test(
        "-2/3+i/5", "1/3+i/7", 1, 1, Down, Up, "1.0-2.0i", Less, Less,
    );
    test(
        "-2/3+i/5", "1/3+i/7", 1, 1, Up, Down, "2.0-1.0i", Greater, Greater,
    );
    test(
        "-2/3+i/5", "1/3+i/7", 1, 1, Nearest, Nearest, "1.0-1.0i", Less, Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Floor,
        Ceiling,
        "1.1855-1.06i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Ceiling,
        Floor,
        "1.19-1.12i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Down,
        Up,
        "1.1855-1.12i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Up,
        Down,
        "1.19-1.06i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        10,
        5,
        Nearest,
        Nearest,
        "1.1855-1.06i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Floor,
        Ceiling,
        "1.185981282431523-1.088075210961402421639861i",
        Less,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Ceiling,
        Floor,
        "1.1859812824315237-1.0880752109614024216398632i",
        Greater,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Down,
        Up,
        "1.185981282431523-1.0880752109614024216398632i",
        Less,
        Less,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Up,
        Down,
        "1.1859812824315237-1.088075210961402421639861i",
        Greater,
        Greater,
    );
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        Nearest,
        Nearest,
        "1.185981282431523-1.0880752109614024216398632i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0-4.0i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0-8.0i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Down,
        Up,
        "-2.0-8.0i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Up,
        Down,
        "-4.0-4.0i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        1,
        1,
        Nearest,
        Nearest,
        "-4.0-4.0i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Floor,
        Ceiling,
        "-3.9648-4.50i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Ceiling,
        Floor,
        "-3.961-4.75i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Down,
        Up,
        "-3.961-4.75i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Up,
        Down,
        "-3.9648-4.50i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        10,
        5,
        Nearest,
        Nearest,
        "-3.9648-4.75i",
        Less,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Floor,
        Ceiling,
        "-3.9643327064448814-4.63720552244530877977373i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Ceiling,
        Floor,
        "-3.9643327064448810-4.6372055224453087797737358i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Down,
        Up,
        "-3.9643327064448810-4.6372055224453087797737358i",
        Greater,
        Less,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Up,
        Down,
        "-3.9643327064448814-4.63720552244530877977373i",
        Less,
        Greater,
    );
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        Nearest,
        Nearest,
        "-3.9643327064448814-4.6372055224453087797737358i",
        Less,
        Less,
    );
    // - a or b is a pole
    test(
        "0",
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/3+i",
        "-2",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    // - a and b are real
    test(
        "1/3", "2/5", 10, 5, Nearest, Floor, "1.5605", Greater, Equal,
    );
    test(
        "1/3",
        "-4/3",
        10,
        5,
        Exact,
        Exact,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    // - a + b is a nonpositive integer
    test(
        "1/3+i/7",
        "-7/3-i/7",
        10,
        5,
        Exact,
        Exact,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    // - b is a positive integer
    test(
        "1/3+i",
        "1",
        10,
        5,
        Nearest,
        Floor,
        "-0.052673-1.2i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5", "1", 10, 5, Nearest, Floor, "-0.938i", Equal, Less,
    );
    test(
        "i/7",
        "3",
        10,
        5,
        Nearest,
        Floor,
        "1.934-1.81i",
        Greater,
        Less,
    );
    // - a part is 0 because of a symmetry
    test(
        "1/3+i/7", "1/3-i/7", 20, 20, Nearest, Exact, "1.476784", Less, Equal,
    );
    // - a and b are large
    test(
        "1000000000000000000000000000000/3+1000000000000000000000000000000i/3",
        "2000000000000000000000000000000/7+2000000000000000000000000000000i/7",
        20,
        20,
        Nearest,
        Floor,
        "-4.2725796e29-4.2725796e29i",
        Less,
        Less,
    );
    // - a number is close to an integer
    test(
        "1+i/1000000000000000000000000000000000000000",
        "1/3",
        20,
        20,
        Nearest,
        Floor,
        "1.0986118-4.4518201e-40i",
        Less,
        Less,
    );
    test(
        "1+i/1000000000000000000000000000000000000000",
        "2-i/3000000000000000000000000000000000000001",
        20,
        20,
        Nearest,
        Floor,
        "-0.69314671-1.3333341e-39i",
        Greater,
        Less,
    );
    test(
        "2/7+3i",
        "5/7-9000000000000000000000000000000000000001i/3000000000000000000000000000000000000000",
        20,
        20,
        Nearest,
        Floor,
        "-7.586899-0.6731987i",
        Greater,
        Less,
    );
    // - the real part is 0
    test(
        "1", "3/5+4i/5", 1, 1, Floor, Ceiling, "-0.50i", Equal, Greater,
    );
    test(
        "1", "3/5+4i/5", 1, 1, Nearest, Down, "-0.50i", Equal, Greater,
    );
    test(
        "1",
        "3/5+4i/5",
        20,
        53,
        Floor,
        Ceiling,
        "-0.92729521800161219i",
        Equal,
        Greater,
    );
    test(
        "1",
        "3/5+4i/5",
        20,
        53,
        Nearest,
        Down,
        "-0.92729521800161219i",
        Equal,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        1,
        1,
        Floor,
        Ceiling,
        "-0.25-2.0i",
        Less,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        1,
        1,
        Nearest,
        Down,
        "-0.25-2.0i",
        Less,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.2231436-3.1415926535897931i",
        Less,
        Greater,
    );
    test(
        "2",
        "-1/2+i",
        20,
        53,
        Nearest,
        Down,
        "-0.2231436-3.1415926535897931i",
        Less,
        Greater,
    );
    // - the imaginary part is close to 0, and a - conj(b) is an integer
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        1,
        1,
        Floor,
        Ceiling,
        "0.50-1.7e-18i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        1,
        1,
        Nearest,
        Down,
        "1.0-1.7e-18i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        20,
        53,
        Floor,
        Ceiling,
        "0.97454357-2.9999999999999998e-18i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1000000000000000000",
        "4/3-i/1000000000000000000",
        20,
        53,
        Nearest,
        Down,
        "0.97454357-2.9999999999999998e-18i",
        Less,
        Greater,
    );
}

// A part of B(a, b) is 0 only because of a rational factor, so that the imaginary part is a multiple
// of pi / 2. If it is 0, Azurite returns NaN, so the rows are not recorded.
#[test]
fn test_ln_beta_gaussian_rational_zero_part() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    // - a part is 0 only because of the rational factor
    test(
        "7/3-2i/3",
        "1/3+2i/3",
        20,
        20,
        Nearest,
        Nearest,
        "-0.39732313-1.570797i",
        Less,
        Less,
    );
    test(
        "i",
        "4-i",
        20,
        20,
        Nearest,
        Nearest,
        "-0.79102039-3.141594i",
        Greater,
        Less,
    );
    // - a - conj(b) = 4, and the imaginary part is 0
    test(
        "59/80-109i/80",
        "-261/80+109i/80",
        20,
        20,
        Floor,
        Ceiling,
        "-5.4048843",
        Less,
        Equal,
    );
    test(
        "59/80-109i/80",
        "-261/80+109i/80",
        20,
        20,
        Nearest,
        Down,
        "-5.4048843",
        Less,
        Equal,
    );
    test(
        "59/80+109i/80",
        "-261/80-109i/80",
        20,
        20,
        Floor,
        Ceiling,
        "-5.4048843+18.849579i",
        Less,
        Greater,
    );
    test(
        "59/80+109i/80",
        "-261/80-109i/80",
        20,
        20,
        Nearest,
        Down,
        "-5.4048843+18.84955i",
        Less,
        Less,
    );
}

#[test]
fn test_ln_beta_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::ln_beta_gaussian_rational_prec(
                    x.clone(),
                    y.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(
                    &x, &y, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("-2/3+i/5", "1/3+i/7", 1, 1, "1.0-1.0i", Less, Greater);
    test("-2/3+i/5", "1/3+i/7", 10, 5, "1.1855-1.06i", Less, Greater);
    test(
        "-2/3+i/5",
        "1/3+i/7",
        53,
        80,
        "1.185981282431523-1.0880752109614024216398632i",
        Less,
        Less,
    );
    test("5/2-i/3", "-7/3+4i", 1, 1, "-4.0-4.0i", Less, Greater);
    test("5/2-i/3", "-7/3+4i", 10, 5, "-3.9648-4.75i", Less, Less);
    test(
        "5/2-i/3",
        "-7/3+4i",
        53,
        80,
        "-3.9643327064448814-4.6372055224453087797737358i",
        Less,
        Less,
    );
    test("0", "1/3+i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3+i", "-2", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3", "2/5", 10, 5, "1.5605", Greater, Equal);
    test("1/3", "-4/3", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test("4", "1", 10, 5, "-1.387", Less, Equal);
    test(
        "1/3+i/7",
        "-7/3-i/7",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1/3+i", "1", 10, 5, "-0.052673-1.2i", Greater, Less);
    test("3/5+4i/5", "1", 10, 5, "-0.938i", Equal, Less);
    test("i/7", "3", 10, 5, "1.934-1.81i", Greater, Less);
    test(
        "1/3+2i/3",
        "2",
        20,
        20,
        "-0.1053605-1.570797i",
        Greater,
        Less,
    );
    test("-1/2+i/3", "2", 20, 20, "1.018570-3.141594i", Greater, Less);
    test("1/3+i/7", "1/3-i/7", 20, 20, "1.476784", Less, Equal);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(x, y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(x, y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(x, y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(x, y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(&x, &y, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec(x, y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, 0, 10);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec(x, y, 10, 0);
}

#[test]
#[should_panic]
fn ln_beta_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
        &x, &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    for (z_alt, o_re_alt, o_im_alt) in [
        ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(
            x.clone(),
            y.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        ),
        ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, rm_re, rm_im,
        ),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the function is symmetric
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
            &y, &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !z.real.is_nan()
        && !z.imaginary.is_nan()
        && x.imaginary() != 0u32
        && y.imaginary() != 0u32
        && x.imaginary() != -y.imaginary()
    {
        // - ln B(conj(x), conj(y)) = conj(ln B(x, y)), except on the branch cuts
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round(
                (&x).conjugate(),
                (&y).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !z.real.is_nan() && x.imaginary() == 0u32 && y.imaginary() == 0u32 {
        // - agrees with the real function
        let (w, _, o) =
            BigExponentFloat::ln_abs_beta_rational_prec_round(x.real(), y.real(), prec_re, rm_re);
        assert_eq!(z.real, w);
        assert_eq!(o_re, o);
    }
}

#[test]
fn ln_beta_gaussian_rational_prec_round_properties() {
    gaussian_rational_pair_ln_beta_part_precs_and_rms_gen()
        .test_properties(ln_beta_gaussian_rational_prec_round_helper);
}

#[test]
fn ln_beta_gaussian_rational_prec_properties() {
    gaussian_rational_pair_power_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_round_ref(
            &x, &y, prec_re, prec_im, Nearest, Nearest,
        );
        for (z_alt, o_re_alt, o_im_alt) in [
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
            ),
            ComplexBigExponentFloat::ln_beta_gaussian_rational_prec_ref(&x, &y, prec_re, prec_im),
        ] {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    });
}

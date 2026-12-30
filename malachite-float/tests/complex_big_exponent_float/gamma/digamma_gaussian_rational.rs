// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Reciprocal};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{IsInteger, IsReal};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_digamma_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_digamma_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "1/3-19i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50-1.0i",
        Less,
        Greater,
    );
    test("1/3-19i/7", 1, 1, Ceiling, Floor, "1.0-2.0i", Greater, Less);
    test("1/3-19i/7", 1, 1, Down, Up, "0.50-2.0i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "1.0-1.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-2.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-1.6328489339683438277698341505484i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-1.632848933968343827769834150550i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.50-1.632848933968343827769834150550i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "1.0-1.6328489339683438277698341505484i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.632848933968343827769834150550i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.9946784580255612980764130127351-1.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.99467845802556129807641301273591-2.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.9946784580255612980764130127351-2.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.99467845802556129807641301273591-1.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.99467845802556129807641301273591-2.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.99467754-1.632848933968344i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.9946785-1.6328489339683439i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.99467754-1.6328489339683439i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.9946785-1.632848933968344i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.9946785-1.6328489339683439i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "-3.133", Less, Equal);
    test("i/3", 10, 5, Nearest, Floor, "-0.4551+3.5i", Greater, Less);
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "-0.92871+1.88i",
        Greater,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.96387+1.88i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.6445+1.81i",
        Greater,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "0.3262", Less, Equal);
    test("-13/7", 10, 5, Nearest, Floor, "-5.656", Greater, Equal);
    test("5/2", 10, 5, Nearest, Floor, "0.703", Less, Equal);
    test("6", 10, 5, Nearest, Floor, "1.707", Greater, Equal);
    test("-6", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2i", 10, 5, Nearest, Floor, "0.7148+1.81i", Greater, Less);
    test("-5i/3", 10, 5, Nearest, Floor, "0.54199-1.88i", Less, Less);
    test("-7/3", 10, 5, Nearest, Floor, "2.859", Less, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "3.492+0.00415i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "4.9297+1.62i",
        Less,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "3.508+1.56i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "-2.5354e6+1.0e6i",
        Less,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "2.5354e6-1.11e6i",
        Greater,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "1.2559+1.3e30i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "1.8730-4.36e29i",
        Greater,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "-0.57715+4.16e29i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        Nearest,
        Floor,
        "-1.0139e30+4.95e29i",
        Greater,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "0.92285+3.08e-31i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "0.4229+2.88e6i",
        Greater,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "0.92285-3.01e6i",
        Greater,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "1.2559+2.88e6i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.2559+2.83e-31i",
        Less,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "25.69+1.71e-12i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "-0.57715", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, Nearest, Floor, "0.59473+2.5i", Greater, Less);
    test("3", 10, 5, Nearest, Floor, "0.92285", Greater, Equal);
    test("-3", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "-3.547", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "2.164", Less, Equal);
    test("i", 10, 5, Nearest, Floor, "0.094604+2.0i", Less, Less);
    test("-8i", 10, 5, Nearest, Floor, "2.0820-1.69i", Greater, Less);
    test("1/2+i/3", 10, 5, Nearest, Floor, "-1.305+1.19i", Less, Less);
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "1.5488-1.12i",
        Less,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "1.164+2.38i", Less, Less);
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "-0.005096-1.31i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.5527+7.0i",
        Greater,
        Less,
    );
    test("-3", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_digamma_gaussian_rational_prec() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::digamma_gaussian_rational_prec(x.clone(), prec_re, prec_im),
            ComplexBigExponentFloat::digamma_gaussian_rational_prec_ref(&x, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", 1, 1, "1.0-2.0i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "1.0-1.632848933968343827769834150550i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.99467845802556129807641301273591-2.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.9946785-1.6328489339683439i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "-3.133", Less, Equal);
    test("i/3", 10, 5, "-0.4551+3.5i", Greater, Less);
    test("1/3+i/2", 10, 5, "-0.92871+1.88i", Greater, Less);
    test("-1/3+5i/2", 10, 5, "0.96387+1.88i", Less, Less);
    test("13i/7", 10, 5, "0.6445+1.81i", Greater, Less);
    test("13/7", 10, 5, "0.3262", Less, Equal);
    test("-13/7", 10, 5, "-5.656", Greater, Equal);
    test("5/2", 10, 5, "0.703", Less, Equal);
    test("6", 10, 5, "1.707", Greater, Equal);
    test("-6", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2i", 10, 5, "0.7148+1.81i", Greater, Less);
    test("-5i/3", 10, 5, "0.54199-1.88i", Less, Less);
    test("-7/3", 10, 5, "2.859", Less, Equal);
    test("100/3+i/7", 10, 5, "3.492+0.00439i", Greater, Greater);
    test("-100/3+i/7", 10, 5, "4.9297+1.69i", Less, Greater);
    test("1/7+100i/3", 10, 5, "3.508+1.56i", Greater, Less);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "-2.5354e6+1.11e6i",
        Less,
        Greater,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "2.5354e6-1.11e6i",
        Greater,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        "1.2559+1.3e30i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        "1.8730-4.16e29i",
        Greater,
        Greater,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        "-0.57715+4.16e29i",
        Greater,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        "-1.0139e30+5.15e29i",
        Greater,
        Greater,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.92285+3.08e-31i",
        Greater,
        Less,
    );
    test("-1+i/3000000", 10, 5, "0.4229+3.01e6i", Greater, Greater);
    test("-2-i/3000000", 10, 5, "0.92285-3.01e6i", Greater, Less);
    test("-3+i/3000000", 10, 5, "1.2559+3.01e6i", Less, Greater);
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "1.2559+2.83e-31i",
        Less,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        "25.69+1.76e-12i",
        Greater,
        Greater,
    );
    test("0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 10, 5, "-0.57715", Greater, Equal);
    test("-1", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1+i", 10, 5, "0.59473+2.62i", Greater, Greater);
    test("3", 10, 5, "0.92285", Greater, Equal);
    test("-3", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-8", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("8/27", 10, 5, "-3.547", Greater, Equal);
    test("-8/27", 10, 5, "2.164", Less, Equal);
    test("i", 10, 5, "0.094604+2.12i", Less, Greater);
    test("-8i", 10, 5, "2.0820-1.62i", Greater, Greater);
    test("1/2+i/3", 10, 5, "-1.305+1.2i", Less, Greater);
    test("-7/5-i/9", 10, 5, "1.5488-1.12i", Less, Less);
    test("-2+2i", 10, 5, "1.164+2.5i", Less, Greater);
    test("3/4-i", 10, 5, "-0.005096-1.31i", Less, Less);
    test("1/1000003+i/7", 10, 5, "-0.5527+7.25i", Greater, Greater);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn digamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::digamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(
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
    if !z.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::digamma_gaussian_rational_prec_round(
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.is_real() {
        // - the real part agrees with the real function on the real axis
        let a = x.real();
        assert_eq!(z.imaginary.is_nan(), z.real.is_nan());
        if z.real.is_nan() {
            assert!(a <= 0u32 && a.is_integer());
        } else {
            let (y, o) = BigExponentFloat::digamma_rational_prec_round(a, prec_re, rm_re);
            assert_eq!(z.real, y);
            assert_eq!(o_re, o);
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
    if !z.imaginary.is_nan()
        && let Ok(y) = ComplexBigExponentFloat::try_from(&x)
    {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.digamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.imaginary.is_nan() && x != 0u32 {
        // - f(x + 1) = f(x) + 1 / x
        const PREC: u64 = 100;
        let y = ComplexBigExponentFloat::digamma_gaussian_rational_prec_ref(&x, PREC, PREC).0;
        let reciprocal =
            ComplexBigExponentFloat::from_gaussian_rational_prec((&x).reciprocal(), PREC, PREC).0;
        let y_alt = ComplexBigExponentFloat::digamma_gaussian_rational_prec(
            &x + GaussianRational::ONE,
            PREC,
            PREC,
        )
        .0;
        let size = y.abs_squared_prec_ref(PREC).0 + reciprocal.abs_squared_prec_ref(PREC).0;
        let difference = y
            .add_prec(reciprocal, PREC, PREC)
            .0
            .sub_prec(y_alt, PREC, PREC)
            .0;
        assert!(difference.abs_squared_prec(PREC).0 <= size >> 180u32);
    }
}

#[test]
fn digamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_digamma_part_precs_and_rms_gen()
        .test_properties(digamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::digamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::digamma_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::digamma_gaussian_rational_prec_round_ref(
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
fn digamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(digamma_gaussian_rational_prec_helper);
}

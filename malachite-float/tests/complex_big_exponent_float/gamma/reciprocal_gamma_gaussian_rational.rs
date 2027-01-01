// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_reciprocal_gamma_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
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
        "32.0-8.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "64.0-16.0i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "32.0-16.0i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "64.0-8.0i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "32.0-8.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "32.0-8.4548025159814738732968971886380i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "64.0-8.454802515981473873296897188651i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "32.0-8.454802515981473873296897188651i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "64.0-8.4548025159814738732968971886380i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "32.0-8.454802515981473873296897188651i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "32.369477923228605354462720942807-8.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "32.36947792322860535446272094286-16.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "32.369477923228605354462720942807-16.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "32.36947792322860535446272094286-8.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "32.36947792322860535446272094286-8.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "32.369446-8.4548025159814735i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "32.36951-8.4548025159814753i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "32.369446-8.4548025159814753i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "32.36951-8.4548025159814735i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "32.36951-8.4548025159814735i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.3730", Less, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.064575+0.344i",
        Greater,
        Less,
    );
    test(
        "1/3+i/2",
        10,
        5,
        Nearest,
        Floor,
        "0.3975+0.656i",
        Greater,
        Less,
    );
    test(
        "-1/3+5i/2",
        10,
        5,
        Nearest,
        Floor,
        "-3.0195+42.0i",
        Less,
        Less,
    );
    test(
        "13i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.3271+10.0i",
        Greater,
        Less,
    );
    test("13/7", 10, 5, Nearest, Floor, "1.055", Less, Equal);
    test("-13/7", 10, 5, Nearest, Floor, "0.2432", Greater, Equal);
    test("5/2", 10, 5, Nearest, Floor, "0.7520", Less, Equal);
    test("6", 10, 5, Nearest, Floor, "0.008331", Less, Equal);
    test("-6", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("2i", 10, 5, Nearest, Floor, "1.69+12.5i", Less, Less);
    test("-5i/3", 10, 5, Nearest, Floor, "-0.5684-7.25i", Less, Less);
    test("-7/3", 10, 5, Nearest, Floor, "-0.766", Greater, Equal);
    test(
        "100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.0447e-36-5.88e-37i",
        Greater,
        Less,
    );
    test(
        "-100/3+i/7",
        10,
        5,
        Nearest,
        Floor,
        "6.4696e36-5.98e36i",
        Greater,
        Less,
    );
    test(
        "1/7+100i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.985e22-7.6e22i",
        Greater,
        Less,
    );
    test(
        "1/3000000+i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "3.334e-7+1.42e-7i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        Nearest,
        Floor,
        "-3.334e-7-1.5e-7i",
        Less,
        Less,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "-4.6916e-60-4.93e-30i",
        Less,
        Less,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "7.547e-57-1.72e-27i",
        Less,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "-3.2331e-60+2.4e-30i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        Nearest,
        Floor,
        "7.9e-31+3.9e-31i",
        Less,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Floor,
        "0.50-3.70e-31i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-4.696e-14-3.43e-7i",
        Greater,
        Less,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "2.052e-13-6.85e-7i",
        Greater,
        Less,
    );
    test(
        "-3+i/3000000",
        10,
        5,
        Nearest,
        Floor,
        "-8.3755e-13-2.03e-6i",
        Less,
        Less,
    );
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "0.16675-2.10e-31i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        Nearest,
        Floor,
        "2.453e-1531515354007-3.45e-1531515354008i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1+i", 10, 5, Nearest, Floor, "-1.262-2.5i", Less, Less);
    test("3", 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("-3", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-8", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.3301", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-0.22925", Greater, Equal);
    test("i", 10, 5, Nearest, Floor, "-0.56934+1.81i", Greater, Less);
    test("-8i", 10, 5, Nearest, Floor, "4616.0+3.11e5i", Less, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.60059+0.38i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.3936+0.0703i",
        Less,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "74.25-38.0i", Less, Less);
    test("3/4-i", 10, 5, Nearest, Floor, "1.602-1.12i", Less, Less);
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "-0.011795+0.141i",
        Greater,
        Less,
    );
    test("3", 20, 20, Exact, Exact, "0.50", Equal, Equal);
    test("-3", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_reciprocal_gamma_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec(
                    x.clone(),
                    prec_re,
                    prec_im,
                ),
                ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_ref(
                    &x, prec_re, prec_im,
                ),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "32.0-8.0i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "32.0-8.454802515981473873296897188651i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "32.36947792322860535446272094286-8.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "32.36951-8.4548025159814735i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, "0.3730", Less, Equal);
    test("i/3", 10, 5, "-0.064575+0.359i", Greater, Greater);
    test("1/3+i/2", 10, 5, "0.3975+0.656i", Greater, Less);
    test("-1/3+5i/2", 10, 5, "-3.0195+44.0i", Less, Greater);
    test("13i/7", 10, 5, "0.3271+10.0i", Greater, Less);
    test("13/7", 10, 5, "1.055", Less, Equal);
    test("-13/7", 10, 5, "0.2432", Greater, Equal);
    test("5/2", 10, 5, "0.7520", Less, Equal);
    test("6", 10, 5, "0.008331", Less, Equal);
    test("-6", 10, 5, "0.0", Equal, Equal);
    test("2i", 10, 5, "1.69+13.0i", Less, Greater);
    test("-5i/3", 10, 5, "-0.5684-7.0i", Less, Greater);
    test("-7/3", 10, 5, "-0.766", Greater, Equal);
    test("100/3+i/7", 10, 5, "1.0447e-36-5.6e-37i", Greater, Greater);
    test("-100/3+i/7", 10, 5, "6.4696e36-5.98e36i", Greater, Less);
    test("1/7+100i/3", 10, 5, "1.985e22-7.32e22i", Greater, Greater);
    test(
        "1/3000000+i/7000000",
        10,
        5,
        "3.334e-7+1.42e-7i",
        Greater,
        Less,
    );
    test(
        "-1/3000000-i/7000000",
        10,
        5,
        "-3.334e-7-1.42e-7i",
        Less,
        Greater,
    );
    test(
        "-3+i/1267650600228229401496703205376",
        10,
        5,
        "-4.6916e-60-4.7e-30i",
        Less,
        Greater,
    );
    test(
        "-6-3i/1267650600228229401496703205376",
        10,
        5,
        "7.547e-57-1.72e-27i",
        Less,
        Less,
    );
    test(
        "3i/1267650600228229401496703205376",
        10,
        5,
        "-3.2331e-60+2.4e-30i",
        Less,
        Less,
    );
    test(
        "1/1267650600228229401496703205376+i/2535301200456458802993406410752",
        10,
        5,
        "7.9e-31+3.9e-31i",
        Less,
        Less,
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.50-3.70e-31i",
        Greater,
        Less,
    );
    test(
        "-1+i/3000000",
        10,
        5,
        "-4.696e-14-3.28e-7i",
        Greater,
        Greater,
    );
    test(
        "-2-i/3000000",
        10,
        5,
        "2.052e-13-6.56e-7i",
        Greater,
        Greater,
    );
    test("-3+i/3000000", 10, 5, "-8.3755e-13-2.03e-6i", Less, Less);
    test(
        "4+i/1000000000000000000000000000000",
        10,
        5,
        "0.16675-2.10e-31i",
        Greater,
        Less,
    );
    test(
        "1000000000000/7+i/4",
        10,
        5,
        "2.453e-1531515354007-3.45e-1531515354008i",
        Less,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("-1", 10, 5, "0.0", Equal, Equal);
    test("-1+i", 10, 5, "-1.262-2.38i", Less, Greater);
    test("3", 10, 5, "0.50", Equal, Equal);
    test("-3", 10, 5, "0.0", Equal, Equal);
    test("-8", 10, 5, "0.0", Equal, Equal);
    test("8/27", 10, 5, "0.3301", Greater, Equal);
    test("-8/27", 10, 5, "-0.22925", Greater, Equal);
    test("i", 10, 5, "-0.56934+1.81i", Greater, Less);
    test("-8i", 10, 5, "4616.0+3.3e5i", Less, Greater);
    test("1/2+i/3", 10, 5, "0.60059+0.391i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "0.3936+0.0703i", Less, Less);
    test("-2+2i", 10, 5, "74.25-36.0i", Less, Greater);
    test("3/4-i", 10, 5, "1.602-1.06i", Less, Greater);
    test("1/1000003+i/7", 10, 5, "-0.011795+0.148i", Greater, Greater);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
        &x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
        &x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
        &x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
        &x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(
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
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round(
            (&x).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
    assert_eq!(z_alt, (&z).conjugate());
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im.reverse());
    if x.is_real() {
        // - the real part agrees with the real function on the real axis
        let (y, o) =
            BigExponentFloat::reciprocal_gamma_rational_prec_round(x.real(), prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real, y);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            y.reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - f(x) = xf(x + 1)
    const PREC: u64 = 100;
    let y = ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, PREC, PREC).0;
    let y_alt = ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec(
        &x + GaussianRational::ONE,
        PREC,
        PREC,
    )
    .0;
    let y_alt = y_alt.mul_gaussian_rational_prec_val_ref(&x, PREC, PREC).0;
    let difference = y.sub_prec_val_ref(&y_alt, PREC, PREC).0;
    assert!(difference.abs_squared_prec(PREC).0 <= y_alt.abs_squared_prec(PREC).0 >> 180u32);
}

#[test]
fn reciprocal_gamma_gaussian_rational_prec_round_properties() {
    gaussian_rational_reciprocal_gamma_part_precs_and_rms_gen()
        .test_properties(reciprocal_gamma_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec(
            x.clone(),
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
        ComplexBigExponentFloat::reciprocal_gamma_gaussian_rational_prec_round_ref(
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
fn reciprocal_gamma_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(reciprocal_gamma_gaussian_rational_prec_helper);
}

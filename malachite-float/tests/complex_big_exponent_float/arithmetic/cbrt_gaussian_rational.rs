// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_cbrt_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cbrt_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(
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
        "1.0-0.50i",
        Less,
        Greater,
    );
    test("1/3-19i/7", 1, 1, Ceiling, Floor, "2.0-1.0i", Greater, Less);
    test("1/3-19i/7", 1, 1, Down, Up, "1.0-1.0i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "2.0-0.50i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.6493114293394075528720945301450i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.64931142933940755287209453014574i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "1.0-0.64931142933940755287209453014574i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "2.0-0.6493114293394075528720945301450i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-0.6493114293394075528720945301450i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.2385284029278164307724092528820-0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.238528402927816430772409252884-1.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "1.2385284029278164307724092528820-1.0i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "1.238528402927816430772409252884-0.50i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.2385284029278164307724092528820-0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.2385273-0.64931142933940744i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.238529-0.6493114293394076i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "1.2385273-0.6493114293394076i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "1.238529-0.64931142933940744i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.238529-0.6493114293394076i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "0.50+0.844i", Equal, Less);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "0.79395+0.781i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "1.441", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "0.7207+1.19i", Less, Less);
    test("-8", 10, 5, Nearest, Floor, "1.0+1.69i", Equal, Less);
    test("8/27", 10, 5, Nearest, Floor, "0.66699", Greater, Equal);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "0.33350+0.562i",
        Greater,
        Less,
    );
    test("i", 10, 5, Nearest, Floor, "0.86621+0.50i", Greater, Equal);
    test("-8i", 10, 5, Nearest, Floor, "1.7324-1.0i", Greater, Equal);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.828+0.164i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.58496-0.969i",
        Less,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "1.0+1.0i", Equal, Equal);
    test("3/4-i", 10, 5, Nearest, Floor, "1.0254-0.328i", Less, Less);
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.45264+0.25i",
        Less,
        Less,
    );
    test("27/8", 20, 20, Exact, Exact, "1.5", Equal, Equal);
    test("0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("2+11i", 20, 20, Exact, Exact, "2.0+1.0i", Equal, Equal);
}

#[test]
fn test_cbrt_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cbrt_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexBigExponentFloat::cbrt_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "1.0-0.50i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "1.0-0.6493114293394075528720945301450i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "1.2385284029278164307724092528820-0.50i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "1.238529-0.6493114293394076i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0", Equal, Equal);
    test("-1", 10, 5, "0.50+0.88i", Equal, Greater);
    test("-1+i", 10, 5, "0.79395+0.781i", Greater, Less);
    test("3", 10, 5, "1.441", Less, Equal);
    test("-3", 10, 5, "0.7207+1.2i", Less, Greater);
    test("-8", 10, 5, "1.0+1.8i", Equal, Greater);
    test("8/27", 10, 5, "0.66699", Greater, Equal);
    test("-8/27", 10, 5, "0.33350+0.562i", Greater, Less);
    test("i", 10, 5, "0.86621+0.50i", Greater, Equal);
    test("-8i", 10, 5, "1.7324-1.0i", Greater, Equal);
    test("1/2+i/3", 10, 5, "0.828+0.164i", Greater, Less);
    test("-7/5-i/9", 10, 5, "0.58496-0.969i", Less, Less);
    test("-2+2i", 10, 5, "1.0+1.0i", Equal, Equal);
    test("3/4-i", 10, 5, "1.0254-0.328i", Less, Less);
    test("1/1000003+i/7", 10, 5, "0.45264+0.266i", Less, Greater);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::cbrt_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(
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
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
            &x,
            &GaussianRational::from(Rational::from_unsigneds(1u32, 3)),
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
    // - agrees with the 3rd root
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::root_u_gaussian_rational_prec_round_ref(
            &x, 3, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if o_re == Equal && o_im == Equal && z.real.is_finite() && z.imaginary.is_finite() {
        // - an exact root can be raised to the power of n
        assert_eq!(GaussianRational::try_from(&z).unwrap().pow(3u64), x);
    }
    if z.imaginary != 0u32 && !z.imaginary.is_nan() && !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round(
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
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.cbrt_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cbrt_gaussian_rational_prec_round_properties() {
    gaussian_rational_cbrt_part_precs_and_rms_gen()
        .test_properties(cbrt_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cbrt_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cbrt_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cbrt_gaussian_rational_prec_round_ref(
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
fn cbrt_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(cbrt_gaussian_rational_prec_helper);
}

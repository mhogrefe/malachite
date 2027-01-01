// Copyright © 2027 Mikhail Hogrefe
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
use malachite_float::test_util::generators::{
    gaussian_rational_cbrt_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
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
            ComplexFloat::cbrt_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "1.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-1.0#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "1.0#1-1.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "2.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-0.64931142933940755287209453014495#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-0.64931142933940755287209453014574#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "1.0#1-0.64931142933940755287209453014574#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "2.0#1-0.64931142933940755287209453014495#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-0.64931142933940755287209453014495#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.2385284029278164307724092528820#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.2385284029278164307724092528836#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "1.2385284029278164307724092528820#100-1.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "1.2385284029278164307724092528836#100-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.2385284029278164307724092528820#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.2385273#20-0.64931142933940744#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.2385292#20-0.64931142933940755#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "1.2385273#20-0.64931142933940755#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "1.2385292#20-0.64931142933940744#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.2385292#20-0.64931142933940755#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-1",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10+0.844#5i",
        Equal,
        Less,
    );
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "0.79395#10+0.781#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "1.4414#10", Less, Equal);
    test(
        "-3",
        10,
        5,
        Nearest,
        Floor,
        "0.72070#10+1.19#5i",
        Less,
        Less,
    );
    test(
        "-8",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.69#5i",
        Equal,
        Less,
    );
    test("8/27", 10, 5, Nearest, Floor, "0.66699#10", Greater, Equal);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Floor,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "1.7324#10-1.00#5i",
        Greater,
        Equal,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.82812#10+0.164#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.58496#10-0.969#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.0254#10-0.328#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "0.45264#10+0.250#5i",
        Less,
        Less,
    );
    test("27/8", 20, 20, Exact, Exact, "1.5000000#20", Equal, Equal);
    test("0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test(
        "2+11i",
        20,
        20,
        Exact,
        Exact,
        "2.0000000#20+1.0000000#20i",
        Equal,
        Equal,
    );
}

#[test]
fn test_cbrt_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::cbrt_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::cbrt_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "1.0#1-0.50#1i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "1.0#1-0.64931142933940755287209453014495#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "1.2385284029278164307724092528820#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "1.2385292#20-0.64931142933940755#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "1.0000#10", Equal, Equal);
    test("-1", 10, 5, "0.50000#10+0.875#5i", Equal, Greater);
    test("-1+i", 10, 5, "0.79395#10+0.781#5i", Greater, Less);
    test("3", 10, 5, "1.4414#10", Less, Equal);
    test("-3", 10, 5, "0.72070#10+1.25#5i", Less, Greater);
    test("-8", 10, 5, "1.0000#10+1.75#5i", Equal, Greater);
    test("8/27", 10, 5, "0.66699#10", Greater, Equal);
    test("-8/27", 10, 5, "0.33350#10+0.562#5i", Greater, Less);
    test("i", 10, 5, "0.86621#10+0.500#5i", Greater, Equal);
    test("-8i", 10, 5, "1.7324#10-1.00#5i", Greater, Equal);
    test("1/2+i/3", 10, 5, "0.82812#10+0.164#5i", Greater, Less);
    test("-7/5-i/9", 10, 5, "0.58496#10-0.969#5i", Less, Less);
    test("-2+2i", 10, 5, "1.0000#10+1.00#5i", Equal, Equal);
    test("3/4-i", 10, 5, "1.0254#10-0.328#5i", Less, Less);
    test("1/1000003+i/7", 10, 5, "0.45264#10+0.266#5i", Less, Greater);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cbrt_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::cbrt_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cbrt_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::gaussian_rational_pow_gaussian_rational_prec_round_ref(
            &x,
            &GaussianRational::from(Rational::from_unsigneds(1u32, 3)),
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
    // - agrees with the 3rd root
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::root_u_gaussian_rational_prec_round_ref(
        &x, 3, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if o_re == Equal && o_im == Equal && z.real.is_finite() && z.imaginary.is_finite() {
        // - an exact root can be raised to the power of n
        assert_eq!(GaussianRational::try_from(&z).unwrap().pow(3u64), x);
    }
    if z.imaginary != 0u32 && !z.imaginary.is_nan() && !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::cbrt_gaussian_rational_prec_round(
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
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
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
    let (z, o_re, o_im) = ComplexFloat::cbrt_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cbrt_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::cbrt_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cbrt_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(cbrt_gaussian_rational_prec_helper);
}

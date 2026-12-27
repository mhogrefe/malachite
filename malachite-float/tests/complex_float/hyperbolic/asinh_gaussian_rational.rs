// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_asinh_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_asinh_gaussian_rational_prec_round() {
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
            ComplexFloat::asinh_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::asinh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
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
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-2.0#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "1.0#1-2.0#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "2.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.4396318256248742449080470885630#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.4396318256248742449080470885646#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "1.0#1-1.4396318256248742449080470885646#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "2.0#1-1.4396318256248742449080470885630#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-1.4396318256248742449080470885646#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.6651454880341434421874945157992#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.6651454880341434421874945158007#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "1.6651454880341434421874945157992#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "1.6651454880341434421874945158007#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.6651454880341434421874945158007#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.6651440#20-1.4396318256248741#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.6651459#20-1.4396318256248744#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "1.6651440#20-1.4396318256248744#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "1.6651459#20-1.4396318256248741#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.6651459#20-1.4396318256248744#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.32764#10", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "-0.32764#10", Less, Equal);
    test("4/3", 10, 5, Nearest, Floor, "1.0977#10", Less, Equal);
    test("-4/3", 10, 5, Nearest, Floor, "-1.0977#10", Greater, Equal);
    test("i/3", 10, 5, Nearest, Floor, "0.328#5i", Equal, Less);
    test(
        "4i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.79492#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "-4i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.79492#10-1.62#5i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.71289#10+0.656#5i",
        Greater,
        Less,
    );
    test(
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "0.59180#10+1.00#5i",
        Less,
        Less,
    );
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.90137#10+0.234#5i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.88184#10", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-0.88184#10", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0605#10+0.656#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "1.8184#10", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "-1.8184#10", Greater, Equal);
    test("-8", 10, 5, Nearest, Floor, "-2.7773#10", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "0.29199#10", Less, Equal);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "-0.29199#10",
        Greater,
        Equal,
    );
    test("i", 10, 5, Nearest, Floor, "1.56#5i", Equal, Less);
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "2.7695#10-1.62#5i",
        Greater,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50195#10+0.297#5i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-1.1406#10-0.0664#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-1.7344#10+0.750#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.90918#10-0.781#5i",
        Less,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.0096e-6#10+0.141#5i",
        Less,
        Less,
    );
    test("0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_asinh_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::asinh_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::asinh_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "2.0#1-1.0#1i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "2.0#1-1.4396318256248742449080470885646#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "1.6651454880341434421874945158007#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "1.6651459#20-1.4396318256248744#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "0.32764#10", Greater, Equal);
    test("-1/3", 10, 5, "-0.32764#10", Less, Equal);
    test("4/3", 10, 5, "1.0977#10", Less, Equal);
    test("-4/3", 10, 5, "-1.0977#10", Greater, Equal);
    test("i/3", 10, 5, "0.344#5i", Equal, Greater);
    test("4i/3", 10, 5, "0.79492#10+1.56#5i", Less, Less);
    test("-4i/3", 10, 5, "0.79492#10-1.56#5i", Less, Greater);
    test("3/5+4i/5", 10, 5, "0.71289#10+0.688#5i", Greater, Greater);
    test("1/3+i", 10, 5, "0.59180#10+1.00#5i", Less, Less);
    test("1+i/3", 10, 5, "0.90137#10+0.234#5i", Greater, Less);
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "0.88184#10", Greater, Equal);
    test("-1", 10, 5, "-0.88184#10", Less, Equal);
    test("-1+i", 10, 5, "-1.0605#10+0.656#5i", Greater, Less);
    test("3", 10, 5, "1.8184#10", Less, Equal);
    test("-3", 10, 5, "-1.8184#10", Greater, Equal);
    test("-8", 10, 5, "-2.7773#10", Less, Equal);
    test("8/27", 10, 5, "0.29199#10", Less, Equal);
    test("-8/27", 10, 5, "-0.29199#10", Greater, Equal);
    test("i", 10, 5, "1.56#5i", Equal, Less);
    test("-8i", 10, 5, "2.7695#10-1.56#5i", Greater, Greater);
    test("1/2+i/3", 10, 5, "0.50195#10+0.297#5i", Less, Less);
    test("-7/5-i/9", 10, 5, "-1.1406#10-0.0664#5i", Less, Less);
    test("-2+2i", 10, 5, "-1.7344#10+0.750#5i", Less, Less);
    test("3/4-i", 10, 5, "0.90918#10-0.781#5i", Less, Less);
    test("1/1000003+i/7", 10, 5, "1.0096e-6#10+0.141#5i", Less, Less);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn asinh_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asinh_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asinh_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::asinh_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::asinh_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::asinh_gaussian_rational_prec_round(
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
    if x.real() != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::asinh_gaussian_rational_prec_round(-&x, prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - f(x) = -iasin(ix)
    let ix = GaussianRational::from_real_and_imaginary(-x.imaginary(), x.real());
    let (y, o_im_alt, o_re_alt) =
        ComplexFloat::asin_gaussian_rational_prec_round_ref(&ix, prec_im, prec_re, -rm_im, rm_re);
    let z_alt = ComplexFloat {
        real: y.imaginary,
        imaginary: -y.real,
    };
    assert_eq!(z_alt, z);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt.reverse(), o_im);
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.asinh_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn asinh_gaussian_rational_prec_round_properties() {
    gaussian_rational_asinh_part_precs_and_rms_gen()
        .test_properties(asinh_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asinh_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::asinh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::asinh_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::asinh_gaussian_rational_prec_round_ref(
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
fn asinh_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(asinh_gaussian_rational_prec_helper);
}

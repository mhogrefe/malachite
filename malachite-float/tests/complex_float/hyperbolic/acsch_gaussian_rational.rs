// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Reciprocal};
use malachite_base::num::conversion::traits::IsReal;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_acsch_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_acsch_gaussian_rational_prec_round() {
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
            ComplexFloat::acsch_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::acsch_gaussian_rational_prec_round_ref(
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
        "0.031#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Down,
        Up,
        "0.031#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.062#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.031#1+0.37098420902470655436905834151313#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.062#1+0.37098420902470655436905834151274#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.031#1+0.37098420902470655436905834151313#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.062#1+0.37098420902470655436905834151274#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.062#1+0.37098420902470655436905834151313#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.047807811805965614107314934179491#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.047807811805965614107314934179540#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.047807811805965614107314934179491#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.047807811805965614107314934179540#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.047807811805965614107314934179540#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.047807753#20+0.37098420902470658#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.047807813#20+0.37098420902470652#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.047807753#20+0.37098420902470658#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.047807813#20+0.37098420902470652#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.047807813#20+0.37098420902470658#53i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.8184#10", Less, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "-1.8184#10", Greater, Equal);
    test("4/3", 10, 5, Nearest, Floor, "0.69336#10", Greater, Equal);
    test("-4/3", 10, 5, Nearest, Floor, "-0.69336#10", Less, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.7637#10-1.62#5i",
        Greater,
        Less,
    );
    test("4i/3", 10, 5, Nearest, Floor, "-0.875#5i", Equal, Less);
    test("-4i/3", 10, 5, Nearest, Floor, "0.844#5i", Equal, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.71289#10-0.688#5i",
        Greater,
        Less,
    );
    test(
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "0.48486#10-0.938#5i",
        Less,
        Less,
    );
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.82520#10-0.227#5i",
        Less,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.88184#10", Greater, Equal);
    test("-1", 10, 5, Nearest, Floor, "-0.88184#10", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "-0.53027#10-0.453#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "0.32764#10", Greater, Equal);
    test("-3", 10, 5, Nearest, Floor, "-0.32764#10", Less, Equal);
    test("-8", 10, 5, Nearest, Floor, "-0.12463#10", Greater, Equal);
    test("8/27", 10, 5, Nearest, Floor, "1.9316#10", Greater, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "-1.9316#10", Less, Equal);
    test("i", 10, 5, Nearest, Floor, "-1.62#5i", Equal, Less);
    test("-8i", 10, 5, Nearest, Floor, "0.125#5i", Equal, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.2441#10-0.531#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "-0.66113#10+0.0449#5i",
        Greater,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "-0.25488#10-0.250#5i",
        Greater,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "0.54883#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "2.6328#10-1.62#5i",
        Less,
        Less,
    );
    test("0", 20, 20, Exact, Exact, "Infinity", Equal, Equal);
}

#[test]
fn test_acsch_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::acsch_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::acsch_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.062#1+0.25#1i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.062#1+0.37098420902470655436905834151313#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.047807811805965614107314934179540#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.047807813#20+0.37098420902470658#53i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, "1.8184#10", Less, Equal);
    test("-1/3", 10, 5, "-1.8184#10", Greater, Equal);
    test("4/3", 10, 5, "0.69336#10", Greater, Equal);
    test("-4/3", 10, 5, "-0.69336#10", Less, Equal);
    test("i/3", 10, 5, "1.7637#10-1.56#5i", Greater, Greater);
    test("4i/3", 10, 5, "-0.844#5i", Equal, Greater);
    test("-4i/3", 10, 5, "0.844#5i", Equal, Less);
    test("3/5+4i/5", 10, 5, "0.71289#10-0.688#5i", Greater, Less);
    test("1/3+i", 10, 5, "0.48486#10-0.938#5i", Less, Less);
    test("1+i/3", 10, 5, "0.82520#10-0.219#5i", Less, Greater);
    test("0", 10, 5, "Infinity", Equal, Equal);
    test("1", 10, 5, "0.88184#10", Greater, Equal);
    test("-1", 10, 5, "-0.88184#10", Less, Equal);
    test("-1+i", 10, 5, "-0.53027#10-0.453#5i", Greater, Less);
    test("3", 10, 5, "0.32764#10", Greater, Equal);
    test("-3", 10, 5, "-0.32764#10", Less, Equal);
    test("-8", 10, 5, "-0.12463#10", Greater, Equal);
    test("8/27", 10, 5, "1.9316#10", Greater, Equal);
    test("-8/27", 10, 5, "-1.9316#10", Less, Equal);
    test("i", 10, 5, "-1.56#5i", Equal, Greater);
    test("-8i", 10, 5, "0.125#5i", Equal, Less);
    test("1/2+i/3", 10, 5, "1.2441#10-0.500#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "-0.66113#10+0.0469#5i", Greater, Greater);
    test("-2+2i", 10, 5, "-0.25488#10-0.242#5i", Greater, Greater);
    test("3/4-i", 10, 5, "0.54883#10+0.594#5i", Greater, Greater);
    test("1/1000003+i/7", 10, 5, "2.6328#10-1.56#5i", Less, Greater);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn acsch_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::acsch_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acsch_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::acsch_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::acsch_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::acsch_gaussian_rational_prec_round(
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
            ComplexFloat::acsch_gaussian_rational_prec_round(-&x, prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(z_alt, -&z);
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x != 0u32 {
        // - f(x) = iacsc(ix)
        let ix = GaussianRational::from_real_and_imaginary(-x.imaginary(), x.real());
        let (y, o_im_alt, o_re_alt) = ComplexFloat::acsc_gaussian_rational_prec_round_ref(
            &ix, prec_im, prec_re, rm_im, -rm_re,
        );
        let z_alt = ComplexFloat {
            real: -y.imaginary,
            imaginary: y.real,
        };
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt.reverse(), o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.is_real() && x.real() != 0u32 {
        // - agrees with the inverse hyperbolic sine of the reciprocal
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::asinh_gaussian_rational_prec_round(
            (&x).reciprocal(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if let Ok(y) = ComplexFloat::try_from(&x) {
        // - agrees with the function of a `ComplexFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.acsch_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn acsch_gaussian_rational_prec_round_properties() {
    gaussian_rational_acsch_part_precs_and_rms_gen()
        .test_properties(acsch_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acsch_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::acsch_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::acsch_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::acsch_gaussian_rational_prec_round_ref(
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
fn acsch_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(acsch_gaussian_rational_prec_helper);
}

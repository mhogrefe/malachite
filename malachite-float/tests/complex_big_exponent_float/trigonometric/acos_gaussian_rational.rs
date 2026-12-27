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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_acos_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_acos_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::acos_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("1/3-19i/7", 1, 1, Floor, Ceiling, "1.0+2.0i", Less, Greater);
    test("1/3-19i/7", 1, 1, Ceiling, Floor, "2.0+1.0i", Greater, Less);
    test("1/3-19i/7", 1, 1, Down, Up, "1.0+2.0i", Less, Greater);
    test("1/3-19i/7", 1, 1, Up, Down, "2.0+1.0i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0+1.7302032618823639061517006265007i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0+1.730203261882363906151700626499i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "1.0+1.7302032618823639061517006265007i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "2.0+1.730203261882363906151700626499i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+1.7302032618823639061517006265007i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.4559779540816072471565450723355+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.455977954081607247156545072337+1.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "1.4559779540816072471565450723355+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "1.455977954081607247156545072337+1.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.4559779540816072471565450723355+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.4559765+1.7302032618823640i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.455978+1.7302032618823637i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "1.4559765+1.7302032618823640i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "1.455978+1.7302032618823637i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.455978+1.7302032618823640i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.230", Less, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "1.910", Less, Equal);
    test("4/3", 10, 5, Nearest, Floor, "-0.812i", Equal, Less);
    test("-4/3", 10, 5, Nearest, Floor, "3.141-0.812i", Less, Less);
    test("i/3", 10, 5, Nearest, Floor, "1.570-0.328i", Less, Less);
    test("4i/3", 10, 5, Nearest, Floor, "1.570-1.12i", Less, Less);
    test("-4i/3", 10, 5, Nearest, Floor, "1.570+1.06i", Less, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.1074-0.812i",
        Greater,
        Less,
    );
    test("1/3+i", 10, 5, Nearest, Floor, "1.336-0.906i", Less, Less);
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.5605-0.594i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "3.141", Less, Equal);
    test("-1+i", 10, 5, Nearest, Floor, "2.2383-1.06i", Greater, Less);
    test("3", 10, 5, Nearest, Floor, "-1.81i", Equal, Less);
    test("-3", 10, 5, Nearest, Floor, "3.141-1.81i", Less, Less);
    test("-8", 10, 5, Nearest, Floor, "3.141-2.88i", Less, Less);
    test("8/27", 10, 5, Nearest, Floor, "1.270", Less, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "1.871", Less, Equal);
    test("i", 10, 5, Nearest, Floor, "1.570-0.906i", Less, Less);
    test("-8i", 10, 5, Nearest, Floor, "1.570+2.75i", Less, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.0840-0.38i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "3.031+0.88i",
        Greater,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "2.3242-1.8i", Less, Less);
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.0566+0.969i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.570-0.148i",
        Less,
        Less,
    );
    test("1", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_acos_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::acos_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexBigExponentFloat::acos_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "1.0+2.0i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "1.0+1.7302032618823639061517006265007i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "1.4559779540816072471565450723355+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "1.455978+1.7302032618823640i",
        Greater,
        Greater,
    );
    test("1/3", 10, 5, "1.230", Less, Equal);
    test("-1/3", 10, 5, "1.910", Less, Equal);
    test("4/3", 10, 5, "-0.781i", Equal, Greater);
    test("-4/3", 10, 5, "3.141-0.781i", Less, Greater);
    test("i/3", 10, 5, "1.570-0.328i", Less, Less);
    test("4i/3", 10, 5, "1.570-1.12i", Less, Less);
    test("-4i/3", 10, 5, "1.570+1.12i", Less, Greater);
    test("3/5+4i/5", 10, 5, "1.1074-0.812i", Greater, Less);
    test("1/3+i", 10, 5, "1.336-0.906i", Less, Less);
    test("1+i/3", 10, 5, "0.5605-0.594i", Greater, Less);
    test("0", 10, 5, "1.570", Less, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "3.141", Less, Equal);
    test("-1+i", 10, 5, "2.2383-1.06i", Greater, Less);
    test("3", 10, 5, "-1.8i", Equal, Greater);
    test("-3", 10, 5, "3.141-1.8i", Less, Greater);
    test("-8", 10, 5, "3.141-2.75i", Less, Greater);
    test("8/27", 10, 5, "1.270", Less, Equal);
    test("-8/27", 10, 5, "1.871", Less, Equal);
    test("i", 10, 5, "1.570-0.88i", Less, Greater);
    test("-8i", 10, 5, "1.570+2.75i", Less, Less);
    test("1/2+i/3", 10, 5, "1.0840-0.38i", Greater, Less);
    test("-7/5-i/9", 10, 5, "3.031+0.88i", Greater, Less);
    test("-2+2i", 10, 5, "2.3242-1.8i", Less, Less);
    test("3/4-i", 10, 5, "1.0566+0.969i", Greater, Less);
    test("1/1000003+i/7", 10, 5, "1.570-0.141i", Less, Greater);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn acos_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::acos_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acos_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::acos_gaussian_rational_prec_round(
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
    if !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::acos_gaussian_rational_prec_round(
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
    // - the imaginary part is the negative of that of the inverse sine
    let (y, _, o_im_alt) = ComplexBigExponentFloat::asin_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, Nearest, -rm_im,
    );
    if z.imaginary.is_nan() {
        assert!(y.imaginary.is_nan());
    } else {
        assert_eq!(-y.imaginary, z.imaginary);
    }
    assert_eq!(o_im_alt.reverse(), o_im);
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.acos_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn acos_gaussian_rational_prec_round_properties() {
    gaussian_rational_acos_part_precs_and_rms_gen()
        .test_properties(acos_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acos_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::acos_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::acos_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::acos_gaussian_rational_prec_round_ref(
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
fn acos_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(acos_gaussian_rational_prec_helper);
}

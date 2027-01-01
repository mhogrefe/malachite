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
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_asec_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_asec_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::asec_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(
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
        "1.0-0.25i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-0.50i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "1.0-0.50i", Less, Less);
    test("1/3-19i/7", 1, 1, Up, Down, "2.0-0.25i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-0.25i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.3557168208592178464180878921830i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.35571682085921784641808789218343i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "1.0-0.35571682085921784641808789218343i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "2.0-0.3557168208592178464180878921830i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.35571682085921784641808789218343i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.5288901712322552425287125264656-0.25i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.528890171232255242528712526467-0.50i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "1.5288901712322552425287125264656-0.50i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "1.528890171232255242528712526467-0.25i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.528890171232255242528712526467-0.25i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.528889-0.35571682085921780i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.5288906-0.35571682085921785i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "1.528889-0.35571682085921785i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "1.5288906-0.35571682085921780i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.5288906-0.35571682085921785i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.8i", Equal, Less);
    test("-1/3", 10, 5, Nearest, Floor, "3.141+1.8i", Less, Less);
    test("4/3", 10, 5, Nearest, Floor, "0.7227", Less, Equal);
    test("-4/3", 10, 5, Nearest, Floor, "2.4180", Less, Equal);
    test("i/3", 10, 5, Nearest, Floor, "1.570+1.81i", Less, Less);
    test("4i/3", 10, 5, Nearest, Floor, "1.570+0.688i", Less, Less);
    test("-4i/3", 10, 5, Nearest, Floor, "1.570-0.719i", Less, Less);
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.1074+0.781i",
        Greater,
        Less,
    );
    test("1/3+i", 10, 5, Nearest, Floor, "1.348+0.812i", Less, Less);
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.63770+0.484i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "3.141", Less, Equal);
    test("-1+i", 10, 5, Nearest, Floor, "2.023+0.50i", Greater, Less);
    test("3", 10, 5, Nearest, Floor, "1.230", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "1.910", Less, Equal);
    test("-8", 10, 5, Nearest, Floor, "1.695", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "1.88i", Equal, Less);
    test("-8/27", 10, 5, Nearest, Floor, "3.141+1.88i", Less, Less);
    test("i", 10, 5, Nearest, Floor, "1.570+0.88i", Less, Less);
    test("-8i", 10, 5, Nearest, Floor, "1.570-0.12i", Less, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.67871+1.12i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "2.3555-0.0820i",
        Less,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "1.8145+0.25i", Less, Less);
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.1660-0.656i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.570+2.62i",
        Less,
        Less,
    );
    test("1", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_asec_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::asec_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexBigExponentFloat::asec_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "2.0-0.25i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "2.0-0.35571682085921784641808789218343i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "1.528890171232255242528712526467-0.25i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "1.5288906-0.35571682085921785i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "1.8i", Equal, Less);
    test("-1/3", 10, 5, "3.141+1.8i", Less, Less);
    test("4/3", 10, 5, "0.7227", Less, Equal);
    test("-4/3", 10, 5, "2.4180", Less, Equal);
    test("i/3", 10, 5, "1.570+1.81i", Less, Less);
    test("4i/3", 10, 5, "1.570+0.688i", Less, Less);
    test("-4i/3", 10, 5, "1.570-0.688i", Less, Greater);
    test("3/5+4i/5", 10, 5, "1.1074+0.812i", Greater, Greater);
    test("1/3+i", 10, 5, "1.348+0.812i", Less, Less);
    test("1+i/3", 10, 5, "0.63770+0.484i", Greater, Less);
    test("0", 10, 5, "Infinity*i", Equal, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "3.141", Less, Equal);
    test("-1+i", 10, 5, "2.023+0.531i", Greater, Greater);
    test("3", 10, 5, "1.230", Less, Equal);
    test("-3", 10, 5, "1.910", Less, Equal);
    test("-8", 10, 5, "1.695", Less, Equal);
    test("8/27", 10, 5, "1.88i", Equal, Less);
    test("-8/27", 10, 5, "3.141+1.88i", Less, Less);
    test("i", 10, 5, "1.570+0.88i", Less, Less);
    test("-8i", 10, 5, "1.570-0.12i", Less, Less);
    test("1/2+i/3", 10, 5, "0.67871+1.19i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "2.3555-0.078i", Less, Greater);
    test("-2+2i", 10, 5, "1.8145+0.25i", Less, Less);
    test("3/4-i", 10, 5, "1.1660-0.656i", Greater, Less);
    test("1/1000003+i/7", 10, 5, "1.570+2.62i", Less, Less);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asec_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asec_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::asec_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::asec_gaussian_rational_prec_round(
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
    // - the imaginary part is the negative of that of the inverse cosecant
    let (y, _, o_im_alt) = ComplexBigExponentFloat::acsc_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, Nearest, -rm_im,
    );
    assert_eq!(-y.imaginary, z.imaginary);
    assert_eq!(o_im_alt.reverse(), o_im);
    if !x.is_real() && x.real() != 0u32 {
        // - agrees with the inverse cosine of the reciprocal
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::acos_gaussian_rational_prec_round(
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
    if let Ok(y) = ComplexBigExponentFloat::try_from(&x) {
        // - agrees with the function of a `ComplexBigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = y.asec_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn asec_gaussian_rational_prec_round_properties() {
    gaussian_rational_asec_part_precs_and_rms_gen()
        .test_properties(asec_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asec_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::asec_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::asec_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(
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
fn asec_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(asec_gaussian_rational_prec_helper);
}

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
    gaussian_rational_asech_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_asech_gaussian_rational_prec_round() {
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
            ComplexBigExponentFloat::asech_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(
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
        "0.25+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.50+1.0i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "0.25+2.0i", Less, Greater);
    test("1/3-19i/7", 1, 1, Up, Down, "0.50+1.0i", Greater, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.25+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.25+1.528890171232255242528712526467i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.50+1.5288901712322552425287125264656i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "0.25+1.528890171232255242528712526467i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "0.50+1.5288901712322552425287125264656i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.25+1.528890171232255242528712526467i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.3557168208592178464180878921830+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.35571682085921784641808789218343+1.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "0.3557168208592178464180878921830+2.0i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "0.35571682085921784641808789218343+1.0i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.35571682085921784641808789218343+2.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.3557167+1.5288901712322553i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.35571718+1.5288901712322551i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "0.3557167+1.5288901712322553i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "0.35571718+1.5288901712322551i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.3557167+1.5288901712322553i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.7637", Greater, Equal);
    test("-1/3", 10, 5, Nearest, Floor, "1.7637-3.25i", Greater, Less);
    test("4/3", 10, 5, Nearest, Floor, "-0.75i", Equal, Less);
    test("-4/3", 10, 5, Nearest, Floor, "-2.5i", Equal, Less);
    test("i/3", 10, 5, Nearest, Floor, "1.8184-1.62i", Less, Less);
    test("4i/3", 10, 5, Nearest, Floor, "0.6934-1.62i", Greater, Less);
    test(
        "-4i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.6934+1.56i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "0.8047-1.12i",
        Less,
        Less,
    );
    test("1/3+i", 10, 5, Nearest, Floor, "0.82520-1.38i", Less, Less);
    test("1+i/3", 10, 5, Nearest, Floor, "0.48486-0.656i", Less, Less);
    test("0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "-3.25i", Equal, Less);
    test("-1+i", 10, 5, Nearest, Floor, "0.53027-2.12i", Less, Less);
    test("3", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test("-3", 10, 5, Nearest, Floor, "-1.94i", Equal, Less);
    test("-8", 10, 5, Nearest, Floor, "-1.8i", Equal, Less);
    test("8/27", 10, 5, Nearest, Floor, "1.887", Less, Equal);
    test("-8/27", 10, 5, Nearest, Floor, "1.887-3.25i", Less, Less);
    test("i", 10, 5, Nearest, Floor, "0.88184-1.62i", Greater, Less);
    test("-8i", 10, 5, Nearest, Floor, "0.12463+1.56i", Less, Less);
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.1777-0.688i",
        Less,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "0.07959+2.25i",
        Less,
        Less,
    );
    test("-2+2i", 10, 5, Nearest, Floor, "0.2549-1.88i", Less, Less);
    test("3/4-i", 10, 5, Nearest, Floor, "0.64941+1.12i", Less, Less);
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "2.6445-1.62i",
        Greater,
        Less,
    );
    test("1", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("0", 20, 20, Exact, Exact, "Infinity", Equal, Equal);
}

#[test]
fn test_asech_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::asech_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexBigExponentFloat::asech_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "0.25+2.0i", Less, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "0.25+1.528890171232255242528712526467i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "0.35571682085921784641808789218343+2.0i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "0.3557167+1.5288901712322553i",
        Less,
        Greater,
    );
    test("1/3", 10, 5, "1.7637", Greater, Equal);
    test("-1/3", 10, 5, "1.7637-3.12i", Greater, Greater);
    test("4/3", 10, 5, "-0.719i", Equal, Greater);
    test("-4/3", 10, 5, "-2.38i", Equal, Greater);
    test("i/3", 10, 5, "1.8184-1.56i", Less, Greater);
    test("4i/3", 10, 5, "0.6934-1.56i", Greater, Greater);
    test("-4i/3", 10, 5, "0.6934+1.56i", Greater, Less);
    test("3/5+4i/5", 10, 5, "0.8047-1.12i", Less, Less);
    test("1/3+i", 10, 5, "0.82520-1.38i", Less, Less);
    test("1+i/3", 10, 5, "0.48486-0.62i", Less, Greater);
    test("0", 10, 5, "Infinity", Equal, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "-3.12i", Equal, Greater);
    test("-1+i", 10, 5, "0.53027-2.0i", Less, Greater);
    test("3", 10, 5, "-1.2i", Equal, Less);
    test("-3", 10, 5, "-1.94i", Equal, Less);
    test("-8", 10, 5, "-1.69i", Equal, Greater);
    test("8/27", 10, 5, "1.887", Less, Equal);
    test("-8/27", 10, 5, "1.887-3.12i", Less, Greater);
    test("i", 10, 5, "0.88184-1.56i", Greater, Greater);
    test("-8i", 10, 5, "0.12463+1.56i", Less, Less);
    test("1/2+i/3", 10, 5, "1.1777-0.688i", Less, Less);
    test("-7/5-i/9", 10, 5, "0.07959+2.38i", Less, Greater);
    test("-2+2i", 10, 5, "0.2549-1.81i", Less, Greater);
    test("3/4-i", 10, 5, "0.64941+1.19i", Less, Greater);
    test("1/1000003+i/7", 10, 5, "2.6445-1.56i", Greater, Greater);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn asech_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexBigExponentFloat::asech_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::asech_gaussian_rational_prec_round(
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
            ComplexBigExponentFloat::asech_gaussian_rational_prec_round(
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
    // - f(x) is i or -i times the inverse secant of x
    let (z_alt, o_re_alt, o_im_alt) = if x.imaginary() < 0u32 {
        let (y, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(
                &x, prec_im, prec_re, rm_im, -rm_re,
            );
        (
            ComplexBigExponentFloat {
                real: -y.imaginary,
                imaginary: y.real,
            },
            o_im_alt.reverse(),
            o_re_alt,
        )
    } else {
        let (y, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::asec_gaussian_rational_prec_round_ref(
                &x, prec_im, prec_re, -rm_im, rm_re,
            );
        (
            ComplexBigExponentFloat {
                real: y.imaginary,
                imaginary: -y.real,
            },
            o_im_alt,
            o_re_alt.reverse(),
        )
    };
    assert_eq!(z_alt, z);
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_real() && x.real() != 0u32 {
        // - agrees with the inverse hyperbolic cosine of the reciprocal
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::acosh_gaussian_rational_prec_round(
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
        let (z_alt, o_re_alt, o_im_alt) = y.asech_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn asech_gaussian_rational_prec_round_properties() {
    gaussian_rational_asech_part_precs_and_rms_gen()
        .test_properties(asech_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asech_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::asech_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::asech_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::asech_gaussian_rational_prec_round_ref(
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
fn asech_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(asech_gaussian_rational_prec_helper);
}

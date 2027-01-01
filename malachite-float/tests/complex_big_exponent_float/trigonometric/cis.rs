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
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    big_exponent_float_cis_part_precs_and_rms_gen, big_exponent_float_cis_part_precs_gen,
    big_exponent_float_cis_pi_part_precs_and_rms_gen,
    big_exponent_float_cis_with_period_part_precs_and_rms_gen, big_exponent_float_part_precs_gen,
    big_exponent_float_period_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::{self, *};

#[test]
fn test_cis_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = BigExponentFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexBigExponentFloat::cis_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        1,
        1,
        Floor,
        Ceiling,
        "-1.0+0.50i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        1,
        1,
        Ceiling,
        Floor,
        "-0.50+0.25i",
        Greater,
        Less,
    );
    test("2.7182818", 1, 1, Down, Up, "-0.50+0.50i", Greater, Greater);
    test("2.7182818", 1, 1, Up, Down, "-1.0+0.25i", Less, Less);
    test(
        "2.7182818",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0+0.50i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        1,
        100,
        Floor,
        Ceiling,
        "-1.0+0.4107813114215090001633168713153i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        1,
        100,
        Ceiling,
        Floor,
        "-0.50+0.41078131142150900016331687131493i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        1,
        100,
        Down,
        Up,
        "-0.50+0.4107813114215090001633168713153i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        1,
        100,
        Up,
        Down,
        "-1.0+0.41078131142150900016331687131493i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        1,
        100,
        Nearest,
        Nearest,
        "-1.0+0.41078131142150900016331687131493i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        Floor,
        Ceiling,
        "-0.9117339053620991885348616619838+0.50i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        100,
        1,
        Ceiling,
        Floor,
        "-0.91173390536209918853486166198302+0.25i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        Down,
        Up,
        "-0.91173390536209918853486166198302+0.50i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        100,
        1,
        Up,
        Down,
        "-0.9117339053620991885348616619838+0.25i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        Nearest,
        Nearest,
        "-0.91173390536209918853486166198302+0.50i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        Floor,
        Ceiling,
        "-0.91173458+0.41078131142150903i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        Ceiling,
        Floor,
        "-0.9117336+0.41078131142150898i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        20,
        53,
        Down,
        Up,
        "-0.9117336+0.41078131142150903i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        Up,
        Down,
        "-0.91173458+0.41078131142150898i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        20,
        53,
        Nearest,
        Nearest,
        "-0.9117336+0.41078131142150898i",
        Greater,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "0.54004+0.812i", Less, Less);
    test("-1.0", 10, 5, Nearest, Floor, "0.54004-0.844i", Less, Less);
    test(
        "0.5",
        10,
        5,
        Nearest,
        Floor,
        "0.87793+0.469i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "0.87793-0.484i",
        Greater,
        Less,
    );
    test("0.25", 10, 5, Nearest, Floor, "0.969+0.242i", Less, Less);
    test("-0.75", 10, 5, Nearest, Floor, "0.73145-0.688i", Less, Less);
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.4160+0.906i",
        Greater,
        Less,
    );
    test("3.0", 10, 5, Nearest, Floor, "-0.9902+0.141i", Less, Less);
    test("100.0", 10, 5, Nearest, Floor, "0.86230-0.531i", Less, Less);
    test(
        "3.1415927",
        10,
        5,
        Nearest,
        Floor,
        "-1.0-5.77e-8i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        10,
        5,
        Nearest,
        Floor,
        "-7.3458e-8-1.0i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        10,
        5,
        Nearest,
        Floor,
        "1.0+9.74e-21i",
        Greater,
        Less,
    );
    test(
        "-1.0e20",
        10,
        5,
        Nearest,
        Floor,
        "0.89551-0.453i",
        Less,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "1.0", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_cis_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = BigExponentFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cis_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::cis_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("2.7182818", 1, 1, "-1.0+0.50i", Less, Greater);
    test(
        "2.7182818",
        1,
        100,
        "-1.0+0.41078131142150900016331687131493i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        100,
        1,
        "-0.91173390536209918853486166198302+0.50i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        20,
        53,
        "-0.9117336+0.41078131142150898i",
        Greater,
        Less,
    );
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "0.54004+0.844i", Less, Greater);
    test("-1.0", 10, 5, "0.54004-0.844i", Less, Less);
    test("0.5", 10, 5, "0.87793+0.484i", Greater, Greater);
    test("-0.5", 10, 5, "0.87793-0.484i", Greater, Less);
    test("0.25", 10, 5, "0.969+0.25i", Less, Greater);
    test("-0.75", 10, 5, "0.73145-0.688i", Less, Less);
    test("2.0", 10, 5, "-0.4160+0.906i", Greater, Less);
    test("3.0", 10, 5, "-0.9902+0.141i", Less, Less);
    test("100.0", 10, 5, "0.86230-0.50i", Less, Greater);
    test("3.1415927", 10, 5, "-1.0-5.77e-8i", Less, Less);
    test("-1.5707964", 10, 5, "-7.3458e-8-1.0i", Greater, Less);
    test("1.0e-20", 10, 5, "1.0+9.74e-21i", Greater, Less);
    test("-1.0e20", 10, 5, "0.89551-0.44i", Less, Greater);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_1() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_2() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_3() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_3() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_prec_round_fail_4() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_prec_round_ref_fail_4() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_prec_fail_1() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_prec_ref_fail_1() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_prec_fail_2() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_prec_ref_fail_2() {
    let x = BigExponentFloat::from_str("2.7182818").unwrap();
    ComplexBigExponentFloat::cis_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (BigExponentFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cis_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = x.cos_prec_round_ref(prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.real)
    );
    assert_eq!(o, o_re);
    let (y, o) = x.sin_prec_round_ref(prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec_round_ref(
        &BigExponentFloat::ONE,
        &x,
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
    if !x.is_nan() {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cis_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn cis_prec_round_properties() {
    big_exponent_float_cis_part_precs_and_rms_gen().test_properties(cis_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_prec_helper((x, prec_re, prec_im): (BigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cis_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_prec_properties() {
    big_exponent_float_cis_part_precs_gen().test_properties(cis_prec_helper);
}

#[test]
fn test_cis_with_period_prec_round() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = BigExponentFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_with_period_prec_round_ref(
                &x, u, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::cis_with_period_prec_round(
                x.clone(),
                u,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "100.0",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "-0.25+1.0i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "-0.12+0.50i",
        Greater,
        Less,
    );
    test("100.0", 360, 1, 1, Down, Up, "-0.12+1.0i", Greater, Greater);
    test("100.0", 360, 1, 1, Up, Down, "-0.25+0.50i", Less, Less);
    test(
        "100.0",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "-0.12+1.0i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "-0.25+0.9848077530122080593667430245898i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "-0.12+0.98480775301220805936674302458900i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Down,
        Up,
        "-0.12+0.9848077530122080593667430245898i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Up,
        Down,
        "-0.25+0.98480775301220805936674302458900i",
        Less,
        Less,
    );
    test(
        "100.0",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "-0.12+0.9848077530122080593667430245898i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "-0.17364817766693034885171662676942+1.0i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "-0.173648177666930348851716626769+0.50i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Down,
        Up,
        "-0.173648177666930348851716626769+1.0i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Up,
        Down,
        "-0.17364817766693034885171662676942+0.50i",
        Less,
        Less,
    );
    test(
        "100.0",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "-0.173648177666930348851716626769+1.0i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "-0.1736484+0.98480775301220813i",
        Less,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "-0.17364812+0.98480775301220802i",
        Greater,
        Less,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Down,
        Up,
        "-0.17364812+0.98480775301220813i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Up,
        Down,
        "-0.1736484+0.98480775301220802i",
        Less,
        Less,
    );
    test(
        "100.0",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "-0.17364812+0.98480775301220802i",
        Greater,
        Less,
    );
    test("0.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0.0", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0.0", 8, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0.0", 360, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 8, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 360, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("NaN", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 8, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN", 360, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        8,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        360,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        1,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        8,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 3, 10, 5, Nearest, Floor, "-0.50+0.844i", Equal, Less);
    test("1.0", 8, 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test(
        "1.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.0166i",
        Greater,
        Less,
    );
    test("-1.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 3, 10, 5, Nearest, Floor, "-0.50-0.88i", Equal, Less);
    test(
        "-1.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.7070-0.719i",
        Less,
        Less,
    );
    test(
        "-1.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.0176i",
        Greater,
        Less,
    );
    test("0.5", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.5", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("0.5", 3, 10, 5, Nearest, Floor, "0.50+0.844i", Equal, Less);
    test("0.5", 8, 10, 5, Nearest, Floor, "0.9238+0.38i", Less, Less);
    test(
        "0.5",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.00830i",
        Greater,
        Less,
    );
    test("-0.5", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.5", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-0.5", 3, 10, 5, Nearest, Floor, "0.50-0.88i", Equal, Less);
    test(
        "-0.5",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.9238-0.391i",
        Less,
        Less,
    );
    test(
        "-0.5",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.00879i",
        Greater,
        Less,
    );
    test("0.25", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.25", 1, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test(
        "0.25",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test("0.25", 8, 10, 5, Nearest, Floor, "0.9805+0.19i", Less, Less);
    test(
        "0.25",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.00415i",
        Greater,
        Less,
    );
    test("-0.75", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.75", 1, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-0.75", 3, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test(
        "-0.75",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.83105-0.562i",
        Less,
        Less,
    );
    test(
        "-0.75",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.0132i",
        Greater,
        Less,
    );
    test("2.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("2.0", 3, 10, 5, Nearest, Floor, "-0.50-0.88i", Equal, Less);
    test("2.0", 8, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test(
        "2.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99902+0.0332i",
        Less,
        Less,
    );
    test("3.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("3.0", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3.0",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.7070+0.688i",
        Greater,
        Less,
    );
    test(
        "3.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.99902+0.0508i",
        Greater,
        Less,
    );
    test("100.0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("100.0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "100.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.844i",
        Equal,
        Less,
    );
    test("100.0", 8, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test(
        "100.0",
        360,
        10,
        5,
        Nearest,
        Floor,
        "-0.17358+0.969i",
        Greater,
        Less,
    );
    test(
        "3.1415927",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.1415927",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62988+0.75i",
        Greater,
        Less,
    );
    test(
        "3.1415927",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.95605+0.281i",
        Less,
        Less,
    );
    test(
        "3.1415927",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.781+0.594i",
        Less,
        Less,
    );
    test(
        "3.1415927",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.9980+0.055i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.5707964",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.9023+0.422i",
        Greater,
        Less,
    );
    test(
        "-1.5707964",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.98926+0.141i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.33057-0.969i",
        Less,
        Less,
    );
    test(
        "-1.5707964",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.0283i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-20",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0+6.10e-20i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0+2.0e-20i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        8,
        10,
        5,
        Nearest,
        Floor,
        "1.0+7.62e-21i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.72e-22i",
        Greater,
        Less,
    );
    test(
        "-1.0e20",
        0,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1.0e20", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0e20", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0e20", 8, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "-1.0e20",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.66895+0.719i",
        Less,
        Less,
    );
    test("90.0", 360, 1, 1, Exact, Exact, "1.0i", Equal, Equal);
    test("-180.0", 360, 1, 1, Exact, Exact, "-1.0", Equal, Equal);
    test(
        "Infinity",
        360,
        1,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_cis_with_period_prec() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = BigExponentFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im),
            ComplexBigExponentFloat::cis_with_period_prec(x.clone(), u, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("100.0", 360, 1, 1, "-0.12+1.0i", Greater, Greater);
    test(
        "100.0",
        360,
        1,
        100,
        "-0.12+0.9848077530122080593667430245898i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        100,
        1,
        "-0.173648177666930348851716626769+1.0i",
        Greater,
        Greater,
    );
    test(
        "100.0",
        360,
        20,
        53,
        "-0.17364812+0.98480775301220802i",
        Greater,
        Less,
    );
    test("0.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 1, 10, 5, "1.0", Equal, Equal);
    test("0.0", 3, 10, 5, "1.0", Equal, Equal);
    test("0.0", 8, 10, 5, "1.0", Equal, Equal);
    test("0.0", 360, 10, 5, "1.0", Equal, Equal);
    test("-0.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 1, 10, 5, "1.0", Equal, Equal);
    test("-0.0", 3, 10, 5, "1.0", Equal, Equal);
    test("-0.0", 8, 10, 5, "1.0", Equal, Equal);
    test("-0.0", 360, 10, 5, "1.0", Equal, Equal);
    test("NaN", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 8, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 8, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 1, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 8, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 1, 10, 5, "1.0", Equal, Equal);
    test("1.0", 3, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("1.0", 8, 10, 5, "0.7070+0.719i", Less, Greater);
    test("1.0", 360, 10, 5, "1.0+0.0176i", Greater, Greater);
    test("-1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 1, 10, 5, "1.0", Equal, Equal);
    test("-1.0", 3, 10, 5, "-0.50-0.88i", Equal, Less);
    test("-1.0", 8, 10, 5, "0.7070-0.719i", Less, Less);
    test("-1.0", 360, 10, 5, "1.0-0.0176i", Greater, Less);
    test("0.5", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.5", 1, 10, 5, "-1.0", Equal, Equal);
    test("0.5", 3, 10, 5, "0.50+0.88i", Equal, Greater);
    test("0.5", 8, 10, 5, "0.9238+0.38i", Less, Less);
    test("0.5", 360, 10, 5, "1.0+0.00879i", Greater, Greater);
    test("-0.5", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5", 1, 10, 5, "-1.0", Equal, Equal);
    test("-0.5", 3, 10, 5, "0.50-0.88i", Equal, Less);
    test("-0.5", 8, 10, 5, "0.9238-0.38i", Less, Greater);
    test("-0.5", 360, 10, 5, "1.0-0.00879i", Greater, Less);
    test("0.25", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.25", 1, 10, 5, "1.0i", Equal, Equal);
    test("0.25", 3, 10, 5, "0.86621+0.50i", Greater, Equal);
    test("0.25", 8, 10, 5, "0.9805+0.195i", Less, Greater);
    test("0.25", 360, 10, 5, "1.0+0.00439i", Greater, Greater);
    test("-0.75", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.75", 1, 10, 5, "1.0i", Equal, Equal);
    test("-0.75", 3, 10, 5, "-1.0i", Equal, Equal);
    test("-0.75", 8, 10, 5, "0.83105-0.562i", Less, Less);
    test("-0.75", 360, 10, 5, "1.0-0.0132i", Greater, Less);
    test("2.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0", 1, 10, 5, "1.0", Equal, Equal);
    test("2.0", 3, 10, 5, "-0.50-0.88i", Equal, Less);
    test("2.0", 8, 10, 5, "1.0i", Equal, Equal);
    test("2.0", 360, 10, 5, "0.99902+0.0352i", Less, Greater);
    test("3.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, 10, 5, "1.0", Equal, Equal);
    test("3.0", 3, 10, 5, "1.0", Equal, Equal);
    test("3.0", 8, 10, 5, "-0.7070+0.719i", Greater, Greater);
    test("3.0", 360, 10, 5, "0.99902+0.0527i", Greater, Greater);
    test("100.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("100.0", 1, 10, 5, "1.0", Equal, Equal);
    test("100.0", 3, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("100.0", 8, 10, 5, "-1.0", Equal, Equal);
    test("100.0", 360, 10, 5, "-0.17358+1.0i", Greater, Greater);
    test("3.1415927", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.1415927", 1, 10, 5, "0.62988+0.781i", Greater, Greater);
    test("3.1415927", 3, 10, 5, "0.95605+0.297i", Less, Greater);
    test("3.1415927", 8, 10, 5, "-0.781+0.62i", Less, Greater);
    test("3.1415927", 360, 10, 5, "0.9980+0.055i", Less, Less);
    test("-1.5707964", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.5707964", 1, 10, 5, "-0.9023+0.44i", Greater, Greater);
    test("-1.5707964", 3, 10, 5, "-0.98926+0.148i", Less, Greater);
    test("-1.5707964", 8, 10, 5, "0.33057-0.938i", Less, Greater);
    test("-1.5707964", 360, 10, 5, "1.0-0.027i", Greater, Greater);
    test("1.0e-20", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0e-20", 1, 10, 5, "1.0+6.10e-20i", Greater, Less);
    test("1.0e-20", 3, 10, 5, "1.0+2.12e-20i", Greater, Greater);
    test("1.0e-20", 8, 10, 5, "1.0+7.62e-21i", Greater, Less);
    test("1.0e-20", 360, 10, 5, "1.0+1.72e-22i", Greater, Less);
    test("-1.0e20", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0e20", 1, 10, 5, "1.0", Equal, Equal);
    test("-1.0e20", 3, 10, 5, "1.0", Equal, Equal);
    test("-1.0e20", 8, 10, 5, "1.0", Equal, Equal);
    test("-1.0e20", 360, 10, 5, "0.66895+0.75i", Less, Greater);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round(x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_1() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round_ref(&x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round(x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_2() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round_ref(&x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_3() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round(x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_3() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round_ref(&x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_fail_4() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round(x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_prec_round_ref_fail_4() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_round_ref(&x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_prec_fail_1() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec(x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_prec_ref_fail_1() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_ref(&x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_prec_fail_2() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec(x, 360, 10, 0);
}

#[test]
#[should_panic]
fn cis_with_period_prec_ref_fail_2() {
    let x = BigExponentFloat::from_str("100.0").unwrap();
    ComplexBigExponentFloat::cis_with_period_prec_ref(&x, 360, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_prec_round_helper(
    (x, u, prec_re, prec_im, rm_re, rm_im): (
        BigExponentFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_prec_round_ref(
        &x, u, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_with_period_prec_round(
        x.clone(),
        u,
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
    // - the parts are the cosine and the sine
    let (y, o) = x.cos_with_period_prec_round_ref(u, prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.real)
    );
    assert_eq!(o, o_re);
    let (y, o) = x.sin_with_period_prec_round_ref(u, prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_prec_round_ref(
            &BigExponentFloat::ONE,
            &x,
            u,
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
    if !x.is_nan() {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_with_period_prec_round(
            -&x, u, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn cis_with_period_prec_round_properties() {
    big_exponent_float_cis_with_period_part_precs_and_rms_gen()
        .test_properties(cis_with_period_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_prec_helper((x, u, prec_re, prec_im): (BigExponentFloat, u64, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cis_with_period_prec_ref(&x, u, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_with_period_prec(x.clone(), u, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_with_period_prec_round_ref(
        &x, u, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_with_period_prec_properties() {
    big_exponent_float_period_part_precs_gen().test_properties(cis_with_period_prec_helper);
}

#[test]
fn test_cis_pi_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = BigExponentFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
            ComplexBigExponentFloat::cis_pi_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.7", 1, 1, Floor, Ceiling, "-1.0+1.0i", Less, Greater);
    test("0.7", 1, 1, Ceiling, Floor, "-0.50+0.50i", Greater, Less);
    test("0.7", 1, 1, Down, Up, "-0.50+1.0i", Greater, Greater);
    test("0.7", 1, 1, Up, Down, "-1.0+0.50i", Less, Less);
    test(
        "0.7",
        1,
        1,
        Nearest,
        Nearest,
        "-0.50+1.0i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        1,
        100,
        Floor,
        Ceiling,
        "-1.0+0.8314696123025452370787883776182i",
        Less,
        Greater,
    );
    test(
        "0.7",
        1,
        100,
        Ceiling,
        Floor,
        "-0.50+0.83146961230254523707878837761737i",
        Greater,
        Less,
    );
    test(
        "0.7",
        1,
        100,
        Down,
        Up,
        "-0.50+0.8314696123025452370787883776182i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        1,
        100,
        Up,
        Down,
        "-1.0+0.83146961230254523707878837761737i",
        Less,
        Less,
    );
    test(
        "0.7",
        1,
        100,
        Nearest,
        Nearest,
        "-0.50+0.8314696123025452370787883776182i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        Floor,
        Ceiling,
        "-0.5555702330196022247428308139485+1.0i",
        Less,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        Ceiling,
        Floor,
        "-0.55557023301960222474283081394775+0.50i",
        Greater,
        Less,
    );
    test(
        "0.7",
        100,
        1,
        Down,
        Up,
        "-0.55557023301960222474283081394775+1.0i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        Up,
        Down,
        "-0.5555702330196022247428308139485+0.50i",
        Less,
        Less,
    );
    test(
        "0.7",
        100,
        1,
        Nearest,
        Nearest,
        "-0.5555702330196022247428308139485+1.0i",
        Less,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        Floor,
        Ceiling,
        "-0.5555706+0.83146961230254535i",
        Less,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        Ceiling,
        Floor,
        "-0.55556965+0.83146961230254524i",
        Greater,
        Less,
    );
    test(
        "0.7",
        20,
        53,
        Down,
        Up,
        "-0.55556965+0.83146961230254535i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        20,
        53,
        Up,
        Down,
        "-0.5555706+0.83146961230254524i",
        Less,
        Less,
    );
    test(
        "0.7",
        20,
        53,
        Nearest,
        Nearest,
        "-0.5555706+0.83146961230254524i",
        Less,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-0.5", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("0.25", 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test(
        "-0.75",
        10,
        5,
        Nearest,
        Floor,
        "-0.7070-0.719i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("3.0", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("100.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3.1415927",
        10,
        5,
        Nearest,
        Floor,
        "-0.9023-0.44i",
        Greater,
        Less,
    );
    test(
        "-1.5707964",
        10,
        5,
        Nearest,
        Floor,
        "0.2207+0.969i",
        Greater,
        Less,
    );
    test(
        "1.0e-20",
        10,
        5,
        Nearest,
        Floor,
        "1.0+3.05e-20i",
        Greater,
        Less,
    );
    test("-1.0e20", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0.5", 1, 1, Exact, Exact, "1.0i", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-1.0", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_cis_pi_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = BigExponentFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cis_pi_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::cis_pi_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.7", 1, 1, "-0.50+1.0i", Greater, Greater);
    test(
        "0.7",
        1,
        100,
        "-0.50+0.8314696123025452370787883776182i",
        Greater,
        Greater,
    );
    test(
        "0.7",
        100,
        1,
        "-0.5555702330196022247428308139485+1.0i",
        Less,
        Greater,
    );
    test("0.7", 20, 53, "-0.5555706+0.83146961230254524i", Less, Less);
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "-1.0", Equal, Equal);
    test("-1.0", 10, 5, "-1.0", Equal, Equal);
    test("0.5", 10, 5, "1.0i", Equal, Equal);
    test("-0.5", 10, 5, "-1.0i", Equal, Equal);
    test("0.25", 10, 5, "0.7070+0.719i", Less, Greater);
    test("-0.75", 10, 5, "-0.7070-0.719i", Greater, Less);
    test("2.0", 10, 5, "1.0", Equal, Equal);
    test("3.0", 10, 5, "-1.0", Equal, Equal);
    test("100.0", 10, 5, "1.0", Equal, Equal);
    test("3.1415927", 10, 5, "-0.9023-0.44i", Greater, Less);
    test("-1.5707964", 10, 5, "0.2207+0.969i", Greater, Less);
    test("1.0e-20", 10, 5, "1.0+3.05e-20i", Greater, Less);
    test("-1.0e20", 10, 5, "1.0", Equal, Equal);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_3() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_3() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_fail_4() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_prec_round_ref_fail_4() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_prec_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_prec_fail_2() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_pi_prec_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.7").unwrap();
    ComplexBigExponentFloat::cis_pi_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (BigExponentFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_pi_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = x.cos_pi_prec_round_ref(prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.real)
    );
    assert_eq!(o, o_re);
    let (y, o) = x.sin_pi_prec_round_ref(prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_prec_round_ref(
        &BigExponentFloat::ONE,
        &x,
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
    if !x.is_nan() {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cis_pi_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function for angles with a period of 2
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_with_period_prec_round_ref(
        &x, 2, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_pi_prec_round_properties() {
    big_exponent_float_cis_pi_part_precs_and_rms_gen().test_properties(cis_pi_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_prec_helper((x, prec_re, prec_im): (BigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cis_pi_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_pi_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cis_pi_prec_properties() {
    big_exponent_float_part_precs_gen().test_properties(cis_pi_prec_helper);
}

// Tiny angles, angles close to a multiple of a quarter of a turn, and large ones.
#[test]
fn cis_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = ComplexBigExponentFloat::cis_prec_round_ref(&x, 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "ComplexBigExponentFloat::cis_prec_round_ref(&{:#x}, 5, 10, {rm_re}, {rm_im}) = (\
            {z:#x}, {o_re:?}, {o_im:?})",
            x
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        Up,
        Down,
        "1.0+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0+3.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test("1.0E-10", Floor, Ceiling, "0.f8+1.0E-10i", Less, Greater);
    test("1.0E-10", Ceiling, Floor, "1.0+f.fcE-11i", Greater, Less);
    test("1.0E-10", Down, Up, "0.f8+1.0E-10i", Less, Greater);
    test("1.0E-10", Up, Down, "1.0+f.fcE-11i", Greater, Less);
    test(
        "1.0E-10",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Floor,
        Ceiling,
        "1.bE-26+1.0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Ceiling,
        Floor,
        "1.cE-26+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Down,
        Up,
        "1.bE-26+1.0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Up,
        Down,
        "1.cE-26+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Nearest,
        Nearest,
        "1.cE-26+1.0i",
        Greater,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Floor,
        Ceiling,
        "-1.0-3.7E-26i",
        Less,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Ceiling,
        Floor,
        "-0.f8-3.71E-26i",
        Greater,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Down,
        Up,
        "-0.f8-3.71E-26i",
        Greater,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Up,
        Down,
        "-1.0-3.7E-26i",
        Less,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Nearest,
        Nearest,
        "-1.0-3.7E-26i",
        Less,
        Greater,
    );
    test("1.0E+20", Floor, Ceiling, "0.8-0.db8i", Less, Greater);
    test("1.0E+20", Ceiling, Floor, "0.88-0.dbci", Greater, Less);
    test("1.0E+20", Down, Up, "0.8-0.dbci", Less, Less);
    test("1.0E+20", Up, Down, "0.88-0.db8i", Greater, Greater);
    test("1.0E+20", Nearest, Nearest, "0.8-0.dbci", Less, Less);
    test("-7.0E+30", Floor, Ceiling, "0.e8-0.6a8i", Less, Greater);
    test("-7.0E+30", Ceiling, Floor, "0.f-0.6aai", Greater, Less);
    test("-7.0E+30", Down, Up, "0.e8-0.6aai", Less, Less);
    test("-7.0E+30", Up, Down, "0.f-0.6a8i", Greater, Greater);
    test("-7.0E+30", Nearest, Nearest, "0.e8-0.6aai", Less, Less);
}

// Tiny angles, angles close to a multiple of a quarter of a turn, and large ones.
#[test]
fn cis_pi_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::cis_pi_prec_round_ref(&x, 5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "ComplexBigExponentFloat::cis_pi_prec_round_ref(&{:#x}, 5, 10, {rm_re}, {rm_im}) = (\
            {z:#x}, {o_re:?}, {o_im:?})",
            x
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8+3.25E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0+3.24E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8+3.25E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0+3.24E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0+3.24E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8-3.24E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0-3.25E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8-3.25E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0-3.24E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0-3.24E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8+9.7E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0+9.6cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8+9.7E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        Up,
        Down,
        "1.0+9.6cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0+9.6cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test("1.0E-10", Floor, Ceiling, "0.f8+3.25E-10i", Less, Greater);
    test("1.0E-10", Ceiling, Floor, "1.0+3.24E-10i", Greater, Less);
    test("1.0E-10", Down, Up, "0.f8+3.25E-10i", Less, Greater);
    test("1.0E-10", Up, Down, "1.0+3.24E-10i", Greater, Less);
    test("1.0E-10", Nearest, Nearest, "1.0+3.24E-10i", Greater, Less);
    test(
        "1.921fb54442d18469898cc517",
        Floor,
        Ceiling,
        "0.38-0.f98i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Ceiling,
        Floor,
        "0.3a-0.f9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Down,
        Up,
        "0.38-0.f9ci",
        Less,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517",
        Up,
        Down,
        "0.3a-0.f98i",
        Greater,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517",
        Nearest,
        Nearest,
        "0.38-0.f9ci",
        Less,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Floor,
        Ceiling,
        "-0.e8+0.6e4i",
        Less,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Ceiling,
        Floor,
        "-0.e+0.6e2i",
        Greater,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Down,
        Up,
        "-0.e+0.6e4i",
        Greater,
        Greater,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Up,
        Down,
        "-0.e8+0.6e2i",
        Less,
        Less,
    );
    test(
        "-3.243f6a8885a308d313198a2e",
        Nearest,
        Nearest,
        "-0.e8+0.6e2i",
        Less,
        Less,
    );
    test("1.0E+20", Floor, Ceiling, "1.0", Equal, Equal);
    test("1.0E+20", Ceiling, Floor, "1.0", Equal, Equal);
    test("1.0E+20", Down, Up, "1.0", Equal, Equal);
    test("1.0E+20", Up, Down, "1.0", Equal, Equal);
    test("1.0E+20", Nearest, Nearest, "1.0", Equal, Equal);
    test("-7.0E+30", Floor, Ceiling, "1.0", Equal, Equal);
    test("-7.0E+30", Ceiling, Floor, "1.0", Equal, Equal);
    test("-7.0E+30", Down, Up, "1.0", Equal, Equal);
    test("-7.0E+30", Up, Down, "1.0", Equal, Equal);
    test("-7.0E+30", Nearest, Nearest, "1.0", Equal, Equal);
    test("1.0E+100000000", Floor, Ceiling, "1.0", Equal, Equal);
    test("1.0E+100000000", Ceiling, Floor, "1.0", Equal, Equal);
    test("1.0E+100000000", Down, Up, "1.0", Equal, Equal);
    test("1.0E+100000000", Up, Down, "1.0", Equal, Equal);
    test("1.0E+100000000", Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "0.80000000000000000001",
        Floor,
        Ceiling,
        "-3.4E-20+1.0i",
        Less,
        Greater,
    );
    test(
        "0.80000000000000000001",
        Ceiling,
        Floor,
        "-3.2E-20+0.ffci",
        Greater,
        Less,
    );
    test(
        "0.80000000000000000001",
        Down,
        Up,
        "-3.2E-20+1.0i",
        Greater,
        Greater,
    );
    test(
        "0.80000000000000000001",
        Up,
        Down,
        "-3.4E-20+0.ffci",
        Less,
        Less,
    );
    test(
        "0.80000000000000000001",
        Nearest,
        Nearest,
        "-3.2E-20+1.0i",
        Greater,
        Greater,
    );
}

// Copyright © 2026 Mikhail Hogrefe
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
    gaussian_rational_asec_part_precs_and_rms_gen, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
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
            ComplexFloat::asec_gaussian_rational_prec_round(
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im),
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
        "1.0#1-0.25#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-0.50#1i",
        Greater,
        Less,
    );
    test("1/3-19i/7", 1, 1, Down, Up, "1.0#1-0.50#1i", Less, Less);
    test(
        "1/3-19i/7",
        1,
        1,
        Up,
        Down,
        "2.0#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-0.35571682085921784641808789218303#100i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-0.35571682085921784641808789218343#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Down,
        Up,
        "1.0#1-0.35571682085921784641808789218343#100i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Up,
        Down,
        "2.0#1-0.35571682085921784641808789218303#100i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-0.35571682085921784641808789218343#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Floor,
        Ceiling,
        "1.5288901712322552425287125264656#100-0.25#1i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Ceiling,
        Floor,
        "1.5288901712322552425287125264672#100-0.50#1i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Down,
        Up,
        "1.5288901712322552425287125264656#100-0.50#1i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Up,
        Down,
        "1.5288901712322552425287125264672#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        Nearest,
        Nearest,
        "1.5288901712322552425287125264672#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Floor,
        Ceiling,
        "1.5288887#20-0.35571682085921780#53i",
        Less,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Ceiling,
        Floor,
        "1.5288906#20-0.35571682085921785#53i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Down,
        Up,
        "1.5288887#20-0.35571682085921785#53i",
        Less,
        Less,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Up,
        Down,
        "1.5288906#20-0.35571682085921780#53i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        Nearest,
        Nearest,
        "1.5288906#20-0.35571682085921785#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "1.75#5i", Equal, Less);
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10+1.75#5i",
        Less,
        Less,
    );
    test("4/3", 10, 5, Nearest, Floor, "0.72266#10", Less, Equal);
    test("-4/3", 10, 5, Nearest, Floor, "2.4180#10", Less, Equal);
    test(
        "i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+1.81#5i",
        Less,
        Less,
    );
    test(
        "4i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-4i/3",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Floor,
        "1.1074#10+0.781#5i",
        Greater,
        Less,
    );
    test(
        "1/3+i",
        10,
        5,
        Nearest,
        Floor,
        "1.3477#10+0.812#5i",
        Less,
        Less,
    );
    test(
        "1+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.63770#10+0.484#5i",
        Greater,
        Less,
    );
    test("0", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "3.1406#10", Less, Equal);
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Floor,
        "2.0234#10+0.500#5i",
        Greater,
        Less,
    );
    test("3", 10, 5, Nearest, Floor, "1.2305#10", Less, Equal);
    test("-3", 10, 5, Nearest, Floor, "1.9102#10", Less, Equal);
    test("-8", 10, 5, Nearest, Floor, "1.6953#10", Less, Equal);
    test("8/27", 10, 5, Nearest, Floor, "1.88#5i", Equal, Less);
    test(
        "-8/27",
        10,
        5,
        Nearest,
        Floor,
        "3.1406#10+1.88#5i",
        Less,
        Less,
    );
    test("i", 10, 5, Nearest, Floor, "1.5703#10+0.875#5i", Less, Less);
    test(
        "-8i",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10-0.125#5i",
        Less,
        Less,
    );
    test(
        "1/2+i/3",
        10,
        5,
        Nearest,
        Floor,
        "0.67871#10+1.12#5i",
        Greater,
        Less,
    );
    test(
        "-7/5-i/9",
        10,
        5,
        Nearest,
        Floor,
        "2.3555#10-0.0820#5i",
        Less,
        Less,
    );
    test(
        "-2+2i",
        10,
        5,
        Nearest,
        Floor,
        "1.8145#10+0.250#5i",
        Less,
        Less,
    );
    test(
        "3/4-i",
        10,
        5,
        Nearest,
        Floor,
        "1.1660#10-0.656#5i",
        Greater,
        Less,
    );
    test(
        "1/1000003+i/7",
        10,
        5,
        Nearest,
        Floor,
        "1.5703#10+2.62#5i",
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
                ComplexFloat::asec_gaussian_rational_prec(x.clone(), prec_re, prec_im),
                ComplexFloat::asec_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("1/3-19i/7", 1, 1, "2.0#1-0.25#1i", Greater, Greater);
    test(
        "1/3-19i/7",
        1,
        100,
        "2.0#1-0.35571682085921784641808789218343#100i",
        Greater,
        Less,
    );
    test(
        "1/3-19i/7",
        100,
        1,
        "1.5288901712322552425287125264672#100-0.25#1i",
        Greater,
        Greater,
    );
    test(
        "1/3-19i/7",
        20,
        53,
        "1.5288906#20-0.35571682085921785#53i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, "1.75#5i", Equal, Less);
    test("-1/3", 10, 5, "3.1406#10+1.75#5i", Less, Less);
    test("4/3", 10, 5, "0.72266#10", Less, Equal);
    test("-4/3", 10, 5, "2.4180#10", Less, Equal);
    test("i/3", 10, 5, "1.5703#10+1.81#5i", Less, Less);
    test("4i/3", 10, 5, "1.5703#10+0.688#5i", Less, Less);
    test("-4i/3", 10, 5, "1.5703#10-0.688#5i", Less, Greater);
    test("3/5+4i/5", 10, 5, "1.1074#10+0.812#5i", Greater, Greater);
    test("1/3+i", 10, 5, "1.3477#10+0.812#5i", Less, Less);
    test("1+i/3", 10, 5, "0.63770#10+0.484#5i", Greater, Less);
    test("0", 10, 5, "Infinity*i", Equal, Equal);
    test("1", 10, 5, "0.0", Equal, Equal);
    test("-1", 10, 5, "3.1406#10", Less, Equal);
    test("-1+i", 10, 5, "2.0234#10+0.531#5i", Greater, Greater);
    test("3", 10, 5, "1.2305#10", Less, Equal);
    test("-3", 10, 5, "1.9102#10", Less, Equal);
    test("-8", 10, 5, "1.6953#10", Less, Equal);
    test("8/27", 10, 5, "1.88#5i", Equal, Less);
    test("-8/27", 10, 5, "3.1406#10+1.88#5i", Less, Less);
    test("i", 10, 5, "1.5703#10+0.875#5i", Less, Less);
    test("-8i", 10, 5, "1.5703#10-0.125#5i", Less, Less);
    test("1/2+i/3", 10, 5, "0.67871#10+1.19#5i", Greater, Greater);
    test("-7/5-i/9", 10, 5, "2.3555#10-0.0781#5i", Less, Greater);
    test("-2+2i", 10, 5, "1.8145#10+0.250#5i", Less, Less);
    test("3/4-i", 10, 5, "1.1660#10-0.656#5i", Greater, Less);
    test("1/1000003+i/7", 10, 5, "1.5703#10+2.62#5i", Less, Less);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_3() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_round_ref_fail_4() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_ref_fail_1() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn asec_gaussian_rational_prec_ref_fail_2() {
    let x = GaussianRational::from_str("1/3-19i/7").unwrap();
    ComplexFloat::asec_gaussian_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asec_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::asec_gaussian_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.is_real() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::asec_gaussian_rational_prec_round(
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
    let (y, _, o_im_alt) =
        ComplexFloat::acsc_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, -rm_im);
    assert_eq!(-y.imaginary, z.imaginary);
    assert_eq!(o_im_alt.reverse(), o_im);
    if !x.is_real() && x.real() != 0u32 {
        // - agrees with the inverse cosine of the reciprocal
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::acos_gaussian_rational_prec_round(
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
    let (z, o_re, o_im) = ComplexFloat::asec_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::asec_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::asec_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asec_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(asec_gaussian_rational_prec_helper);
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    rational_cis_part_precs_and_rms_gen, rational_cis_pi_part_precs_and_rms_gen,
    rational_cis_with_period_part_precs_and_rms_gen, rational_part_precs_gen,
    rational_period_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cis_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::cis_rational_prec_round(
                x.clone(),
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
    test("3/5", 1, 1, Floor, Ceiling, "0.50+1.0i", Less, Greater);
    test("3/5", 1, 1, Ceiling, Floor, "1.0+0.50i", Greater, Less);
    test("3/5", 1, 1, Down, Up, "0.50+1.0i", Less, Greater);
    test("3/5", 1, 1, Up, Down, "1.0+0.50i", Greater, Less);
    test("3/5", 1, 1, Nearest, Nearest, "1.0+0.50i", Greater, Less);
    test(
        "3/5",
        1,
        100,
        Floor,
        Ceiling,
        "0.50+0.5646424733950353572009454456594i",
        Less,
        Greater,
    );
    test(
        "3/5",
        1,
        100,
        Ceiling,
        Floor,
        "1.0+0.56464247339503535720094544565865i",
        Greater,
        Less,
    );
    test(
        "3/5",
        1,
        100,
        Down,
        Up,
        "0.50+0.5646424733950353572009454456594i",
        Less,
        Greater,
    );
    test(
        "3/5",
        1,
        100,
        Up,
        Down,
        "1.0+0.56464247339503535720094544565865i",
        Greater,
        Less,
    );
    test(
        "3/5",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+0.56464247339503535720094544565865i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        Floor,
        Ceiling,
        "0.8253356149096782972409524989547+1.0i",
        Less,
        Greater,
    );
    test(
        "3/5",
        100,
        1,
        Ceiling,
        Floor,
        "0.82533561490967829724095249895546+0.50i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        Down,
        Up,
        "0.8253356149096782972409524989547+1.0i",
        Less,
        Greater,
    );
    test(
        "3/5",
        100,
        1,
        Up,
        Down,
        "0.82533561490967829724095249895546+0.50i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        Nearest,
        Nearest,
        "0.82533561490967829724095249895546+0.50i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        Floor,
        Ceiling,
        "0.82533550+0.56464247339503537i",
        Less,
        Greater,
    );
    test(
        "3/5",
        20,
        53,
        Ceiling,
        Floor,
        "0.8253365+0.56464247339503526i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        Down,
        Up,
        "0.82533550+0.56464247339503537i",
        Less,
        Greater,
    );
    test(
        "3/5",
        20,
        53,
        Up,
        Down,
        "0.8253365+0.56464247339503526i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        Nearest,
        Nearest,
        "0.82533550+0.56464247339503537i",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "0.54004+0.812i", Less, Less);
    test("-1", 10, 5, Nearest, Floor, "0.54004-0.844i", Less, Less);
    test(
        "1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.87793+0.469i",
        Greater,
        Less,
    );
    test(
        "-1/2",
        10,
        5,
        Nearest,
        Floor,
        "0.87793-0.484i",
        Greater,
        Less,
    );
    test("1/3", 10, 5, Nearest, Floor, "0.9453+0.31i", Greater, Less);
    test(
        "-2/3",
        10,
        5,
        Nearest,
        Floor,
        "0.78613-0.62i",
        Greater,
        Less,
    );
    test("3/4", 10, 5, Nearest, Floor, "0.73145+0.656i", Less, Less);
    test("22/7", 10, 5, Nearest, Floor, "-1.0-0.00128i", Less, Less);
    test(
        "-355/113",
        10,
        5,
        Nearest,
        Floor,
        "-1.0+2.53e-7i",
        Less,
        Less,
    );
    test("100/3", 10, 5, Nearest, Floor, "-0.3398+0.938i", Less, Less);
    test("45", 10, 5, Nearest, Floor, "0.5254+0.844i", Greater, Less);
    test(
        "1/1000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.0+9.53e-22i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        Nearest,
        Floor,
        "-0.5762+0.812i",
        Less,
        Less,
    );
    test("0", 1, 1, Exact, Exact, "1.0", Equal, Equal);
}

#[test]
fn test_cis_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = Rational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cis_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::cis_rational_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5", 1, 1, "1.0+0.50i", Greater, Less);
    test(
        "3/5",
        1,
        100,
        "1.0+0.56464247339503535720094544565865i",
        Greater,
        Less,
    );
    test(
        "3/5",
        100,
        1,
        "0.82533561490967829724095249895546+0.50i",
        Greater,
        Less,
    );
    test(
        "3/5",
        20,
        53,
        "0.82533550+0.56464247339503537i",
        Less,
        Greater,
    );
    test("0", 10, 5, "1.0", Equal, Equal);
    test("1", 10, 5, "0.54004+0.844i", Less, Greater);
    test("-1", 10, 5, "0.54004-0.844i", Less, Less);
    test("1/2", 10, 5, "0.87793+0.484i", Greater, Greater);
    test("-1/2", 10, 5, "0.87793-0.484i", Greater, Less);
    test("1/3", 10, 5, "0.9453+0.328i", Greater, Greater);
    test("-2/3", 10, 5, "0.78613-0.62i", Greater, Less);
    test("3/4", 10, 5, "0.73145+0.688i", Less, Greater);
    test("22/7", 10, 5, "-1.0-0.00128i", Less, Less);
    test("-355/113", 10, 5, "-1.0+2.68e-7i", Less, Greater);
    test("100/3", 10, 5, "-0.3398+0.938i", Less, Less);
    test("45", 10, 5, "0.5254+0.844i", Greater, Less);
    test(
        "1/1000000000000000000000",
        10,
        5,
        "1.0+1.01e-21i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        "-0.5762+0.812i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_3() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_3() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_fail_4() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_rational_prec_round_ref_fail_4() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_rational_prec_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_rational_prec_ref_fail_1() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_rational_prec_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_rational_prec_ref_fail_2() {
    let x = Rational::from_str("3/5").unwrap();
    ComplexBigExponentFloat::cis_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (Rational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cis_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_rational_prec_round(x.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the parts are the cosine and the sine
    let (y, o) = BigExponentFloat::cos_rational_prec_round_ref(&x, prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.real)
    );
    assert_eq!(o, o_re);
    let (y, o) = BigExponentFloat::sin_rational_prec_round_ref(&x, prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_rational_prec_round_ref(
            &Rational::ONE,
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
    if x != 0u32 {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cis_rational_prec_round(-&x, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(y) = BigExponentFloat::try_from(&x) {
        // - agrees with the function of a `BigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cis_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cis_rational_prec_round_properties() {
    rational_cis_part_precs_and_rms_gen().test_properties(cis_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_rational_prec_helper((x, prec_re, prec_im): (Rational, u64, u64)) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cis_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_rational_prec_round_ref(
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
fn cis_rational_prec_properties() {
    rational_part_precs_gen().test_properties(cis_rational_prec_helper);
}

#[test]
fn test_cis_with_period_rational_prec_round() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(
                &x, u, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::cis_with_period_rational_prec_round(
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
        "100/3",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "0.50+1.0i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "1.0+0.50i",
        Greater,
        Less,
    );
    test("100/3", 360, 1, 1, Down, Up, "0.50+1.0i", Less, Greater);
    test("100/3", 360, 1, 1, Up, Down, "1.0+0.50i", Greater, Less);
    test(
        "100/3",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "1.0+0.50i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "0.50+0.54950897807080603526278037405033i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "1.0+0.5495089780708060352627803740495i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Down,
        Up,
        "0.50+0.54950897807080603526278037405033i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Up,
        Down,
        "1.0+0.5495089780708060352627803740495i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "1.0+0.54950897807080603526278037405033i",
        Greater,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "0.83548781141293641965382617001951+1.0i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "0.8354878114129364196538261700203+0.50i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Down,
        Up,
        "0.83548781141293641965382617001951+1.0i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Up,
        Down,
        "0.8354878114129364196538261700203+0.50i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "0.83548781141293641965382617001951+0.50i",
        Less,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "0.8354874+0.54950897807080612i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "0.83548832+0.5495089780708060i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Down,
        Up,
        "0.8354874+0.54950897807080612i",
        Less,
        Greater,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Up,
        Down,
        "0.83548832+0.5495089780708060i",
        Greater,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "0.8354874+0.5495089780708060i",
        Less,
        Less,
    );
    test("0", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 8, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("0", 360, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 3, 10, 5, Nearest, Floor, "-0.50+0.844i", Equal, Less);
    test("1", 8, 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test(
        "1",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.0166i",
        Greater,
        Less,
    );
    test("-1", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1", 3, 10, 5, Nearest, Floor, "-0.50-0.88i", Equal, Less);
    test("-1", 8, 10, 5, Nearest, Floor, "0.7070-0.719i", Less, Less);
    test(
        "-1",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.0176i",
        Greater,
        Less,
    );
    test("1/2", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1/2", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("1/2", 3, 10, 5, Nearest, Floor, "0.50+0.844i", Equal, Less);
    test("1/2", 8, 10, 5, Nearest, Floor, "0.9238+0.38i", Less, Less);
    test(
        "1/2",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.00830i",
        Greater,
        Less,
    );
    test("-1/2", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1/2", 1, 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1/2", 3, 10, 5, Nearest, Floor, "0.50-0.88i", Equal, Less);
    test(
        "-1/2",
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
        "-1/2",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.00879i",
        Greater,
        Less,
    );
    test("1/3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1/3", 1, 10, 5, Nearest, Floor, "-0.50+0.844i", Equal, Less);
    test("1/3", 3, 10, 5, Nearest, Floor, "0.766+0.62i", Less, Less);
    test("1/3", 8, 10, 5, Nearest, Floor, "0.96582+0.25i", Less, Less);
    test(
        "1/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.00562i",
        Greater,
        Less,
    );
    test("-2/3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-2/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.844i",
        Equal,
        Less,
    );
    test("-2/3", 3, 10, 5, Nearest, Floor, "0.17358-1.0i", Less, Less);
    test(
        "-2/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.86621-0.50i",
        Greater,
        Equal,
    );
    test(
        "-2/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0-0.012i",
        Greater,
        Less,
    );
    test("3/4", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3/4", 1, 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("3/4", 3, 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test(
        "3/4",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.83105+0.531i",
        Less,
        Less,
    );
    test(
        "3/4",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.0127i",
        Greater,
        Less,
    );
    test("22/7", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "22/7",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.6230+0.781i",
        Less,
        Less,
    );
    test(
        "22/7",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.95605+0.281i",
        Greater,
        Less,
    );
    test(
        "22/7",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.78223+0.594i",
        Less,
        Less,
    );
    test(
        "22/7",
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
        "-355/113",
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
        "-355/113",
        1,
        10,
        5,
        Nearest,
        Floor,
        "0.62988-0.781i",
        Greater,
        Less,
    );
    test(
        "-355/113",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.95605-0.297i",
        Less,
        Less,
    );
    test(
        "-355/113",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.781-0.62i",
        Less,
        Less,
    );
    test(
        "-355/113",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.9980-0.0566i",
        Less,
        Less,
    );
    test("100/3", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "100/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50+0.844i",
        Equal,
        Less,
    );
    test("100/3", 3, 10, 5, Nearest, Floor, "0.766+0.62i", Less, Less);
    test(
        "100/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "100/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.8359+0.531i",
        Greater,
        Less,
    );
    test("45", 0, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("45", 1, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("45", 3, 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "45",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.7070-0.719i",
        Greater,
        Less,
    );
    test(
        "45",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.7070+0.688i",
        Less,
        Less,
    );
    test(
        "1/1000000000000000000000",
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
        "1/1000000000000000000000",
        1,
        10,
        5,
        Nearest,
        Floor,
        "1.0+6.14e-21i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0+2.01e-21i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        8,
        10,
        5,
        Nearest,
        Floor,
        "1.0+7.68e-22i",
        Greater,
        Less,
    );
    test(
        "1/1000000000000000000000",
        360,
        10,
        5,
        Nearest,
        Floor,
        "1.0+1.74e-23i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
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
        "1000000000000000000001/3",
        1,
        10,
        5,
        Nearest,
        Floor,
        "-0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "1000000000000000000001/3",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.17358+0.969i",
        Less,
        Less,
    );
    test(
        "1000000000000000000001/3",
        8,
        10,
        5,
        Nearest,
        Floor,
        "-0.2588-0.969i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        360,
        10,
        5,
        Nearest,
        Floor,
        "0.8965-0.453i",
        Greater,
        Less,
    );
    test("90", 360, 1, 1, Exact, Exact, "1.0i", Equal, Equal);
    test("180", 360, 1, 1, Exact, Exact, "-1.0", Equal, Equal);
}

#[test]
fn test_cis_with_period_rational_prec() {
    let test = |s,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_with_period_rational_prec_ref(&x, u, prec_re, prec_im),
            ComplexBigExponentFloat::cis_with_period_rational_prec(x.clone(), u, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("100/3", 360, 1, 1, "1.0+0.50i", Greater, Less);
    test(
        "100/3",
        360,
        1,
        100,
        "1.0+0.54950897807080603526278037405033i",
        Greater,
        Greater,
    );
    test(
        "100/3",
        360,
        100,
        1,
        "0.83548781141293641965382617001951+0.50i",
        Less,
        Less,
    );
    test(
        "100/3",
        360,
        20,
        53,
        "0.8354874+0.5495089780708060i",
        Less,
        Less,
    );
    test("0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0", 1, 10, 5, "1.0", Equal, Equal);
    test("0", 3, 10, 5, "1.0", Equal, Equal);
    test("0", 8, 10, 5, "1.0", Equal, Equal);
    test("0", 360, 10, 5, "1.0", Equal, Equal);
    test("1", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1", 1, 10, 5, "1.0", Equal, Equal);
    test("1", 3, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("1", 8, 10, 5, "0.7070+0.719i", Less, Greater);
    test("1", 360, 10, 5, "1.0+0.0176i", Greater, Greater);
    test("-1", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 5, "1.0", Equal, Equal);
    test("-1", 3, 10, 5, "-0.50-0.88i", Equal, Less);
    test("-1", 8, 10, 5, "0.7070-0.719i", Less, Less);
    test("-1", 360, 10, 5, "1.0-0.0176i", Greater, Less);
    test("1/2", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/2", 1, 10, 5, "-1.0", Equal, Equal);
    test("1/2", 3, 10, 5, "0.50+0.88i", Equal, Greater);
    test("1/2", 8, 10, 5, "0.9238+0.38i", Less, Less);
    test("1/2", 360, 10, 5, "1.0+0.00879i", Greater, Greater);
    test("-1/2", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1/2", 1, 10, 5, "-1.0", Equal, Equal);
    test("-1/2", 3, 10, 5, "0.50-0.88i", Equal, Less);
    test("-1/2", 8, 10, 5, "0.9238-0.38i", Less, Greater);
    test("-1/2", 360, 10, 5, "1.0-0.00879i", Greater, Less);
    test("1/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1/3", 1, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("1/3", 3, 10, 5, "0.766+0.656i", Less, Greater);
    test("1/3", 8, 10, 5, "0.96582+0.266i", Less, Greater);
    test("1/3", 360, 10, 5, "1.0+0.0059i", Greater, Greater);
    test("-2/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2/3", 1, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("-2/3", 3, 10, 5, "0.17358-1.0i", Less, Less);
    test("-2/3", 8, 10, 5, "0.86621-0.50i", Greater, Equal);
    test("-2/3", 360, 10, 5, "1.0-0.012i", Greater, Less);
    test("3/4", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3/4", 1, 10, 5, "-1.0i", Equal, Equal);
    test("3/4", 3, 10, 5, "1.0i", Equal, Equal);
    test("3/4", 8, 10, 5, "0.83105+0.562i", Less, Greater);
    test("3/4", 360, 10, 5, "1.0+0.0132i", Greater, Greater);
    test("22/7", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("22/7", 1, 10, 5, "0.6230+0.781i", Less, Less);
    test("22/7", 3, 10, 5, "0.95605+0.297i", Greater, Greater);
    test("22/7", 8, 10, 5, "-0.78223+0.62i", Less, Greater);
    test("22/7", 360, 10, 5, "0.9980+0.055i", Less, Less);
    test("-355/113", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-355/113", 1, 10, 5, "0.62988-0.781i", Greater, Less);
    test("-355/113", 3, 10, 5, "0.95605-0.297i", Less, Less);
    test("-355/113", 8, 10, 5, "-0.781-0.62i", Less, Less);
    test("-355/113", 360, 10, 5, "0.9980-0.055i", Less, Greater);
    test("100/3", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("100/3", 1, 10, 5, "-0.50+0.88i", Equal, Greater);
    test("100/3", 3, 10, 5, "0.766+0.656i", Less, Greater);
    test("100/3", 8, 10, 5, "0.50+0.88i", Equal, Greater);
    test("100/3", 360, 10, 5, "0.8359+0.562i", Greater, Greater);
    test("45", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("45", 1, 10, 5, "1.0", Equal, Equal);
    test("45", 3, 10, 5, "1.0", Equal, Equal);
    test("45", 8, 10, 5, "-0.7070-0.719i", Greater, Less);
    test("45", 360, 10, 5, "0.7070+0.719i", Less, Greater);
    test(
        "1/1000000000000000000000",
        0,
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1/1000000000000000000000",
        1,
        10,
        5,
        "1.0+6.35e-21i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000",
        3,
        10,
        5,
        "1.0+2.1e-21i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000",
        8,
        10,
        5,
        "1.0+7.94e-22i",
        Greater,
        Greater,
    );
    test(
        "1/1000000000000000000000",
        360,
        10,
        5,
        "1.0+1.74e-23i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        0,
        10,
        5,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1000000000000000000001/3",
        1,
        10,
        5,
        "-0.50-0.88i",
        Equal,
        Less,
    );
    test(
        "1000000000000000000001/3",
        3,
        10,
        5,
        "0.17358+1.0i",
        Less,
        Greater,
    );
    test(
        "1000000000000000000001/3",
        8,
        10,
        5,
        "-0.2588-0.969i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        360,
        10,
        5,
        "0.8965-0.44i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round(x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(&x, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round(x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(&x, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_3() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round(x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_3() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(&x, 360, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_fail_4() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round(x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_round_ref_fail_4() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(&x, 360, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec(x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_ref_fail_1() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_ref(&x, 360, 0, 10);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec(x, 360, 10, 0);
}

#[test]
#[should_panic]
fn cis_with_period_rational_prec_ref_fail_2() {
    let x = Rational::from_str("100/3").unwrap();
    ComplexBigExponentFloat::cis_with_period_rational_prec_ref(&x, 360, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_rational_prec_round_helper(
    (x, u, prec_re, prec_im, rm_re, rm_im): (Rational, u64, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(
        &x, u, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_with_period_rational_prec_round(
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
    let (y, o) = BigExponentFloat::cos_with_period_rational_prec_round_ref(&x, u, prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.real)
    );
    assert_eq!(o, o_re);
    let (y, o) = BigExponentFloat::sin_with_period_rational_prec_round_ref(&x, u, prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_rational_prec_round_ref(
            &Rational::ONE,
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
    if x != 0u32 {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cis_with_period_rational_prec_round(
                -&x, u, prec_re, prec_im, rm_re, -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if let Ok(y) = BigExponentFloat::try_from(&x) {
        // - agrees with the function of a `BigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_with_period_prec_round(
            y, u, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cis_with_period_rational_prec_round_properties() {
    rational_cis_with_period_part_precs_and_rms_gen()
        .test_properties(cis_with_period_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_with_period_rational_prec_helper((x, u, prec_re, prec_im): (Rational, u64, u64, u64)) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cis_with_period_rational_prec_ref(&x, u, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_with_period_rational_prec(x.clone(), u, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(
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
fn cis_with_period_rational_prec_properties() {
    rational_period_part_precs_gen().test_properties(cis_with_period_rational_prec_helper);
}

#[test]
fn test_cis_pi_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::cis_pi_rational_prec_round(
                x.clone(),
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
    test("3/7", 1, 1, Floor, Ceiling, "0.12+1.0i", Less, Greater);
    test("3/7", 1, 1, Ceiling, Floor, "0.25+0.50i", Greater, Less);
    test("3/7", 1, 1, Down, Up, "0.12+1.0i", Less, Greater);
    test("3/7", 1, 1, Up, Down, "0.25+0.50i", Greater, Less);
    test("3/7", 1, 1, Nearest, Nearest, "0.25+1.0i", Greater, Greater);
    test(
        "3/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.12+0.97492791218182360701813168299400i",
        Less,
        Greater,
    );
    test(
        "3/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.25+0.9749279121818236070181316829932i",
        Greater,
        Less,
    );
    test(
        "3/7",
        1,
        100,
        Down,
        Up,
        "0.12+0.97492791218182360701813168299400i",
        Less,
        Greater,
    );
    test(
        "3/7",
        1,
        100,
        Up,
        Down,
        "0.25+0.9749279121818236070181316829932i",
        Greater,
        Less,
    );
    test(
        "3/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.25+0.97492791218182360701813168299400i",
        Greater,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.22252093395631440428890256449676+1.0i",
        Less,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.222520933956314404288902564497+0.50i",
        Greater,
        Less,
    );
    test(
        "3/7",
        100,
        1,
        Down,
        Up,
        "0.22252093395631440428890256449676+1.0i",
        Less,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        Up,
        Down,
        "0.222520933956314404288902564497+0.50i",
        Greater,
        Less,
    );
    test(
        "3/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.22252093395631440428890256449676+1.0i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.2225208+0.97492791218182362i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.22252107+0.97492791218182351i",
        Greater,
        Less,
    );
    test(
        "3/7",
        20,
        53,
        Down,
        Up,
        "0.2225208+0.97492791218182362i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        Up,
        Down,
        "0.22252107+0.97492791218182351i",
        Greater,
        Less,
    );
    test(
        "3/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.2225208+0.97492791218182362i",
        Less,
        Greater,
    );
    test("0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("-1", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test("1/2", 10, 5, Nearest, Floor, "1.0i", Equal, Equal);
    test("-1/2", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("1/3", 10, 5, Nearest, Floor, "0.50+0.844i", Equal, Less);
    test("-2/3", 10, 5, Nearest, Floor, "-0.50-0.88i", Equal, Less);
    test(
        "3/4",
        10,
        5,
        Nearest,
        Floor,
        "-0.7070+0.688i",
        Greater,
        Less,
    );
    test("22/7", 10, 5, Nearest, Floor, "-0.90137-0.44i", Less, Less);
    test(
        "-355/113",
        10,
        5,
        Nearest,
        Floor,
        "-0.9023+0.422i",
        Greater,
        Less,
    );
    test("100/3", 10, 5, Nearest, Floor, "-0.50-0.88i", Equal, Less);
    test("45", 10, 5, Nearest, Floor, "-1.0", Equal, Equal);
    test(
        "1/1000000000000000000000",
        10,
        5,
        Nearest,
        Floor,
        "1.0+3.07e-21i",
        Greater,
        Less,
    );
    test(
        "1000000000000000000001/3",
        10,
        5,
        Nearest,
        Floor,
        "0.50-0.88i",
        Equal,
        Less,
    );
    test("1/2", 1, 1, Exact, Exact, "1.0i", Equal, Equal);
    test("-1", 1, 1, Exact, Exact, "-1.0", Equal, Equal);
}

#[test]
fn test_cis_pi_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = Rational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::cis_pi_rational_prec_ref(&x, prec_re, prec_im),
                ComplexBigExponentFloat::cis_pi_rational_prec(x.clone(), prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/7", 1, 1, "0.25+1.0i", Greater, Greater);
    test(
        "3/7",
        1,
        100,
        "0.25+0.97492791218182360701813168299400i",
        Greater,
        Greater,
    );
    test(
        "3/7",
        100,
        1,
        "0.22252093395631440428890256449676+1.0i",
        Less,
        Greater,
    );
    test(
        "3/7",
        20,
        53,
        "0.2225208+0.97492791218182362i",
        Less,
        Greater,
    );
    test("0", 10, 5, "1.0", Equal, Equal);
    test("1", 10, 5, "-1.0", Equal, Equal);
    test("-1", 10, 5, "-1.0", Equal, Equal);
    test("1/2", 10, 5, "1.0i", Equal, Equal);
    test("-1/2", 10, 5, "-1.0i", Equal, Equal);
    test("1/3", 10, 5, "0.50+0.88i", Equal, Greater);
    test("-2/3", 10, 5, "-0.50-0.88i", Equal, Less);
    test("3/4", 10, 5, "-0.7070+0.719i", Greater, Greater);
    test("22/7", 10, 5, "-0.90137-0.44i", Less, Less);
    test("-355/113", 10, 5, "-0.9023+0.44i", Greater, Greater);
    test("100/3", 10, 5, "-0.50-0.88i", Equal, Less);
    test("45", 10, 5, "-1.0", Equal, Equal);
    test(
        "1/1000000000000000000000",
        10,
        5,
        "1.0+3.18e-21i",
        Greater,
        Greater,
    );
    test("1000000000000000000001/3", 10, 5, "0.50-0.88i", Equal, Less);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_3() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_3() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_fail_4() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_round_ref_fail_4() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_ref_fail_1() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn cis_pi_rational_prec_ref_fail_2() {
    let x = Rational::from_str("3/7").unwrap();
    ComplexBigExponentFloat::cis_pi_rational_prec_ref(&x, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (Rational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_pi_rational_prec_round(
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
    // - the parts are the cosine and the sine
    let (y, o) = BigExponentFloat::cos_pi_rational_prec_round_ref(&x, prec_re, rm_re);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.real)
    );
    assert_eq!(o, o_re);
    let (y, o) = BigExponentFloat::sin_pi_rational_prec_round_ref(&x, prec_im, rm_im);
    assert_eq!(
        ComparableBigExponentFloatRef(&y),
        ComparableBigExponentFloatRef(&z.imaginary)
    );
    assert_eq!(o, o_im);
    // - agrees with the function for any absolute value
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_pi_rational_prec_round_ref(
            &Rational::ONE,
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
    if x != 0u32 {
        // - f(-x) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_pi_rational_prec_round(
            -&x, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function for angles with a period of 2
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_with_period_rational_prec_round_ref(
            &x, 2, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if let Ok(y) = BigExponentFloat::try_from(&x) {
        // - agrees with the function of a `BigExponentFloat`, if x can be converted to one
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::cis_pi_prec_round(y, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn cis_pi_rational_prec_round_properties() {
    rational_cis_pi_part_precs_and_rms_gen().test_properties(cis_pi_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cis_pi_rational_prec_helper((x, prec_re, prec_im): (Rational, u64, u64)) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::cis_pi_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::cis_pi_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::cis_pi_rational_prec_round_ref(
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
fn cis_pi_rational_prec_properties() {
    rational_part_precs_gen().test_properties(cis_pi_rational_prec_helper);
}

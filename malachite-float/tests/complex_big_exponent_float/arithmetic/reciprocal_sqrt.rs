// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_12,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_reciprocal_sqrt_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.reciprocal_sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.reciprocal_sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "0.25+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.50+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25+0.4004377921318030726850001808074i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50+0.40043779213180307268500018080699i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25+0.4004377921318030726850001808074i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50+0.40043779213180307268500018080699i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.50+0.4004377921318030726850001808074i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.45254157715740138406011620935209+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.4525415771574013840601162093525+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.45254157715740138406011620935209+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.4525415771574013840601162093525+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.4525415771574013840601162093525+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.4525414+0.40043779213180308i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.45254183+0.40043779213180303i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.4525414+0.40043779213180308i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.45254183+0.40043779213180303i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.4525414+0.40043779213180308i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-1.0i", Equal, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.7070-0.719i", Less, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.32178-0.781i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.32178+0.75i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.719i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-0.719i", Equal, Less);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.594i", Equal, Less);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15356-0.656i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.7070", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0996+0.453i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "9.99e-16+4.82e-46i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "7.7735e14+3.17e14i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.44i", Equal, Less);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.39990-0.203i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574-0.44i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.55176-0.906i",
        Greater,
        Less,
    );
    test("4.0", 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("2.0i", 10, 5, Nearest, Floor, "0.50-0.50i", Equal, Equal);
    test("-8.0i", 10, 5, Nearest, Floor, "0.25+0.25i", Equal, Equal);
    test("-0.25", 10, 5, Nearest, Floor, "-2.0i", Equal, Equal);
    test("0.5i", 10, 5, Nearest, Floor, "1.0-1.0i", Equal, Equal);
    test("9.0", 10, 5, Nearest, Floor, "0.33350", Greater, Equal);
    test(
        "-3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.19995-0.406i",
        Less,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-1.0i", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_reciprocal_sqrt_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.reciprocal_sqrt_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.reciprocal_sqrt_prec_ref(prec_re, prec_im),
                x.reciprocal_sqrt_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "0.50+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.50+0.4004377921318030726850001808074i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.4525415771574013840601162093525+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.4525414+0.40043779213180308i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity", 10, 5, "0.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-1.0", 10, 5, "-1.0i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-1.0i", Equal, Equal);
    test("1.0i", 10, 5, "0.7070-0.719i", Less, Less);
    test("-1.0i", 10, 5, "0.7070+0.719i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "0.32178-0.781i", Less, Less);
    test("-1.0-1.0i", 10, 5, "0.32178+0.781i", Less, Greater);
    test("-2.0", 10, 5, "-0.719i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "-0.719i", Equal, Less);
    test("-3.0-0.0i", 10, 5, "-0.562i", Equal, Greater);
    test("-2.0+1.0i", 10, 5, "0.15356-0.656i", Less, Less);
    test("2.0", 10, 5, "0.7070", Less, Equal);
    test("0.5-0.5i", 10, 5, "1.0996+0.453i", Greater, Less);
    test("1.0e30-1.0i", 10, 5, "9.99e-16+5.04e-46i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "7.7735e14+3.17e14i", Less, Less);
    test("-0.5", 10, 5, "-1.44i", Equal, Less);
    test("3.0+4.0i", 10, 5, "0.39990-0.203i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.88574-0.44i", Less, Less);
    test("-0.4+0.8i", 10, 5, "0.55176-0.906i", Greater, Less);
    test("4.0", 10, 5, "0.50", Equal, Equal);
    test("2.0i", 10, 5, "0.50-0.50i", Equal, Equal);
    test("-8.0i", 10, 5, "0.25+0.25i", Equal, Equal);
    test("-0.25", 10, 5, "-2.0i", Equal, Equal);
    test("0.5i", 10, 5, "1.0-1.0i", Equal, Equal);
    test("9.0", 10, 5, "0.33350", Greater, Equal);
    test("-3.0+4.0i", 10, 5, "0.19995-0.406i", Less, Less);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.reciprocal_sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the reciprocal square root of a `BigExponentFloat`, if the input is real and
    //   positive
    if x.imaginary == 0u32 && x.real > 0u32 {
        let (real, o) = x.real.reciprocal_sqrt_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    // - multiplying the input by 4 divides the result by 2
    let (z_alt, o_re_alt, o_im_alt) =
        (&x << 2u32).reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&(&z >> 1u32))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x != 0u32
        && x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::reciprocal_sqrt_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn reciprocal_sqrt_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_12()
        .test_properties(reciprocal_sqrt_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.reciprocal_sqrt_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().reciprocal_sqrt_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.reciprocal_sqrt_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.reciprocal_sqrt_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().reciprocal_sqrt_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn reciprocal_sqrt_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(reciprocal_sqrt_prec_helper);
}

// Inputs for which the result is extremely close to a number with few bits, and other values that
// need care.
#[test]
fn reciprocal_sqrt_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-7.feE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-8.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-8.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-7.feE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-8.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.b-0.b5i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.b8-0.b54i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.b-0.b54i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.b8-0.b5i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.b8-0.b5i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE-10000000000000000000001+1.0i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E-10000000000000000000001+0.ffci",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.cE-10000000000000000000001+1.0i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0E-10000000000000000000001+0.ffci",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001+1.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "c.0E+4999999999999999999999-5.26E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "c.8E+4999999999999999999999-5.28E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "c.0E+4999999999999999999999-5.28E+4999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "c.8E+4999999999999999999999-5.26E+4999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "c.8E+4999999999999999999999-5.26E+4999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "b.0E+4999999999999999999999-b.5E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "b.8E+4999999999999999999999-b.54E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "b.0E+4999999999999999999999-b.54E+4999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "b.8E+4999999999999999999999-b.5E+4999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "b.8E+4999999999999999999999-b.5E+4999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "b.0E+4999999999999999999999-b.5E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "b.8E+4999999999999999999999-b.54E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "b.0E+4999999999999999999999-b.54E+4999999999999999999999i",
        Less,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "b.8E+4999999999999999999999-b.5E+4999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "b.8E+4999999999999999999999-b.5E+4999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-5000000000000000000001-7.feE-15000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-5000000000000000000000-8.0E-15000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "f.8E-5000000000000000000001-8.0E-15000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.0E-5000000000000000000000-7.feE-15000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000-8.0E-15000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.cE-10000000000000000000001-0.b5i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.eE-10000000000000000000001-0.b54i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.cE-10000000000000000000001-0.b54i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.eE-10000000000000000000001-0.b5i",
        Greater,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.eE-10000000000000000000001-0.b5i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE-10000000000000000000001-0.ffci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E-10000000000000000000001-1.0i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.cE-10000000000000000000001-1.0i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0E-10000000000000000000001-0.ffci",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001-1.0i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-5000000000000000000001+8.0E-25000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-5000000000000000000000+7.feE-25000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-5000000000000000000001+8.0E-25000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-5000000000000000000000+7.feE-25000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000+8.0E-25000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "7.cE-15000000000000000000001-f.fcE-5000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "8.0E-15000000000000000000001-1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "7.cE-15000000000000000000001-1.0E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "8.0E-15000000000000000000001-f.fcE-5000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "8.0E-15000000000000000000001-1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+4999999999999999999999+3.44E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+4999999999999999999999+3.43E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+4999999999999999999999+3.44E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+4999999999999999999999+3.43E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+4999999999999999999999+3.44E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+1.0E-20i",
        Floor,
        Ceiling,
        "c.0E+9-5.26E+9i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+1.0E-20i",
        Ceiling,
        Floor,
        "c.8E+9-5.28E+9i",
        Greater,
        Less,
    );
    test("1.0E-20+1.0E-20i", Down, Up, "c.0E+9-5.28E+9i", Less, Less);
    test(
        "1.0E-20+1.0E-20i",
        Up,
        Down,
        "c.8E+9-5.26E+9i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20+1.0E-20i",
        Nearest,
        Nearest,
        "c.8E+9-5.26E+9i",
        Greater,
        Greater,
    );
    test(
        "-1.8+0.a0000001i",
        Floor,
        Ceiling,
        "0.26-0.c4ci",
        Less,
        Greater,
    );
    test(
        "-1.8+0.a0000001i",
        Ceiling,
        Floor,
        "0.28-0.c5i",
        Greater,
        Less,
    );
    test("-1.8+0.a0000001i", Down, Up, "0.26-0.c5i", Less, Less);
    test(
        "-1.8+0.a0000001i",
        Up,
        Down,
        "0.28-0.c4ci",
        Greater,
        Greater,
    );
    test(
        "-1.8+0.a0000001i",
        Nearest,
        Nearest,
        "0.28-0.c5i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.7c-f.fcE-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.8-1.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.7c-1.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.8-f.fcE-10000000000000000000002i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.8-1.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000002+0.8i",
        Less,
        Greater,
    );
    test(
        "-4.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000001+0.7fei",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000002+0.8i",
        Less,
        Greater,
    );
    test(
        "-4.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000001+0.7fei",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000001+0.8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "0.8-0.7fei",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "0.88-0.8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "0.8-0.8i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "0.88-0.7fei",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "0.8-0.8i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-5000000000000000000001-7.feE-25000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-5000000000000000000000-8.0E-25000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-5000000000000000000001-8.0E-25000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-5000000000000000000000-7.feE-25000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000-8.0E-25000000000000000000001i",
        Greater,
        Less,
    );
}

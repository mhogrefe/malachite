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
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_gen_var_2,
    complex_big_exponent_float_tanh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_csch_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.csch_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.csch_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.csch_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "-2.0+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-1.0+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-1.0+2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-2.0+1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0+2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-2.0+1.5273597968628030911996759249058i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-1.0+1.527359796862803091199675924904i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-1.0+1.5273597968628030911996759249058i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-2.0+1.527359796862803091199675924904i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-1.0+1.5273597968628030911996759249058i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-1.089925869335135287334963239104+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-1.0899258693351352873349632391028+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-1.0899258693351352873349632391028+2.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-1.089925869335135287334963239104+1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-1.089925869335135287334963239104+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.089928+1.5273597968628032i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-1.0899258+1.5273597968628030i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-1.0899258+1.5273597968628032i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-1.089928+1.5273597968628030i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-1.0899258+1.5273597968628030i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
    test("1.0", 10, 5, Nearest, Floor, "0.85059", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.85059", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-0.85059", Greater, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.85059",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "1.19i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3037-0.62i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3037+0.594i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.27588", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-0.27588", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.09985", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.14136-0.234i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.27588", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.9121+1.06i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "5.0075e29+4.95e29i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.9199", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.064819+0.0742i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.4717-0.906i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4092-1.12i",
        Greater,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        Equal,
        Equal,
    );
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN*i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "-1.12i", Equal, Less);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "1.06i", Equal, Less);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.5176-0.844i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    test("Infinity", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "-2.0i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "0.2754", Less, Equal);
}

#[test]
fn test_csch_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.csch_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.csch_prec_ref(prec_re, prec_im),
                x.csch_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-1.0+2.0i", Greater, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-1.0+1.5273597968628030911996759249058i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-1.089925869335135287334963239104+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-1.0899258+1.5273597968628030i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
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
    test("1.0", 10, 5, "0.85059", Less, Equal);
    test("1.0-0.0i", 10, 5, "0.85059", Less, Equal);
    test("-1.0", 10, 5, "-0.85059", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-0.85059", Greater, Equal);
    test("1.0i", 10, 5, "-1.19i", Equal, Greater);
    test("-1.0i", 10, 5, "1.19i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.3037-0.62i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.3037+0.62i", Greater, Greater);
    test("-2.0", 10, 5, "-0.27588", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-0.27588", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-0.09985", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.14136-0.227i", Greater, Greater);
    test("2.0", 10, 5, "0.27588", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.9121+1.06i", Greater, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "5.0075e29+4.95e29i", Less, Less);
    test("-0.5", 10, 5, "-1.9199", Less, Equal);
    test("3.0+4.0i", 10, 5, "-0.064819+0.0742i", Greater, Less);
    test("0.6+0.8i", 10, 5, "0.4717-0.906i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.4092-1.12i", Greater, Less);
    test("-0.0+Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-1.12i", Equal, Less);
    test("0.0-2.0i", 10, 5, "1.12i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-1.5176-0.844i", Less, Less);
}

#[test]
#[should_panic]
fn csch_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn csch_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn csch_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn csch_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn csch_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec(0, 10);
}

#[test]
#[should_panic]
fn csch_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn csch_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn csch_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec(10, 0);
}

#[test]
#[should_panic]
fn csch_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn csch_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.csch_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn csch_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.csch_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().csch_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.csch_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .csch_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).csch_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real != 0u32 {
        let (y, o) = x.real.csch_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 && x.imaginary != 0u32 {
        let (y, o) = x.imaginary.csc_prec_round_ref(prec_im, -rm_im);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&-y)
        );
        assert_eq!(o_im, o.reverse());
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
        && (x.real != 0u32 || x.imaginary != 0u32)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::csch_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn csch_prec_round_properties() {
    complex_big_exponent_float_tanh_part_precs_and_rms_gen()
        .test_properties(csch_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn csch_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.csch_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().csch_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.csch_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.csch_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn csch_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(csch_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn csch_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.csch_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).csch_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E+9999999999999999999999-8.04E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.cE+9999999999999999999999-8.04E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.4E+9999999999999999999999-3.33E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.8E+9999999999999999999999-3.34E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.4E+9999999999999999999999-3.34E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.8E+9999999999999999999999-3.33E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "6.8E+9999999999999999999999-3.33E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2E+9999999999999999999999-6.66E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4E+9999999999999999999999-6.68E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2E+9999999999999999999999-6.68E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4E+9999999999999999999999-6.66E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.4E+9999999999999999999999-6.66E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.aE+9999999999999999999999-2.76E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.cE+9999999999999999999999-2.77E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "3.aE+9999999999999999999999-2.77E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.cE+9999999999999999999999-2.76E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.cE+9999999999999999999999-2.76E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.6E+9999999999999999999999-3.b1E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.8E+9999999999999999999999-3.b2E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "2.6E+9999999999999999999999-3.b2E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.8E+9999999999999999999999-3.b1E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.8E+9999999999999999999999-3.b1E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-7.cE+9999999999999999999999-8.04E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-7.cE+9999999999999999999999-8.04E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+1.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "c.0E-10000000000000000000001-1.3i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "c.8E-10000000000000000000001-1.308i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "c.0E-10000000000000000000001-1.308i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "c.8E-10000000000000000000001-1.3i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "c.0E-10000000000000000000001-1.3i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.d8-1.1eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.e-1.1e8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.d8-1.1e8E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.e-1.1eE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.d8-1.1eE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.008E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.008E+10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.0E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "f.8E+9999999999999999999999",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.f+4.28E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.e+4.26E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.e+4.28E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.f+4.26E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.f+4.28E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "7.cE+4-8.0E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "8.0E+4-8.04E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "7.cE+4-8.04E+4i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "8.0E+4-8.0E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Greater,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "7.cE+4-7.feE+4i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "8.0E+4-8.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "7.cE+4-8.0E+4i",
        Less,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "8.0E+4-7.feE+4i",
        Greater,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "7.cE+4-8.0E+4i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "8.0E+4-8.04E+4i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "7.cE+4-8.04E+4i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "8.0E+4-8.0E+4i",
        Greater,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "1.6E+9+2.5bE+9i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Down,
        Up,
        "1.6E+9+2.5bE+9i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "1.7E+9+2.5aE+9i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "3.2E+4-6.66E+4i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "3.4E+4-6.68E+4i",
        Greater,
        Less,
    );
    test("0.00001+0.00002i", Down, Up, "3.2E+4-6.68E+4i", Less, Less);
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "3.4E+4-6.66E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "3.4E+4-6.66E+4i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.4c-0.9fi", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.5-0.9f4i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.4c-0.9f4i", Less, Less);
    test("1.0+1.0i", Up, Down, "0.5-0.9fi", Greater, Greater);
    test("1.0+1.0i", Nearest, Nearest, "0.4c-0.9fi", Less, Greater);
    test("1.0i", Floor, Ceiling, "-1.3i", Equal, Greater);
    test("1.0i", Ceiling, Floor, "-1.308i", Equal, Less);
    test("1.0i", Down, Up, "-1.308i", Equal, Less);
    test("1.0i", Up, Down, "-1.3i", Equal, Greater);
    test("1.0i", Nearest, Nearest, "-1.3i", Equal, Greater);
    test("1.8", Floor, Ceiling, "0.78", Less, Equal);
    test("1.8", Ceiling, Floor, "0.7c", Greater, Equal);
    test("1.8", Down, Up, "0.78", Less, Equal);
    test("1.8", Up, Down, "0.7c", Greater, Equal);
    test("1.8", Nearest, Nearest, "0.78", Less, Equal);
    test("4.0+3.0i", Floor, Ceiling, "-0.098-0.0153i", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "-0.09-0.01538i", Greater, Less);
    test("4.0+3.0i", Down, Up, "-0.09-0.01538i", Greater, Less);
    test("4.0+3.0i", Up, Down, "-0.098-0.0153i", Less, Greater);
    test(
        "4.0+3.0i",
        Nearest,
        Nearest,
        "-0.098-0.0153i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "3.6E-6051102-5.6E-6051102i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "3.8E-6051102-5.62E-6051102i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Down,
        Up,
        "3.6E-6051102-5.62E-6051102i",
        Less,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "3.8E-6051102-5.6E-6051102i",
        Greater,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "3.8E-6051102-5.62E-6051102i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-f.8E-479417659432418521236688814732512928-f.3cE-479417659432428521236688814732512928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-f.0E-479417659432418521236688814732512928-f.4E-479417659432428521236688814732512928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-f.0E-479417659432418521236688814732512928-f.4E-479417659432428521236688814732512928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-f.8E-479417659432418521236688814732512928-f.3cE-479417659432428521236688814732512928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-f.0E-479417659432418521236688814732512928-f.4E-479417659432428521236688814732512928i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.e+4.28E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.f+4.26E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.e+4.28E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.f+4.26E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.f+4.28E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "100.0+1.0i",
        Floor,
        Ceiling,
        "6.cE-93-a.b4E-93i",
        Less,
        Greater,
    );
    test(
        "100.0+1.0i",
        Ceiling,
        Floor,
        "7.0E-93-a.b8E-93i",
        Greater,
        Less,
    );
    test("100.0+1.0i", Down, Up, "6.cE-93-a.b8E-93i", Less, Less);
    test(
        "100.0+1.0i",
        Up,
        Down,
        "7.0E-93-a.b4E-93i",
        Greater,
        Greater,
    );
    test(
        "100.0+1.0i",
        Nearest,
        Nearest,
        "7.0E-93-a.b8E-93i",
        Greater,
        Less,
    );
    test(
        "100.0+0.8i",
        Floor,
        Ceiling,
        "b.0E-93-6.1aE-93i",
        Less,
        Greater,
    );
    test(
        "100.0+0.8i",
        Ceiling,
        Floor,
        "b.8E-93-6.1cE-93i",
        Greater,
        Less,
    );
    test("100.0+0.8i", Down, Up, "b.0E-93-6.1cE-93i", Less, Less);
    test(
        "100.0+0.8i",
        Up,
        Down,
        "b.8E-93-6.1aE-93i",
        Greater,
        Greater,
    );
    test(
        "100.0+0.8i",
        Nearest,
        Nearest,
        "b.0E-93-6.1aE-93i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Floor,
        Ceiling,
        "-5.8E-93-b.9E-93i",
        Less,
        Greater,
    );
    test(
        "100.0+2.0i",
        Ceiling,
        Floor,
        "-5.4E-93-b.94E-93i",
        Greater,
        Less,
    );
    test("100.0+2.0i", Down, Up, "-5.4E-93-b.94E-93i", Greater, Less);
    test("100.0+2.0i", Up, Down, "-5.8E-93-b.9E-93i", Less, Greater);
    test(
        "100.0+2.0i",
        Nearest,
        Nearest,
        "-5.4E-93-b.94E-93i",
        Greater,
        Less,
    );
    test(
        "100.0+3.0i",
        Floor,
        Ceiling,
        "-d.0E-93-1.cb8E-93i",
        Less,
        Greater,
    );
    test(
        "100.0+3.0i",
        Ceiling,
        Floor,
        "-c.8E-93-1.ccE-93i",
        Greater,
        Less,
    );
    test("100.0+3.0i", Down, Up, "-c.8E-93-1.ccE-93i", Greater, Less);
    test("100.0+3.0i", Up, Down, "-d.0E-93-1.cb8E-93i", Less, Greater);
    test(
        "100.0+3.0i",
        Nearest,
        Nearest,
        "-c.8E-93-1.ccE-93i",
        Greater,
        Less,
    );
    test(
        "-100.0+1.0i",
        Floor,
        Ceiling,
        "-7.0E-93-a.b4E-93i",
        Less,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Ceiling,
        Floor,
        "-6.cE-93-a.b8E-93i",
        Greater,
        Less,
    );
    test("-100.0+1.0i", Down, Up, "-6.cE-93-a.b8E-93i", Greater, Less);
    test("-100.0+1.0i", Up, Down, "-7.0E-93-a.b4E-93i", Less, Greater);
    test(
        "-100.0+1.0i",
        Nearest,
        Nearest,
        "-7.0E-93-a.b8E-93i",
        Less,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Floor,
        Ceiling,
        "c.8E-93+1.1f8E-101i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Ceiling,
        Floor,
        "d.0E-93+1.1fE-101i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Down,
        Up,
        "c.8E-93+1.1f8E-101i",
        Less,
        Greater,
    );
    test(
        "100.0+c.90fdaa22i",
        Up,
        Down,
        "d.0E-93+1.1fE-101i",
        Greater,
        Less,
    );
    test(
        "100.0+c.90fdaa22i",
        Nearest,
        Nearest,
        "c.8E-93+1.1fE-101i",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "d.8E-27-0.a5ci",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "e.0E-27-0.a6i",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "d.8E-27-0.a6i",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "e.0E-27-0.a5ci",
        Greater,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "d.8E-27-0.a6i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.bE-28-0.ffci",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.cE-28-1.0i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.bE-28-1.0i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.cE-28-0.ffci",
        Greater,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.cE-28-1.0i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.bE-36+1.0i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.cE-36+0.ffci",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.bE-36+1.0i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.cE-36+0.ffci",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.cE-36+1.0i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Floor,
        Ceiling,
        "f.8E+9+d.c4E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Ceiling,
        Floor,
        "1.0E+10+d.cE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Down,
        Up,
        "f.8E+9+d.c4E-6i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Up,
        Down,
        "1.0E+10+d.cE-6i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Nearest,
        Nearest,
        "1.0E+10+d.cE-6i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999-0.68i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000-0.682i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Down,
        Up,
        "f.8E+9999999999999999999999-0.682i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Up,
        Down,
        "1.0E+10000000000000000000000-0.68i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000-0.68i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999-0.68ei",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000-0.69i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Down,
        Up,
        "f.8E+9999999999999999999999-0.69i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Up,
        Down,
        "1.0E+10000000000000000000000-0.68ei",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000-0.69i",
        Greater,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+0.682i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+0.68i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Down,
        Up,
        "f.8E+9999999999999999999999+0.682i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Up,
        Down,
        "1.0E+10000000000000000000000+0.68i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+0.68i",
        Greater,
        Less,
    );
    test("0.0", Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("0.0", Ceiling, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("0.0", Up, Down, "NaN+NaN*i", Equal, Equal);
    test("0.0", Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
}

// Inputs that reach each branch of the computation.
#[test]
fn csch_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.csch_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).csch_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a is 0
    test("1.0i", 5, 10, Ceiling, Up, "-1.308i", Equal, Less);
    // - b is 0
    test("1.0", 5, 10, Nearest, Nearest, "0.d8", Less, Equal);
    // - a and b are 0
    test("0.0", 5, 10, Floor, Exact, "NaN+NaN*i", Equal, Equal);
    // - a and b are tiny, and a number with few bits separates the real part from a / (a^2 + b^2),
    //   or is equal to the latter
    test(
        "0.00001+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "8.0E+4-1.0E+5i",
        Greater,
        Less,
    );
    test(
        "0.000000000000001+0.00000fffffffffffi",
        1,
        1,
        Ceiling,
        Up,
        "0.00001-2.0E+5i",
        Greater,
        Less,
    );
    test(
        "0.08+0.08i",
        1,
        1,
        Ceiling,
        Up,
        "1.0E+1-2.0E+1i",
        Greater,
        Less,
    );
    // - a and b are tiny, and a number with few bits separates the imaginary part from -b / (a^2 +
    //   b^2), or is equal to the latter
    test(
        "0.00001+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "8.0E+4-8.0E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000000000068i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E+5-0.68i",
        Greater,
        Greater,
    );
    test(
        "0.08+0.08i",
        20,
        5,
        Floor,
        Floor,
        "f.feaa-11.0i",
        Less,
        Less,
    );
    // - a and b are small, but not small enough for the precisions
    test(
        "0.00001+0.00001i",
        40,
        64,
        Ceiling,
        Up,
        "8.0E+4-80000.000002aaaabi",
        Greater,
        Less,
    );
    test(
        "0.00003+0.00002i",
        40,
        64,
        Ceiling,
        Up,
        "3b13b.13b134-27627.62762cb7cb8i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000068i",
        40,
        64,
        Ceiling,
        Up,
        "1.0E+5-0.6800000000002b558i",
        Greater,
        Less,
    );
    // - a and b are tiny enough for one of the precisions only
    test(
        "0.00001+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "7ffff.fffffd5555555554b60b60b60b824d7a2cf82bb921f888-8.0E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00003+0.00002i",
        200,
        3,
        Nearest,
        Nearest,
        "3b13b.13b13313b13b13ae6e46e46e5a79f79f79e8acdd9aa664-2.8E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000068i",
        200,
        3,
        Nearest,
        Nearest,
        "fffff.fffffab155555556148b4fa4fa0d66816da596c536d89-0.7i",
        Greater,
        Less,
    );
    // - a and b are tiny, and the real part is slightly closer to 0 than a / (a^2 + b^2)
    test(
        "0.00003+0.00002i",
        1,
        1,
        Ceiling,
        Up,
        "4.0E+4-4.0E+4i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000068i",
        1,
        1,
        Ceiling,
        Up,
        "1.0E+5-0.8i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000069i",
        1,
        1,
        Ceiling,
        Up,
        "1.0E+5-0.8i",
        Greater,
        Less,
    );
    // - a and b are tiny, and the imaginary part is slightly farther from 0 than -b / (a^2 + b^2)
    test(
        "0.00003+0.00002i",
        5,
        10,
        Nearest,
        Nearest,
        "3.cE+4-2.76E+4i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000000000069i",
        200,
        3,
        Nearest,
        Nearest,
        "fffff.fffffaa44555555618e5c1b4fa0b8cdfd15176369a696-0.7i",
        Less,
        Less,
    );
    test(
        "0.000000000000001+0.00000fffffffffffi",
        5,
        10,
        Nearest,
        Nearest,
        "0.00001-1.0E+5i",
        Greater,
        Greater,
    );
    // - a and b are tiny, and the imaginary part is extremely close to a number with few bits, but
    //   on the same side as -b / (a^2 + b^2)
    test(
        "0.00001+0.000000000069i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E+5-0.69i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000069i",
        20,
        5,
        Floor,
        Floor,
        "fffff.0-0.6ci",
        Less,
        Less,
    );
    // - a and b are tiny, and the real part is extremely close to a number with few bits, but on
    //   the same side as a / (a^2 + b^2)
    test(
        "0.000000000000001+0.00000ffffffffffi",
        1,
        1,
        Ceiling,
        Up,
        "0.00002-2.0E+5i",
        Greater,
        Less,
    );
    test(
        "0.000000000000001+0.00000ffffffffffi",
        5,
        10,
        Nearest,
        Nearest,
        "0.00001-1.0E+5i",
        Less,
        Greater,
    );
    test(
        "0.000000000000001+0.00000ffffffffffi",
        20,
        5,
        Floor,
        Floor,
        "0.00001-1.1E+5i",
        Less,
        Less,
    );
    // - a and b are tiny, and a part is too close to a number with few bits
    test(
        "0.00001+0.000000000080000000000aaaaaaaaaa8e38e38e38di",
        1,
        1,
        Ceiling,
        Up,
        "1.0E+5-0.8i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000080000000000aaaaaaaaaa8e38e38e38di",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E+5-0.8i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000000000080000000000aaaaaaaaaa8e38e38e38di",
        20,
        5,
        Floor,
        Floor,
        "fffff.0-0.8i",
        Less,
        Less,
    );
    // - neither a nor b is small
    test("1.0+1.0i", 1, 1, Ceiling, Up, "0.8-1.0i", Greater, Less);
    test("4.0+1.0i", 1, 1, Ceiling, Up, "0.08-0.08i", Greater, Less);
    test(
        "1.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.4c-0.9fi",
        Less,
        Greater,
    );
}

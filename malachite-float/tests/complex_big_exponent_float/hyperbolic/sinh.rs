// Copyright © 2027 Mikhail Hogrefe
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
    complex_big_exponent_float_sinh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sinh_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sinh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sinh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sinh_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "-0.50-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-0.25-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-0.25-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-0.50-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-0.25-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-0.50-0.4338145861297556969234229724613i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-0.25-0.43381458612975569692342297246167i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-0.25-0.43381458612975569692342297246167i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-0.50-0.4338145861297556969234229724613i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-0.25-0.43381458612975569692342297246167i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-0.3095706335134131035878342741700-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-0.30957063351341310358783427416964-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-0.30957063351341310358783427416964-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-0.3095706335134131035878342741700-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-0.30957063351341310358783427416964-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.30957079-0.43381458612975565i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-0.3096-0.43381458612975571i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-0.3096-0.43381458612975571i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-0.30957079-0.43381458612975565i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-0.30957079-0.43381458612975571i",
        Less,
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
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.176", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.176", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.176", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-1.176", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.812i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.844i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6348+1.2i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6348-1.31i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-3.62", Greater, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-3.62", Greater, Equal);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-10.016",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.9590+3.12i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "3.62", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.45752-0.562i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.5215", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-6.547-7.75i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.45850+0.844i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.2871+0.781i",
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
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "0.906i", Equal, Less);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-0.938i", Equal, Less);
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
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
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
        "-0.50488+0.266i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "0.50i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "3.62", Less, Equal);
}

#[test]
fn test_sinh_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sinh_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sinh_prec_ref(prec_re, prec_im),
                x.sinh_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-0.25-0.50i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-0.25-0.43381458612975569692342297246167i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-0.30957063351341310358783427416964-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-0.30957079-0.43381458612975571i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "-Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.176", Greater, Equal);
    test("1.0-0.0i", 10, 5, "1.176", Greater, Equal);
    test("-1.0", 10, 5, "-1.176", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-1.176", Less, Equal);
    test("1.0i", 10, 5, "0.844i", Equal, Greater);
    test("-1.0i", 10, 5, "-0.844i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.6348+1.31i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "-0.6348-1.31i", Greater, Less);
    test("-2.0", 10, 5, "-3.62", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-3.62", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-10.016", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-1.9590+3.12i", Greater, Less);
    test("2.0", 10, 5, "3.62", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.45752-0.531i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.5215", Less, Equal);
    test("3.0+4.0i", 10, 5, "-6.547-7.50i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.45850+0.88i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "-0.2871+0.781i", Greater, Less);
    test("-0.0+Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "0.906i", Equal, Less);
    test("0.0-2.0i", 10, 5, "-0.906i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "-Infinity+Infinity*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "-0.50488+0.281i", Greater, Greater);
}

#[test]
#[should_panic]
fn sinh_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec(0, 10);
}

#[test]
#[should_panic]
fn sinh_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sinh_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sinh_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec(10, 0);
}

#[test]
#[should_panic]
fn sinh_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sinh_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.sinh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sinh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sinh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .sinh_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).sinh_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.sinh_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.sin_prec_round_ref(prec_im, rm_im);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.imaginary),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_im, o);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::sinh_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn sinh_prec_round_properties() {
    complex_big_exponent_float_sinh_part_precs_and_rms_gen()
        .test_properties(sinh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sinh_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sinh_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sinh_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sinh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sinh_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(sinh_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sinh_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sinh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sinh_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.eE-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "2.eE-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-10000000000000000000000+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "1.fE-10000000000000000000000+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-f.8E-10000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000-1.008E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000-1.008E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "8.8E-10000000000000000000001+0.d78i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "9.0E-10000000000000000000001+0.d74i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "8.8E-10000000000000000000001+0.d78i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "9.0E-10000000000000000000001+0.d74i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "8.8E-10000000000000000000001+0.d78i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.2+1.8b8E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.3+1.8bE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.2+1.8b8E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.3+1.8bE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.3+1.8bE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.88-1.208E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.8-1.21E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.8-1.21E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.88-1.208E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.88-1.208E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "0.00001+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "0.000011+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "f.8E-6+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "2.eE-10-5.0E-10i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "3.0E-10-5.02E-10i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Down,
        Up,
        "2.eE-10-5.02E-10i",
        Less,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Up,
        Down,
        "3.0E-10-5.0E-10i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "3.0E-10-5.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "f.8E-6+0.00002i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "0.00001+0.00001ff8i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Down,
        Up,
        "f.8E-6+0.00002i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "0.00001+0.00001ff8i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "0.00001+0.00002i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.a+1.4c8i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.a8+1.4ci", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.a+1.4c8i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.a8+1.4ci", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.a+1.4c8i", Less, Greater);
    test("1.0i", Floor, Ceiling, "0.d78i", Equal, Greater);
    test("1.0i", Ceiling, Floor, "0.d74i", Equal, Less);
    test("1.0i", Down, Up, "0.d78i", Equal, Greater);
    test("1.0i", Up, Down, "0.d74i", Equal, Less);
    test("1.0i", Nearest, Nearest, "0.d78i", Equal, Greater);
    test("1.8", Floor, Ceiling, "2.2", Less, Equal);
    test("1.8", Ceiling, Floor, "2.4", Greater, Equal);
    test("1.8", Down, Up, "2.2", Less, Equal);
    test("1.8", Up, Down, "2.4", Greater, Equal);
    test("1.8", Nearest, Nearest, "2.2", Less, Equal);
    test("4.0+3.0i", Floor, Ceiling, "-1c.0+3.dbi", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "-1b.0+3.dai", Greater, Less);
    test("4.0+3.0i", Down, Up, "-1b.0+3.dbi", Greater, Greater);
    test("4.0+3.0i", Up, Down, "-1c.0+3.dai", Less, Less);
    test(
        "4.0+3.0i",
        Nearest,
        Nearest,
        "-1b.0+3.dbi",
        Greater,
        Greater,
    );
    test("1.0+1.0E+20i", Floor, Ceiling, "0.98-1.53i", Less, Greater);
    test("1.0+1.0E+20i", Ceiling, Floor, "0.a-1.538i", Greater, Less);
    test("1.0+1.0E+20i", Down, Up, "0.98-1.538i", Less, Less);
    test("1.0+1.0E+20i", Up, Down, "0.a-1.53i", Greater, Greater);
    test(
        "1.0+1.0E+20i",
        Nearest,
        Nearest,
        "0.98-1.53i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "1.5E+6051101+2.1bE+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Ceiling,
        Floor,
        "1.6E+6051101+2.1aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Down,
        Up,
        "1.5E+6051101+2.1bE+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0E+6+1.0i",
        Up,
        Down,
        "1.6E+6051101+2.1aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.6E+6051101+2.1bE+6051101i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Floor,
        Ceiling,
        "-1.0E+479417659432418521236688814732512927+6.5aE+479417659432418521236688814732512926i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Ceiling,
        Floor,
        "-f.8E+479417659432418521236688814732512926+6.58E+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Down,
        Up,
        "-f.8E+479417659432418521236688814732512926+6.5aE+479417659432418521236688814732512926i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Up,
        Down,
        "-1.0E+479417659432418521236688814732512927+6.58E+479417659432418521236688814732512926i",
        Less,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Nearest,
        Nearest,
        "-f.8E+479417659432418521236688814732512926+6.58E+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1E+479417659432418521236688814732512927+1.0dE+479417659432408521236688814732512927i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.0E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.0E+479417659432418521236688814732512927+1.0dE+479417659432408521236688814732512927i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        Less,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        Less,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn sinh_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sinh_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a is 0
    test("1.0i", 1, 1, Up, Down, "0.8i", Equal, Less);
    test("1.0i", 1, 1, Up, Floor, "0.8i", Equal, Less);
    test("1.0i", 20, 5, Up, Down, "0.di", Equal, Less);
    // - b is 0
    test("1.8", 20, 5, Up, Up, "2.21188", Greater, Equal);
    test("1.0", 5, 10, Down, Up, "1.2", Less, Equal);
    test("1.8", 5, 10, Up, Floor, "2.4", Greater, Equal);
    // - not tiny
    test("1.0+1.0i", 1, 1, Up, Up, "1.0+2.0i", Greater, Greater);
    test(
        "4.0+3.0i",
        40,
        64,
        Up,
        Up,
        "-1b.044ddfa96+3.da8e93783705e17i",
        Less,
        Greater,
    );
    test("4.0+3.0i", 1, 1, Up, Floor, "-2.0E+1+2.0i", Less, Less);
    // - the real part exceeds the simple number: None
    test(
        "0.0000ddb3d742d+0.00008i",
        20,
        5,
        Up,
        Nearest,
        "0.0000ddb3e+0.00008i",
        Greater,
        Less,
    );
    test(
        "0.0000ddb3d742d+0.00008i",
        1,
        1,
        Down,
        Ceiling,
        "0.00008+0.0001i",
        Less,
        Greater,
    );
    test(
        "0.0000ddb3d742d+0.00008i",
        5,
        10,
        Nearest,
        Floor,
        "0.0000e+0.00008i",
        Greater,
        Less,
    );
    // - the real part exceeds the simple number: Some(false)
    test(
        "3.0E-10-5.0E-10i",
        1,
        1,
        Up,
        Up,
        "4.0E-10-8.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        20,
        5,
        Up,
        Up,
        "0.00001+0.00002i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        1,
        1,
        Down,
        Up,
        "8.0E-6+0.00002i",
        Less,
        Greater,
    );
    // - the real part exceeds the simple number: Some(true)
    test(
        "0.0002+0.0001i",
        1,
        1,
        Up,
        Floor,
        "0.0004+0.0001i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        1,
        1,
        Down,
        Up,
        "0.00002+0.00002i",
        Less,
        Greater,
    );
    test(
        "0.0002+0.0001i",
        20,
        5,
        Down,
        Floor,
        "0.0002+0.0001i",
        Less,
        Less,
    );
    // - the real part is not close enough to a simple number
    test("0.48+0.4i", 1, 1, Up, Floor, "0.8+0.4i", Greater, Less);
    test(
        "0.08+0.08i",
        20,
        5,
        Down,
        Up,
        "0.07ff55+0.088i",
        Less,
        Greater,
    );
    test(
        "0.48+0.4i",
        40,
        64,
        Floor,
        Up,
        "0.46af5f580e8+0.41db600ed2bc9fa9i",
        Less,
        Greater,
    );
    // - the real part is replaced: false
    test(
        "0.08+0.08i",
        5,
        10,
        Nearest,
        Down,
        "0.08+0.08i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        20,
        5,
        Up,
        Down,
        "0.0000100002+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00008000000001+0.00008i",
        5,
        10,
        Down,
        Down,
        "0.00007c+0.00008i",
        Less,
        Less,
    );
    // - the real part is replaced: true
    test(
        "3.0E-10-5.0E-10i",
        1,
        1,
        Up,
        Up,
        "4.0E-10-8.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        20,
        5,
        Up,
        Up,
        "0.00001+0.00002i",
        Greater,
        Greater,
    );
    test(
        "0.0002+0.0001i",
        1,
        1,
        Up,
        Floor,
        "0.0004+0.0001i",
        Greater,
        Less,
    );
    // - the imaginary part exceeds the simple number: None
    test(
        "0.00008+0.0000ddb3d742c2655i",
        1,
        1,
        Up,
        Down,
        "0.00008+0.00008i",
        Greater,
        Less,
    );
    test(
        "0.00008+0.0000ddb3d742c2655i",
        20,
        5,
        Down,
        Down,
        "0.00007ffff8+0.0000d8i",
        Less,
        Less,
    );
    test(
        "0.00008+0.0000ddb3d742c2655i",
        5,
        10,
        Ceiling,
        Up,
        "0.00008+0.0000ddci",
        Greater,
        Greater,
    );
    // - the imaginary part exceeds the simple number: Some(false)
    test(
        "0.00001+0.00002i",
        20,
        5,
        Up,
        Up,
        "0.00001+0.00002i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        1,
        1,
        Down,
        Up,
        "8.0E-6+0.00002i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        5,
        10,
        Down,
        Floor,
        "f.8E-6+0.00001ff8i",
        Less,
        Less,
    );
    // - the imaginary part exceeds the simple number: Some(true)
    test(
        "0.08+0.08i",
        20,
        5,
        Down,
        Up,
        "0.07ff55+0.088i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        1,
        1,
        Up,
        Up,
        "4.0E-10-8.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.0002+0.0001i",
        1,
        1,
        Up,
        Floor,
        "0.0004+0.0001i",
        Greater,
        Less,
    );
    // - the imaginary part is not close enough to a simple number
    test("0.48+0.4i", 1, 1, Up, Floor, "0.8+0.4i", Greater, Less);
    test(
        "0.48+0.4i",
        40,
        64,
        Floor,
        Up,
        "0.46af5f580e8+0.41db600ed2bc9fa9i",
        Less,
        Greater,
    );
    test(
        "0.48+0.4i",
        5,
        10,
        Ceiling,
        Up,
        "0.48+0.41ei",
        Greater,
        Greater,
    );
    // - the imaginary part is replaced: false
    test(
        "0.08+0.08i",
        20,
        5,
        Down,
        Up,
        "0.07ff55+0.088i",
        Less,
        Greater,
    );
    test(
        "0.00008+0.0000ddb3d742di",
        20,
        5,
        Up,
        Down,
        "0.00008+0.0000d8i",
        Greater,
        Less,
    );
    test(
        "0.00008+0.0000ddb3d742c2655i",
        1,
        1,
        Up,
        Down,
        "0.00008+0.00008i",
        Greater,
        Less,
    );
    // - the imaginary part is replaced: true
    test(
        "3.0E-10-5.0E-10i",
        1,
        1,
        Up,
        Up,
        "4.0E-10-8.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        20,
        5,
        Up,
        Up,
        "0.00001+0.00002i",
        Greater,
        Greater,
    );
    test(
        "0.0002+0.0001i",
        1,
        1,
        Up,
        Floor,
        "0.0004+0.0001i",
        Greater,
        Less,
    );
}

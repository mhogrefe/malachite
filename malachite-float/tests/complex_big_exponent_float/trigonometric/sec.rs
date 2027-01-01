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
    complex_big_exponent_float_cosh_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sec_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sec_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sec_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sec_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.062-0.031i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.12-0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.062-0.062i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.12-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.12-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.062-0.042700778128204668913108705939095i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.12-0.04270077812820466891310870593914i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.062-0.04270077812820466891310870593914i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.12-0.042700778128204668913108705939095i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.12-0.04270077812820466891310870593914i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.12440097609635104624239841658304-0.031i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.1244009760963510462423984165831-0.062i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.12440097609635104624239841658304-0.062i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.1244009760963510462423984165831-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.1244009760963510462423984165831-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.12440097-0.042700778128204664i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.124401-0.042700778128204671i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.12440097-0.042700778128204671i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.124401-0.042700778128204664i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.12440097-0.042700778128204671i",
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
    test("1.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.852", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.852", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "1.852", Greater, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "1.852", Greater, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.6484", Greater, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "0.6484", Greater, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49854-0.594i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49854+0.562i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-2.4023", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.4023",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0098",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4131-0.719i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "-2.4023", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.95020-0.242i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0-1.01e-60i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "1.1387", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.03625+0.00513i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.74121+0.344i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.74512-0.22i",
        Greater,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "0.266", Less, Equal);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "0.266", Less, Equal);
    test("NaN+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "1.086-0.148i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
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
    test("-Infinity*i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("1.0+Infinity*i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN+2.0i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0", 10, 1, Floor, Exact, "-2.406", Less, Equal);
    test("2.0i", 10, 1, Floor, Exact, "0.266", Less, Equal);
}

#[test]
fn test_sec_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sec_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sec_prec_ref(prec_re, prec_im),
                x.sec_prec(prec_re, prec_im),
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
        "0.12-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.12-0.04270077812820466891310870593914i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.1244009760963510462423984165831-0.031i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.12440097-0.042700778128204671i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity", 10, 5, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.0", 10, 5, "1.852", Greater, Equal);
    test("1.0-0.0i", 10, 5, "1.852", Greater, Equal);
    test("-1.0", 10, 5, "1.852", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "1.852", Greater, Equal);
    test("1.0i", 10, 5, "0.6484", Greater, Equal);
    test("-1.0i", 10, 5, "0.6484", Greater, Equal);
    test("-1.0+1.0i", 10, 5, "0.49854-0.594i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.49854+0.594i", Greater, Greater);
    test("-2.0", 10, 5, "-2.4023", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-2.4023", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-1.0098", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-0.4131-0.688i", Greater, Greater);
    test("2.0", 10, 5, "-2.4023", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.95020-0.242i", Greater, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0-1.01e-60i", Greater, Less);
    test("-0.5", 10, 5, "1.1387", Less, Equal);
    test("3.0+4.0i", 10, 5, "-0.03625+0.00513i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.74121+0.359i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "0.74512-0.22i", Greater, Less);
    test("-0.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "0.266", Less, Equal);
    test("0.0-2.0i", 10, 5, "0.266", Less, Equal);
    test("NaN+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "1.086-0.148i", Greater, Less);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sec_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec(0, 10);
}

#[test]
#[should_panic]
fn sec_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sec_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sec_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec(10, 0);
}

#[test]
#[should_panic]
fn sec_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sec_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sec_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.sec_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sec_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sec_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .sec_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).sec_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - sec(x) = sech(ix)
    let ix = ComplexBigExponentFloat {
        real: -&x.imaginary,
        imaginary: x.real.clone(),
    };
    let (z_alt, o_re_alt, o_im_alt) = ix.sech_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.real == 0u32 {
        let (y, o) = x.imaginary.sech_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.imaginary == 0u32 {
        let (y, o) = x.real.sec_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sec_gaussian_rational_prec_round(
            q, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn sec_prec_round_properties() {
    complex_big_exponent_float_cosh_part_precs_and_rms_gen().test_properties(sec_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sec_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sec_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sec_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sec_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sec_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sec_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(sec_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sec_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sec_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sec_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+1.ff8E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+1.ff8E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+2.01E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+2.01E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+2.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+5.feE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+5.feE-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+6.02E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+6.02E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+1.008E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0+1.008E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1+1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.d+2.e2E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.e+2.e1E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.d+2.e2E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.e+2.e1E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.e+2.e2E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.a+7.e6E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.a8+7.e4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.a+7.e6E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.a8+7.e4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.a8+7.e6E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Equal,
    );
    test("1.0E-10000000000000000000000", Down, Up, "1.0", Less, Equal);
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.1",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Floor,
        Ceiling,
        "0.e+6.9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Ceiling,
        Floor,
        "0.e8+6.8eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Down,
        Up,
        "0.e+6.9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Up,
        Down,
        "0.e8+6.8eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Nearest,
        Nearest,
        "0.e+6.8eE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.f8+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "0.f8+1.0E-10i", Less, Greater);
    test("0.00001+0.00001i", Up, Down, "1.0+f.fcE-11i", Greater, Less);
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "0.f8+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "1.0+1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "0.f8+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "1.0+1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "0.f8+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "1.0+1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "1.0-f.0E-20i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "1.1-f.04E-20i",
        Greater,
        Less,
    );
    test("-5.0E-10+3.0E-10i", Down, Up, "1.0-f.04E-20i", Less, Less);
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "1.1-f.0E-20i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "1.0-f.0E-20i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "1.0+2.01E-10i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "1.1+2.0E-10i",
        Greater,
        Less,
    );
    test("0.00002+0.00001i", Down, Up, "1.0+2.01E-10i", Less, Greater);
    test("0.00002+0.00001i", Up, Down, "1.1+2.0E-10i", Greater, Less);
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "1.0+2.0E-10i",
        Less,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.7c+0.978i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.8+0.974i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.7c+0.978i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.8+0.974i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.8+0.974i", Greater, Less);
    test("1.0", Floor, Ceiling, "1.d", Less, Equal);
    test("1.0", Ceiling, Floor, "1.e", Greater, Equal);
    test("1.0", Down, Up, "1.d", Less, Equal);
    test("1.0", Up, Down, "1.e", Greater, Equal);
    test("1.0", Nearest, Nearest, "1.e", Greater, Equal);
    test("1.8i", Floor, Ceiling, "0.6c", Less, Equal);
    test("1.8i", Ceiling, Floor, "0.7", Greater, Equal);
    test("1.8i", Down, Up, "0.6c", Less, Equal);
    test("1.8i", Up, Down, "0.7", Greater, Equal);
    test("1.8i", Nearest, Nearest, "0.6c", Less, Equal);
    test("3.0+4.0i", Floor, Ceiling, "-0.098+0.01528i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "-0.09+0.0152i", Greater, Less);
    test("3.0+4.0i", Down, Up, "-0.09+0.01528i", Greater, Greater);
    test("3.0+4.0i", Up, Down, "-0.098+0.0152i", Less, Less);
    test(
        "3.0+4.0i",
        Nearest,
        Nearest,
        "-0.098+0.01528i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "3.6E-6051102+5.62E-6051102i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "3.8E-6051102+5.6E-6051102i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "3.6E-6051102+5.62E-6051102i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "3.8E-6051102+5.6E-6051102i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "3.8E-6051102+5.62E-6051102i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Floor,
        Ceiling,
        "f.0E-479417659432418521236688814732512928-f.3cE-479417659432428521236688814732512928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Ceiling,
        Floor,
        "f.8E-479417659432418521236688814732512928-f.4E-479417659432428521236688814732512928i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Down,
        Up,
        "f.0E-479417659432418521236688814732512928-f.4E-479417659432428521236688814732512928i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Up,
        Down,
        "f.8E-479417659432418521236688814732512928-f.3cE-479417659432428521236688814732512928i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Nearest,
        Nearest,
        "f.0E-479417659432418521236688814732512928-f.4E-479417659432428521236688814732512928i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "0.e-6.8eE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "0.e8-6.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "0.e-6.9E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "0.e8-6.8eE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "0.e-6.8eE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+100.0i",
        Floor,
        Ceiling,
        "6.cE-93+a.b8E-93i",
        Less,
        Greater,
    );
    test(
        "1.0+100.0i",
        Ceiling,
        Floor,
        "7.0E-93+a.b4E-93i",
        Greater,
        Less,
    );
    test("1.0+100.0i", Down, Up, "6.cE-93+a.b8E-93i", Less, Greater);
    test("1.0+100.0i", Up, Down, "7.0E-93+a.b4E-93i", Greater, Less);
    test(
        "1.0+100.0i",
        Nearest,
        Nearest,
        "7.0E-93+a.b8E-93i",
        Greater,
        Greater,
    );
    test(
        "0.8+100.0i",
        Floor,
        Ceiling,
        "b.0E-93+6.1cE-93i",
        Less,
        Greater,
    );
    test(
        "0.8+100.0i",
        Ceiling,
        Floor,
        "b.8E-93+6.1aE-93i",
        Greater,
        Less,
    );
    test("0.8+100.0i", Down, Up, "b.0E-93+6.1cE-93i", Less, Greater);
    test("0.8+100.0i", Up, Down, "b.8E-93+6.1aE-93i", Greater, Less);
    test(
        "0.8+100.0i",
        Nearest,
        Nearest,
        "b.0E-93+6.1aE-93i",
        Less,
        Less,
    );
    test(
        "2.0+100.0i",
        Floor,
        Ceiling,
        "-5.8E-93+b.94E-93i",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Ceiling,
        Floor,
        "-5.4E-93+b.9E-93i",
        Greater,
        Less,
    );
    test(
        "2.0+100.0i",
        Down,
        Up,
        "-5.4E-93+b.94E-93i",
        Greater,
        Greater,
    );
    test("2.0+100.0i", Up, Down, "-5.8E-93+b.9E-93i", Less, Less);
    test(
        "2.0+100.0i",
        Nearest,
        Nearest,
        "-5.4E-93+b.94E-93i",
        Greater,
        Greater,
    );
    test(
        "3.0+100.0i",
        Floor,
        Ceiling,
        "-d.0E-93+1.ccE-93i",
        Less,
        Greater,
    );
    test(
        "3.0+100.0i",
        Ceiling,
        Floor,
        "-c.8E-93+1.cb8E-93i",
        Greater,
        Less,
    );
    test(
        "3.0+100.0i",
        Down,
        Up,
        "-c.8E-93+1.ccE-93i",
        Greater,
        Greater,
    );
    test("3.0+100.0i", Up, Down, "-d.0E-93+1.cb8E-93i", Less, Less);
    test(
        "3.0+100.0i",
        Nearest,
        Nearest,
        "-c.8E-93+1.ccE-93i",
        Greater,
        Greater,
    );
    test(
        "1.0-100.0i",
        Floor,
        Ceiling,
        "6.cE-93-a.b4E-93i",
        Less,
        Greater,
    );
    test(
        "1.0-100.0i",
        Ceiling,
        Floor,
        "7.0E-93-a.b8E-93i",
        Greater,
        Less,
    );
    test("1.0-100.0i", Down, Up, "6.cE-93-a.b8E-93i", Less, Less);
    test(
        "1.0-100.0i",
        Up,
        Down,
        "7.0E-93-a.b4E-93i",
        Greater,
        Greater,
    );
    test(
        "1.0-100.0i",
        Nearest,
        Nearest,
        "7.0E-93-a.b8E-93i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Floor,
        Ceiling,
        "c.8E-93-1.1fE-101i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Ceiling,
        Floor,
        "d.0E-93-1.1f8E-101i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Down,
        Up,
        "c.8E-93-1.1f8E-101i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Up,
        Down,
        "d.0E-93-1.1fE-101i",
        Greater,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Nearest,
        Nearest,
        "c.8E-93-1.1fE-101i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Floor,
        Ceiling,
        "1.eE-26+0.dai",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Ceiling,
        Floor,
        "1.fE-26+0.d9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Down,
        Up,
        "1.eE-26+0.dai",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Up,
        Down,
        "1.fE-26+0.d9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Nearest,
        Nearest,
        "1.fE-26+0.d9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Floor,
        Ceiling,
        "1.bE-22+1.0E+2i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Ceiling,
        Floor,
        "1.cE-22+ff.ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Down,
        Up,
        "1.bE-22+1.0E+2i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Up,
        Down,
        "1.cE-22+ff.ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Nearest,
        Nearest,
        "1.cE-22+1.0E+2i",
        Greater,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Floor,
        Ceiling,
        "1.bE-6-f.fcE+9i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Ceiling,
        Floor,
        "1.cE-6-1.0E+10i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Down,
        Up,
        "1.bE-6-1.0E+10i",
        Less,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Up,
        Down,
        "1.cE-6-f.fcE+9i",
        Greater,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Nearest,
        Nearest,
        "1.cE-6-1.0E+10i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Floor,
        Ceiling,
        "0.f8-d.cE-36i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Ceiling,
        Floor,
        "1.0-d.c4E-36i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Down,
        Up,
        "0.f8-d.c4E-36i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Up,
        Down,
        "1.0-d.cE-36i",
        Greater,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Nearest,
        Nearest,
        "1.0-d.cE-36i",
        Greater,
        Greater,
    );
    test(
        "6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+6.8E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+6.7eE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+6.8E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+6.7eE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.8E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "6.9E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+6.9E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "6.9E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+6.8eE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "6.9E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+6.9E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "6.9E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+6.8eE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "6.9E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+6.9E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+9.3E-20000000000000000000001i",
        Floor,
        Ceiling,
        "1.0+9.34E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+9.3E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.1+9.3E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+9.3E-20000000000000000000001i",
        Down,
        Up,
        "1.0+9.34E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+9.3E-20000000000000000000001i",
        Up,
        Down,
        "1.1+9.3E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+9.3E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0+9.3E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+9.4E-20000000000000000000001i",
        Floor,
        Ceiling,
        "1.0+9.44E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+9.4E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.1+9.4E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+9.4E-20000000000000000000001i",
        Down,
        Up,
        "1.0+9.44E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+9.4E-20000000000000000000001i",
        Up,
        Down,
        "1.1+9.4E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+9.4E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0+9.4E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-6.7eE-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-6.8E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-6.8E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-6.7eE-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-6.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-6.8E-30000000000000000000001i",
        Greater,
        Less,
    );
    test("0.0", Floor, Ceiling, "1.0", Equal, Equal);
    test("0.0", Ceiling, Floor, "1.0", Equal, Equal);
    test("0.0", Down, Up, "1.0", Equal, Equal);
    test("0.0", Up, Down, "1.0", Equal, Equal);
    test("0.0", Nearest, Nearest, "1.0", Equal, Equal);
}

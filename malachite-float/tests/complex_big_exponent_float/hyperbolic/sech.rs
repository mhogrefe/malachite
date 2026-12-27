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
    complex_big_exponent_float_cosh_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sech_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sech_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sech_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sech_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "-2.0+0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-1.0+0.12i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-1.0+0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-2.0+0.12i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-1.0+0.12i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-2.0+0.14735347195349645669487320212137i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-1.0+0.1473534719534964566948732021212i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-1.0+0.14735347195349645669487320212137i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-2.0+0.1473534719534964566948732021212i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-1.0+0.14735347195349645669487320212137i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-1.0172310881761922479971372119822+0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-1.017231088176192247997137211981+0.12i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-1.017231088176192247997137211981+0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-1.0172310881761922479971372119822+0.12i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-1.0172310881761922479971372119822+0.12i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-1.0172329+0.14735347195349646i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-1.017231+0.14735347195349643i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-1.017231+0.14735347195349646i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-1.0172329+0.14735347195349643i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-1.017231+0.14735347195349646i",
        Greater,
        Greater,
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
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.6484", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.6484", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.6484", Greater, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.6484", Greater, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.852", Greater, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "1.852", Greater, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49854+0.562i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49854-0.594i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.266", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "0.266", Less, Equal);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.09937",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15112+0.227i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.266", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.95020+0.234i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0+9.72e-61i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.8867", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.065308+0.0742i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.90137-0.531i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.152+0.453i",
        Greater,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN",
        Equal,
        Equal,
    );
    test("0.0-Infinity*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.4023",
        Greater,
        Equal,
    );
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-2.4023", Greater, Equal);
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
        "0.9023+0.105i",
        Less,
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
    test("Infinity", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0", 10, 1, Floor, Exact, "0.266", Less, Equal);
    test("2.0i", 10, 1, Floor, Exact, "-2.406", Less, Equal);
}

#[test]
fn test_sech_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sech_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sech_prec_ref(prec_re, prec_im),
                x.sech_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-1.0+0.12i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-1.0+0.14735347195349645669487320212137i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-1.0172310881761922479971372119822+0.12i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-1.017231+0.14735347195349646i",
        Greater,
        Greater,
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
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.0", 10, 5, "0.6484", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.6484", Greater, Equal);
    test("-1.0", 10, 5, "0.6484", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "0.6484", Greater, Equal);
    test("1.0i", 10, 5, "1.852", Greater, Equal);
    test("-1.0i", 10, 5, "1.852", Greater, Equal);
    test("-1.0+1.0i", 10, 5, "0.49854+0.594i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "0.49854-0.594i", Greater, Less);
    test("-2.0", 10, 5, "0.266", Less, Equal);
    test("-2.0-0.0i", 10, 5, "0.266", Less, Equal);
    test("-3.0-0.0i", 10, 5, "0.09937", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "0.15112+0.227i", Less, Less);
    test("2.0", 10, 5, "0.266", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.95020+0.242i", Greater, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0+1.01e-60i", Greater, Greater);
    test("-0.5", 10, 5, "0.8867", Less, Equal);
    test("3.0+4.0i", 10, 5, "-0.065308+0.0742i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.90137-0.531i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "1.152+0.469i", Greater, Greater);
    test("-0.0+Infinity*i", 10, 5, "NaN", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "-2.4023", Greater, Equal);
    test("0.0-2.0i", 10, 5, "-2.4023", Greater, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "0.9023+0.105i", Less, Less);
}

#[test]
#[should_panic]
fn sech_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sech_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sech_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sech_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sech_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec(0, 10);
}

#[test]
#[should_panic]
fn sech_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sech_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sech_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec(10, 0);
}

#[test]
#[should_panic]
fn sech_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sech_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sech_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sech_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.sech_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sech_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sech_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .sech_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).sech_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.sech_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.sec_prec_round_ref(prec_re, rm_re);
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
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::sech_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn sech_prec_round_properties() {
    complex_big_exponent_float_cosh_part_precs_and_rms_gen()
        .test_properties(sech_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sech_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sech_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sech_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sech_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sech_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sech_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(sech_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sech_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sech_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sech_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "0.f8-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-1.ff8E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-2.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-1.ff8E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-2.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-2.01E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-2.01E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-2.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-2.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8-5.feE-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0-6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8-6.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0-5.feE-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-6.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-6.02E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-6.02E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-6.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-6.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Down,
        Up,
        "0.f8+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0+f.fcE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.0E-30000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-1.008E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-1.008E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-1.0E-30000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.d-2.e1E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.e-2.e2E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.d-2.e2E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.e-2.e1E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.e-2.e2E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.a-7.e4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.a8-7.e6E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.a-7.e6E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.a8-7.e4E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.a8-7.e6E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "0.f8",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Equal,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e-6.8eE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.e8-6.9E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e-6.9E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.e8-6.8eE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.e-6.8eE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test("0.00001+0.00001i", Down, Up, "0.f8-1.0E-10i", Less, Less);
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "1.0-f.fcE-11i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "0.f8-1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Ceiling,
        Floor,
        "1.0-1.008E-10i",
        Greater,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Down,
        Up,
        "0.f8-1.008E-10i",
        Less,
        Less,
    );
    test(
        "0.000010000000001+0.00001i",
        Up,
        Down,
        "1.0-1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Ceiling,
        Floor,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Down,
        Up,
        "0.f8-1.0E-10i",
        Less,
        Less,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Up,
        Down,
        "1.0-f.fcE-11i",
        Greater,
        Greater,
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "1.0+f.04E-20i",
        Less,
        Greater,
    );
    test(
        "3.0E-10-5.0E-10i",
        Ceiling,
        Floor,
        "1.1+f.0E-20i",
        Greater,
        Less,
    );
    test("3.0E-10-5.0E-10i", Down, Up, "1.0+f.04E-20i", Less, Greater);
    test("3.0E-10-5.0E-10i", Up, Down, "1.1+f.0E-20i", Greater, Less);
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "1.0+f.0E-20i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "1.0-2.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Ceiling,
        Floor,
        "1.1-2.01E-10i",
        Greater,
        Less,
    );
    test("0.00001+0.00002i", Down, Up, "1.0-2.01E-10i", Less, Less);
    test(
        "0.00001+0.00002i",
        Up,
        Down,
        "1.1-2.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "1.0-2.0E-10i",
        Less,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.7c-0.974i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.8-0.978i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.7c-0.978i", Less, Less);
    test("1.0+1.0i", Up, Down, "0.8-0.974i", Greater, Greater);
    test("1.0+1.0i", Nearest, Nearest, "0.8-0.974i", Greater, Greater);
    test("1.0i", Floor, Ceiling, "1.d", Less, Equal);
    test("1.0i", Ceiling, Floor, "1.e", Greater, Equal);
    test("1.0i", Down, Up, "1.d", Less, Equal);
    test("1.0i", Up, Down, "1.e", Greater, Equal);
    test("1.0i", Nearest, Nearest, "1.e", Greater, Equal);
    test("1.8", Floor, Ceiling, "0.6c", Less, Equal);
    test("1.8", Ceiling, Floor, "0.7", Greater, Equal);
    test("1.8", Down, Up, "0.6c", Less, Equal);
    test("1.8", Up, Down, "0.7", Greater, Equal);
    test("1.8", Nearest, Nearest, "0.6c", Less, Equal);
    test("4.0+3.0i", Floor, Ceiling, "-0.098-0.0152i", Less, Greater);
    test("4.0+3.0i", Ceiling, Floor, "-0.09-0.01528i", Greater, Less);
    test("4.0+3.0i", Down, Up, "-0.09-0.01528i", Greater, Less);
    test("4.0+3.0i", Up, Down, "-0.098-0.0152i", Less, Greater);
    test("4.0+3.0i", Nearest, Nearest, "-0.098-0.01528i", Less, Less);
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
        "f.0E-479417659432418521236688814732512928+f.4E-479417659432428521236688814732512928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "f.8E-479417659432418521236688814732512928+f.3cE-479417659432428521236688814732512928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.0E-479417659432418521236688814732512928+f.4E-479417659432428521236688814732512928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Up,
        Down,
        "f.8E-479417659432418521236688814732512928+f.3cE-479417659432428521236688814732512928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "f.0E-479417659432418521236688814732512928+f.4E-479417659432428521236688814732512928i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e+6.9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.e8+6.8eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e+6.9E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.e8+6.8eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.e+6.8eE-10000000000000000000001i",
        Less,
        Less,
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
        "6.cE-93+a.b8E-93i",
        Less,
        Greater,
    );
    test(
        "-100.0+1.0i",
        Ceiling,
        Floor,
        "7.0E-93+a.b4E-93i",
        Greater,
        Less,
    );
    test("-100.0+1.0i", Down, Up, "6.cE-93+a.b8E-93i", Less, Greater);
    test("-100.0+1.0i", Up, Down, "7.0E-93+a.b4E-93i", Greater, Less);
    test(
        "-100.0+1.0i",
        Nearest,
        Nearest,
        "7.0E-93+a.b8E-93i",
        Greater,
        Greater,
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
        "1.eE-26-0.d9ci",
        Less,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.fE-26-0.dai",
        Greater,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.eE-26-0.dai",
        Less,
        Less,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.fE-26-0.d9ci",
        Greater,
        Greater,
    );
    test(
        "1.0+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.fE-26-0.d9ci",
        Greater,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.bE-22-ff.ci",
        Less,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.cE-22-1.0E+2i",
        Greater,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.bE-22-1.0E+2i",
        Less,
        Less,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.cE-22-ff.ci",
        Greater,
        Greater,
    );
    test(
        "0.01+1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.cE-22-1.0E+2i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Floor,
        Ceiling,
        "1.bE-6+1.0E+10i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Ceiling,
        Floor,
        "1.cE-6+f.fcE+9i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Down,
        Up,
        "1.bE-6+1.0E+10i",
        Less,
        Greater,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Up,
        Down,
        "1.cE-6+f.fcE+9i",
        Greater,
        Less,
    );
    test(
        "0.0000000001-1.921fb54442d18469898cc517i",
        Nearest,
        Nearest,
        "1.cE-6+1.0E+10i",
        Greater,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Floor,
        Ceiling,
        "0.f8+d.c4E-36i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Ceiling,
        Floor,
        "1.0+d.cE-36i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Down,
        Up,
        "0.f8+d.c4E-36i",
        Less,
        Greater,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Up,
        Down,
        "1.0+d.cE-36i",
        Greater,
        Less,
    );
    test(
        "0.0000000001+c.90fdaa22168c234c4c6628b8i",
        Nearest,
        Nearest,
        "1.0+d.cE-36i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8-6.7eE-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.0-6.8E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Down,
        Up,
        "0.f8-6.8E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Up,
        Down,
        "1.0-6.7eE-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.8E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0-6.8E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8-6.8eE-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.0-6.9E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Down,
        Up,
        "0.f8-6.9E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Up,
        Down,
        "1.0-6.8eE-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+6.9E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0-6.9E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-9.3E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-9.34E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-9.34E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-9.3E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "9.3E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-9.3E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-9.4E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-9.44E-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-9.44E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-9.4E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "9.4E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-9.4E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8+6.8E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Ceiling,
        Floor,
        "1.0+6.7eE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Down,
        Up,
        "0.f8+6.8E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Up,
        Down,
        "1.0+6.7eE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-6.8E-20000000000000000000001i",
        Nearest,
        Nearest,
        "1.0+6.8E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test("0.0", Floor, Ceiling, "1.0", Equal, Equal);
    test("0.0", Ceiling, Floor, "1.0", Equal, Equal);
    test("0.0", Down, Up, "1.0", Equal, Equal);
    test("0.0", Up, Down, "1.0", Equal, Equal);
    test("0.0", Nearest, Nearest, "1.0", Equal, Equal);
}

// Inputs that reach each branch of the computation.
#[test]
fn sech_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sech_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sech_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - a is 0
    test("1.0i", 5, 10, Ceiling, Up, "1.e", Greater, Equal);
    // - b is 0
    test("1.0", 5, 10, Nearest, Nearest, "0.a8", Greater, Equal);
    // - a and b are 0
    test("0.0", 5, 10, Floor, Exact, "1.0", Equal, Equal);
    // - a and b are tiny, and the real part is slightly closer to 0 than 1, although |a| = |b|
    test(
        "0.00001+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test("0.08+0.08i", 1, 1, Ceiling, Up, "1.0-0.004i", Greater, Less);
    test(
        "0.00001+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    // - a and b are tiny, and the imaginary part is slightly closer to 0 than -ab, although |a| =
    //   |b|
    test(
        "0.00001+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.fffff-1.0E-10i",
        Less,
        Less,
    );
    test(
        "0.08+0.08i",
        200,
        3,
        Nearest,
        Nearest,
        "0.fffff2aaab375d70103825836bdf9ab430754ef0e2655973af-0.004i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "0.ffffffffffffffffffff2aaaaaaaaaaaaaaaaaab375d75d75d-1.0E-10i",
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
        "1.0-1.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00002i",
        40,
        64,
        Ceiling,
        Up,
        "1.0000000002-2.0000000005000004E-10i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        40,
        64,
        Ceiling,
        Up,
        "0.ffffffffff-1.fffffffffb000002E-10i",
        Greater,
        Less,
    );
    // - a and b are tiny, but a part is not close enough to 1 or -ab for the precision
    test(
        "0.00001+0.00001i",
        3,
        200,
        Floor,
        Floor,
        "0.e-f.fffffffffffffffffff527d27d27d27d27d27d2ef34dc8c5dE-11i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00002i",
        200,
        3,
        Nearest,
        Nearest,
        "1.00000000017ffffffffe8aaaaaaaa0c1111110fef6d00d00cc-2.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        200,
        3,
        Nearest,
        Nearest,
        "0.fffffffffe7ffffffffe8aaaaaaab494444444322a03403407-2.0E-10i",
        Greater,
        Less,
    );
    // - a and b are tiny, and the real part is slightly farther from 0 than 1
    test(
        "0.00001+0.00002i",
        1,
        1,
        Ceiling,
        Up,
        "2.0-4.0E-10i",
        Greater,
        Less,
    );
    test(
        "-0.00001+0.00002i",
        1,
        1,
        Ceiling,
        Up,
        "2.0+4.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.00002i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-2.0E-10i",
        Less,
        Greater,
    );
    // - a and b are tiny, and the imaginary part is slightly farther from 0 than -ab
    test(
        "0.00001+0.00002i",
        20,
        5,
        Floor,
        Floor,
        "1.0-2.2E-10i",
        Less,
        Less,
    );
    test(
        "-0.00001+0.00002i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0+2.0E-10i",
        Less,
        Less,
    );
    test(
        "-0.00001+0.00002i",
        20,
        5,
        Floor,
        Floor,
        "1.0+2.0E-10i",
        Less,
        Less,
    );
    // - a and b are tiny, and the real part is slightly closer to 0 than 1
    test(
        "0.00002+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0-2.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-2.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        20,
        5,
        Floor,
        Floor,
        "0.fffff-2.0E-10i",
        Less,
        Less,
    );
    // - a and b are tiny, and the imaginary part is slightly closer to 0 than -ab
    test(
        "0.00002+0.00001i",
        1,
        1,
        Ceiling,
        Up,
        "1.0-2.0E-10i",
        Greater,
        Less,
    );
    // - a and b are tiny, and |b| is only slightly greater than |a|
    test(
        "0.00001+0.000010000000001i",
        1,
        1,
        Ceiling,
        Up,
        "2.0-2.0E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        20,
        5,
        Floor,
        Floor,
        "1.0-1.1E-10i",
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
        "0.8-0.974i",
        Greater,
        Greater,
    );
}

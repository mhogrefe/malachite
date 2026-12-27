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
    complex_big_exponent_float_sinh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sin_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sin_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "2.0-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0-8.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0-4.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0-7.128884606524257276854319191062i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0-7.1288846065242572768543191910684i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0-7.1288846065242572768543191910684i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0-7.128884606524257276854319191062i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-7.1288846065242572768543191910684i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.4899924949717013812485298156481-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.489992494971701381248529815651-8.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.4899924949717013812485298156481-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.489992494971701381248529815651-4.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.4899924949717013812485298156481-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.48999-7.1288846065242568i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.4899940-7.1288846065242577i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.48999-7.1288846065242577i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.4899940-7.1288846065242568i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.4899940-7.1288846065242577i",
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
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
        "NaN+Infinity*i",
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
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.8418", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.8418", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-0.8418", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-0.8418", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.12i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-1.19i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988+0.62i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988-0.656i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.90918", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.1411",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.402-0.50i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.90918", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.5410-0.469i",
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
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.4795", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.8555-28.0i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.7891+0.719i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.5332+0.812i",
        Less,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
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
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "3.62i", Equal, Less);
    test("0.0-2.0i", 10, 5, Nearest, Floor, "-3.75i", Equal, Less);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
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
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-0.49463+0.22i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 1, Exact, Floor, "2.0i", Equal, Less);
    test("2.0", 10, 1, Floor, Exact, "0.90918", Less, Equal);
}

#[test]
fn test_sin_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sin_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sin_prec_ref(prec_re, prec_im),
                x.sin_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0-8.0i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0-7.1288846065242572768543191910684i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.4899924949717013812485298156481-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.4899940-7.1288846065242577i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "0.8418", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.8418", Greater, Equal);
    test("-1.0", 10, 5, "-0.8418", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-0.8418", Less, Equal);
    test("1.0i", 10, 5, "1.19i", Equal, Greater);
    test("-1.0i", 10, 5, "-1.19i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-1.2988+0.62i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-1.2988-0.62i", Less, Greater);
    test("-2.0", 10, 5, "-0.90918", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.90918", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.1411", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-1.402-0.484i", Greater, Greater);
    test("2.0", 10, 5, "0.90918", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.5410-0.453i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.4795", Less, Equal);
    test("3.0+4.0i", 10, 5, "3.8555-27.0i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.7891+0.719i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.5332+0.844i", Less, Greater);
    test("-0.0+Infinity*i", 10, 5, "Infinity*i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "-Infinity*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test(
        "-1.0-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0+2.0i", 10, 5, "3.62i", Equal, Less);
    test("0.0-2.0i", 10, 5, "-3.62i", Equal, Greater);
    test("NaN+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-0.5+0.25i", 10, 5, "-0.49463+0.22i", Less, Less);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec(0, 10);
}

#[test]
#[should_panic]
fn sin_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sin_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sin_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec(10, 0);
}

#[test]
#[should_panic]
fn sin_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sin_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sin_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .sin_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).sin_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - sin(x) = -i sinh(ix)
    let ix = ComplexBigExponentFloat {
        real: -&x.imaginary,
        imaginary: x.real.clone(),
    };
    let (y, o_re_alt, o_im_alt) = ix.sinh_prec_round(prec_im, prec_re, -rm_im, rm_re);
    let z_alt = ComplexBigExponentFloat {
        real: y.imaginary,
        imaginary: -y.real,
    };
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_im_alt, o_re);
    assert_eq!(o_re_alt.reverse(), o_im);
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 {
        let (y, o) = x.real.sin_prec_round_ref(prec_re, rm_re);
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_re, o);
    }
    if x.real == 0u32 {
        let (y, o) = x.imaginary.sinh_prec_round_ref(prec_im, rm_im);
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
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::sin_gaussian_rational_prec_round(
            q, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn sin_prec_round_properties() {
    complex_big_exponent_float_sinh_part_precs_and_rms_gen().test_properties(sin_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sin_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sin_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sin_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sin_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sin_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(sin_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sin_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sin_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sin_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+2.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+2.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.fE-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.0E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2E-10000000000000000000000+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2E-10000000000000000000000+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.2E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Down,
        Up,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Up,
        Down,
        "3.2E-10000000000000000000000+1.ff8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1E-20000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.0E-20000000000000000000000+1.008E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.1E-20000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.d+8.a8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d8+8.a4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.d+8.a8E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.d8+8.a4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.d8+8.a4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.8E-10000000000000000000000+1.2di",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.9E-10000000000000000000000+1.2c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.8E-10000000000000000000000+1.2di",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.9E-10000000000000000000000+1.2c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9E-10000000000000000000000+1.2di",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "f.8E-10000000000000000000001",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.008E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.008E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Floor,
        Ceiling,
        "-1.3E-10000000000000000000000-0.854i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Ceiling,
        Floor,
        "-1.2E-10000000000000000000000-0.858i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Down,
        Up,
        "-1.2E-10000000000000000000000-0.858i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Up,
        Down,
        "-1.3E-10000000000000000000000-0.854i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Nearest,
        Nearest,
        "-1.2E-10000000000000000000000-0.858i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "0.00001+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "0.000011+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "0.00001+0.00001008i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "0.000011+0.00001i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "0.000011+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-5.4E-10+3.0E-10i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "-5.0E-10+2.ffE-10i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Down,
        Up,
        "-5.0E-10+3.0E-10i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "-5.4E-10+2.ffE-10i",
        Less,
        Less,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-5.0E-10+3.0E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.00001f+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "0.00002+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Down,
        Up,
        "0.00001f+0.00001i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Up,
        Down,
        "0.00002+f.fcE-6i",
        Greater,
        Less,
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "0.00002+0.00001i",
        Greater,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "1.4+0.a2ci", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.5+0.a28i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.4+0.a2ci", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.5+0.a28i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.5+0.a28i", Greater, Less);
    test("1.0", Floor, Ceiling, "0.d", Less, Equal);
    test("1.0", Ceiling, Floor, "0.d8", Greater, Equal);
    test("1.0", Down, Up, "0.d", Less, Equal);
    test("1.0", Up, Down, "0.d8", Greater, Equal);
    test("1.0", Nearest, Nearest, "0.d8", Greater, Equal);
    test("1.8i", Floor, Ceiling, "2.22i", Equal, Greater);
    test("1.8i", Ceiling, Floor, "2.21i", Equal, Less);
    test("1.8i", Down, Up, "2.22i", Equal, Greater);
    test("1.8i", Up, Down, "2.21i", Equal, Less);
    test("1.8i", Nearest, Nearest, "2.21i", Equal, Less);
    test("3.0+4.0i", Floor, Ceiling, "3.c-1b.0i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "3.e-1b.08i", Greater, Less);
    test("3.0+4.0i", Down, Up, "3.c-1b.08i", Less, Less);
    test("3.0+4.0i", Up, Down, "3.e-1b.0i", Greater, Greater);
    test("3.0+4.0i", Nearest, Nearest, "3.e-1b.08i", Greater, Less);
    test("1.0E+20+1.0i", Floor, Ceiling, "-1.6+0.9a8i", Less, Greater);
    test("1.0E+20+1.0i", Ceiling, Floor, "-1.5+0.9a4i", Greater, Less);
    test("1.0E+20+1.0i", Down, Up, "-1.5+0.9a8i", Greater, Greater);
    test("1.0E+20+1.0i", Up, Down, "-1.6+0.9a4i", Less, Less);
    test(
        "1.0E+20+1.0i",
        Nearest,
        Nearest,
        "-1.5+0.9a8i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "2.0E+6051101+1.5a8E+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "2.2E+6051101+1.5aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "2.0E+6051101+1.5a8E+6051101i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "2.2E+6051101+1.5aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "2.2E+6051101+1.5aE+6051101i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Floor,
        Ceiling,
        "6.4E+479417659432418521236688814732512926-f.8cE+479417659432418521236688814732512926i",
        Less,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Ceiling,
        Floor,
        "6.8E+479417659432418521236688814732512926-f.9E+479417659432418521236688814732512926i",
        Greater,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Down,
        Up,
        "6.4E+479417659432418521236688814732512926-f.9E+479417659432418521236688814732512926i",
        Less,
        Less,
    );
    test(
        "1.0E+30+1.0E+30i",
        Up,
        Down,
        "6.8E+479417659432418521236688814732512926-f.8cE+479417659432418521236688814732512926i",
        Greater,
        Greater,
    );
    test(
        "1.0E+30+1.0E+30i",
        Nearest,
        Nearest,
        "6.4E+479417659432418521236688814732512926-f.8cE+479417659432418521236688814732512926i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Floor,
        Ceiling,
        "1.0E+479417659432408521236688814732512927-1.0c8E+479417659432418521236688814732512927i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Ceiling,
        Floor,
        "1.1E+479417659432408521236688814732512927-1.0dE+479417659432418521236688814732512927i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Down,
        Up,
        "1.0E+479417659432408521236688814732512927-1.0dE+479417659432418521236688814732512927i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Up,
        Down,
        "1.1E+479417659432408521236688814732512927-1.0c8E+479417659432418521236688814732512927i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Nearest,
        Nearest,
        "1.1E+479417659432408521236688814732512927-1.0c8E+479417659432418521236688814732512927i",
        Greater,
        Greater,
    );
}

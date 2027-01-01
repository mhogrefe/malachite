// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, PowerOf2};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_pair_gen_var_1,
    complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4,
    complex_big_exponent_float_pair_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_div_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let y = ComplexBigExponentFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .div_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.div_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.div_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let mut z = x.clone();
        assert_eq!(
            z.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Floor,
        Ceiling,
        "-1.0-0.4120970i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Ceiling,
        Down,
        "-0.50-0.4120970i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Down,
        Up,
        "-0.50-0.41209745i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Up,
        Nearest,
        "-1.0-0.4120970i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Nearest,
        Floor,
        "-0.50-0.41209745i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Floor,
        Ceiling,
        "-0.68066-0.38i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Ceiling,
        Down,
        "-0.6797-0.38i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Down,
        Up,
        "-0.6797-0.44i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Up,
        Nearest,
        "-0.68066-0.44i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Nearest,
        Floor,
        "-0.6797-0.44i",
        Greater,
        Less,
    );
    test(
        "5.0+5.0i", "1.0+3.0i", 1, 1, Exact, Exact, "2.0-1.0i", Equal, Equal,
    );
    test(
        "5.5+5.0i", "1.0+3.0i", 1, 1, Floor, Ceiling, "2.0-1.0i", Less, Greater,
    );
    test(
        "Infinity+NaN*i",
        "1.0+2.0i",
        1,
        1,
        Exact,
        Exact,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        "Infinity+NaN*i",
        1,
        1,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "1.5-2.0i", 1, 1, Floor, Floor, "0.0", Equal, Equal);
    test(
        "1.0+1.0i", "1.0+1.0i", 1, 1, Exact, Floor, "1.0", Equal, Equal,
    );
    test(
        "1.0+1.0i", "1.0-1.0i", 1, 1, Floor, Exact, "1.0i", Equal, Equal,
    );
    test(
        "1.0e100-1.0e-100i",
        "1.0e100-1.0e-100i",
        1,
        1,
        Exact,
        Exact,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "3.0+1.0i", "1.0", 1, 1, Nearest, Exact, "4.0+1.0i", Greater, Equal,
    );
    test(
        "3.0+1.0i", "1.0i", 1, 1, Exact, Nearest, "1.0-4.0i", Equal, Less,
    );
    test("1.0", "0.0", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_div_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let y = ComplexBigExponentFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone().div_prec(y.clone(), prec_re, prec_im),
                x.clone().div_prec_val_ref(&y, prec_re, prec_im),
                x.div_prec_ref_val(y.clone(), prec_re, prec_im),
                x.div_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.div_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            let mut z = x.clone();
            assert_eq!(
                z.div_prec_assign_ref(&y, prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        "-0.50-0.4120970i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        "-0.6797-0.44i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        100,
        1,
        "-0.6797471250815913493186238734010-0.50i",
        Less,
        Less,
    );
    test("5.0+5.0i", "1.0+3.0i", 1, 1, "2.0-1.0i", Equal, Equal);
    test("5.5+5.0i", "1.0+3.0i", 1, 1, "2.0-1.0i", Less, Greater);
    test(
        "Infinity+NaN*i",
        "1.0+2.0i",
        1,
        1,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("1.0+2.0i", "Infinity+NaN*i", 1, 1, "0.0", Equal, Equal);
    test("0.0", "1.5-2.0i", 1, 1, "0.0", Equal, Equal);
    test("1.0+1.0i", "1.0+1.0i", 1, 1, "1.0", Equal, Equal);
    test("1.0+1.0i", "1.0-1.0i", 1, 1, "1.0i", Equal, Equal);
    test(
        "1.0e100-1.0e-100i",
        "1.0e100-1.0e-100i",
        1,
        1,
        "1.0",
        Equal,
        Equal,
    );
    test("3.0+1.0i", "1.0", 1, 1, "4.0+1.0i", Greater, Equal);
    test("3.0+1.0i", "1.0i", 1, 1, "1.0-4.0i", Equal, Less);
    test("1.0", "0.0", 1, 1, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn div_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec(y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_val_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_val(y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign(y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_assign_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec(y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_val_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_val(y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign(y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_assign_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign_ref(&y, 5, 0);
}

fn div_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .div_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.div_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.div_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary, &y.real, &y.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) && q != 0u32
    {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
            p / q,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn div_prec_round_properties() {
    complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4()
        .test_properties(div_prec_round_helper);

    // - large values
    complex_big_exponent_float_pair_part_precs_and_rms_gen_var_4()
        .test_properties_with_config(&large_config(), div_prec_round_helper);
}

fn div_prec_helper(
    (x, y, prec_re, prec_im): (ComplexBigExponentFloat, ComplexBigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().div_prec(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.clone().div_prec_val_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.div_prec_ref_val(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.div_prec_assign(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.div_prec_assign_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    // - dividing the conjugates gives the conjugate of the quotient, except that a zero part may
    //   have a
    // different sign
    let (w, p_re, p_im) = (&x)
        .conjugate()
        .div_prec((&y).conjugate(), prec_re, prec_im);
    let same = |a: &BigExponentFloat, b: &BigExponentFloat| a == b || a.is_nan() && b.is_nan();
    if x.real.is_finite() && x.imaginary.is_finite() {
        assert!(same(&z.real, &w.real) && same(&z.imaginary, &-&w.imaginary));
        assert_eq!((o_re, o_im.reverse()), (p_re, p_im));
    }
    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary, &y.real, &y.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) && q != 0u32
    {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec(p / q, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn div_prec_properties() {
    complex_big_exponent_float_pair_part_precs_gen().test_properties(div_prec_helper);

    // - large values
    complex_big_exponent_float_pair_part_precs_gen()
        .test_properties_with_config(&large_config(), div_prec_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

// The algorithm in section G.5.1 of the C99 standard, without the scaling, which is only needed to
// avoid overflow and underflow.
fn c99_div((mut a, mut b): (f64, f64), (mut c, mut d): (f64, f64)) -> (f64, f64) {
    let denominator = c * c + d * d;
    let x = (a * c + b * d) / denominator;
    let y = (b * c - a * d) / denominator;
    if !x.is_nan() || !y.is_nan() {
        return (x, y);
    }
    let boxed =
        |p: f64| f64::from(u8::from(p.is_infinite())).copysign(if p.is_nan() { 1.0 } else { p });
    if denominator == 0.0 && (!a.is_nan() || !b.is_nan()) {
        let infinity = f64::INFINITY.copysign(c);
        (infinity * a, infinity * b)
    } else if (a.is_infinite() || b.is_infinite()) && c.is_finite() && d.is_finite() {
        (a, b) = (boxed(a), boxed(b));
        (
            f64::INFINITY * (a * c + b * d),
            f64::INFINITY * (b * c - a * d),
        )
    } else if (c.is_infinite() || d.is_infinite()) && a.is_finite() && b.is_finite() {
        (c, d) = (boxed(c), boxed(d));
        (0.0 * (a * c + b * d), 0.0 * (b * c - a * d))
    } else {
        (x, y)
    }
}

#[test]
fn div_special_values() {
    let values = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, 1.0, -1.0, 2.0, -2.0];
    let mut pairs = Vec::new();
    for a in values {
        for b in values {
            pairs.push((a, b));
        }
    }
    let to_complex = |(a, b)| ComplexBigExponentFloat {
        real: BigExponentFloat::from(a),
        imaginary: BigExponentFloat::from(b),
    };
    // Precisions are not compared.
    let same = |a: &BigExponentFloat, b: &BigExponentFloat| a == b || a.is_nan() && b.is_nan();
    for &p in &pairs {
        let x = to_complex(p);
        for &q in &pairs {
            let y = to_complex(q);
            let expected = to_complex(if q == (0.0, 0.0) {
                (f64::NAN, f64::NAN)
            } else {
                c99_div(p, q)
            });
            let z = x.div_prec_ref_ref(&y, 53, 53).0;
            assert!(
                same(&z.real, &expected.real) && same(&z.imaginary, &expected.imaginary),
                "{x} / {y}: {z} {expected}"
            );
        }
    }
}

// Quotients that are exact, or as close as possible to being exact.
#[test]
fn div_nearly_exact_properties() {
    complex_big_exponent_float_pair_gen_var_1().test_properties(|(q, y)| {
        if [&q.real, &q.imaginary, &y.real, &y.imaginary]
            .iter()
            .any(|p| !p.is_finite())
            || y == 0u32
            || q.real == 0u32
            || q.imaginary == 0u32
        {
            return;
        }
        let (prec_re, prec_im) = (q.real.get_prec().unwrap(), q.imaginary.get_prec().unwrap());
        let x = &q * &y;
        for rm in exhaustive_rounding_modes() {
            let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm, rm);
            assert_eq!(z, q);
            assert_eq!((o_re, o_im), (Equal, Equal));
        }
        // Adding t > 0 to x adds t(c - di) / (c^2 + d^2) to the quotient, where y = c + di.
        let t = BigExponentFloat::power_of_2(-1000000i64);
        let x = &x
            + ComplexBigExponentFloat {
                real: t,
                imaginary: BigExponentFloat::ZERO,
            };
        let direction = |p: &BigExponentFloat| p.partial_cmp(&0u32).unwrap();
        let (e_re, e_im) = (direction(&y.real), direction(&-&y.imaginary));
        let (z, o_re, o_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
        assert_eq!(z, q);
        assert_eq!((o_re, o_im), (e_re.reverse(), e_im.reverse()));
        let check =
            |z: &BigExponentFloat, q: &BigExponentFloat, o: Ordering, e: Ordering, up: bool| {
                if e == Equal || (e == Less) == up {
                    assert_eq!(z, q);
                    assert_eq!(o, e.reverse());
                } else {
                    assert_eq!(z.partial_cmp(q), Some(e));
                    assert_eq!(o, e);
                }
            };
        let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, prec_re, prec_im, Floor, Floor);
        check(&z.real, &q.real, o_re, e_re, false);
        check(&z.imaginary, &q.imaginary, o_im, e_im, false);
        let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, prec_re, prec_im, Ceiling, Ceiling);
        check(&z.real, &q.real, o_re, e_re, true);
        check(&z.imaginary, &q.imaginary, o_im, e_im, true);
        // - with one bit less, q can be halfway between two values
        if prec_re > 1 && prec_im > 1 {
            let (z, o_re, o_im) = x.div_prec_ref_ref(&y, prec_re - 1, prec_im - 1);
            for (z, q, o, e) in
                [(z.real, &q.real, o_re, e_re), (z.imaginary, &q.imaginary, o_im, e_im)]
            {
                // q has an odd significand, so it is halfway.
                if e == Equal {
                    assert_eq!(z, q.round_to_prec_ref(q.get_prec().unwrap() - 1).0);
                } else {
                    assert_eq!(z.partial_cmp(q), Some(e));
                    assert_eq!(o, e);
                }
            }
        }
    });
}

// Quotients of values whose parts have very different exponents.
#[test]
fn div_extreme() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, 10, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).div_prec_round_ref_ref({:#x}, 10, 10, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap(),
            ComplexBigExponentFloat::from_string_base(16, t).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
    };
    test(
        "1.0E+10000000000000000000000+1.0i",
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "8.0E+19999999999999999999999-7.feE+19999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Down,
        "8.04E+19999999999999999999999-7.feE+19999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "8.0E+19999999999999999999999-8.0E+19999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Nearest,
        "8.04E+19999999999999999999999-8.0E+19999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Floor,
        "8.0E+19999999999999999999999-8.0E+19999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Down,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Nearest,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Floor,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.ffc-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Down,
        "1.0-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.ffc-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Nearest,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Floor,
        "1.0-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "3.0+1.0i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Down,
        "3.01+0.ffci",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "3.0+1.0i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Nearest,
        "3.01+1.0i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Floor,
        "3.0+0.ffci",
        Less,
        Less,
    );
}

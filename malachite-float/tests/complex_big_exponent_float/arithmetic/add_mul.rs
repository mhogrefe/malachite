// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{AddMul, AddMulAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_triple_gen_var_1,
    complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_triple_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_add_mul_prec_round() {
    let test = |x,
                y,
                z,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = ComplexBigExponentFloat::from_str(z).unwrap();
        for (w, o_re, o_im) in [
            x.clone()
                .add_mul_prec_round(y.clone(), z.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .add_mul_prec_round_val_val_ref(y.clone(), &z, prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .add_mul_prec_round_val_ref_val(&y, z.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .add_mul_prec_round_val_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im),
            x.add_mul_prec_round_ref_val_val(y.clone(), z.clone(), prec_re, prec_im, rm_re, rm_im),
            x.add_mul_prec_round_ref_val_ref(y.clone(), &z, prec_re, prec_im, rm_re, rm_im),
            x.add_mul_prec_round_ref_ref_val(&y, z.clone(), prec_re, prec_im, rm_re, rm_im),
            x.add_mul_prec_round_ref_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
        let mut w = x.clone();
        let (o_re, o_im) =
            w.add_mul_prec_round_assign(y.clone(), z.clone(), prec_re, prec_im, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.add_mul_prec_round_assign_val_ref(y.clone(), &z, prec_re, prec_im, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.add_mul_prec_round_assign_ref_val(&y, z.clone(), prec_re, prec_im, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
        let mut w = x.clone();
        let (o_re, o_im) =
            w.add_mul_prec_round_assign_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0-8.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        1,
        Down,
        Up,
        "-2.0-8.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        1,
        Up,
        Down,
        "-4.0-4.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        1,
        Nearest,
        Nearest,
        "-4.0-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        100,
        Floor,
        Ceiling,
        "-4.0-7.0943788437450443i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        100,
        Ceiling,
        Floor,
        "-2.0-7.0943788437450443i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        100,
        Down,
        Up,
        "-2.0-7.0943788437450443i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        100,
        Up,
        Down,
        "-4.0-7.0943788437450443i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        100,
        Nearest,
        Nearest,
        "-4.0-7.0943788437450443i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        100,
        1,
        Floor,
        Ceiling,
        "-3.525708719004875-4.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        100,
        1,
        Ceiling,
        Floor,
        "-3.525708719004875-8.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        100,
        1,
        Down,
        Up,
        "-3.525708719004875-8.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        100,
        1,
        Up,
        Down,
        "-3.525708719004875-4.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        100,
        1,
        Nearest,
        Nearest,
        "-3.525708719004875-8.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        20,
        53,
        Floor,
        Ceiling,
        "-3.525711-7.0943788437450443i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        20,
        53,
        Ceiling,
        Floor,
        "-3.5257072-7.0943788437450443i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        20,
        53,
        Down,
        Up,
        "-3.5257072-7.0943788437450443i",
        Greater,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        20,
        53,
        Up,
        Down,
        "-3.525711-7.0943788437450443i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        20,
        53,
        Nearest,
        Nearest,
        "-3.5257072-7.0943788437450443i",
        Greater,
        Equal,
    );
    test(
        "0.0", "0.0", "0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-9.0i", "1.0+2.0i", "3.0+4.0i", 10, 5, Nearest, Floor, "1.0i", Equal, Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "1.0", "1.0", 10, 5, Nearest, Floor, "NaN", Equal, Equal,
    );
    test(
        "1.0",
        "1.0+NaN*i",
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-30", "1.0+1.0i", "1.0", 10, 5, Nearest, Floor, "1.0+1.0i", Less, Equal,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        5,
        Nearest,
        Floor,
        "9.0156-2.88i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        10,
        5,
        Nearest,
        Floor,
        "1.7480+0.422i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1.4142136+3.1415927i",
        10,
        5,
        Nearest,
        Floor,
        "-2.8086-1.31i",
        Less,
        Less,
    );
    test(
        "0.0", "0.0", "0.0", 10, 5, Floor, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        "1.0",
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        10,
        5,
        Floor,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-9.0i", "1.0+2.0i", "3.0+4.0i", 10, 5, Floor, Nearest, "1.0i", Equal, Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        Floor,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0i",
        10,
        5,
        Floor,
        Nearest,
        "Infinity+1.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        Floor,
        Nearest,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "1.0", "1.0", 10, 5, Floor, Nearest, "NaN", Equal, Equal,
    );
    test(
        "1.0",
        "1.0+NaN*i",
        "1.0",
        10,
        5,
        Floor,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0e-30", "1.0+1.0i", "1.0", 10, 5, Floor, Nearest, "1.0+1.0i", Less, Equal,
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        5,
        Floor,
        Nearest,
        "9.00-2.75i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        10,
        5,
        Floor,
        Nearest,
        "1.746+0.422i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1.4142136+3.1415927i",
        10,
        5,
        Floor,
        Nearest,
        "-2.8086-1.31i",
        Less,
        Less,
    );
    test(
        "1.0",
        "1.0+2.0i",
        "3.0+4.0i",
        3,
        4,
        Exact,
        Exact,
        "-4.0+10.0i",
        Equal,
        Equal,
    );
}

#[test]
fn test_add_mul_prec() {
    let test =
        |x, y, z, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(x).unwrap();
            let y = ComplexBigExponentFloat::from_str(y).unwrap();
            let z = ComplexBigExponentFloat::from_str(z).unwrap();
            for (w, o_re, o_im) in [
                x.clone()
                    .add_mul_prec(y.clone(), z.clone(), prec_re, prec_im),
                x.clone()
                    .add_mul_prec_val_val_ref(y.clone(), &z, prec_re, prec_im),
                x.clone()
                    .add_mul_prec_val_ref_val(&y, z.clone(), prec_re, prec_im),
                x.clone().add_mul_prec_val_ref_ref(&y, &z, prec_re, prec_im),
                x.add_mul_prec_ref_val_val(y.clone(), z.clone(), prec_re, prec_im),
                x.add_mul_prec_ref_val_ref(y.clone(), &z, prec_re, prec_im),
                x.add_mul_prec_ref_ref_val(&y, z.clone(), prec_re, prec_im),
                x.add_mul_prec_ref_ref_ref(&y, &z, prec_re, prec_im),
            ] {
                assert!(w.is_valid());
                assert_eq!(w.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
            let mut w = x.clone();
            let (o_re, o_im) = w.add_mul_prec_assign(y.clone(), z.clone(), prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
            let mut w = x.clone();
            let (o_re, o_im) = w.add_mul_prec_assign_val_ref(y.clone(), &z, prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
            let mut w = x.clone();
            let (o_re, o_im) = w.add_mul_prec_assign_ref_val(&y, z.clone(), prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
            let mut w = x.clone();
            let (o_re, o_im) = w.add_mul_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        1,
        "-4.0-8.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        1,
        100,
        "-4.0-7.0943788437450443i",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        100,
        1,
        "-3.525708719004875-8.0i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        20,
        53,
        "-3.5257072-7.0943788437450443i",
        Greater,
        Equal,
    );
    test("0.0", "0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", "0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test(
        "5.0-10.0i",
        "1.0+2.0i",
        "3.0+4.0i",
        10,
        5,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5.0-9.0i", "1.0+2.0i", "3.0+4.0i", 10, 5, "1.0i", Equal, Equal,
    );
    test(
        "1.0",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        "1.0i",
        10,
        5,
        "Infinity+1.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        "1.0+1.0i",
        10,
        5,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("NaN", "1.0", "1.0", 10, 5, "NaN", Equal, Equal);
    test("1.0", "1.0+NaN*i", "1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0e-30", "1.0+1.0i", "1.0", 10, 5, "1.0+1.0i", Less, Equal);
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        5,
        "9.0156-2.75i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        10,
        5,
        "1.7480+0.422i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1.4142136+3.1415927i",
        10,
        5,
        "-2.8086-1.31i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn add_mul_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_val(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign(y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_val_ref(y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_val(&y, z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_ref(&y, &z, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_val(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign(y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_val_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_val_ref(y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_val_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_val(&y, z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_ref(&y, &z, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_val(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_val_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign(y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_val_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_val_ref(y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_val_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_val(&y, z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_ref_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_ref(&y, &z, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn add_mul_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_val_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_val_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_val(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_val_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_val_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_ref_ref_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_ref_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign(y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_val_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_val_ref(y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_val_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_val(&y, z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_round_assign_ref_ref_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_round_assign_ref_ref(&y, &z, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn add_mul_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec(y, z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_val_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_val_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_val_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_val_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_val_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_val_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_val_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_val_val(y, z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_val_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_ref_val_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_ref_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign(y, z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_val_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign_val_ref(y, &z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_ref_val_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign_ref_val(&y, z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_ref_ref_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign_ref_ref(&y, &z, 0, 10);
}

#[test]
#[should_panic]
fn add_mul_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec(y, z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_val_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_val_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_val_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_val_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_val_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_val_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_val_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_val_val(y, z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_val_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_ref_val_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_ref_ref_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_ref_ref_ref(&y, &z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign(y, z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_val_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign_val_ref(y, &z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_ref_val_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign_ref_val(&y, z, 10, 0);
}

#[test]
#[should_panic]
fn add_mul_prec_assign_ref_ref_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    x.add_mul_prec_assign_ref_ref(&y, &z, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn add_mul_prec_round_helper(
    (x, y, z, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (w, o_re, o_im) = x.add_mul_prec_round_ref_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .add_mul_prec_round(y.clone(), z.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .add_mul_prec_round_val_val_ref(y.clone(), &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .add_mul_prec_round_val_ref_val(&y, z.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .add_mul_prec_round_val_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_prec_round_ref_val_val(y.clone(), z.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_prec_round_ref_val_ref(y.clone(), &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_prec_round_ref_ref_val(&y, z.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.add_mul_prec_round_assign(y.clone(), z.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.add_mul_prec_round_assign_val_ref(y.clone(), &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.add_mul_prec_round_assign_ref_val(&y, z.clone(), prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        w_alt.add_mul_prec_round_assign_ref_ref(&y, &z, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y, &z].into_iter().all(|w| {
        big_exponent_float_exponent_is_small(&w.real)
            && big_exponent_float_exponent_is_small(&w.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .add_mul(&y, &z)
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_prec_round_ref_ref_ref(&z, &y, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn add_mul_prec_round_properties() {
    complex_big_exponent_float_triple_part_precs_and_rms_gen_var_1()
        .test_properties(add_mul_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn add_mul_prec_helper(
    (x, y, z, prec_re, prec_im): (
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        ComplexBigExponentFloat,
        u64,
        u64,
    ),
) {
    let (w, o_re, o_im) = x.add_mul_prec_ref_ref_ref(&y, &z, prec_re, prec_im);
    assert!(w.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .add_mul_prec(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .add_mul_prec_val_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.clone()
            .add_mul_prec_val_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.clone().add_mul_prec_val_ref_ref(&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_prec_ref_val_val(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.add_mul_prec_ref_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.add_mul_prec_ref_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.add_mul_prec_assign(y.clone(), z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.add_mul_prec_assign_val_ref(y.clone(), &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.add_mul_prec_assign_ref_val(&y, z.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut w_alt = x.clone();
    let (o_re_alt, o_im_alt) = w_alt.add_mul_prec_assign_ref_ref(&y, &z, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&w_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.add_mul_prec_round_ref_ref_ref(&y, &z, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - rounding the exact result gives the same value
    if [&x, &y, &z].into_iter().all(|w| {
        big_exponent_float_exponent_is_small(&w.real)
            && big_exponent_float_exponent_is_small(&w.imaginary)
    }) {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .add_mul(&y, &z)
            .round_to_prec_round(prec_re, prec_im, Nearest, Nearest);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - multiplication is commutative
    let (z_alt, o_re_alt, o_im_alt) = x.add_mul_prec_ref_ref_ref(&z, &y, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn add_mul_prec_properties() {
    complex_big_exponent_float_triple_part_precs_gen().test_properties(add_mul_prec_helper);
}

#[test]
fn test_add_mul() {
    let test = |x, y, z, out: &str| {
        let x = ComplexBigExponentFloat::from_str(x).unwrap();
        let y = ComplexBigExponentFloat::from_str(y).unwrap();
        let z = ComplexBigExponentFloat::from_str(z).unwrap();
        for w in [
            x.clone().add_mul(y.clone(), z.clone()),
            x.clone().add_mul(y.clone(), &z),
            x.clone().add_mul(&y, z.clone()),
            x.clone().add_mul(&y, &z),
            (&x).add_mul(y.clone(), z.clone()),
            (&x).add_mul(y.clone(), &z),
            (&x).add_mul(&y, z.clone()),
            (&x).add_mul(&y, &z),
        ] {
            assert!(w.is_valid());
            assert_eq!(w.to_string(), out);
        }
        let mut w = x.clone();
        w.add_mul_assign(y.clone(), z.clone());
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        let mut w = x.clone();
        w.add_mul_assign(y.clone(), &z);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        let mut w = x.clone();
        w.add_mul_assign(&y, z.clone());
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
        let mut w = x.clone();
        w.add_mul_assign(&y, &z);
        assert!(w.is_valid());
        assert_eq!(w.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-1.6180340+0.5i",
        "-3.525708719004875-7.0943788437450443i",
    );
    test("0.0", "0.0", "0.0", "0.0");
    test("-0.0-0.0i", "0.0", "1.0", "0.0");
    test("5.0-10.0i", "1.0+2.0i", "3.0+4.0i", "0.0");
    test("5.0-9.0i", "1.0+2.0i", "3.0+4.0i", "1.0i");
    test("1.0", "Infinity", "1.0+1.0i", "Infinity+Infinity*i");
    test("Infinity", "1.0", "1.0i", "Infinity+1.0i");
    test("-Infinity", "Infinity", "1.0+1.0i", "NaN+Infinity*i");
    test("NaN", "1.0", "1.0", "NaN");
    test("1.0", "1.0+NaN*i", "1.0", "NaN+NaN*i");
    test(
        "1.0e-30",
        "1.0+1.0i",
        "1.0",
        "1.000000000000000000000000000000998+1.0i",
    );
    test(
        "0.0",
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "9.01113883278930050-2.7970335371437991i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        "1.4142136+3.1415927i",
        "1.747546926+0.423310906i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0i",
        "1.4142136+3.1415927i",
        "-2.808259383-1.30406821i",
    );
}

#[test]
fn add_mul_properties() {
    complex_big_exponent_float_triple_gen_var_1().test_properties(|(x, y, z)| {
        let w = (&x).add_mul(&y, &z);
        assert!(w.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().add_mul(y.clone(), z.clone())),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().add_mul(y.clone(), &z)),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().add_mul(&y, z.clone())),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().add_mul(&y, &z)),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).add_mul(y.clone(), z.clone())),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).add_mul(y.clone(), &z)),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x).add_mul(&y, z.clone())),
            ComparableComplexBigExponentFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.add_mul_assign(y.clone(), z.clone());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.add_mul_assign(y.clone(), &z);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.add_mul_assign(&y, z.clone());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        let mut w_alt = x.clone();
        w_alt.add_mul_assign(&y, &z);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w_alt),
            ComparableComplexBigExponentFloatRef(&w)
        );
        if [&x, &y, &z]
            .into_iter()
            .all(|w| w.real.is_finite() && w.imaginary.is_finite())
        {
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&(&x + &y * &z)),
                ComparableComplexBigExponentFloatRef(&w)
            );
        }
    });
}

#[test]
fn add_mul_extreme() {
    let test = |x, y, z, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, x).unwrap();
        let y = ComplexBigExponentFloat::from_string_base(16, y).unwrap();
        let z = ComplexBigExponentFloat::from_string_base(16, z).unwrap();
        let (w, o_re, o_im) = x.add_mul_prec_round(y, z, 10, 5, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(w.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "2.0+1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "2.0+1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "2.0+1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "2.0+1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0E+10000000000000000000000",
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "2.0+1.0E+10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        Down,
        Up,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        Up,
        Down,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Equal,
    );
}

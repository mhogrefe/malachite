// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::max;
use malachite_base::num::arithmetic::traits::{Conjugate, MulI};
use malachite_base::num::basic::traits::{I, One, Zero};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_pair_gen, complex_float_pair_part_precs_and_rms_gen_var_3,
    complex_float_pair_part_precs_gen, complex_float_pair_rms_gen_var_3,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_mul_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .mul_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .mul_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.mul_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.mul_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.mul_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.mul_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Floor,
        Ceiling,
        "8.0#1-2.7970314#20i",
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
        "16.0#1-2.7970314#20i",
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
        "8.0#1-2.7970352#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Up,
        Nearest,
        "16.0#1-2.7970352#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        Nearest,
        Floor,
        "8.0#1-2.7970352#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Floor,
        Ceiling,
        "9.0000#10-2.5#3i",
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
        "9.0156#10-2.5#3i",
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
        "9.0000#10-3.0#3i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Up,
        Nearest,
        "9.0156#10-3.0#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        Nearest,
        Floor,
        "9.0156#10-3.0#3i",
        Greater,
        Less,
    );
    test(
        "1.5-2.0i",
        "0.5+3.0i",
        5,
        3,
        Exact,
        Exact,
        "6.75#5+3.5#3i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "1.0+2.0i",
        1,
        1,
        Exact,
        Exact,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "1.5-2.0i", 1, 1, Floor, Floor, "-0.0i", Equal, Equal);
    test(
        "1.0+1.0i",
        "1.0+1.0i",
        1,
        1,
        Floor,
        Exact,
        "-0.0+2.0#1i",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        "1.0-1.0i",
        1,
        1,
        Exact,
        Floor,
        "2.0#1-0.0i",
        Equal,
        Equal,
    );
    // - a_low.abs_diff(b_low) > MAX_PADDING
    test(
        "1.5+3.14159265358979323846264338327950288419716939937510582097494459230781640628\
    620899862803482534211706798214808651i",
        "2.0-2.71828182845904523536028747135266249775724709369995957496696762772407663035\
    354759457138217852516642742746639193i",
        10,
        20,
        Floor,
        Nearest,
        "11.531#10+2.2057610#20i",
        Less,
        Less,
    );
    // - a_low.abs_diff(b_low) > MAX_PADDING, for the first operand only
    test(
        "3.141592653589793238462643383279502884197169399375105820974944592307816406286208\
    99862803482534211706798214808651+1.5i",
        "3.0-2.0i",
        20,
        10,
        Nearest,
        Ceiling,
        "12.424774#20-1.7812#10i",
        Less,
        Greater,
    );
}

#[test]
fn test_mul_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone().mul_prec(y.clone(), prec_re, prec_im),
                x.clone().mul_prec_val_ref(&y, prec_re, prec_im),
                x.mul_prec_ref_val(y.clone(), prec_re, prec_im),
                x.mul_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.mul_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            let mut z = x;
            assert_eq!(
                z.mul_prec_assign_ref(&y, prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        1,
        20,
        "8.0#1-2.7970352#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        "9.0156#10-3.0#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        100,
        1,
        "9.0111388327893005012469984649215#100-2.0#1i",
        Equal,
        Greater,
    );
    test("1.5-2.0i", "0.5+3.0i", 5, 3, "6.75#5+3.5#3i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "1.0+2.0i",
        1,
        1,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "1.5-2.0i", 1, 1, "0.0", Equal, Equal);
    test("1.0+1.0i", "1.0+1.0i", 1, 1, "2.0#1i", Equal, Equal);
    test("1.0+1.0i", "1.0-1.0i", 1, 1, "2.0#1", Equal, Equal);
}

#[test]
fn test_mul_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone().mul_round(y.clone(), rm_re, rm_im),
            x.clone().mul_round_val_ref(&y, rm_re, rm_im),
            x.mul_round_ref_val(y.clone(), rm_re, rm_im),
            x.mul_round_ref_ref(&y, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.mul_round_assign(y.clone(), rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.mul_round_assign_ref(&y, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Floor,
        Ceiling,
        "9.011138797#27-2.797033519#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Ceiling,
        Down,
        "9.011138916#27-2.797033519#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Down,
        Up,
        "9.011138797#27-2.797033548#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Up,
        Nearest,
        "9.011138916#27-2.797033548#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Nearest,
        Floor,
        "9.011138797#27-2.797033548#27i",
        Less,
        Less,
    );
    test(
        "1.5-2.0i",
        "0.5+3.0i",
        Floor,
        Up,
        "6.0#2+4.0#2i",
        Less,
        Greater,
    );
    test(
        "Infinity+NaN*i",
        "1.0+2.0i",
        Floor,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "1.5-2.0i", Floor, Up, "0.0", Equal, Equal);
    test(
        "1.0+1.0i",
        "1.0+1.0i",
        Floor,
        Up,
        "-0.0+2.0#1i",
        Equal,
        Equal,
    );
    test("1.0+1.0i", "1.0-1.0i", Floor, Up, "2.0#1", Equal, Equal);
}

#[test]
#[should_panic]
fn mul_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_round_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_prec_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_val_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_ref_val(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_ref_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_assign(
        ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_round_assign_ref(
        &ComplexFloat::from_str("1.4142136+3.1415927i").unwrap(),
        Floor,
        Exact,
    );
}

fn mul_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .mul_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .mul_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.mul_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - multiplication is commutative
    let (w, p_re, p_im) = y.mul_prec_round_ref_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.mul_prec_ref_ref(&y, prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
            &p * &q,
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
fn mul_prec_round_properties() {
    complex_float_pair_part_precs_and_rms_gen_var_3().test_properties(mul_prec_round_helper);

    // - large values, which use a different algorithm
    complex_float_pair_part_precs_and_rms_gen_var_3()
        .test_properties_with_config(&large_config(), mul_prec_round_helper);
}

fn mul_prec_helper((x, y, prec_re, prec_im): (ComplexFloat, ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.mul_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().mul_prec(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.clone().mul_prec_val_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.mul_prec_ref_val(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_prec_assign(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_prec_assign_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - multiplication is commutative
    let (w, p_re, p_im) = y.mul_prec_ref_ref(&x, prec_re, prec_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec(&p * &q, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn mul_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(mul_prec_helper);

    // - large values, which use a different algorithm
    complex_float_pair_part_precs_gen()
        .test_properties_with_config(&large_config(), mul_prec_helper);
}

fn mul_round_helper(
    (x, y, rm_re, rm_im): (ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.mul_round_ref_ref(&y, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().mul_round(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.clone().mul_round_val_ref(&y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.mul_round_ref_val(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_round_assign(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_round_assign_ref(&y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - multiplication is commutative
    let (w, p_re, p_im) = y.mul_round_ref_ref(&x, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let prec = max!(
        x.real.significant_bits(),
        x.imaginary.significant_bits(),
        y.real.significant_bits(),
        y.imaginary.significant_bits()
    );
    let (w, p_re, p_im) = x.mul_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&(&x * &y))
        );
    }
    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec_round(&p * &q, prec, prec, rm_re, rm_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn mul_round_properties() {
    complex_float_pair_rms_gen_var_3().test_properties(mul_round_helper);

    // - large values, which use a different algorithm
    complex_float_pair_rms_gen_var_3()
        .test_properties_with_config(&large_config(), mul_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_mul() {
    let test = |s, t, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for z in [
            x.clone() * y.clone(),
            x.clone() * &y,
            &x * y.clone(),
            &x * &y,
            y.clone() * x.clone(),
            y.clone() * &x,
            &y * x.clone(),
            &y * &x,
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
        let mut z = x.clone();
        z *= y.clone();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        z *= &y;
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "9.011138797#27-2.797033548#27i",
    );
    test("0.0", "0.0", "0.0");
    test("1.5-2.0i", "0.5+3.0i", "6.0#2+4.0#2i");
    test("1.0", "1.5-2.0i", "1.5#2-2.0#2i");
    test("1.0i", "1.5-2.0i", "2.0#2+1.5#2i");
    test("-1.0i", "1.0i", "1.0#1");
    test("Infinity+NaN*i", "1.0+2.0i", "Infinity+Infinity*i");
    test("Infinity+NaN*i", "-3.0i", "NaN-Infinity*i");
    test("Infinity+NaN*i", "0.0", "NaN+NaN*i");
    test("Infinity+NaN*i", "Infinity-1.0i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "NaN+Infinity*i", "NaN+Infinity*i");
    test("NaN-Infinity*i", "1.0+2.0i", "Infinity-Infinity*i");
    test("NaN-Infinity*i", "-3.0i", "-Infinity+NaN*i");
    test("NaN-Infinity*i", "0.0", "NaN+NaN*i");
    test("NaN-Infinity*i", "Infinity-1.0i", "NaN-Infinity*i");
    test("NaN-Infinity*i", "NaN+Infinity*i", "Infinity+NaN*i");
    test("Infinity+1.0i", "1.0+2.0i", "Infinity+Infinity*i");
    test("Infinity+1.0i", "-3.0i", "NaN-Infinity*i");
    test("Infinity+1.0i", "0.0", "NaN+NaN*i");
    test("Infinity+1.0i", "Infinity-1.0i", "Infinity+NaN*i");
    test("Infinity+1.0i", "NaN+Infinity*i", "NaN+Infinity*i");
    test("-Infinity-Infinity*i", "1.0+2.0i", "NaN-Infinity*i");
    test("-Infinity-Infinity*i", "-3.0i", "-Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "0.0", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "Infinity-1.0i", "-Infinity+NaN*i");
    test(
        "-Infinity-Infinity*i",
        "NaN+Infinity*i",
        "Infinity-Infinity*i",
    );
    test("NaN", "1.0+2.0i", "NaN+NaN*i");
    test("NaN", "-3.0i", "NaN+NaN*i");
    test("NaN", "0.0", "NaN+NaN*i");
    test("NaN", "Infinity-1.0i", "NaN+NaN*i");
    test("NaN", "NaN+Infinity*i", "NaN+NaN*i");
    test("0.0", "1.0+2.0i", "0.0");
    test("0.0", "-3.0i", "0.0");
    test("0.0", "0.0", "0.0");
    test("0.0", "Infinity-1.0i", "NaN+NaN*i");
    test("0.0", "NaN+Infinity*i", "NaN+NaN*i");
    test("-0.0", "1.0", "-0.0");
    test("1.5-0.0i", "2.0", "3.0#2");
    test("-0.0-0.0i", "-0.0-0.0i", "0.0");
}

#[test]
fn mul_properties() {
    complex_float_pair_gen().test_properties(|(x, y)| {
        let z = &x * &y;
        assert!(z.is_valid());
        for w in [
            x.clone() * y.clone(),
            x.clone() * &y,
            &x * y.clone(),
            y.clone() * x.clone(),
            y.clone() * &x,
            &y * x.clone(),
            &y * &x,
        ] {
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        }
        let mut w = x.clone();
        w *= y.clone();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        let mut w = x.clone();
        w *= &y;
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));

        // - these hold except that a zero part may have a different sign, which can also affect a
        //   NaN or
        // infinite result
        let same =
            |p: &ComplexFloat, q: &ComplexFloat| p == q || p.real.is_nan() || p.imaginary.is_nan();
        assert!(same(&(-&x * &y), &-&z));
        assert!(same(&((&x).mul_i() * &y), &(&z).mul_i()));
        assert!(same(
            &((&x).conjugate() * (&y).conjugate()),
            &(&z).conjugate()
        ));
        // - the product of an infinity and a nonzero value is an infinity
        let infinite = |p: &ComplexFloat| p.real.is_infinite() || p.imaginary.is_infinite();
        let nan = |p: &ComplexFloat| !infinite(p) && (p.real.is_nan() || p.imaginary.is_nan());
        let yc = &y;
        if infinite(&x) && !nan(yc) && *yc != 0u32 || infinite(yc) && !nan(&x) && x != 0u32 {
            assert!(infinite(&z));
        }
        // - otherwise, a NaN part makes both parts NaN
        if nan(&x) && !infinite(yc) || nan(yc) && !infinite(&x) {
            assert!(!infinite(&z) && z.real.is_nan() && z.imaginary.is_nan());
        }
    });

    complex_float_gen().test_properties(|x| {
        // - these hold except for the signs of zeros, and the parts of an infinity
        if x.real.is_finite() && x.imaginary.is_finite() {
            assert_eq!(&x * ComplexFloat::ONE, x);
            assert_eq!(&x * ComplexFloat::I, (&x).mul_i());
            assert_eq!(&x * ComplexFloat::ZERO, ComplexFloat::ZERO);
        }
    });
}

// The algorithm in section G.5.1 of the C99 standard. (The last step, recovering infinities that
// come from overflow, is not needed.)
fn c99_mul((mut a, mut b): (f64, f64), (mut c, mut d): (f64, f64)) -> (f64, f64) {
    let (ac, bd, ad, bc) = (a * c, b * d, a * d, b * c);
    let (x, y) = (ac - bd, ad + bc);
    if !x.is_nan() || !y.is_nan() {
        return (x, y);
    }
    let boxed = |p: f64| f64::from(u8::from(p.is_infinite())).copysign(p);
    let nan_to_zero = |p: f64| if p.is_nan() { 0.0f64.copysign(p) } else { p };
    let mut recalculate = false;
    if a.is_infinite() || b.is_infinite() {
        (a, b, c, d) = (boxed(a), boxed(b), nan_to_zero(c), nan_to_zero(d));
        recalculate = true;
    }
    if c.is_infinite() || d.is_infinite() {
        (c, d, a, b) = (boxed(c), boxed(d), nan_to_zero(a), nan_to_zero(b));
        recalculate = true;
    }
    if recalculate {
        (
            f64::INFINITY * (a * c - b * d),
            f64::INFINITY * (a * d + b * c),
        )
    } else {
        (x, y)
    }
}

#[test]
fn mul_special_values() {
    let values = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, 1.0, -1.0, 2.0, -2.0];
    let mut pairs = Vec::new();
    for a in values {
        for b in values {
            pairs.push((a, b));
        }
    }
    let to_complex = |(a, b)| ComplexFloat {
        real: Float::from(a),
        imaginary: Float::from(b),
    };
    for &p in &pairs {
        let x = to_complex(p);
        for &q in &pairs {
            let y = to_complex(q);
            let expected = to_complex(c99_mul(p, q));
            let (z, o_re, o_im) = x.mul_prec_ref_ref(&y, 53, 53);
            assert_eq!((o_re, o_im), (Equal, Equal));
            // Precisions are not compared.
            let same = |a: &Float, b: &Float| {
                if a.is_nan() {
                    b.is_nan()
                } else {
                    a == b && a.is_sign_negative() == b.is_sign_negative()
                }
            };
            assert!(
                same(&z.real, &expected.real) && same(&z.imaginary, &expected.imaginary),
                "{x} * {y}: {z} {expected}"
            );
        }
        let z = x.square_prec_ref(53, 53).0;
        assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&x.mul_prec_ref_ref(&x.clone(), 53, 53).0)
        );
    }
}

// Products that overflow or underflow, one part at a time.
#[test]
fn mul_extreme() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let y = ComplexFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&y, 10, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).mul_prec_round_ref_ref({:#x}, 10, 10, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, t).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
    };
    test(
        "1.0E+200000000+1.0i",
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "7.feE+268435455+1.008E+200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E+100000000+1.0i",
        Ceiling,
        Down,
        "Infinity+1.000E+200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "7.feE+268435455+1.008E+200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E+100000000+1.0i",
        Up,
        Nearest,
        "Infinity+1.000E+200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E+100000000+1.0i",
        Nearest,
        Floor,
        "Infinity+1.000E+200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000+1.0E+200000000i",
        Floor,
        Ceiling,
        "-0.0+Infinity*i",
        Equal,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000+1.0E+200000000i",
        Ceiling,
        Down,
        "7.feE+268435455i",
        Equal,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000+1.0E+200000000i",
        Down,
        Up,
        "Infinity*i",
        Equal,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000+1.0E+200000000i",
        Up,
        Nearest,
        "Infinity*i",
        Equal,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000+1.0E+200000000i",
        Nearest,
        Floor,
        "7.feE+268435455i",
        Equal,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000-1.0E+200000000i",
        Floor,
        Ceiling,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000-1.0E+200000000i",
        Ceiling,
        Down,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000-1.0E+200000000i",
        Down,
        Up,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000-1.0E+200000000i",
        Up,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "1.0E+200000000-1.0E+200000000i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0E-200000000+1.0i",
        "1.0E-200000000+1.0E-250000000i",
        Floor,
        Ceiling,
        "-1.000E-250000000+1.008E-200000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-200000000+1.0i",
        "1.0E-200000000+1.0E-250000000i",
        Ceiling,
        Down,
        "-f.fcE-250000001+1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-200000000+1.0i",
        "1.0E-200000000+1.0E-250000000i",
        Down,
        Up,
        "-f.fcE-250000001+1.008E-200000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-200000000+1.0i",
        "1.0E-200000000+1.0E-250000000i",
        Up,
        Nearest,
        "-1.000E-250000000+1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "3.0E-200000000+1.0i",
        "1.0E-200000000+1.0E-250000000i",
        Nearest,
        Floor,
        "-1.000E-250000000+1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E-200000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "-1.000E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E-200000000+1.0E-200000000i",
        Ceiling,
        Down,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E-200000000+1.0E-200000000i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E-200000000+1.0E-200000000i",
        Up,
        Nearest,
        "-1.000E-268435456",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E-200000000+1.0E-200000000i",
        Nearest,
        Floor,
        "-0.0",
        Greater,
        Less,
    );
}

// - core::ptr::eq(x, y)
#[test]
fn mul_same_reference() {
    for s in ["0.33333333-2.7182818i", "1.0+1.0i", "-0.0-0.0i", "NaN+1.0i", "Infinity-Infinity*i"] {
        let x = ComplexFloat::from_str(s).unwrap();
        for rm in [Floor, Ceiling, Down, Up, Nearest] {
            let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&x, 5, 10, rm, rm);
            assert!(z.is_valid());
            for (z_alt, o_re_alt, o_im_alt) in [
                x.mul_prec_round_ref_val(x.clone(), 5, 10, rm, rm),
                x.square_prec_round_ref(5, 10, rm, rm),
            ] {
                assert_eq!(
                    ComparableComplexFloatRef(&z),
                    ComparableComplexFloatRef(&z_alt)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }
        }
    }
}

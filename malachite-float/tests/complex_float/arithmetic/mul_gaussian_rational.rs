// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, MulI};
use malachite_base::num::basic::traits::{I, One, Zero};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_pair_gen,
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_3,
    complex_float_gaussian_rational_part_precs_gen, complex_float_gaussian_rational_rms_gen_var_3,
    complex_float_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_mul_gaussian_rational_prec_round() {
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
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .mul_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .mul_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.mul_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.mul_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.mul_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.mul_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Floor,
        Ceiling,
        "8.0#1+0.14152527#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Ceiling,
        Down,
        "16.0#1+0.14152503#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Down,
        Up,
        "8.0#1+0.14152527#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Up,
        Nearest,
        "16.0#1+0.14152503#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Nearest,
        Floor,
        "8.0#1+0.14152503#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Floor,
        Ceiling,
        "8.6406#10+0.16#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Ceiling,
        Down,
        "8.6562#10+0.12#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Down,
        Up,
        "8.6406#10+0.16#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Up,
        Nearest,
        "8.6562#10+0.16#3i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Nearest,
        Floor,
        "8.6562#10+0.12#3i",
        Greater,
        Less,
    );
    test(
        "1.5-2.0i",
        "1/2+3i",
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
        "1/3+i",
        1,
        1,
        Exact,
        Exact,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "3/2-2i", 1, 1, Floor, Floor, "-0.0i", Equal, Equal);
    test(
        "1.0+1.0i",
        "1/3-i/3",
        10,
        1,
        Nearest,
        Floor,
        "0.66699#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0",
        "1/3+i/7",
        1,
        10,
        Exact,
        Nearest,
        "1.0#1+0.42871#10i",
        Equal,
        Greater,
    );
    test(
        "3.0i",
        "1/3+i/7",
        10,
        1,
        Nearest,
        Exact,
        "-0.42871#10+1.0#1i",
        Less,
        Equal,
    );
    // - *v == 0u32 in both parts: the multiplier is real
    test(
        "1.0+2.0i",
        "3",
        5,
        5,
        Exact,
        Exact,
        "3.00#5+6.00#5i",
        Equal,
        Equal,
    );
    test(
        "1.0+2.0i",
        "1/3",
        5,
        10,
        Floor,
        Up,
        "0.328#5+0.66699#10i",
        Less,
        Greater,
    );
    // - real.is_nan() && !imaginary.is_nan()
    test(
        "Infinity+Infinity*i",
        "1+i",
        5,
        5,
        Nearest,
        Nearest,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    // - real.is_nan() && imaginary.is_nan() && !abs_is_infinite(a, b)
    test(
        "NaN+1.0i",
        "1+i",
        5,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_mul_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone()
                    .mul_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.mul_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.mul_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            let mut z = x;
            assert_eq!(
                z.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        "8.0#1+0.14152503#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        "8.6562#10+0.16#3i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        100,
        1,
        "8.6542824982177643548874627976184#100+0.12#1i",
        Less,
        Less,
    );
    test("1.5-2.0i", "1/2+3i", 5, 3, "6.75#5+3.5#3i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "1/3+i",
        1,
        1,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "3/2-2i", 1, 1, "0.0", Equal, Equal);
    test("1.0+1.0i", "1/3-i/3", 10, 1, "0.66699#10", Greater, Equal);
    test("3.0", "1/3+i/7", 1, 10, "1.0#1+0.42871#10i", Equal, Greater);
    test("3.0i", "1/3+i/7", 10, 1, "-0.42871#10+1.0#1i", Less, Equal);
}

#[test]
fn test_mul_gaussian_rational_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .mul_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .mul_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.mul_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.mul_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.mul_gaussian_rational_round_assign(y.clone(), rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.mul_gaussian_rational_round_assign_ref(&y, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Floor,
        Ceiling,
        "8.654282451#27+0.1415250972#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Ceiling,
        Down,
        "8.654282570#27+0.1415250953#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Down,
        Up,
        "8.654282451#27+0.1415250972#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Up,
        Nearest,
        "8.654282570#27+0.1415250972#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Nearest,
        Floor,
        "8.654282451#27+0.1415250953#27i",
        Less,
        Less,
    );
    test(
        "1.5-2.0i",
        "1/2+3i",
        Floor,
        Up,
        "6.0#2+4.0#2i",
        Less,
        Greater,
    );
    test(
        "Infinity+NaN*i",
        "1/3+i",
        Floor,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "3/2-2i", Floor, Up, "0.0", Equal, Equal);
    test("1.0+1.0i", "1/3-i/3", Floor, Up, "0.50#1", Less, Equal);
    test("3.0", "1/3+i/7", Floor, Up, "1.0#2+0.50#2i", Equal, Greater);
    test("3.0i", "1/3+i/7", Floor, Up, "-0.50#2+1.0#2i", Less, Equal);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn mul_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn mul_gaussian_rational_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.mul_gaussian_rational_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

fn mul_gaussian_rational_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.mul_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) =
        x.clone()
            .mul_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) =
        x.mul_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
            &p * &y,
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
fn mul_gaussian_rational_prec_round_properties() {
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
        .test_properties(mul_gaussian_rational_prec_round_helper);

    // - large values, which use a different algorithm
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_3()
        .test_properties_with_config(&large_config(), mul_gaussian_rational_prec_round_helper);
}

fn mul_gaussian_rational_prec_helper(
    (x, y, prec_re, prec_im): (ComplexFloat, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) = x.mul_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_prec(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_prec_val_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.mul_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - the product of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec(&p * &y, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn mul_gaussian_rational_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen()
        .test_properties(mul_gaussian_rational_prec_helper);

    // - large values, which use a different algorithm
    complex_float_gaussian_rational_part_precs_gen()
        .test_properties_with_config(&large_config(), mul_gaussian_rational_prec_helper);
}

fn mul_gaussian_rational_round_helper(
    (x, y, rm_re, rm_im): (ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.mul_gaussian_rational_round_ref_ref(&y, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_round(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .mul_gaussian_rational_round_val_ref(&y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.mul_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.mul_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (w, p_re, p_im) = x.mul_gaussian_rational_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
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
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec_round(&p * &y, prec, prec, rm_re, rm_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn mul_gaussian_rational_round_properties() {
    complex_float_gaussian_rational_rms_gen_var_3()
        .test_properties(mul_gaussian_rational_round_helper);

    // - large values, which use a different algorithm
    complex_float_gaussian_rational_rms_gen_var_3()
        .test_properties_with_config(&large_config(), mul_gaussian_rational_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_mul_gaussian_rational() {
    let test = |s, t, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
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
        "1/3+22i/7",
        "8.654282451#27+0.1415250972#27i",
    );
    test("0.0", "0", "0.0");
    test("1.5-2.0i", "1/2+3i", "6.0#2+4.0#2i");
    test("0.33333333", "1/3+i/7", "0.1111111091#27+0.04761904711#27i");
    test(
        "0.33333333i",
        "1/3+i/7",
        "-0.04761904711#27+0.1111111091#27i",
    );
    test("0.0", "1/3+i/7", "0.0");
    test("Infinity+NaN*i", "1/3+2i", "Infinity+Infinity*i");
    test("Infinity+NaN*i", "-3i", "NaN-Infinity*i");
    test("Infinity+NaN*i", "0", "NaN+NaN*i");
    test("Infinity+NaN*i", "-2/7", "-Infinity+NaN*i");
    test("NaN-Infinity*i", "1/3+2i", "Infinity-Infinity*i");
    test("NaN-Infinity*i", "-3i", "-Infinity+NaN*i");
    test("NaN-Infinity*i", "0", "NaN+NaN*i");
    test("NaN-Infinity*i", "-2/7", "NaN+Infinity*i");
    test("Infinity+1.0i", "1/3+2i", "Infinity+Infinity*i");
    test("Infinity+1.0i", "-3i", "NaN-Infinity*i");
    test("Infinity+1.0i", "0", "NaN+NaN*i");
    test("Infinity+1.0i", "-2/7", "-Infinity+NaN*i");
    test("-Infinity-Infinity*i", "1/3+2i", "NaN-Infinity*i");
    test("-Infinity-Infinity*i", "-3i", "-Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "0", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "-2/7", "Infinity+Infinity*i");
    test("NaN", "1/3+2i", "NaN+NaN*i");
    test("NaN", "-3i", "NaN+NaN*i");
    test("NaN", "0", "NaN+NaN*i");
    test("NaN", "-2/7", "NaN+NaN*i");
    test("0.0", "1/3+2i", "0.0");
    test("0.0", "-3i", "0.0");
    test("0.0", "0", "0.0");
    test("0.0", "-2/7", "-0.0");
    test("-0.0", "1", "-0.0");
    test("1.5-0.0i", "2", "3.0#2");
    test("-0.0-0.0i", "-1", "0.0");
}

#[test]
fn mul_gaussian_rational_properties() {
    complex_float_gaussian_rational_pair_gen().test_properties(|(x, y)| {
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
        let yc = &ComplexFloat::from_gaussian_rational_prec_ref(&y, 1, 1).0;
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
            assert_eq!(&x * GaussianRational::ONE, x);
            assert_eq!(&x * GaussianRational::I, (&x).mul_i());
            assert_eq!(&x * GaussianRational::ZERO, ComplexFloat::ZERO);
        }
    });
}

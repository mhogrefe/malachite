// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Reciprocal, ReciprocalAssign};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_2, complex_float_part_precs_gen,
    complex_float_rms_gen_var_2,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_reciprocal_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .reciprocal_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.reciprocal_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.reciprocal_prec_round_assign(prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Floor,
        Ceiling,
        "0.031#1+0.36242962#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Down,
        "0.062#1+0.36242914#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "0.031#1+0.36242962#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Nearest,
        "0.062#1+0.36242962#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Floor,
        "0.031#1+0.36242914#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Floor,
        Ceiling,
        "0.044434#10+0.38#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Ceiling,
        Down,
        "0.044495#10+0.31#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Down,
        Up,
        "0.044434#10+0.38#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Up,
        Nearest,
        "0.044495#10+0.38#3i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Nearest,
        Floor,
        "0.044434#10+0.31#3i",
        Less,
        Less,
    );
    test(
        "1.0-1.0i",
        1,
        1,
        Exact,
        Exact,
        "0.50#1+0.50#1i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 1, 1, Exact, Exact, "-0.0i", Equal, Equal);
    test("0.0", 1, 1, Floor, Floor, "Infinity+NaN*i", Equal, Equal);
    test("3.0", 1, 1, Floor, Exact, "0.25#1-0.0i", Less, Equal);
    test("2.0i", 1, 1, Exact, Exact, "-0.50#1i", Equal, Equal);
    test(
        "1.0+1.0e-100i",
        10,
        10,
        Floor,
        Up,
        "0.99902#10-1.0001e-100#10i",
        Less,
        Less,
    );
}

#[test]
fn test_reciprocal_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                x.clone().reciprocal_prec(prec_re, prec_im),
                x.reciprocal_prec_ref(prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.reciprocal_prec_assign(prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        "0.031#1+0.36242962#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        "0.044434#10+0.38#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.044443453688715143326904482257833#100+0.25#1i",
        Less,
        Less,
    );
    test("1.0-1.0i", 1, 1, "0.50#1+0.50#1i", Equal, Equal);
    test("Infinity+NaN*i", 1, 1, "-0.0i", Equal, Equal);
    test("0.0", 1, 1, "Infinity+NaN*i", Equal, Equal);
    test("3.0", 1, 1, "0.25#1-0.0i", Less, Equal);
    test("2.0i", 1, 1, "-0.50#1i", Equal, Equal);
    test(
        "1.0+1.0e-100i",
        10,
        10,
        "1.0000#10-1.0001e-100#10i",
        Greater,
        Less,
    );
}

#[test]
fn test_reciprocal_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in
            [x.clone().reciprocal_round(rm_re, rm_im), x.reciprocal_round_ref(rm_re, rm_im)]
        {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.reciprocal_round_assign(rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "0.04444345366#27+0.3624295034#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Down,
        "0.04444345413#27+0.3624294996#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.04444345366#27+0.3624295034#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Nearest,
        "0.04444345413#27+0.3624294996#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Floor,
        "0.04444345366#27+0.3624294996#27i",
        Less,
        Less,
    );
    test("1.0-1.0i", Floor, Up, "0.50#1+0.50#1i", Equal, Equal);
    test("Infinity+NaN*i", Floor, Up, "-0.0i", Equal, Equal);
    test("0.0", Floor, Up, "Infinity+NaN*i", Equal, Equal);
    test("3.0", Floor, Up, "0.25#2-0.0i", Less, Equal);
    test("2.0i", Floor, Up, "-0.50#1i", Equal, Equal);
    test(
        "1.0+1.0e-100i",
        Floor,
        Up,
        "0.9922#7-1.000e-100#7i",
        Less,
        Less,
    );
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec(0, 5);
}

#[test]
#[should_panic]
fn reciprocal_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_ref(0, 5);
}

#[test]
#[should_panic]
fn reciprocal_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_assign(0, 5);
}

#[test]
#[should_panic]
fn reciprocal_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec(5, 0);
}

#[test]
#[should_panic]
fn reciprocal_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_ref(5, 0);
}

#[test]
#[should_panic]
fn reciprocal_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_assign(5, 0);
}

#[test]
#[should_panic]
fn reciprocal_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_round(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_round(Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_round_assign(Floor, Exact);
}

fn reciprocal_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.reciprocal_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .reciprocal_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.reciprocal_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.reciprocal_prec_ref(prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if x != 0u32 {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from(&x).reciprocal_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloat(ComplexBigExponentFloat::from(&z)),
            ComparableComplexBigExponentFloat(w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the reciprocal of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x)
        && p != 0u32
    {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
            p.reciprocal(),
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
fn reciprocal_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_2().test_properties(reciprocal_prec_round_helper);

    // - large values
    complex_float_part_precs_and_rms_gen_var_2()
        .test_properties_with_config(&large_config(), reciprocal_prec_round_helper);
}

fn reciprocal_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.reciprocal_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().reciprocal_prec(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.reciprocal_prec_assign(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    // - the reciprocal of the conjugate; a NaN has no sign, which can affect the sign of a zero
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        let (w, p_re, p_im) = (&x).conjugate().reciprocal_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&(&z).conjugate()),
            ComparableComplexFloatRef(&w)
        );
        assert_eq!((o_re, o_im.reverse()), (p_re, p_im));
    }
    // - the same as dividing 1 by x, except that a zero part may have a different sign
    let (w, p_re, p_im) = ComplexFloat::ONE.div_prec_val_ref(&x, prec_re, prec_im);
    let same = |a: &Float, b: &Float| a == b || a.is_nan() && b.is_nan();
    assert!(same(&z.real, &w.real) && same(&z.imaginary, &w.imaginary));
    assert_eq!((o_re, o_im), (p_re, p_im));
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if x != 0u32 {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from(&x).reciprocal_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloat(ComplexBigExponentFloat::from(&z)),
            ComparableComplexBigExponentFloat(w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the reciprocal of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x)
        && p != 0u32
    {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec(p.reciprocal(), prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn reciprocal_prec_properties() {
    complex_float_part_precs_gen().test_properties(reciprocal_prec_helper);

    // - large values
    complex_float_part_precs_gen()
        .test_properties_with_config(&large_config(), reciprocal_prec_helper);
}

fn reciprocal_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.reciprocal_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().reciprocal_round(rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.reciprocal_round_assign(rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (w, p_re, p_im) = x.reciprocal_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&(&x).reciprocal())
        );
    }
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if x != 0u32 {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from(&x).reciprocal_prec_round(prec, prec, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloat(ComplexBigExponentFloat::from(&z)),
            ComparableComplexBigExponentFloat(w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the reciprocal of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x)
        && p != 0u32
    {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
            p.reciprocal(),
            prec,
            prec,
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
fn reciprocal_round_properties() {
    complex_float_rms_gen_var_2().test_properties(reciprocal_round_helper);

    // - large values
    complex_float_rms_gen_var_2()
        .test_properties_with_config(&large_config(), reciprocal_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_reciprocal() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        for z in [x.clone().reciprocal(), (&x).reciprocal()] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
        let mut z = x.clone();
        z.reciprocal_assign();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test("0.33333333-2.7182818i", "0.04444345366#27+0.3624294996#27i");
    test("1.0", "1.0#1-0.0i");
    test("1.0i", "-1.0#1i");
    test("1.5-2.0i", "0.25#2+0.38#2i");
    test("-3.0", "-0.38#2-0.0i");
    test("-3.0i", "0.38#2i");
    test("-0.0", "-Infinity+NaN*i");
    test("-0.0-0.0i", "-Infinity+NaN*i");
    test("-0.0i", "Infinity+NaN*i");
    test("1.5-0.0i", "0.75#2");
    test("-0.0+2.0i", "-0.0-0.50#1i");
    test("1.0-1.0i", "0.50#1+0.50#1i");
    test("Infinity+NaN*i", "-0.0i");
    test("NaN-Infinity*i", "0.0");
    test("Infinity+1.0i", "-0.0i");
    test("-Infinity-Infinity*i", "-0.0");
    test("NaN", "NaN+NaN*i");
    test("0.0", "Infinity+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
}

#[test]
fn reciprocal_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).reciprocal();
        assert!(z.is_valid());
        let w = x.clone().reciprocal();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        let mut w = x.clone();
        w.reciprocal_assign();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
    });
}

// Quotients that overflow or underflow, one part at a time, and values whose parts have very
// different exponents.
#[test]
fn reciprocal_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_prec_round_ref(10, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).reciprocal_prec_round_ref(10, 10, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
    };
    test(
        "1.0E+268435455+1.0i",
        Floor,
        Ceiling,
        "f.fcE-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0i",
        Ceiling,
        Down,
        "1.000E-268435455-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435455+1.0i",
        Down,
        Up,
        "f.fcE-268435456-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+268435455+1.0i",
        Up,
        Nearest,
        "1.000E-268435455-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435455+1.0i",
        Nearest,
        Floor,
        "1.000E-268435455-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "7.feE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "7.feE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "f.fcE-200000001-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        Ceiling,
        Down,
        "1.000E-200000000-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        Down,
        Up,
        "f.fcE-200000001-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        Up,
        Nearest,
        "1.000E-200000000-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        Nearest,
        Floor,
        "1.000E-200000000-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+134217728+1.0i",
        Floor,
        Ceiling,
        "f.fcE-134217729-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+134217728+1.0i",
        Ceiling,
        Down,
        "1.000E-134217728-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+134217728+1.0i",
        Down,
        Up,
        "f.fcE-134217729-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+134217728+1.0i",
        Up,
        Nearest,
        "1.000E-134217728-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+134217728+1.0i",
        Nearest,
        Floor,
        "1.000E-134217728-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        Floor,
        Ceiling,
        "2.49E-268435456-0.0i",
        Less,
        Equal,
    );
    test(
        "7.0E+268435455",
        Ceiling,
        Down,
        "2.4aE-268435456-0.0i",
        Greater,
        Equal,
    );
    test(
        "7.0E+268435455",
        Down,
        Up,
        "2.49E-268435456-0.0i",
        Less,
        Equal,
    );
    test(
        "7.0E+268435455",
        Up,
        Nearest,
        "2.4aE-268435456-0.0i",
        Greater,
        Equal,
    );
    test(
        "7.0E+268435455",
        Nearest,
        Floor,
        "2.49E-268435456-0.0i",
        Less,
        Equal,
    );
}

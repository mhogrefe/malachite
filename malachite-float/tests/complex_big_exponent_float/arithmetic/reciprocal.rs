// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Reciprocal};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_2,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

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
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .reciprocal_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.reciprocal_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.reciprocal_prec_round_assign(prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Floor,
        Ceiling,
        "0.031+0.3624296i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Down,
        "0.062+0.36242914i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "0.031+0.3624296i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Nearest,
        "0.062+0.3624296i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Floor,
        "0.031+0.36242914i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Floor,
        Ceiling,
        "0.04443+0.38i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Ceiling,
        Down,
        "0.044495+0.31i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Down,
        Up,
        "0.04443+0.38i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Up,
        Nearest,
        "0.044495+0.38i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Nearest,
        Floor,
        "0.04443+0.31i",
        Less,
        Less,
    );
    test("1.0-1.0i", 1, 1, Exact, Exact, "0.50+0.50i", Equal, Equal);
    test("Infinity+NaN*i", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("0.0", 1, 1, Floor, Floor, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, 1, Floor, Exact, "0.25", Less, Equal);
    test("2.0i", 1, 1, Exact, Exact, "-0.50i", Equal, Equal);
    test(
        "1.0+1.0e-100i",
        10,
        10,
        Floor,
        Up,
        "0.99902-1.0e-100i",
        Less,
        Less,
    );
}

#[test]
fn test_reciprocal_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                x.clone().reciprocal_prec(prec_re, prec_im),
                x.reciprocal_prec_ref(prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.reciprocal_prec_assign(prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        "0.031+0.3624296i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        "0.04443+0.38i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.04444345368871514332690448225783+0.25i",
        Less,
        Less,
    );
    test("1.0-1.0i", 1, 1, "0.50+0.50i", Equal, Equal);
    test("Infinity+NaN*i", 1, 1, "0.0", Equal, Equal);
    test("0.0", 1, 1, "NaN+NaN*i", Equal, Equal);
    test("3.0", 1, 1, "0.25", Less, Equal);
    test("2.0i", 1, 1, "-0.50i", Equal, Equal);
    test("1.0+1.0e-100i", 10, 10, "1.0-1.0e-100i", Greater, Less);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_ref(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_round_assign(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec(0, 5);
}

#[test]
#[should_panic]
fn reciprocal_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_ref(0, 5);
}

#[test]
#[should_panic]
fn reciprocal_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_assign(0, 5);
}

#[test]
#[should_panic]
fn reciprocal_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec(5, 0);
}

#[test]
#[should_panic]
fn reciprocal_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_ref(5, 0);
}

#[test]
#[should_panic]
fn reciprocal_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_prec_assign(5, 0);
}

fn reciprocal_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.reciprocal_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x
        .clone()
        .reciprocal_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.reciprocal_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.reciprocal_prec_ref(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the reciprocal of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x)
        && p != 0u32
    {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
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
    complex_big_exponent_float_part_precs_and_rms_gen_var_2()
        .test_properties(reciprocal_prec_round_helper);

    // - large values
    complex_big_exponent_float_part_precs_and_rms_gen_var_2()
        .test_properties_with_config(&large_config(), reciprocal_prec_round_helper);
}

fn reciprocal_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.reciprocal_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().reciprocal_prec(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.reciprocal_prec_assign(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);
    // - the reciprocal of the conjugate; a NaN has no sign, which can affect the sign of a zero
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        let (w, p_re, p_im) = (&x).conjugate().reciprocal_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&z).conjugate()),
            ComparableComplexBigExponentFloatRef(&w)
        );
        assert_eq!((o_re, o_im.reverse()), (p_re, p_im));
    }
    // - the same as dividing 1 by x, except that a zero part may have a different sign
    let (w, p_re, p_im) = ComplexBigExponentFloat::ONE.div_prec_val_ref(&x, prec_re, prec_im);
    let same = |a: &BigExponentFloat, b: &BigExponentFloat| a == b || a.is_nan() && b.is_nan();
    assert!(same(&z.real, &w.real) && same(&z.imaginary, &w.imaginary));
    assert_eq!((o_re, o_im), (p_re, p_im));
    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the reciprocal of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x)
        && p != 0u32
    {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec(p.reciprocal(), prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn reciprocal_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(reciprocal_prec_helper);

    // - large values
    complex_big_exponent_float_part_precs_gen()
        .test_properties_with_config(&large_config(), reciprocal_prec_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

// Quotients of values whose parts have very different exponents.
#[test]
fn reciprocal_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_prec_round_ref(10, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).reciprocal_prec_round_ref(10, 10, {rm_re}, {rm_im}) = \
             ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
    };
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "f.fcE-10000000000000000000001-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Down,
        "1.0E-10000000000000000000000-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "f.fcE-10000000000000000000001-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Floor,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Down,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Nearest,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Floor,
        "8.0E+9999999999999999999999-8.0E+9999999999999999999999i",
        Equal,
        Equal,
    );
    test(
        "3.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.54E-10000000000000000000001-1.c7E-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Down,
        "5.56E-10000000000000000000001-1.c7E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.54E-10000000000000000000001-1.c78E-30000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Nearest,
        "5.56E-10000000000000000000001-1.c7E-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Floor,
        "5.56E-10000000000000000000001-1.c78E-30000000000000000000001i",
        Greater,
        Less,
    );
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{MulI, Square, SquareAssign};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen_var_4, complex_big_exponent_float_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_float::{ComplexBigExponentFloat, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_square_prec_round() {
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
            x.clone().square_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x;
        assert_eq!(
            z.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im),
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
        "-8.0-1.812187i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Down,
        "-4.0-1.812187i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "-4.0-1.8121891i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Nearest,
        "-8.0-1.812187i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Floor,
        "-8.0-1.8121891i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Floor,
        Ceiling,
        "-7.281-1.8i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Ceiling,
        Down,
        "-7.2734-1.8i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Down,
        Up,
        "-7.2734-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Up,
        Nearest,
        "-7.281-1.8i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Nearest,
        Floor,
        "-7.281-2.0i",
        Less,
        Less,
    );
    test("1.5-2.0i", 3, 2, Exact, Exact, "-1.8-6.0i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        1,
        1,
        Exact,
        Exact,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 1, 1, Floor, Floor, "0.0", Equal, Equal);
    test("1.0+1.0i", 1, 1, Floor, Exact, "2.0i", Equal, Equal);
}

#[test]
fn test_square_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in
                [x.clone().square_prec(prec_re, prec_im), x.square_prec_ref(prec_re, prec_im)]
            {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x;
            assert_eq!(z.square_prec_assign(prec_re, prec_im), (o_re_out, o_im_out));
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        "-8.0-1.812187i",
        Less,
        Greater,
    );
    test("0.33333333-2.7182818i", 10, 3, "-7.281-1.8i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-7.27794486639571914-2.0i",
        Equal,
        Less,
    );
    test("1.5-2.0i", 3, 2, "-1.8-6.0i", Equal, Equal);
    test("Infinity+NaN*i", 1, 1, "Infinity+NaN*i", Equal, Equal);
    test("0.0", 1, 1, "0.0", Equal, Equal);
    test("1.0+1.0i", 1, 1, "2.0i", Equal, Equal);
}

#[test]
#[should_panic]
fn square_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn square_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec(0, 5);
}

#[test]
#[should_panic]
fn square_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_ref(0, 5);
}

#[test]
#[should_panic]
fn square_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_assign(0, 5);
}

#[test]
#[should_panic]
fn square_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec(5, 0);
}

#[test]
#[should_panic]
fn square_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_ref(5, 0);
}

#[test]
#[should_panic]
fn square_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_assign(5, 0);
}

fn square_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().square_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);

    // - the same as multiplying by itself
    let (w, p_re, p_im) = x
        .clone()
        .mul_prec_round_val_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.square_prec_ref(prec_re, prec_im);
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
    // - the square of finite values, computed exactly and then rounded, except that a zero part may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from_gaussian_rational_prec_round(
            (&p).square(),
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
fn square_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_1()
        .test_properties(square_prec_round_helper);

    // - large values, which use a different algorithm
    complex_big_exponent_float_part_precs_and_rms_gen_var_1()
        .test_properties_with_config(&large_config(), square_prec_round_helper);
}

fn square_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.square_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().square_prec(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.square_prec_assign(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), os);

    // - the same as multiplying by itself
    let (w, p_re, p_im) = x.clone().mul_prec_val_ref(&x, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z),
        ComparableComplexBigExponentFloatRef(&w)
    );
    assert_eq!((o_re, o_im), (p_re, p_im));
    // The exact values are only computed for small exponents.
    if ![&x.real, &x.imaginary]
        .iter()
        .all(|p| big_exponent_float_exponent_is_small(p))
    {
        return;
    }
    // - the square of finite values, computed exactly and then rounded, except that a zero part may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) =
            ComplexBigExponentFloat::from_gaussian_rational_prec((&p).square(), prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn square_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(square_prec_helper);

    // - large values, which use a different algorithm
    complex_big_exponent_float_part_precs_gen()
        .test_properties_with_config(&large_config(), square_prec_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_square() {
    let test = |s, out: &str| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let z = x.clone().square();
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let z = (&x).square();
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
        let mut z = x;
        z.square_assign();
        assert!(z.is_valid());
        assert_eq!(z.to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "-7.27794486639571914-1.8121878433398226i",
    );
    test("0.0", "0.0");
    test("1.0", "1.0");
    test("1.0i", "-1.0");
    test("1.5-2.0i", "-1.8-6.0i");
    test("-3.0", "9.00");
    test("-3.0i", "-9.00");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("NaN-Infinity*i", "-Infinity+NaN*i");
    test("Infinity+1.0i", "Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "NaN+Infinity*i");
    test("NaN", "NaN+NaN*i");
    test("0.0", "0.0");
}

#[test]
fn square_properties() {
    complex_big_exponent_float_gen_var_4().test_properties(|x| {
        let z = (&x).square();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().square()),
            ComparableComplexBigExponentFloatRef(&z)
        );
        let mut w = x.clone();
        w.square_assign();
        assert!(w.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&w),
            ComparableComplexBigExponentFloatRef(&z)
        );

        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x * &x)),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&x * x.clone())),
            ComparableComplexBigExponentFloatRef(&z)
        );
        // - (-x)^2 = x^2 and (ix)^2 = -x^2, except that a zero part may have a different sign,
        //   which can
        // also affect a NaN or infinite result
        let same = |p: &ComplexBigExponentFloat, q: &ComplexBigExponentFloat| {
            p == q || p.real.is_nan() || p.imaginary.is_nan()
        };
        assert!(same(&z, &(-&x).square()));
        assert!(same(&z, &-(&x).mul_i().square()));
        if let Ok(p) = GaussianRational::try_from(&x) {
            assert_eq!(GaussianRational::try_from(&z).unwrap(), p.square());
        }
    });
}

// - both parts are long: they are squared as a `GaussianInteger`
// - only the first part is long, and then only the second
// - both are long, but one is much longer
#[test]
fn square_long() {
    for (prec_a, prec_b) in [(1300, 1300), (1300, 100), (100, 1300), (1300, 1800), (1800, 1300)] {
        let x = ComplexFloat {
            real: Float::pi_prec(prec_a).0,
            imaginary: -Float::ln_2_prec(prec_b).0,
        };
        let exact = GaussianRational::exact_from(&x).square();
        let x = ComplexBigExponentFloat::from(&x);
        for (prec_re, prec_im) in [(20, 1500), (1500, 20), (4000, 4000)] {
            for rm in [Floor, Ceiling, Down, Up, Nearest] {
                let (z, o_re, o_im) = x.square_prec_round_ref(prec_re, prec_im, rm, rm);
                assert!(z.is_valid());
                let (z_alt, o_re_alt, o_im_alt) =
                    ComplexBigExponentFloat::from_gaussian_rational_prec_round_ref(
                        &exact, prec_re, prec_im, rm, rm,
                    );
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(&z),
                    ComparableComplexBigExponentFloatRef(&z_alt)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }
        }
    }
}

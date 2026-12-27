// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{MulI, Square, SquareAssign};
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_1, complex_float_part_precs_gen,
    complex_float_rms_gen_var_1,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            x.clone().square_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x;
        assert_eq!(
            z.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im),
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
        "-8.0#1-1.8121872#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Down,
        "-4.0#1-1.8121872#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "-4.0#1-1.8121891#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Nearest,
        "-8.0#1-1.8121872#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Floor,
        "-8.0#1-1.8121891#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Floor,
        Ceiling,
        "-7.2812#10-1.8#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Ceiling,
        Down,
        "-7.2734#10-1.8#3i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Down,
        Up,
        "-7.2734#10-2.0#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Up,
        Nearest,
        "-7.2812#10-1.8#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        Nearest,
        Floor,
        "-7.2812#10-2.0#3i",
        Less,
        Less,
    );
    test(
        "1.5-2.0i",
        3,
        2,
        Exact,
        Exact,
        "-1.8#3-6.0#2i",
        Equal,
        Equal,
    );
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
    test("0.0", 1, 1, Floor, Floor, "-0.0", Equal, Equal);
    test("1.0+1.0i", 1, 1, Floor, Exact, "-0.0+2.0#1i", Equal, Equal);
}

#[test]
fn test_square_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in
                [x.clone().square_prec(prec_re, prec_im), x.square_prec_ref(prec_re, prec_im)]
            {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x;
            assert_eq!(z.square_prec_assign(prec_re, prec_im), (o_re_out, o_im_out));
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        };
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        "-8.0#1-1.8121872#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        10,
        3,
        "-7.2812#10-1.8#3i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-7.2779448663957191367757104671909#100-2.0#1i",
        Equal,
        Less,
    );
    test("1.5-2.0i", 3, 2, "-1.8#3-6.0#2i", Equal, Equal);
    test("Infinity+NaN*i", 1, 1, "Infinity+NaN*i", Equal, Equal);
    test("0.0", 1, 1, "0.0", Equal, Equal);
    test("1.0+1.0i", 1, 1, "2.0#1i", Equal, Equal);
}

#[test]
fn test_square_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in
            [x.clone().square_round(rm_re, rm_im), x.square_round_ref(rm_re, rm_im)]
        {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x;
        assert_eq!(z.square_round_assign(rm_re, rm_im), (o_re_out, o_im_out));
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "-7.277944922#27-1.812187836#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Down,
        "-7.277944863#27-1.812187836#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-7.277944863#27-1.812187850#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Nearest,
        "-7.277944922#27-1.812187850#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Floor,
        "-7.277944863#27-1.812187850#27i",
        Greater,
        Less,
    );
    test("1.5-2.0i", Floor, Up, "-2.0#2-6.0#2i", Less, Equal);
    test("Infinity+NaN*i", Floor, Up, "Infinity+NaN*i", Equal, Equal);
    test("0.0", Floor, Up, "-0.0", Equal, Equal);
    test("1.0+1.0i", Floor, Up, "-0.0+2.0#1i", Equal, Equal);
}

#[test]
#[should_panic]
fn square_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn square_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn square_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_ref(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn square_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_round_assign(100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn square_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec(0, 5);
}

#[test]
#[should_panic]
fn square_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_ref(0, 5);
}

#[test]
#[should_panic]
fn square_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_assign(0, 5);
}

#[test]
#[should_panic]
fn square_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec(5, 0);
}

#[test]
#[should_panic]
fn square_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_ref(5, 0);
}

#[test]
#[should_panic]
fn square_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_prec_assign(5, 0);
}

#[test]
#[should_panic]
fn square_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_round(Exact, Floor);
}

#[test]
#[should_panic]
fn square_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn square_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn square_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_round(Floor, Exact);
}

#[test]
#[should_panic]
fn square_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn square_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.square_round_assign(Floor, Exact);
}

fn square_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.square_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().square_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.square_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - the same as multiplying by itself
    let (w, p_re, p_im) = x
        .clone()
        .mul_prec_round_val_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.square_prec_ref(prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the square of finite values, computed exactly and then rounded, except that a zero part may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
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
    complex_float_part_precs_and_rms_gen_var_1().test_properties(square_prec_round_helper);

    // - large values, which use a different algorithm
    complex_float_part_precs_and_rms_gen_var_1()
        .test_properties_with_config(&large_config(), square_prec_round_helper);
}

fn square_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.square_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().square_prec(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.square_prec_assign(prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - the same as multiplying by itself
    let (w, p_re, p_im) = x.clone().mul_prec_val_ref(&x, prec_re, prec_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    // - the square of finite values, computed exactly and then rounded, except that a zero part may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec((&p).square(), prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn square_prec_properties() {
    complex_float_part_precs_gen().test_properties(square_prec_helper);

    // - large values, which use a different algorithm
    complex_float_part_precs_gen().test_properties_with_config(&large_config(), square_prec_helper);
}

fn square_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.square_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().square_round(rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.square_round_assign(rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);

    // - the same as multiplying by itself
    let (w, p_re, p_im) = x.clone().mul_round_val_ref(&x, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (w, p_re, p_im) = x.square_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&(&x).square())
        );
    }
    // - the square of finite values, computed exactly and then rounded, except that a zero part may
    // have a different sign
    if let Ok(p) = GaussianRational::try_from(&x) {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
            (&p).square(),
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
fn square_round_properties() {
    complex_float_rms_gen_var_1().test_properties(square_round_helper);

    // - large values, which use a different algorithm
    complex_float_rms_gen_var_1().test_properties_with_config(&large_config(), square_round_helper);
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
        let x = ComplexFloat::from_str(s).unwrap();
        let z = x.clone().square();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let z = (&x).square();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        z.square_assign();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test("0.33333333-2.7182818i", "-7.277944863#27-1.812187850#27i");
    test("0.0", "0.0");
    test("1.0", "1.0#1");
    test("1.0i", "-1.0#1");
    test("1.5-2.0i", "-2.0#2-6.0#2i");
    test("-3.0", "8.0#2-0.0i");
    test("-3.0i", "-8.0#2-0.0i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("NaN-Infinity*i", "-Infinity+NaN*i");
    test("Infinity+1.0i", "Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "NaN+Infinity*i");
    test("NaN", "NaN+NaN*i");
    test("0.0", "0.0");
    test("-0.0", "-0.0i");
    test("-0.0-0.0i", "0.0");
    test("1.5-0.0i", "2.0#2-0.0i");
}

#[test]
fn square_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).square();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().square()),
            ComparableComplexFloatRef(&z)
        );
        let mut w = x.clone();
        w.square_assign();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));

        assert_eq!(
            ComparableComplexFloatRef(&(&x * &x)),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x * x.clone())),
            ComparableComplexFloatRef(&z)
        );
        // - (-x)^2 = x^2 and (ix)^2 = -x^2, except that a zero part may have a different sign,
        //   which can
        // also affect a NaN or infinite result
        let same =
            |p: &ComplexFloat, q: &ComplexFloat| p == q || p.real.is_nan() || p.imaginary.is_nan();
        assert!(same(&z, &(-&x).square()));
        assert!(same(&z, &-(&x).mul_i().square()));
    });
}

// Products that overflow or underflow, one part at a time.
#[test]
fn square_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.square_prec_round_ref(10, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).square_prec_round_ref(10, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
    };
    test(
        "1.0E+200000000+1.0i",
        Floor,
        Ceiling,
        "7.feE+268435455+2.00E+200000000i",
        Less,
        Equal,
    );
    test(
        "1.0E+200000000+1.0i",
        Ceiling,
        Down,
        "Infinity+2.00E+200000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000+1.0i",
        Down,
        Up,
        "7.feE+268435455+2.00E+200000000i",
        Less,
        Equal,
    );
    test(
        "1.0E+200000000+1.0i",
        Up,
        Nearest,
        "Infinity+2.00E+200000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000+1.0i",
        Nearest,
        Floor,
        "Infinity+2.00E+200000000i",
        Greater,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        Floor,
        Ceiling,
        "-0.0+Infinity*i",
        Equal,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        Ceiling,
        Down,
        "7.feE+268435455i",
        Equal,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        Down,
        Up,
        "Infinity*i",
        Equal,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        Up,
        Nearest,
        "Infinity*i",
        Equal,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        Nearest,
        Floor,
        "7.feE+268435455i",
        Equal,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+200000000i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+200000000i",
        Ceiling,
        Down,
        "-7.feE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0E+200000000i",
        Down,
        Up,
        "-7.feE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+200000000i",
        Up,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0E+200000000i",
        Nearest,
        Floor,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "3.0E-200000000+1.0i",
        Floor,
        Ceiling,
        "-1.000+6.00E-200000000i",
        Less,
        Equal,
    );
    test(
        "3.0E-200000000+1.0i",
        Ceiling,
        Down,
        "-0.ffc+6.00E-200000000i",
        Greater,
        Equal,
    );
    test(
        "3.0E-200000000+1.0i",
        Down,
        Up,
        "-0.ffc+6.00E-200000000i",
        Greater,
        Equal,
    );
    test(
        "3.0E-200000000+1.0i",
        Up,
        Nearest,
        "-1.000+6.00E-200000000i",
        Less,
        Equal,
    );
    test(
        "3.0E-200000000+1.0i",
        Nearest,
        Floor,
        "-1.000+6.00E-200000000i",
        Less,
        Equal,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        Floor,
        Ceiling,
        "-1.000E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        Ceiling,
        Down,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        Up,
        Nearest,
        "-1.000E-268435456",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        Nearest,
        Floor,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "8.fcE-200000000+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Ceiling,
        Down,
        "9.00E-200000000",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "8.fcE-200000000+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Up,
        Nearest,
        "9.00E-200000000",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+1.0E-200000000i",
        Nearest,
        Floor,
        "9.00E-200000000",
        Greater,
        Less,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Floor,
        Ceiling,
        "8.fcE-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Ceiling,
        Down,
        "9.00E-268435456",
        Greater,
        Less,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Down,
        Up,
        "8.fcE-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Up,
        Nearest,
        "9.00E-268435456",
        Greater,
        Less,
    );
    test(
        "3.0E-134217728+1.0E-134217729i",
        Nearest,
        Floor,
        "9.00E-268435456",
        Greater,
        Less,
    );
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
        for (prec_re, prec_im) in [(20, 1500), (1500, 20), (4000, 4000)] {
            for rm in [Floor, Ceiling, Down, Up, Nearest] {
                let (z, o_re, o_im) = x.square_prec_round_ref(prec_re, prec_im, rm, rm);
                assert!(z.is_valid());
                let (z_alt, o_re_alt, o_im_alt) =
                    ComplexFloat::from_gaussian_rational_prec_round_ref(
                        &exact, prec_re, prec_im, rm, rm,
                    );
                assert_eq!(
                    ComparableComplexFloatRef(&z),
                    ComparableComplexFloatRef(&z_alt)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }
        }
    }
}

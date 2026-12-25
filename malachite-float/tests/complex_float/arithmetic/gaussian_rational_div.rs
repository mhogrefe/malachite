// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_pair_gen,
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_5,
    complex_float_gaussian_rational_part_precs_gen, complex_float_gaussian_rational_rms_gen_var_5,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_gaussian_rational_div_prec_round() {
    let test = |s,
                t,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::gaussian_rational_div_prec_round(
                x.clone(),
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::gaussian_rational_div_prec_round_val_ref(
                x.clone(),
                &y,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::gaussian_rational_div_prec_round_ref_val(
                &x,
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::gaussian_rational_div_prec_round_ref_ref(
                &x, &y, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
    };
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Floor,
        Ceiling,
        "-2.0#1+0.26048946#20i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Down,
        "-1.0#1+0.26048899#20i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "-1.0#1+0.26048946#20i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Nearest,
        "-2.0#1+0.26048946#20i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Floor,
        "-1.0#1+0.26048899#20i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Floor,
        Ceiling,
        "-1.1250#10+0.31#3i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Ceiling,
        Down,
        "-1.1230#10+0.25#3i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Down,
        Up,
        "-1.1230#10+0.31#3i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Up,
        Nearest,
        "-1.1250#10+0.25#3i",
        Less,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        Nearest,
        Floor,
        "-1.1250#10+0.25#3i",
        Less,
        Less,
    );
    test(
        "1/2+i/2", "1.0-1.0i", 1, 1, Exact, Exact, "0.50#1i", Equal, Equal,
    );
    test(
        "1/3",
        "Infinity+NaN*i",
        1,
        1,
        Exact,
        Exact,
        "0.0",
        Equal,
        Equal,
    );
    test("0", "1.5-2.0i", 1, 1, Floor, Floor, "-0.0", Equal, Equal);
    test(
        "1/3+i/3",
        "1.0+1.0i",
        10,
        1,
        Nearest,
        Floor,
        "0.33350#10-0.0i",
        Greater,
        Equal,
    );
    test("3", "0.75", 10, 10, Exact, Exact, "4.0000#10", Equal, Equal);
    test(
        "1/3-i/7",
        "0.0",
        1,
        1,
        Exact,
        Exact,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("1/3", "NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    // - *n != 1u32
    // - o != Equal: the denominator is inexact before it is multiplied by n
    test(
        "1/3+i/7",
        "1.00000000000000001+3.00000000000000001i",
        10,
        20,
        Floor,
        Nearest,
        "0.076172#10-0.085714340#20i",
        Less,
        Less,
    );
    test(
        "1/3+i/7",
        "1.00000000000000001+3.00000000000000001i",
        20,
        10,
        Ceiling,
        Up,
        "0.076190591#20-0.085815#10i",
        Greater,
        Less,
    );
}

#[test]
fn test_gaussian_rational_div_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::gaussian_rational_div_prec(x.clone(), y.clone(), prec_re, prec_im),
                ComplexFloat::gaussian_rational_div_prec_val_ref(x.clone(), &y, prec_re, prec_im),
                ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y.clone(), prec_re, prec_im),
                ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
        };
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        1,
        20,
        "-1.0#1+0.26048946#20i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        10,
        3,
        "-1.1250#10+0.25#3i",
        Less,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        100,
        1,
        "-1.1242496583241189452850644554094#100+0.25#1i",
        Greater,
        Less,
    );
    test("1/2+i/2", "1.0-1.0i", 1, 1, "0.50#1i", Equal, Equal);
    test("1/3", "Infinity+NaN*i", 1, 1, "0.0", Equal, Equal);
    test("0", "1.5-2.0i", 1, 1, "0.0", Equal, Equal);
    test("1/3+i/3", "1.0+1.0i", 10, 1, "0.33350#10", Greater, Equal);
    test("3", "0.75", 10, 10, "4.0000#10", Equal, Equal);
    test("1/3-i/7", "0.0", 1, 1, "Infinity-Infinity*i", Equal, Equal);
    test("1/3", "NaN", 1, 1, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_gaussian_rational_div_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::gaussian_rational_div_round(x.clone(), y.clone(), rm_re, rm_im),
            ComplexFloat::gaussian_rational_div_round_val_ref(x.clone(), &y, rm_re, rm_im),
            ComplexFloat::gaussian_rational_div_round_ref_val(&x, y.clone(), rm_re, rm_im),
            ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
    };
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "-1.124249667#27+0.2604892626#27i",
        Less,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        Ceiling,
        Down,
        "-1.124249652#27+0.2604892589#27i",
        Greater,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-1.124249652#27+0.2604892626#27i",
        Greater,
        Greater,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        Up,
        Nearest,
        "-1.124249667#27+0.2604892589#27i",
        Less,
        Less,
    );
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        Nearest,
        Floor,
        "-1.124249652#27+0.2604892589#27i",
        Greater,
        Less,
    );
    test(
        "1/2+i/2",
        "1.0-1.0i",
        Floor,
        Up,
        "-0.0+0.50#1i",
        Equal,
        Equal,
    );
    test("1/3", "Infinity+NaN*i", Floor, Up, "0.0", Equal, Equal);
    test("0", "1.5-2.0i", Floor, Up, "-0.0", Equal, Equal);
    test("1/3+i/3", "1.0+1.0i", Floor, Up, "0.25#1", Less, Equal);
    test("3", "0.75", Floor, Up, "4.0#2", Equal, Equal);
    test(
        "1/3-i/7",
        "0.0",
        Floor,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("1/3", "NaN", Floor, Up, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round(x, y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round(x, y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round(x, y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_3() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round(x, y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_val_ref_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_val_ref(x, &y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_val_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_val(&x, y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_round_ref_ref_fail_4() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec(x, y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_val_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_val_ref(x, &y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_val_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, 0, 5);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec(x, y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_val_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_val_ref(x, &y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_val_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_prec_ref_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, 5, 0);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round(x, y, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_val_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round_val_ref(x, &y, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_ref_val_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round_ref_val(&x, y, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_ref_ref_fail_1() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, Exact, Floor);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round(x, y, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_val_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round_val_ref(x, &y, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_ref_val_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round_ref_val(&x, y, Floor, Exact);
}

#[test]
#[should_panic]
fn gaussian_rational_div_round_ref_ref_fail_2() {
    let x = GaussianRational::from_str("1/3+22i/7").unwrap();
    let y = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, Floor, Exact);
}

fn gaussian_rational_div_prec_round_helper(
    (y, x, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        GaussianRational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_ref(
        &x, &y, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (w, p_re, p_im) = ComplexFloat::gaussian_rational_div_prec_round(
        x.clone(),
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = ComplexFloat::gaussian_rational_div_prec_round_val_ref(
        x.clone(),
        &y,
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = ComplexFloat::gaussian_rational_div_prec_round_ref_val(
        &x,
        y.clone(),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) =
            ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if y != 0u32 {
        let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_round(
            x.clone(),
            ComplexBigExponentFloat::from(&y),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(ComplexBigExponentFloat::from(&z)),
            ComparableComplexBigExponentFloat(w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(q) = GaussianRational::try_from(&y)
        && q != 0u32
    {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec_round(&x / q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn gaussian_rational_div_prec_round_properties() {
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
        .test_properties(gaussian_rational_div_prec_round_helper);

    // - large values
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_5()
        .test_properties_with_config(&large_config(), gaussian_rational_div_prec_round_helper);
}

fn gaussian_rational_div_prec_helper(
    (y, x, prec_re, prec_im): (ComplexFloat, GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::gaussian_rational_div_prec_ref_ref(&x, &y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_prec(x.clone(), y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_prec_val_ref(x.clone(), &y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_prec_ref_val(&x, y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if y != 0u32 {
        let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec(
            x.clone(),
            ComplexBigExponentFloat::from(&y),
            prec_re,
            prec_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(ComplexBigExponentFloat::from(&z)),
            ComparableComplexBigExponentFloat(w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(q) = GaussianRational::try_from(&y)
        && q != 0u32
    {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec(&x / q, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn gaussian_rational_div_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen()
        .test_properties(gaussian_rational_div_prec_helper);

    // - large values
    complex_float_gaussian_rational_part_precs_gen()
        .test_properties_with_config(&large_config(), gaussian_rational_div_prec_helper);
}

fn gaussian_rational_div_round_helper(
    (y, x, rm_re, rm_im): (ComplexFloat, GaussianRational, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::gaussian_rational_div_round_ref_ref(&x, &y, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_round(x.clone(), y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_round_val_ref(x.clone(), &y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_round_ref_val(&x, y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let prec = max(y.real.significant_bits(), y.imaginary.significant_bits());
    let (w, p_re, p_im) =
        ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, prec, prec, rm_re, rm_im);
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    if rm_re == Nearest && rm_im == Nearest {
        assert_eq!(
            ComparableComplexFloatRef(&z),
            ComparableComplexFloatRef(&(&x / &y))
        );
    }
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if y != 0u32 {
        let (w, p_re, p_im) = ComplexBigExponentFloat::gaussian_rational_div_prec_round(
            x.clone(),
            ComplexBigExponentFloat::from(&y),
            prec,
            prec,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexBigExponentFloat(ComplexBigExponentFloat::from(&z)),
            ComparableComplexBigExponentFloat(w)
        );
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the quotient of finite values, computed exactly and then rounded, except that a zero part
    //   may
    // have a different sign
    if let Ok(q) = GaussianRational::try_from(&y)
        && q != 0u32
    {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec_round(&x / q, prec, prec, rm_re, rm_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn gaussian_rational_div_round_properties() {
    complex_float_gaussian_rational_rms_gen_var_5()
        .test_properties(gaussian_rational_div_round_helper);

    // - large values
    complex_float_gaussian_rational_rms_gen_var_5()
        .test_properties_with_config(&large_config(), gaussian_rational_div_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_gaussian_rational_div() {
    let test = |s, t, out: &str| {
        let x = GaussianRational::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for z in [x.clone() / y.clone(), x.clone() / &y, &x / y.clone(), &x / &y] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "1/3+22i/7",
        "0.33333333-2.7182818i",
        "-1.124249652#27+0.2604892589#27i",
    );
    test("1/3+2i", "Infinity+NaN*i", "0.0");
    test("-3i", "Infinity+NaN*i", "-0.0i");
    test("0", "Infinity+NaN*i", "0.0");
    test("-2/7", "Infinity+NaN*i", "-0.0");
    test("1/3+2i", "NaN-Infinity*i", "-0.0");
    test("-3i", "NaN-Infinity*i", "0.0");
    test("0", "NaN-Infinity*i", "0.0");
    test("-2/7", "NaN-Infinity*i", "-0.0-0.0i");
    test("1/3+2i", "Infinity+1.0i", "0.0");
    test("-3i", "Infinity+1.0i", "-0.0i");
    test("0", "Infinity+1.0i", "0.0");
    test("-2/7", "Infinity+1.0i", "-0.0");
    test("1/3+2i", "-Infinity-Infinity*i", "-0.0-0.0i");
    test("-3i", "-Infinity-Infinity*i", "0.0");
    test("0", "-Infinity-Infinity*i", "-0.0");
    test("-2/7", "-Infinity-Infinity*i", "-0.0i");
    test("1/3+2i", "NaN", "NaN+NaN*i");
    test("-3i", "NaN", "NaN+NaN*i");
    test("0", "NaN", "NaN+NaN*i");
    test("-2/7", "NaN", "NaN+NaN*i");
    test("1/3+2i", "0.0", "Infinity+Infinity*i");
    test("-3i", "0.0", "NaN-Infinity*i");
    test("0", "0.0", "NaN+NaN*i");
    test("-2/7", "0.0", "-Infinity+NaN*i");
    test("1/3+2i", "1.0+NaN*i", "NaN+NaN*i");
    test("-3i", "1.0+NaN*i", "NaN+NaN*i");
    test("0", "1.0+NaN*i", "NaN+NaN*i");
    test("-2/7", "1.0+NaN*i", "NaN+NaN*i");
    test("1/3+2i", "1.5-0.0i", "0.25#2+1.5#2i");
    test("-3i", "1.5-0.0i", "-2.0#2i");
    test("0", "1.5-0.0i", "0.0");
    test("-2/7", "1.5-0.0i", "-0.19#2");
    test("1/3+2i", "-0.0-0.0i", "-Infinity-Infinity*i");
    test("-3i", "-0.0-0.0i", "NaN+Infinity*i");
    test("0", "-0.0-0.0i", "NaN+NaN*i");
    test("-2/7", "-0.0-0.0i", "Infinity+NaN*i");
    test("1/3+2i", "-0.0+1.0i", "2.0#1-0.25#1i");
    test("-3i", "-0.0+1.0i", "-4.0#1");
    test("0", "-0.0+1.0i", "-0.0i");
    test("-2/7", "-0.0+1.0i", "0.25#1i");
    test("1/2+i/2", "1.0-1.0i", "0.50#1i");
}

#[test]
fn gaussian_rational_div_properties() {
    complex_float_gaussian_rational_pair_gen().test_properties(|(y, x)| {
        let z = &x / &y;
        assert!(z.is_valid());
        for w in [x.clone() / y.clone(), x.clone() / &y, &x / y.clone()] {
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        }
    });
}

// - n.significant_bits() > 1 << 26
#[test]
fn gaussian_rational_div_large_denominator() {
    const SHIFT: u64 = (1 << 26) + 1;
    let x = GaussianRational::from_str("3+5i").unwrap();
    let y = ComplexFloat::from_str("1.0-7.0i").unwrap();
    let shifted_x = &x >> SHIFT;
    for rm in [Floor, Nearest] {
        let (z, o_re, o_im) =
            ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&shifted_x, &y, 5, 10, rm, rm);
        assert!(z.is_valid());
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::gaussian_rational_div_prec_round_ref_ref(&x, &y, 5, 10, rm, rm);
        assert_eq!(
            ComparableComplexFloatRef(&(z << SHIFT)),
            ComparableComplexFloatRef(&z_alt)
        );
        assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
    }
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_float::test_util::generators::{
    complex_float_gaussian_rational_pair_gen,
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_2,
    complex_float_gaussian_rational_part_precs_gen, complex_float_gaussian_rational_rms_gen_var_2,
    complex_float_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComparableFloatRef, ComplexFloat, Float};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_sub_gaussian_rational_prec_round() {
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
                .sub_gaussian_rational_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .sub_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.sub_gaussian_rational_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.sub_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.sub_gaussian_rational_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.sub_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        "-7.5e-9#1-5.8611374#20i",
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
        "-3.7e-9#1-5.8611374#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Down,
        Up,
        "-3.7e-9#1-5.8611450#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Up,
        Nearest,
        "-7.5e-9#1-5.8611374#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        1,
        20,
        Nearest,
        Floor,
        "-3.7e-9#1-5.8611450#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Floor,
        Ceiling,
        "-4.9695e-9#10-5.0#3i",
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
        "-4.9622e-9#10-5.0#3i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Down,
        Up,
        "-4.9622e-9#10-6.0#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Up,
        Nearest,
        "-4.9695e-9#10-6.0#3i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        Nearest,
        Floor,
        "-4.9695e-9#10-6.0#3i",
        Less,
        Less,
    );
    test(
        "1.5-2.0i",
        "1/2+3i",
        2,
        3,
        Exact,
        Exact,
        "1.0#2-5.0#3i",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        "1/3+i",
        5,
        1,
        Exact,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "1/3+i/7",
        10,
        20,
        Nearest,
        Nearest,
        "-0.33350#10-0.14285707#20i",
        Less,
        Greater,
    );
}

#[test]
fn test_sub_gaussian_rational_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = GaussianRational::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone()
                    .sub_gaussian_rational_prec(y.clone(), prec_re, prec_im),
                x.clone()
                    .sub_gaussian_rational_prec_val_ref(&y, prec_re, prec_im),
                x.sub_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im),
                x.sub_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.sub_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            let mut z = x;
            assert_eq!(
                z.sub_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im),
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
        "-3.7e-9#1-5.8611374#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        10,
        3,
        "-4.9695e-9#10-6.0#3i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        100,
        1,
        "-4.9670537312825520833333333333353e-9#100-4.0#1i",
        Less,
        Greater,
    );
    test(
        "Infinity+1.0i",
        "1/3+i/3",
        5,
        1,
        "Infinity+0.50#1i",
        Equal,
        Less,
    );
    test("NaN", "1/3+i/3", 5, 10, "NaN-0.33350#10i", Equal, Less);
}

#[test]
fn test_sub_gaussian_rational_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .sub_gaussian_rational_round(y.clone(), rm_re, rm_im),
            x.clone()
                .sub_gaussian_rational_round_val_ref(&y, rm_re, rm_im),
            x.sub_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im),
            x.sub_gaussian_rational_round_ref_ref(&y, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.sub_gaussian_rational_round_assign(y.clone(), rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        assert_eq!(
            z.sub_gaussian_rational_round_assign_ref(&y, rm_re, rm_im),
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
        "-4.967053768e-9#27-5.861138940#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Ceiling,
        Down,
        "-4.967053713e-9#27-5.861138940#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Down,
        Up,
        "-4.967053713e-9#27-5.861138999#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Up,
        Nearest,
        "-4.967053768e-9#27-5.861138940#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        Nearest,
        Floor,
        "-4.967053713e-9#27-5.861138999#27i",
        Greater,
        Less,
    );
    test("1.5-2.0i", "1/2-2i", Exact, Exact, "1.0#2", Equal, Equal);
    test(
        "0.33333333",
        "1/3+i/7",
        Floor,
        Floor,
        "-4.967053768e-9#27-0.1428571437#27i",
        Less,
        Less,
    );
    test(
        "0.33333333i",
        "1/3+i/7",
        Floor,
        Floor,
        "-0.3333333358#27+0.1904761847#27i",
        Less,
        Less,
    );
    test("0.0", "1/3+i/7", Up, Up, "-0.50#1-0.25#1i", Less, Less);
    test("NaN", "1/3+i/7", Up, Up, "NaN-0.25#1i", Equal, Less);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        100,
        1,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        1,
        100,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 0, 5);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        0,
        5,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_val_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_val(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_ref_ref(&GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign(GaussianRational::from_str("1/3+22i/7").unwrap(), 5, 0);
}

#[test]
#[should_panic]
fn sub_gaussian_rational_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_prec_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        5,
        0,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_val_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_ref_val(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_ref_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_assign(
        GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sub_gaussian_rational_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sub_gaussian_rational_round_assign_ref(
        &GaussianRational::from_str("1/3+22i/7").unwrap(),
        Floor,
        Exact,
    );
}

#[test]
fn sub_gaussian_rational_prec_round_properties() {
    complex_float_gaussian_rational_part_precs_and_rms_gen_var_2().test_properties(
        |(x, y, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) =
                x.sub_gaussian_rational_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            let (w, p_re, p_im) = x.clone().sub_gaussian_rational_prec_round(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x
                .clone()
                .sub_gaussian_rational_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let (w, p_re, p_im) = x.sub_gaussian_rational_prec_round_ref_val(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            let mut w = x.clone();
            let os = w.sub_gaussian_rational_prec_round_assign(
                y.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), os);
            let mut w = x.clone();
            let os =
                w.sub_gaussian_rational_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), os);

            // - each part is the result for the parts
            let (real, p_re) = x
                .real
                .sub_rational_prec_round_ref_val(y.real(), prec_re, rm_re);
            let (imaginary, p_im) =
                x.imaginary
                    .sub_rational_prec_round_ref_val(y.imaginary(), prec_im, rm_im);
            let w = ComplexFloat { real, imaginary };
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            // - x - y = x + (-y)
            let (w, p_re, p_im) =
                x.add_gaussian_rational_prec_round_ref_val(-&y, prec_re, prec_im, rm_re, rm_im);
            assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
            assert_eq!((o_re, o_im), (p_re, p_im));
            if rm_re == Nearest && rm_im == Nearest {
                let (w, p_re, p_im) = x.sub_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
                assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
                assert_eq!((o_re, o_im), (p_re, p_im));
            }
            // - if y can be converted exactly, that gives the same result, except that a zero part
            //   may have
            // a different sign
            if let Ok(q) = ComplexFloat::try_from(&y) {
                let (w, p_re, p_im) = x.sub_prec_round_ref_val(q, prec_re, prec_im, rm_re, rm_im);
                assert_eq!((o_re, o_im), (p_re, p_im));
                assert!(z == w || w.real.is_nan() || w.imaginary.is_nan());
            }
            // - the difference of two finite values, computed exactly and then rounded, except that
            //   a zero part may
            // have a different sign
            if let Ok(p) = GaussianRational::try_from(&x) {
                let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
                    p - &y,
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
        },
    );
}

#[test]
fn sub_gaussian_rational_prec_properties() {
    complex_float_gaussian_rational_part_precs_gen().test_properties(|(x, y, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.sub_gaussian_rational_prec_ref_ref(&y, prec_re, prec_im);
        assert!(z.is_valid());
        let (w, p_re, p_im) = x
            .clone()
            .sub_gaussian_rational_prec(y.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x
            .clone()
            .sub_gaussian_rational_prec_val_ref(&y, prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.sub_gaussian_rational_prec_ref_val(y.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.sub_gaussian_rational_prec_assign(y.clone(), prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);
        let mut w = x.clone();
        let os = w.sub_gaussian_rational_prec_assign_ref(&y, prec_re, prec_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - each part is the result for the parts
        let (real, p_re) = x.real.sub_rational_prec_ref_val(y.real(), prec_re);
        let (imaginary, p_im) = x
            .imaginary
            .sub_rational_prec_ref_val(y.imaginary(), prec_im);
        let w = ComplexFloat { real, imaginary };
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - x - y = x + (-y)
        let (w, p_re, p_im) = x.add_gaussian_rational_prec_ref_val(-&y, prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - if y can be converted exactly, that gives the same result, except that a zero part may
        //   have
        // a different sign
        if let Ok(q) = ComplexFloat::try_from(&y) {
            let (w, p_re, p_im) = x.sub_prec_ref_val(q, prec_re, prec_im);
            assert_eq!((o_re, o_im), (p_re, p_im));
            assert!(z == w || w.real.is_nan() || w.imaginary.is_nan());
        }
        // - the difference of two finite values, computed exactly and then rounded, except that a
        //   zero part may
        // have a different sign
        if let Ok(p) = GaussianRational::try_from(&x) {
            let (w, p_re, p_im) =
                ComplexFloat::from_gaussian_rational_prec(p - &y, prec_re, prec_im);
            assert_eq!((o_re, o_im), (p_re, p_im));
            assert_eq!(z, w);
            assert_eq!(z.real.get_prec(), w.real.get_prec());
            assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
        }
    });
}

#[test]
fn sub_gaussian_rational_round_properties() {
    complex_float_gaussian_rational_rms_gen_var_2().test_properties(|(x, y, rm_re, rm_im)| {
        let (z, o_re, o_im) = x.sub_gaussian_rational_round_ref_ref(&y, rm_re, rm_im);
        assert!(z.is_valid());
        let (w, p_re, p_im) = x
            .clone()
            .sub_gaussian_rational_round(y.clone(), rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x
            .clone()
            .sub_gaussian_rational_round_val_ref(&y, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let (w, p_re, p_im) = x.sub_gaussian_rational_round_ref_val(y.clone(), rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        let mut w = x.clone();
        let os = w.sub_gaussian_rational_round_assign(y.clone(), rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);
        let mut w = x.clone();
        let os = w.sub_gaussian_rational_round_assign_ref(&y, rm_re, rm_im);
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), os);

        // - a zero part uses the precision of the other part
        let max_prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
        let part_prec = |p: &Float| {
            if *p == 0u32 {
                max_prec
            } else {
                p.significant_bits()
            }
        };
        let prec_re = part_prec(&x.real);
        let prec_im = part_prec(&x.imaginary);
        // - each part is the result for the parts
        let (real, p_re) = x
            .real
            .sub_rational_prec_round_ref_val(y.real(), prec_re, rm_re);
        let (imaginary, p_im) =
            x.imaginary
                .sub_rational_prec_round_ref_val(y.imaginary(), prec_im, rm_im);
        let w = ComplexFloat { real, imaginary };
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        // - x - y = x + (-y)
        let (w, p_re, p_im) = x.add_gaussian_rational_round_ref_val(-&y, rm_re, rm_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
        if rm_re == Nearest && rm_im == Nearest {
            assert_eq!(
                ComparableComplexFloatRef(&z),
                ComparableComplexFloatRef(&(&x - &y))
            );
        }
        // - the difference of two finite values, computed exactly and then rounded, except that a
        //   zero part may
        // have a different sign
        if let Ok(p) = GaussianRational::try_from(&x) {
            let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec_round(
                p - &y,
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
    });
}

#[test]
fn test_sub_gaussian_rational() {
    // - `out` is x - y, and `rev_out` is y - x
    let test = |s, t, out: &str, rev_out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = GaussianRational::from_str(t).unwrap();
        for z in [x.clone() - y.clone(), x.clone() - &y, &x - y.clone(), &x - &y] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
        for z in [y.clone() - x.clone(), y.clone() - &x, &y - x.clone(), &y - &x] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), rev_out);
        }
        let mut z = x.clone();
        z -= y.clone();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x;
        z -= &y;
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test("0.0", "0", "0.0", "-0.0-0.0i");
    test("1.5-2.0i", "1/2+3i", "1.0#2-4.0#1i", "-1.0#2+4.0#1i");
    test("1.5-2.0i", "3/2-2i", "0.0", "0.0");
    test("1.5-2.0i", "-3/2+2i", "3.0#2-4.0#1i", "-3.0#2+4.0#1i");
    test(
        "0.33333333",
        "1/3+i/7",
        "-4.967053713e-9#27-0.1428571437#27i",
        "4.967053713e-9#27+0.1428571437#27i",
    );
    test(
        "0.33333333i",
        "1/3+i/7",
        "-0.3333333321#27+0.1904761847#27i",
        "0.3333333321#27-0.1904761847#27i",
    );
    test("0.0", "1/3+i/7", "-0.25#1-0.12#1i", "0.25#1+0.12#1i");
    test("-0.0-0.0i", "0", "-0.0-0.0i", "0.0");
    test("1.5-0.0i", "0", "1.5#2-0.0i", "-1.5#2");
    test(
        "Infinity+1.0i",
        "1/3",
        "Infinity+1.0#1i",
        "-Infinity-1.0#1i",
    );
    test("NaN+1.0i", "1/3+i", "NaN", "NaN");
    test("NaN-Infinity*i", "1/3", "NaN-Infinity*i", "NaN+Infinity*i");
    test(
        "0.33333333-2.7182818i",
        "1/3+22i/7",
        "-4.967053713e-9#27-5.861138940#27i",
        "4.967053713e-9#27+5.861138940#27i",
    );
    test("NaN", "1/3+i/3", "NaN-0.25#1i", "NaN+0.25#1i");
}

#[test]
fn sub_gaussian_rational_properties() {
    complex_float_gaussian_rational_pair_gen().test_properties(|(x, y)| {
        let z = &x - &y;
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&(x.clone() - y.clone())),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(x.clone() - &y)),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&x - y.clone())),
            ComparableComplexFloatRef(&z)
        );
        let mut w = x.clone();
        w -= y.clone();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        let mut w = x.clone();
        w -= &y;
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));

        let r = &y - &x;
        assert!(r.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&(y.clone() - x.clone())),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(y.clone() - &x)),
            ComparableComplexFloatRef(&r)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(&y - x.clone())),
            ComparableComplexFloatRef(&r)
        );
        // - y - x = -(x - y), except that a zero part may have a different sign
        let w = -&z;
        assert!(r == w || w.real.is_nan() || w.imaginary.is_nan());
        assert_eq!(r.real.get_prec(), w.real.get_prec());
        assert_eq!(r.imaginary.get_prec(), w.imaginary.get_prec());

        // - a nonzero part is the result for the parts, as is a zero part if the other part is zero
        if x.real != 0u32 || x.imaginary == 0u32 {
            assert_eq!(
                ComparableFloatRef(&z.real),
                ComparableFloatRef(&(&x.real - y.real()))
            );
            assert_eq!(
                ComparableFloatRef(&r.real),
                ComparableFloatRef(&(y.real() - &x.real))
            );
        }
        if x.imaginary != 0u32 || x.real == 0u32 {
            assert_eq!(
                ComparableFloatRef(&z.imaginary),
                ComparableFloatRef(&(&x.imaginary - y.imaginary()))
            );
            assert_eq!(
                ComparableFloatRef(&r.imaginary),
                ComparableFloatRef(&(y.imaginary() - &x.imaginary))
            );
        }
    });

    complex_float_gen().test_properties(|x| {
        assert_eq!(
            ComparableComplexFloatRef(&(&x - GaussianRational::ZERO)),
            ComparableComplexFloatRef(&x)
        );
        assert_eq!(
            ComparableComplexFloatRef(&(GaussianRational::ZERO - &x)),
            ComparableComplexFloatRef(&-&x)
        );
    });
}

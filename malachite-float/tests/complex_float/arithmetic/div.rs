// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::max;
use malachite_base::num::arithmetic::traits::{Conjugate, DivI};
use malachite_base::num::basic::traits::{I, One};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloat;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_pair_gen, complex_float_pair_part_precs_and_rms_gen_var_4,
    complex_float_pair_part_precs_gen, complex_float_pair_rms_gen_var_4,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat, Float};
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
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone()
                .div_prec_round(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.clone()
                .div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im),
            x.div_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im),
            x.div_prec_round_ref_ref(&y, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.div_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x.clone();
        assert_eq!(
            z.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im),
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
        "-1.0#1-0.41209698#20i",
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
        "-0.50#1-0.41209698#20i",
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
        "-0.50#1-0.41209745#20i",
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
        "-1.0#1-0.41209698#20i",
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
        "-0.50#1-0.41209745#20i",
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
        "-0.68066#10-0.38#3i",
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
        "-0.67969#10-0.38#3i",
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
        "-0.67969#10-0.44#3i",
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
        "-0.68066#10-0.44#3i",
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
        "-0.67969#10-0.44#3i",
        Greater,
        Less,
    );
    test(
        "5.0+5.0i",
        "1.0+3.0i",
        1,
        1,
        Exact,
        Exact,
        "2.0#1-1.0#1i",
        Equal,
        Equal,
    );
    test(
        "5.5+5.0i",
        "1.0+3.0i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0#1-1.0#1i",
        Less,
        Greater,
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
    test("0.0", "1.5-2.0i", 1, 1, Floor, Floor, "-0.0", Equal, Equal);
    test(
        "1.0+1.0i",
        "1.0+1.0i",
        1,
        1,
        Exact,
        Floor,
        "1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0+1.0i",
        "1.0-1.0i",
        1,
        1,
        Floor,
        Exact,
        "-0.0+1.0#1i",
        Equal,
        Equal,
    );
    test(
        "1.0e100-1.0e-100i",
        "1.0e100-1.0e-100i",
        1,
        1,
        Exact,
        Exact,
        "1.0#1",
        Equal,
        Equal,
    );
    test(
        "3.0+1.0i",
        "1.0",
        1,
        1,
        Nearest,
        Exact,
        "4.0#1+1.0#1i",
        Greater,
        Equal,
    );
    test(
        "3.0+1.0i",
        "1.0i",
        1,
        1,
        Exact,
        Nearest,
        "1.0#1-4.0#1i",
        Equal,
        Less,
    );
    test(
        "1.0",
        "0.0",
        1,
        1,
        Exact,
        Exact,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_div_prec() {
    let test =
        |s, t, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
            for (z, o_re, o_im) in [
                x.clone().div_prec(y.clone(), prec_re, prec_im),
                x.clone().div_prec_val_ref(&y, prec_re, prec_im),
                x.div_prec_ref_val(y.clone(), prec_re, prec_im),
                x.div_prec_ref_ref(&y, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!((o_re, o_im), (o_re_out, o_im_out));
            }
            let mut z = x.clone();
            assert_eq!(
                z.div_prec_assign(y.clone(), prec_re, prec_im),
                (o_re_out, o_im_out)
            );
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            let mut z = x.clone();
            assert_eq!(
                z.div_prec_assign_ref(&y, prec_re, prec_im),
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
        "-0.50#1-0.41209698#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        10,
        3,
        "-0.67969#10-0.44#3i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        100,
        1,
        "-0.67974712508159134931862387340098#100-0.50#1i",
        Less,
        Less,
    );
    test("5.0+5.0i", "1.0+3.0i", 1, 1, "2.0#1-1.0#1i", Equal, Equal);
    test("5.5+5.0i", "1.0+3.0i", 1, 1, "2.0#1-1.0#1i", Less, Greater);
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
    test("1.0+1.0i", "1.0+1.0i", 1, 1, "1.0#1", Equal, Equal);
    test("1.0+1.0i", "1.0-1.0i", 1, 1, "1.0#1i", Equal, Equal);
    test(
        "1.0e100-1.0e-100i",
        "1.0e100-1.0e-100i",
        1,
        1,
        "1.0#1",
        Equal,
        Equal,
    );
    test("3.0+1.0i", "1.0", 1, 1, "4.0#1+1.0#1i", Greater, Equal);
    test("3.0+1.0i", "1.0i", 1, 1, "1.0#1-4.0#1i", Equal, Less);
    test("1.0", "0.0", 1, 1, "Infinity+NaN*i", Equal, Equal);
}

#[test]
fn test_div_round() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for (z, o_re, o_im) in [
            x.clone().div_round(y.clone(), rm_re, rm_im),
            x.clone().div_round_val_ref(&y, rm_re, rm_im),
            x.div_round_ref_val(y.clone(), rm_re, rm_im),
            x.div_round_ref_ref(&y, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!((o_re, o_im), (o_re_out, o_im_out));
        }
        let mut z = x.clone();
        assert_eq!(
            z.div_round_assign(y.clone(), rm_re, rm_im),
            (o_re_out, o_im_out)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x.clone();
        assert_eq!(
            z.div_round_assign_ref(&y, rm_re, rm_im),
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
        "-0.6797471270#27-0.4120970070#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Ceiling,
        Down,
        "-0.6797471195#27-0.4120970070#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Down,
        Up,
        "-0.6797471195#27-0.4120970108#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Up,
        Nearest,
        "-0.6797471270#27-0.4120970070#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        Nearest,
        Floor,
        "-0.6797471270#27-0.4120970108#27i",
        Less,
        Less,
    );
    test(
        "5.0+5.0i",
        "1.0+3.0i",
        Floor,
        Up,
        "2.0#3-1.0#3i",
        Equal,
        Equal,
    );
    test(
        "5.5+5.0i",
        "1.0+3.0i",
        Floor,
        Up,
        "2.00#4-1.25#4i",
        Less,
        Less,
    );
    test(
        "Infinity+NaN*i",
        "1.0+2.0i",
        Floor,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("1.0+2.0i", "Infinity+NaN*i", Floor, Up, "0.0", Equal, Equal);
    test("0.0", "1.5-2.0i", Floor, Up, "-0.0", Equal, Equal);
    test("1.0+1.0i", "1.0+1.0i", Floor, Up, "1.0#1", Equal, Equal);
    test(
        "1.0+1.0i",
        "1.0-1.0i",
        Floor,
        Up,
        "-0.0+1.0#1i",
        Equal,
        Equal,
    );
    test(
        "1.0e100-1.0e-100i",
        "1.0e100-1.0e-100i",
        Floor,
        Up,
        "1.000#7",
        Equal,
        Equal,
    );
    test("3.0+1.0i", "1.0", Floor, Up, "3.0#2+1.0#2i", Equal, Equal);
    test("3.0+1.0i", "1.0i", Floor, Up, "1.0#2-3.0#2i", Equal, Equal);
    test("1.0", "0.0", Floor, Up, "Infinity+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn div_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 1, 100, Exact, Floor);
}

#[test]
#[should_panic]
fn div_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_val_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_val_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_ref_val_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_val(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_ref_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_ref_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign(y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_round_assign_ref_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_round_assign_ref(&y, 100, 1, Floor, Exact);
}

#[test]
#[should_panic]
fn div_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec(y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_val_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_val(y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign(y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign_ref(&y, 0, 5);
}

#[test]
#[should_panic]
fn div_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec(y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_val_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_val(y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_ref_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign(y, 5, 0);
}

#[test]
#[should_panic]
fn div_prec_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_prec_assign_ref(&y, 5, 0);
}

#[test]
#[should_panic]
fn div_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round(y, Exact, Floor);
}

#[test]
#[should_panic]
fn div_round_val_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_val_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn div_round_ref_val_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_ref_val(y, Exact, Floor);
}

#[test]
#[should_panic]
fn div_round_ref_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_ref_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn div_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_assign(y, Exact, Floor);
}

#[test]
#[should_panic]
fn div_round_assign_ref_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_assign_ref(&y, Exact, Floor);
}

#[test]
#[should_panic]
fn div_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round(y, Floor, Exact);
}

#[test]
#[should_panic]
fn div_round_val_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_val_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn div_round_ref_val_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_ref_val(y, Floor, Exact);
}

#[test]
#[should_panic]
fn div_round_ref_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_ref_ref(&y, Floor, Exact);
}

#[test]
#[should_panic]
fn div_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_assign(y, Floor, Exact);
}

#[test]
#[should_panic]
fn div_round_assign_ref_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    x.div_round_assign_ref(&y, Floor, Exact);
}

fn div_prec_round_helper(
    (x, y, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        ComplexFloat,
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
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x
        .clone()
        .div_prec_round_val_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.div_prec_round_ref_val(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.div_prec_round_assign(y.clone(), prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.div_prec_round_assign_ref(&y, prec_re, prec_im, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    if rm_re == Nearest && rm_im == Nearest {
        let (w, p_re, p_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
        assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
        assert_eq!((o_re, o_im), (p_re, p_im));
    }
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if y != 0u32 {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from(&x).div_prec_round(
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
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) && q != 0u32
    {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec_round(p / q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn div_prec_round_properties() {
    complex_float_pair_part_precs_and_rms_gen_var_4().test_properties(div_prec_round_helper);

    // - large values
    complex_float_pair_part_precs_and_rms_gen_var_4()
        .test_properties_with_config(&large_config(), div_prec_round_helper);
}

fn div_prec_helper((x, y, prec_re, prec_im): (ComplexFloat, ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.div_prec_ref_ref(&y, prec_re, prec_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().div_prec(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.clone().div_prec_val_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.div_prec_ref_val(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.div_prec_assign(y.clone(), prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.div_prec_assign_ref(&y, prec_re, prec_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    // - dividing the conjugates gives the conjugate of the quotient, except that a zero part may
    //   have a
    // different sign
    let (w, p_re, p_im) = (&x)
        .conjugate()
        .div_prec((&y).conjugate(), prec_re, prec_im);
    let same = |a: &Float, b: &Float| a == b || a.is_nan() && b.is_nan();
    if x.real.is_finite() && x.imaginary.is_finite() {
        assert!(same(&z.real, &w.real) && same(&z.imaginary, &-&w.imaginary));
        assert_eq!((o_re, o_im.reverse()), (p_re, p_im));
    }
    // - the same as for `ComplexBigExponentFloat`s, unless the divisor is zero
    if y != 0u32 {
        let (w, p_re, p_im) = ComplexBigExponentFloat::from(&x).div_prec(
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
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) && q != 0u32
    {
        let (w, p_re, p_im) = ComplexFloat::from_gaussian_rational_prec(p / q, prec_re, prec_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn div_prec_properties() {
    complex_float_pair_part_precs_gen().test_properties(div_prec_helper);

    // - large values
    complex_float_pair_part_precs_gen()
        .test_properties_with_config(&large_config(), div_prec_helper);
}

fn div_round_helper(
    (x, y, rm_re, rm_im): (ComplexFloat, ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.div_round_ref_ref(&y, rm_re, rm_im);
    assert!(z.is_valid());
    let (w, p_re, p_im) = x.clone().div_round(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.clone().div_round_val_ref(&y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let (w, p_re, p_im) = x.div_round_ref_val(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), (p_re, p_im));
    let mut w = x.clone();
    let os = w.div_round_assign(y.clone(), rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let mut w = x.clone();
    let os = w.div_round_assign_ref(&y, rm_re, rm_im);
    assert!(w.is_valid());
    assert_eq!(ComparableComplexFloatRef(&z), ComparableComplexFloatRef(&w));
    assert_eq!((o_re, o_im), os);
    let prec = max!(
        x.real.significant_bits(),
        x.imaginary.significant_bits(),
        y.real.significant_bits(),
        y.imaginary.significant_bits()
    );
    let (w, p_re, p_im) = x.div_prec_round_ref_ref(&y, prec, prec, rm_re, rm_im);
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
        let (w, p_re, p_im) = ComplexBigExponentFloat::from(&x).div_prec_round(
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
    if let (Ok(p), Ok(q)) = (
        GaussianRational::try_from(&x),
        GaussianRational::try_from(&y),
    ) && q != 0u32
    {
        let (w, p_re, p_im) =
            ComplexFloat::from_gaussian_rational_prec_round(p / q, prec, prec, rm_re, rm_im);
        assert_eq!((o_re, o_im), (p_re, p_im));
        assert_eq!(z, w);
        assert_eq!(z.real.get_prec(), w.real.get_prec());
        assert_eq!(z.imaginary.get_prec(), w.imaginary.get_prec());
    }
}

#[test]
fn div_round_properties() {
    complex_float_pair_rms_gen_var_4().test_properties(div_round_helper);

    // - large values
    complex_float_pair_rms_gen_var_4()
        .test_properties_with_config(&large_config(), div_round_helper);
}

fn large_config() -> GenConfig {
    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 2048);
    config.insert("mean_small_n", 1024);
    config.insert("mean_stripe_n", 256);
    config
}

#[test]
fn test_div() {
    let test = |s, t, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let y = ComplexFloat::from_str(t).unwrap();
        for z in [x.clone() / y.clone(), x.clone() / &y, &x / y.clone(), &x / &y] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
        let mut z = x.clone();
        z /= y.clone();
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        let mut z = x.clone();
        z /= &y;
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
    };
    test(
        "0.33333333-2.7182818i",
        "1.4142136+3.1415927i",
        "-0.6797471270#27-0.4120970070#27i",
    );
    test("Infinity+NaN*i", "1.0+2.0i", "Infinity-Infinity*i");
    test("Infinity+NaN*i", "-3.0i", "NaN+Infinity*i");
    test("Infinity+NaN*i", "0.0", "Infinity+NaN*i");
    test("Infinity+NaN*i", "-0.0", "-Infinity+NaN*i");
    test("Infinity+NaN*i", "Infinity-1.0i", "NaN+NaN*i");
    test("Infinity+NaN*i", "NaN+Infinity*i", "NaN+NaN*i");
    test("Infinity+NaN*i", "NaN", "NaN+NaN*i");
    test("NaN-Infinity*i", "1.0+2.0i", "-Infinity-Infinity*i");
    test("NaN-Infinity*i", "-3.0i", "Infinity+NaN*i");
    test("NaN-Infinity*i", "0.0", "NaN-Infinity*i");
    test("NaN-Infinity*i", "-0.0", "NaN+Infinity*i");
    test("NaN-Infinity*i", "Infinity-1.0i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN", "NaN+NaN*i");
    test("Infinity+1.0i", "1.0+2.0i", "Infinity-Infinity*i");
    test("Infinity+1.0i", "-3.0i", "NaN+Infinity*i");
    test("Infinity+1.0i", "0.0", "Infinity+Infinity*i");
    test("Infinity+1.0i", "-0.0", "-Infinity-Infinity*i");
    test("Infinity+1.0i", "Infinity-1.0i", "NaN+NaN*i");
    test("Infinity+1.0i", "NaN+Infinity*i", "NaN+NaN*i");
    test("Infinity+1.0i", "NaN", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "1.0+2.0i", "-Infinity+NaN*i");
    test("-Infinity-Infinity*i", "-3.0i", "Infinity-Infinity*i");
    test("-Infinity-Infinity*i", "0.0", "-Infinity-Infinity*i");
    test("-Infinity-Infinity*i", "-0.0", "Infinity+Infinity*i");
    test("-Infinity-Infinity*i", "Infinity-1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "NaN+Infinity*i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "NaN", "NaN+NaN*i");
    test("NaN", "1.0+2.0i", "NaN+NaN*i");
    test("NaN", "-3.0i", "NaN+NaN*i");
    test("NaN", "0.0", "NaN+NaN*i");
    test("NaN", "-0.0", "NaN+NaN*i");
    test("NaN", "Infinity-1.0i", "NaN+NaN*i");
    test("NaN", "NaN+Infinity*i", "NaN+NaN*i");
    test("NaN", "NaN", "NaN+NaN*i");
    test("0.0", "1.0+2.0i", "0.0");
    test("0.0", "-3.0i", "0.0");
    test("0.0", "0.0", "NaN+NaN*i");
    test("0.0", "-0.0", "NaN+NaN*i");
    test("0.0", "Infinity-1.0i", "0.0");
    test("0.0", "NaN+Infinity*i", "0.0");
    test("0.0", "NaN", "NaN+NaN*i");
    test("1.0+NaN*i", "1.0+2.0i", "NaN+NaN*i");
    test("1.0+NaN*i", "-3.0i", "NaN+NaN*i");
    test("1.0+NaN*i", "0.0", "Infinity+NaN*i");
    test("1.0+NaN*i", "-0.0", "-Infinity+NaN*i");
    test("1.0+NaN*i", "Infinity-1.0i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+Infinity*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN", "NaN+NaN*i");
    test("1.5-0.0i", "1.0+2.0i", "0.25#2-0.50#2i");
    test("1.5-0.0i", "-3.0i", "0.50#2i");
    test("1.5-0.0i", "0.0", "Infinity+NaN*i");
    test("1.5-0.0i", "-0.0", "-Infinity+NaN*i");
    test("1.5-0.0i", "Infinity-1.0i", "0.0");
    test("1.5-0.0i", "NaN+Infinity*i", "-0.0i");
    test("1.5-0.0i", "NaN", "NaN+NaN*i");
    test("-0.0-0.0i", "1.0+2.0i", "-0.0");
    test("-0.0-0.0i", "-3.0i", "-0.0i");
    test("-0.0-0.0i", "0.0", "NaN+NaN*i");
    test("-0.0-0.0i", "-0.0", "NaN+NaN*i");
    test("-0.0-0.0i", "Infinity-1.0i", "-0.0i");
    test("-0.0-0.0i", "NaN+Infinity*i", "-0.0");
    test("-0.0-0.0i", "NaN", "NaN+NaN*i");
    test("-0.0+1.0i", "1.0+2.0i", "0.50#1+0.25#1i");
    test("-0.0+1.0i", "-3.0i", "-0.38#2");
    test("-0.0+1.0i", "0.0", "NaN+Infinity*i");
    test("-0.0+1.0i", "-0.0", "NaN-Infinity*i");
    test("-0.0+1.0i", "Infinity-1.0i", "-0.0");
    test("-0.0+1.0i", "NaN+Infinity*i", "0.0");
    test("-0.0+1.0i", "NaN", "NaN+NaN*i");
    test("5.0+5.0i", "1.0+3.0i", "2.0#3-1.0#3i");
    test("1.0", "3.0", "0.38#2");
}

#[test]
fn div_properties() {
    complex_float_pair_gen().test_properties(|(x, y)| {
        let z = &x / &y;
        assert!(z.is_valid());
        for w in [x.clone() / y.clone(), x.clone() / &y, &x / y.clone()] {
            assert!(w.is_valid());
            assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        }
        let mut w = x.clone();
        w /= y.clone();
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
        let mut w = x.clone();
        w /= &y;
        assert!(w.is_valid());
        assert_eq!(ComparableComplexFloatRef(&w), ComparableComplexFloatRef(&z));
    });

    complex_float_gen().test_properties(|x| {
        // - these hold except for the signs of zeros, and the parts of an infinity
        if x.real.is_finite() && x.imaginary.is_finite() {
            assert_eq!(&x / ComplexFloat::ONE, x);
            assert_eq!(&x / ComplexFloat::I, (&x).div_i());
            if x != 0u32 {
                assert_eq!(&x / &x, 1u32);
            }
        }
    });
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
    let to_complex = |(a, b)| ComplexFloat {
        real: Float::from(a),
        imaginary: Float::from(b),
    };
    // Precisions are not compared.
    let same = |a: &Float, b: &Float| {
        if a.is_nan() {
            b.is_nan()
        } else {
            a == b && a.is_sign_negative() == b.is_sign_negative()
        }
    };
    for &p in &pairs {
        let x = to_complex(p);
        for &q in &pairs {
            let y = to_complex(q);
            let expected = to_complex(c99_div(p, q));
            let z = x.div_prec_ref_ref(&y, 53, 53).0;
            assert!(
                same(&z.real, &expected.real) && same(&z.imaginary, &expected.imaginary),
                "{x} / {y}: {z} {expected}"
            );
        }
    }
}

// Quotients that overflow or underflow, one part at a time, and values whose parts have very
// different exponents.
#[test]
fn div_extreme() {
    let test = |s, t, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let y = ComplexFloat::from_string_base(16, t).unwrap();
        let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, 10, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).div_prec_round_ref_ref({:#x}, 10, 10, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, t).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!((o_re, o_im), (o_re_out, o_im_out));
    };
    test(
        "1.0E+200000000+1.0i",
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.feE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "7.feE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0i",
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "3.0E+200000000+1.0E+200000000i",
        Floor,
        Ceiling,
        "0.666+0.334i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "3.0E+200000000+1.0E+200000000i",
        Ceiling,
        Down,
        "0.668+0.333i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "3.0E+200000000+1.0E+200000000i",
        Down,
        Up,
        "0.666+0.334i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "3.0E+200000000+1.0E+200000000i",
        Up,
        Nearest,
        "0.668+0.333i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E+200000000i",
        "3.0E+200000000+1.0E+200000000i",
        Nearest,
        Floor,
        "0.666+0.333i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-200000000i",
        "3.0E-200000000+1.0E+100000000i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-200000000i",
        "3.0E-200000000+1.0E+100000000i",
        Ceiling,
        Down,
        "1.000E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-200000000i",
        "3.0E-200000000+1.0E+100000000i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-200000000i",
        "3.0E-200000000+1.0E+100000000i",
        Up,
        Nearest,
        "1.000E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-200000000i",
        "3.0E-200000000+1.0E+100000000i",
        Nearest,
        Floor,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E+68435456+1.0E+68435456i",
        Floor,
        Ceiling,
        "2.00E-268435456+1.000E-268435456i",
        Equal,
        Equal,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E+68435456+1.0E+68435456i",
        Ceiling,
        Down,
        "2.00E-268435456+1.000E-268435456i",
        Equal,
        Equal,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E+68435456+1.0E+68435456i",
        Down,
        Up,
        "2.00E-268435456+1.000E-268435456i",
        Equal,
        Equal,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E+68435456+1.0E+68435456i",
        Up,
        Nearest,
        "2.00E-268435456+1.000E-268435456i",
        Equal,
        Equal,
    );
    test(
        "1.0E-200000000+3.0E-200000000i",
        "1.0E+68435456+1.0E+68435456i",
        Nearest,
        Floor,
        "2.00E-268435456+1.000E-268435456i",
        Equal,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        "1.0E+200000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "1.000",
        Equal,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        "1.0E+200000000+1.0E-200000000i",
        Ceiling,
        Down,
        "1.000",
        Equal,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        "1.0E+200000000+1.0E-200000000i",
        Down,
        Up,
        "1.000",
        Equal,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        "1.0E+200000000+1.0E-200000000i",
        Up,
        Nearest,
        "1.000",
        Equal,
        Equal,
    );
    test(
        "1.0E+200000000+1.0E-200000000i",
        "1.0E+200000000+1.0E-200000000i",
        Nearest,
        Floor,
        "1.000-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "0.ffc-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000+1.0E-200000000i",
        Ceiling,
        Down,
        "1.000-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000+1.0E-200000000i",
        Down,
        Up,
        "0.ffc-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000+1.0E-200000000i",
        Up,
        Nearest,
        "1.000-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E+200000000+1.0E-200000000i",
        Nearest,
        Floor,
        "1.000-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Down,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "7.feE+268435455",
        Less,
        Equal,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "4.0E+268435455+4.0E+268435455i",
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        "7.0E+268435455+7.0E+268435455i",
        Floor,
        Ceiling,
        "0.0",
        Less,
        Equal,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        "7.0E+268435455+7.0E+268435455i",
        Ceiling,
        Down,
        "1.000E-268435456",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        "7.0E+268435455+7.0E+268435455i",
        Down,
        Up,
        "0.0",
        Less,
        Equal,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        "7.0E+268435455+7.0E+268435455i",
        Up,
        Nearest,
        "1.000E-268435456",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        "7.0E+268435455+7.0E+268435455i",
        Nearest,
        Floor,
        "-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-200000000",
        "1.8E+68435456+0.8E+68435456i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.8E+68435456+0.8E+68435456i",
        Ceiling,
        Down,
        "1.000E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.8E+68435456+0.8E+68435456i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.8E+68435456+0.8E+68435456i",
        Up,
        Nearest,
        "1.000E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.8E+68435456+0.8E+68435456i",
        Nearest,
        Floor,
        "1.000E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
}

// The exponents are too large for the `Float` path.
// - z.real == 0u32
// - z.imaginary == 0u32
#[test]
fn div_large_exponent_zero_part() {
    const SHIFT: u32 = 100000000;
    for s in ["3.0", "-3.0", "3.0i", "-3.0i", "3.0-0.0i", "-0.0+3.0i"] {
        for t in ["1.0i", "-1.0i", "1.0", "-7.0-0.0i"] {
            let x = ComplexFloat::from_str(s).unwrap();
            let y = ComplexFloat::from_str(t).unwrap();
            for rm in [Floor, Ceiling, Down, Up, Nearest] {
                let (z, o_re, o_im) = (&x << SHIFT).div_prec_round_ref_ref(&y, 5, 10, rm, rm);
                assert!(z.is_valid());
                let (z_alt, o_re_alt, o_im_alt) = x.div_prec_round_ref_ref(&y, 5, 10, rm, rm);
                assert_eq!(
                    ComparableComplexFloatRef(&(z >> SHIFT)),
                    ComparableComplexFloatRef(&z_alt)
                );
                assert_eq!((o_re, o_im), (o_re_alt, o_im_alt));
            }
        }
    }
}

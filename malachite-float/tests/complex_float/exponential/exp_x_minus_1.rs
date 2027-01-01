// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::exponential::traits::{ExpXMinus1, ExpXMinus1Assign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_7, complex_float_part_precs_gen,
    complex_float_rms_gen_var_6,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_exp_x_minus_1_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.exp_x_minus_1_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.exp_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.exp_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "-4.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-2.0#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-2.0#1-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-4.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-4.0#1-0.57329149936544665423904645594530#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-2.0#1-0.57329149936544665423904645594609#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-2.0#1-0.57329149936544665423904645594609#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-4.0#1-0.57329149936544665423904645594530#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-2.0#1-0.57329149936544665423904645594530#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-2.2724271603753964033242769320803#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-2.2724271603753964033242769320772#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-2.2724271603753964033242769320772#100-1.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-2.2724271603753964033242769320803#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-2.2724271603753964033242769320803#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-2.2724304#20-0.57329149936544654#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-2.2724266#20-0.57329149936544666#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-2.2724266#20-0.57329149936544666#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-2.2724304#20-0.57329149936544654#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-2.2724266#20-0.57329149936544666#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test(
        "NaN+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.7188#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7188#10-0.0i",
        Greater,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "-0.63184#10", Greater, Equal);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.45947#10+0.812#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.45947#10-0.844#5i",
        Greater,
        Less,
    );
    test(
        "-0.0+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.9902#10+0.141#5i",
        Less,
        Less,
    );
    test(
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.46875#10+2.25#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.80078#10-0.312#5i",
        Greater,
        Less,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-14.125#10-15.5#5i",
        Greater,
        Less,
    );
    test(
        "100.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.3172e43#10+1.32e43#5i",
        Less,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 1, Exact, Exact, "-0.0-0.0i", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 1, 1, Exact, Exact, "-1.0#1", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_exp_x_minus_1_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.exp_x_minus_1_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.exp_x_minus_1_prec_ref(prec_re, prec_im),
                x.exp_x_minus_1_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "-2.0#1-0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-2.0#1-0.57329149936544665423904645594530#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-2.2724271603753964033242769320803#100-0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-2.2724266#20-0.57329149936544666#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity+1.0i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "-Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity+4.0i", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "-1.0000#10", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "-1.0000#10", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 10, 5, "1.7188#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "1.7188#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "-0.63184#10", Greater, Equal);
    test("1.0i", 10, 5, "-0.45947#10+0.844#5i", Greater, Greater);
    test("-1.0i", 10, 5, "-0.45947#10-0.844#5i", Greater, Less);
    test("-0.0+3.0i", 10, 5, "-1.9902#10+0.141#5i", Less, Less);
    test("1.0+1.0i", 10, 5, "0.46875#10+2.25#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.80078#10-0.312#5i", Greater, Less);
    test("3.0+4.0i", 10, 5, "-14.125#10-15.0#5i", Greater, Greater);
    test(
        "100.0-100.0i",
        10,
        5,
        "2.3172e43#10+1.39e43#5i",
        Less,
        Greater,
    );
}

#[test]
fn test_exp_x_minus_1_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.exp_x_minus_1_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.exp_x_minus_1_round_ref(rm_re, rm_im),
            x.exp_x_minus_1_round(rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "-2.272427171#27-0.5732914954#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "-2.272427142#27-0.5732915029#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-2.272427142#27-0.5732915029#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "-2.272427171#27-0.5732914954#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "-2.272427171#27-0.5732915029#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("0.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+1.0i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", Nearest, Floor, "-1.0#1", Equal, Equal);
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity+1.0i", Nearest, Floor, "-1.0#1", Equal, Equal);
    test(
        "-Infinity-2.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+4.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "-1.0#1",
        Equal,
        Equal,
    );
    test("-Infinity+NaN*i", Nearest, Floor, "-1.0#1", Equal, Equal);
    test("0.0", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "2.0#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "2.0#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("1.0i", Nearest, Floor, "-0.50#1+0.50#1i", Less, Less);
    test("-1.0i", Nearest, Floor, "-0.50#1-1.0#1i", Less, Less);
    test("-0.0+3.0i", Nearest, Floor, "-2.0#2+0.12#2i", Less, Less);
    test("1.0+1.0i", Nearest, Floor, "0.50#1+2.0#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "-1.0#1-0.50#1i", Less, Less);
    test("3.0+4.0i", Nearest, Floor, "-16.0#2-16.0#2i", Less, Less);
    test(
        "100.0-100.0i",
        Nearest,
        Floor,
        "2.37e43#5+1.32e43#5i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec(0, 10);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec(10, 0);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn exp_x_minus_1_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn exp_x_minus_1_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_round(Exact, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn exp_x_minus_1_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_round(Floor, Exact);
}

#[test]
#[should_panic]
fn exp_x_minus_1_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn exp_x_minus_1_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.exp_x_minus_1_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn exp_x_minus_1_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.exp_x_minus_1_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .exp_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.exp_x_minus_1_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the imaginary part is that of the exponential
    let (z_alt, _, o_im_alt) = x.exp_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableFloatRef(&z_alt.imaginary),
        ComparableFloatRef(&z.imaginary)
    );
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .exp_x_minus_1_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && x.real.lt_abs(&(1u32 << 28))
        && z.real != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .exp_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the result for the real part is that for a `Float`
    if x.real.is_finite() && (x.real == 0u32 || rm_re != Exact) {
        let (z, o_re, o_im) =
            ComplexFloat::from(&x.real).exp_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        let (real, o) = x.real.exp_x_minus_1_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
        assert_eq!(o_re, o);
        assert_eq!(o_im, Equal);
    }
    // - the imaginary part of the result for an imaginary number is a sine
    if x.imaginary == 0u32 || rm_re != Exact && rm_im != Exact {
        let y = ComplexFloat {
            real: Float::ZERO,
            imaginary: x.imaginary.clone(),
        };
        let (z, _, o_im) = y.exp_x_minus_1_prec_round(prec_re, prec_im, rm_re, rm_im);
        let (sin, o_sin) = x.imaginary.sin_prec_round_ref(prec_im, rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&sin));
        assert_eq!(o_im, o_sin);
    }
}

#[test]
fn exp_x_minus_1_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_7().test_properties(exp_x_minus_1_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn exp_x_minus_1_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.exp_x_minus_1_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().exp_x_minus_1_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.exp_x_minus_1_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.exp_x_minus_1_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().exp_x_minus_1_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && x.real.lt_abs(&(1u32 << 28))
        && z.real != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .exp_x_minus_1_prec_round(prec_re, prec_im, Nearest, Nearest);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the result for the real part is that for a `Float`
    if x.real.is_finite() {
        let (z, o_re, o_im) = ComplexFloat::from(&x.real)
            .exp_x_minus_1_prec_round(prec_re, prec_im, Nearest, Nearest);
        let (real, o) = x.real.exp_x_minus_1_prec_round_ref(prec_re, Nearest);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
        assert_eq!(o_re, o);
        assert_eq!(o_im, Equal);
    }
    // - the imaginary part of the result for an imaginary number is a sine
    {
        let y = ComplexFloat {
            real: Float::ZERO,
            imaginary: x.imaginary.clone(),
        };
        let (z, _, o_im) = y.exp_x_minus_1_prec_round(prec_re, prec_im, Nearest, Nearest);
        let (sin, o_sin) = x.imaginary.sin_prec_round_ref(prec_im, Nearest);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&sin));
        assert_eq!(o_im, o_sin);
    }
}

#[test]
fn exp_x_minus_1_prec_properties() {
    complex_float_part_precs_gen().test_properties(exp_x_minus_1_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn exp_x_minus_1_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.exp_x_minus_1_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().exp_x_minus_1_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.exp_x_minus_1_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.exp_x_minus_1_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().exp_x_minus_1_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, if nothing overflows or underflows
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && x.real.lt_abs(&(1u32 << 28))
        && z.real != 0u32
    {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).exp_x_minus_1_prec_round(prec, prec, rm_re, rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the result for the real part is that for a `Float`
    if x.real.is_finite() && (x.real == 0u32 || rm_re != Exact) {
        let (z, o_re, o_im) =
            ComplexFloat::from(&x.real).exp_x_minus_1_prec_round(prec, prec, rm_re, rm_im);
        let (real, o) = x.real.exp_x_minus_1_prec_round_ref(prec, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(
            ComparableFloatRef(&z.imaginary),
            ComparableFloatRef(&Float::ZERO)
        );
        assert_eq!(o_re, o);
        assert_eq!(o_im, Equal);
    }
    // - the imaginary part of the result for an imaginary number is a sine
    if x.imaginary == 0u32 || rm_re != Exact && rm_im != Exact {
        let y = ComplexFloat {
            real: Float::ZERO,
            imaginary: x.imaginary.clone(),
        };
        let (z, _, o_im) = y.exp_x_minus_1_prec_round(prec, prec, rm_re, rm_im);
        let (sin, o_sin) = x.imaginary.sin_prec_round_ref(prec, rm_im);
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&sin));
        assert_eq!(o_im, o_sin);
    }
}

#[test]
fn exp_x_minus_1_round_properties() {
    complex_float_rms_gen_var_6().test_properties(exp_x_minus_1_round_helper);
}

// Tiny values, including some for which the terms of the real part almost cancel, or the imaginary
// part is extremely close to that of the input, and other values that need care.
#[test]
fn exp_x_minus_1_tiny() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.exp_x_minus_1_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "8.0E-41+1.0E-20i",
        Floor,
        Ceiling,
        "-1.6E-81+1.008E-20i",
        Less,
        Greater,
    );
    test(
        "8.0E-41+1.0E-20i",
        Ceiling,
        Floor,
        "-1.5E-81+1.000E-20i",
        Greater,
        Less,
    );
    test(
        "8.0E-41+1.0E-20i",
        Down,
        Up,
        "-1.5E-81+1.008E-20i",
        Greater,
        Greater,
    );
    test(
        "8.0E-41+1.0E-20i",
        Up,
        Down,
        "-1.6E-81+1.000E-20i",
        Less,
        Less,
    );
    test(
        "8.0E-41+1.0E-20i",
        Nearest,
        Nearest,
        "-1.5E-81+1.000E-20i",
        Greater,
        Less,
    );
    test(
        "8.0E-41-1.0E-20i",
        Floor,
        Ceiling,
        "-1.6E-81-1.000E-20i",
        Less,
        Greater,
    );
    test(
        "8.0E-41-1.0E-20i",
        Ceiling,
        Floor,
        "-1.5E-81-1.008E-20i",
        Greater,
        Less,
    );
    test(
        "8.0E-41-1.0E-20i",
        Down,
        Up,
        "-1.5E-81-1.008E-20i",
        Greater,
        Less,
    );
    test(
        "8.0E-41-1.0E-20i",
        Up,
        Down,
        "-1.6E-81-1.000E-20i",
        Less,
        Greater,
    );
    test(
        "8.0E-41-1.0E-20i",
        Nearest,
        Nearest,
        "-1.5E-81-1.000E-20i",
        Greater,
        Greater,
    );
    test(
        "8.0E-31+1.0E-15i",
        Floor,
        Ceiling,
        "-1.6E-61+1.008E-15i",
        Less,
        Greater,
    );
    test(
        "8.0E-31+1.0E-15i",
        Ceiling,
        Floor,
        "-1.5E-61+1.000E-15i",
        Greater,
        Less,
    );
    test(
        "8.0E-31+1.0E-15i",
        Down,
        Up,
        "-1.5E-61+1.008E-15i",
        Greater,
        Greater,
    );
    test(
        "8.0E-31+1.0E-15i",
        Up,
        Down,
        "-1.6E-61+1.000E-15i",
        Less,
        Less,
    );
    test(
        "8.0E-31+1.0E-15i",
        Nearest,
        Nearest,
        "-1.5E-61+1.000E-15i",
        Greater,
        Less,
    );
    test(
        "8.0000001E-15+1.0E-7i",
        Floor,
        Ceiling,
        "f.8E-23+1.008E-7i",
        Less,
        Greater,
    );
    test(
        "8.0000001E-15+1.0E-7i",
        Ceiling,
        Floor,
        "1.0E-22+1.000E-7i",
        Greater,
        Less,
    );
    test(
        "8.0000001E-15+1.0E-7i",
        Down,
        Up,
        "f.8E-23+1.008E-7i",
        Less,
        Greater,
    );
    test(
        "8.0000001E-15+1.0E-7i",
        Up,
        Down,
        "1.0E-22+1.000E-7i",
        Greater,
        Less,
    );
    test(
        "8.0000001E-15+1.0E-7i",
        Nearest,
        Nearest,
        "1.0E-22+1.000E-7i",
        Greater,
        Less,
    );
    test(
        "8.0000000155555555555E-9+1.0E-4i",
        Floor,
        Ceiling,
        "-5.cE-26+0.0001008i",
        Less,
        Greater,
    );
    test(
        "8.0000000155555555555E-9+1.0E-4i",
        Ceiling,
        Floor,
        "-5.8E-26+0.0001000i",
        Greater,
        Less,
    );
    test(
        "8.0000000155555555555E-9+1.0E-4i",
        Down,
        Up,
        "-5.8E-26+0.0001008i",
        Greater,
        Greater,
    );
    test(
        "8.0000000155555555555E-9+1.0E-4i",
        Up,
        Down,
        "-5.cE-26+0.0001000i",
        Less,
        Less,
    );
    test(
        "8.0000000155555555555E-9+1.0E-4i",
        Nearest,
        Nearest,
        "-5.cE-26+0.0001000i",
        Less,
        Less,
    );
    test(
        "2.aaaaaaaabE-9-1.0E-4i",
        Floor,
        Ceiling,
        "-5.8E-9-0.0000ffci",
        Less,
        Greater,
    );
    test(
        "2.aaaaaaaabE-9-1.0E-4i",
        Ceiling,
        Floor,
        "-5.4E-9-0.0001000i",
        Greater,
        Less,
    );
    test(
        "2.aaaaaaaabE-9-1.0E-4i",
        Down,
        Up,
        "-5.4E-9-0.0001000i",
        Greater,
        Less,
    );
    test(
        "2.aaaaaaaabE-9-1.0E-4i",
        Up,
        Down,
        "-5.8E-9-0.0000ffci",
        Less,
        Greater,
    );
    test(
        "2.aaaaaaaabE-9-1.0E-4i",
        Nearest,
        Nearest,
        "-5.4E-9-0.0001000i",
        Greater,
        Less,
    );
    test(
        "8.0000000155555555556E-9-1.0E-4i",
        Floor,
        Ceiling,
        "-5.cE-26-0.0001000i",
        Less,
        Greater,
    );
    test(
        "8.0000000155555555556E-9-1.0E-4i",
        Ceiling,
        Floor,
        "-5.8E-26-0.0001008i",
        Greater,
        Less,
    );
    test(
        "8.0000000155555555556E-9-1.0E-4i",
        Down,
        Up,
        "-5.8E-26-0.0001008i",
        Greater,
        Less,
    );
    test(
        "8.0000000155555555556E-9-1.0E-4i",
        Up,
        Down,
        "-5.cE-26-0.0001000i",
        Less,
        Greater,
    );
    test(
        "8.0000000155555555556E-9-1.0E-4i",
        Nearest,
        Nearest,
        "-5.cE-26-0.0001000i",
        Less,
        Greater,
    );
    test(
        "2.aaaaaaaaaaaaE-41+1.0E-20i",
        Floor,
        Ceiling,
        "-5.8E-41+1.000E-20i",
        Less,
        Greater,
    );
    test(
        "2.aaaaaaaaaaaaE-41+1.0E-20i",
        Ceiling,
        Floor,
        "-5.4E-41+f.fcE-21i",
        Greater,
        Less,
    );
    test(
        "2.aaaaaaaaaaaaE-41+1.0E-20i",
        Down,
        Up,
        "-5.4E-41+1.000E-20i",
        Greater,
        Greater,
    );
    test(
        "2.aaaaaaaaaaaaE-41+1.0E-20i",
        Up,
        Down,
        "-5.8E-41+f.fcE-21i",
        Less,
        Less,
    );
    test(
        "2.aaaaaaaaaaaaE-41+1.0E-20i",
        Nearest,
        Nearest,
        "-5.4E-41+1.000E-20i",
        Greater,
        Greater,
    );
    test(
        "1.0E-40+1.0E-10i",
        Floor,
        Ceiling,
        "-8.0E-21+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "1.0E-40+1.0E-10i",
        Ceiling,
        Floor,
        "-7.cE-21+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.0E-40+1.0E-10i",
        Down,
        Up,
        "-7.cE-21+1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "1.0E-40+1.0E-10i",
        Up,
        Down,
        "-8.0E-21+f.fcE-11i",
        Less,
        Less,
    );
    test(
        "1.0E-40+1.0E-10i",
        Nearest,
        Nearest,
        "-8.0E-21+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "-1.0E-40-1.0E-10i",
        Floor,
        Ceiling,
        "-8.8E-21-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "-1.0E-40-1.0E-10i",
        Ceiling,
        Floor,
        "-8.0E-21-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "-1.0E-40-1.0E-10i",
        Down,
        Up,
        "-8.0E-21-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "-1.0E-40-1.0E-10i",
        Up,
        Down,
        "-8.8E-21-f.fcE-11i",
        Less,
        Greater,
    );
    test(
        "-1.0E-40-1.0E-10i",
        Nearest,
        Nearest,
        "-8.0E-21-1.000E-10i",
        Greater,
        Less,
    );
    test(
        "1.0E-30i",
        Floor,
        Ceiling,
        "-8.0E-61+1.000E-30i",
        Less,
        Greater,
    );
    test(
        "1.0E-30i",
        Ceiling,
        Floor,
        "-7.cE-61+f.fcE-31i",
        Greater,
        Less,
    );
    test(
        "1.0E-30i",
        Down,
        Up,
        "-7.cE-61+1.000E-30i",
        Greater,
        Greater,
    );
    test("1.0E-30i", Up, Down, "-8.0E-61+f.fcE-31i", Less, Less);
    test(
        "1.0E-30i",
        Nearest,
        Nearest,
        "-8.0E-61+1.000E-30i",
        Less,
        Greater,
    );
    test(
        "1.0E-30-1.0i",
        Floor,
        Ceiling,
        "-0.78-0.d74i",
        Less,
        Greater,
    );
    test(
        "1.0E-30-1.0i",
        Ceiling,
        Floor,
        "-0.74-0.d78i",
        Greater,
        Less,
    );
    test("1.0E-30-1.0i", Down, Up, "-0.74-0.d78i", Greater, Less);
    test("1.0E-30-1.0i", Up, Down, "-0.78-0.d74i", Less, Greater);
    test(
        "1.0E-30-1.0i",
        Nearest,
        Nearest,
        "-0.74-0.d78i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-30i",
        Floor,
        Ceiling,
        "1.b+2.b8E-30i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-30i",
        Ceiling,
        Floor,
        "1.c+2.b7E-30i",
        Greater,
        Less,
    );
    test("1.0+1.0E-30i", Down, Up, "1.b+2.b8E-30i", Less, Greater);
    test("1.0+1.0E-30i", Up, Down, "1.c+2.b7E-30i", Greater, Less);
    test(
        "1.0+1.0E-30i",
        Nearest,
        Nearest,
        "1.b+2.b8E-30i",
        Less,
        Greater,
    );
    // - the real part is so close to -1 that only the sign of cos(b) matters
    test("-7.0+1.0i", Floor, Ceiling, "-1.0+0.00325i", Less, Greater);
    test("-7.0+1.0i", Ceiling, Floor, "-0.f8+0.00324i", Greater, Less);
    test("-7.0+1.0i", Down, Up, "-0.f8+0.00325i", Greater, Greater);
    test("-7.0+1.0i", Up, Down, "-1.0+0.00324i", Less, Less);
    test(
        "-7.0+1.0i",
        Nearest,
        Nearest,
        "-1.0+0.00325i",
        Less,
        Greater,
    );
    test("-7.0-2.0i", Floor, Ceiling, "-1.1-0.00365i", Less, Greater);
    test("-7.0-2.0i", Ceiling, Floor, "-1.0-0.00366i", Greater, Less);
    test("-7.0-2.0i", Down, Up, "-1.0-0.00366i", Greater, Less);
    test("-7.0-2.0i", Up, Down, "-1.1-0.00365i", Less, Greater);
    test(
        "-7.0-2.0i",
        Nearest,
        Nearest,
        "-1.0-0.00365i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+2+2.0i",
        Floor,
        Ceiling,
        "-1.1+5.caE-93i",
        Less,
        Greater,
    );
    test(
        "-1.0E+2+2.0i",
        Ceiling,
        Floor,
        "-1.0+5.c8E-93i",
        Greater,
        Less,
    );
    test("-1.0E+2+2.0i", Down, Up, "-1.0+5.caE-93i", Greater, Greater);
    test("-1.0E+2+2.0i", Up, Down, "-1.1+5.c8E-93i", Less, Less);
    test(
        "-1.0E+2+2.0i",
        Nearest,
        Nearest,
        "-1.0+5.caE-93i",
        Greater,
        Greater,
    );
    // - the real part is not quite that close to -1
    test("-6.0+1.0i", Floor, Ceiling, "-1.0+0.0088ci", Less, Greater);
    test("-6.0+1.0i", Ceiling, Floor, "-0.f8+0.00888i", Greater, Less);
    test("-6.0+1.0i", Down, Up, "-0.f8+0.0088ci", Greater, Greater);
    test("-6.0+1.0i", Up, Down, "-1.0+0.00888i", Less, Less);
    test(
        "-6.0+1.0i",
        Nearest,
        Nearest,
        "-1.0+0.0088ci",
        Less,
        Greater,
    );
    // - the real part is computed using a series, and the first approximation is not good enough
    test(
        "8.00000000015555555555b05b05b05b05b05bE-11+1.0E-5i",
        Floor,
        Ceiling,
        "-1.cE-42+0.00001008i",
        Less,
        Greater,
    );
    test(
        "8.00000000015555555555b05b05b05b05b05bE-11+1.0E-5i",
        Ceiling,
        Floor,
        "-1.bE-42+0.00001000i",
        Greater,
        Less,
    );
    test(
        "8.00000000015555555555b05b05b05b05b05bE-11+1.0E-5i",
        Down,
        Up,
        "-1.bE-42+0.00001008i",
        Greater,
        Greater,
    );
    test(
        "8.00000000015555555555b05b05b05b05b05bE-11+1.0E-5i",
        Up,
        Down,
        "-1.cE-42+0.00001000i",
        Less,
        Less,
    );
    test(
        "8.00000000015555555555b05b05b05b05b05bE-11+1.0E-5i",
        Nearest,
        Nearest,
        "-1.cE-42+0.00001000i",
        Less,
        Less,
    );
    // - the real part is not computed using a series, and the first approximation is not good
    //   enough
    test(
        "9.d99b244dc1eb85E-1+1.0i",
        Floor,
        Ceiling,
        "-9.8E-16+1.8f0i",
        Less,
        Greater,
    );
    test(
        "9.d99b244dc1eb85E-1+1.0i",
        Ceiling,
        Floor,
        "-9.0E-16+1.8e8i",
        Greater,
        Less,
    );
    test(
        "9.d99b244dc1eb85E-1+1.0i",
        Down,
        Up,
        "-9.0E-16+1.8f0i",
        Greater,
        Greater,
    );
    test(
        "9.d99b244dc1eb85E-1+1.0i",
        Up,
        Down,
        "-9.8E-16+1.8e8i",
        Less,
        Less,
    );
    test(
        "9.d99b244dc1eb85E-1+1.0i",
        Nearest,
        Nearest,
        "-9.8E-16+1.8e8i",
        Less,
        Less,
    );
    // - the first approximation of the real part is 0
    test(
        "9.d99b244dc1eb85944e4E-1+1.0i",
        Floor,
        Ceiling,
        "-1.3E-21+1.8f0i",
        Less,
        Greater,
    );
    test(
        "9.d99b244dc1eb85944e4E-1+1.0i",
        Ceiling,
        Floor,
        "-1.2E-21+1.8e8i",
        Greater,
        Less,
    );
    test(
        "9.d99b244dc1eb85944e4E-1+1.0i",
        Down,
        Up,
        "-1.2E-21+1.8f0i",
        Greater,
        Greater,
    );
    test(
        "9.d99b244dc1eb85944e4E-1+1.0i",
        Up,
        Down,
        "-1.3E-21+1.8e8i",
        Less,
        Less,
    );
    test(
        "9.d99b244dc1eb85944e4E-1+1.0i",
        Nearest,
        Nearest,
        "-1.3E-21+1.8e8i",
        Less,
        Less,
    );
    // - at first, the partial sum is too close to a number with few bits to tell which is greater
    test(
        "4.007ffff80000156aaaaaaa705b05b127d43740c9E-8+1.0E-5i",
        Floor,
        Ceiling,
        "3.eE-8+0.00001008i",
        Less,
        Greater,
    );
    test(
        "4.007ffff80000156aaaaaaa705b05b127d43740c9E-8+1.0E-5i",
        Ceiling,
        Floor,
        "4.0E-8+0.00001000i",
        Greater,
        Less,
    );
    test(
        "4.007ffff80000156aaaaaaa705b05b127d43740c9E-8+1.0E-5i",
        Down,
        Up,
        "3.eE-8+0.00001008i",
        Less,
        Greater,
    );
    test(
        "4.007ffff80000156aaaaaaa705b05b127d43740c9E-8+1.0E-5i",
        Up,
        Down,
        "4.0E-8+0.00001000i",
        Greater,
        Less,
    );
    test(
        "4.007ffff80000156aaaaaaa705b05b127d43740c9E-8+1.0E-5i",
        Nearest,
        Nearest,
        "4.0E-8+0.00001000i",
        Greater,
        Less,
    );
}

#[test]
fn exp_x_minus_1_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.exp_x_minus_1_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).exp_x_minus_1_prec_round(5, 10, {rm_re}, {rm_im}) = \
             ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.008E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456+1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.008E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456+1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456-1.0E-200000000i",
        Floor,
        Ceiling,
        "-1.1E-268435456-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456-1.0E-200000000i",
        Ceiling,
        Floor,
        "-1.0E-268435456-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456-1.0E-200000000i",
        Down,
        Up,
        "-1.0E-268435456-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456-1.0E-200000000i",
        Up,
        Down,
        "-1.1E-268435456-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456-1.0E-200000000i",
        Nearest,
        Nearest,
        "-1.0E-268435456-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "8.0E-200000001+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.8E-200000001+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "8.0E-200000001+1.008E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "8.8E-200000001+1.000E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E-200000001+1.000E-100000000i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455+1.0i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+1.0i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+1.0i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+1.0i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+1.0i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-7.0E+268435455-2.0i",
        Floor,
        Ceiling,
        "-1.1-0.0i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455-2.0i",
        Ceiling,
        Floor,
        "-1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455-2.0i",
        Down,
        Up,
        "-1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test("-7.0E+268435455-2.0i", Up, Down, "-1.1-0.0i", Less, Greater);
    test(
        "-7.0E+268435455-2.0i",
        Nearest,
        Nearest,
        "-1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "-1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "-0.f8",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "-0.f8+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "-1.0",
        Less,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "-1.0",
        Less,
        Less,
    );
    test(
        "1.0E+10-3.0i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+10-3.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+10-3.0i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+10-3.0i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+10-3.0i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "2.c5c85fdE+7+1.0i",
        Floor,
        Ceiling,
        "3.4E+268435455+5.30E+268435455i",
        Less,
        Greater,
    );
    test(
        "2.c5c85fdE+7+1.0i",
        Ceiling,
        Floor,
        "3.6E+268435455+5.2eE+268435455i",
        Greater,
        Less,
    );
    test(
        "2.c5c85fdE+7+1.0i",
        Down,
        Up,
        "3.4E+268435455+5.30E+268435455i",
        Less,
        Greater,
    );
    test(
        "2.c5c85fdE+7+1.0i",
        Up,
        Down,
        "3.6E+268435455+5.2eE+268435455i",
        Greater,
        Less,
    );
    test(
        "2.c5c85fdE+7+1.0i",
        Nearest,
        Nearest,
        "3.6E+268435455+5.2eE+268435455i",
        Greater,
        Less,
    );
    test(
        "-2.c5c85feE+7-1.0E-3i",
        Floor,
        Ceiling,
        "-1.0-0.0i",
        Less,
        Greater,
    );
    test(
        "-2.c5c85feE+7-1.0E-3i",
        Ceiling,
        Floor,
        "-0.f8-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-2.c5c85feE+7-1.0E-3i",
        Down,
        Up,
        "-0.f8-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-2.c5c85feE+7-1.0E-3i",
        Up,
        Down,
        "-1.0-0.0i",
        Less,
        Greater,
    );
    test(
        "-2.c5c85feE+7-1.0E-3i",
        Nearest,
        Nearest,
        "-1.0-0.0i",
        Less,
        Greater,
    );
}

#[test]
fn test_exp_x_minus_1() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.exp_x_minus_1_assign();
        for z in [(&x).exp_x_minus_1(), x.exp_x_minus_1(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "-2.272427171#27-0.5732915029#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("0.0+NaN*i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity+1.0i", "Infinity+Infinity*i");
    test("Infinity-2.0i", "-Infinity-Infinity*i");
    test("Infinity+Infinity*i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "-1.0#1");
    test("-Infinity-0.0i", "-1.0#1-0.0i");
    test("-Infinity+1.0i", "-1.0#1");
    test("-Infinity-2.0i", "-1.0#1-0.0i");
    test("-Infinity+4.0i", "-1.0#1-0.0i");
    test("-Infinity+Infinity*i", "-1.0#1");
    test("-Infinity+NaN*i", "-1.0#1");
    test("0.0", "0.0");
    test("-0.0", "-0.0");
    test("-0.0i", "-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i");
    test("1.0", "2.0#1");
    test("1.0-0.0i", "2.0#1-0.0i");
    test("-1.0", "-0.50#1");
    test("1.0i", "-0.50#1+1.0#1i");
    test("-1.0i", "-0.50#1-1.0#1i");
    test("-0.0+3.0i", "-2.0#2+0.12#2i");
    test("1.0+1.0i", "0.50#1+2.0#1i");
    test("-1.0-1.0i", "-1.0#1-0.25#1i");
    test("3.0+4.0i", "-16.0#2-16.0#2i");
    test("100.0-100.0i", "2.37e43#5+1.39e43#5i");
}

#[test]
fn exp_x_minus_1_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).exp_x_minus_1();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().exp_x_minus_1()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.exp_x_minus_1_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.exp_x_minus_1_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

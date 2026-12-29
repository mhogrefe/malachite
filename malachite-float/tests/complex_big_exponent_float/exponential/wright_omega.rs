// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_gen_var_3,
    complex_big_exponent_float_wright_omega_part_precs_and_rms_gen,
};
use malachite_nz::integer::Integer;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_wright_omega_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.wright_omega_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.wright_omega_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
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
        "0.062-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.12-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.062-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.12-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.12-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.062-1.239504889518743045067354306838i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.12-1.2395048895187430450673543068399i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.062-1.2395048895187430450673543068399i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.12-1.239504889518743045067354306838i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.12-1.239504889518743045067354306838i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.11438153664056732960532378601046-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.1143815366405673296053237860106-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.11438153664056732960532378601046-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.1143815366405673296053237860106-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.1143815366405673296053237860106-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.11438143-1.2395048895187428i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.1143816-1.2395048895187430i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.11438143-1.2395048895187430i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.1143816-1.2395048895187428i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.1143816-1.2395048895187430i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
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
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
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
    test("-Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.56738", Greater, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.56738", Greater, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.56738", Greater, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.56738",
        Greater,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.2783", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.2783", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.49170+0.359i", Less, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.49170-0.38i", Less, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.21021+0.211i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.21021-0.22i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.12000", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "0.12000", Less, Equal);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.04749",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.07764+0.0977i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.5566", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.74902-0.22i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "0.56738-3.70e-31i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.40479", Greater, Equal);
    test("3.0+4.0i", 10, 5, Nearest, Floor, "1.762+2.88i", Less, Less);
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.77637+0.359i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.383+0.242i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3770-1.31i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.056946-0.203i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.03479+0.938i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.23462-1.2i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.0i",
        Equal,
        Equal,
    );
    test("-Infinity-1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+0.0010i",
        10,
        5,
        Nearest,
        Floor,
        "1.0+0.00049i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6270+0.281i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.328+0.391i",
        Less,
        Less,
    );
    test(
        "-1.0-3.25i",
        10,
        5,
        Nearest,
        Floor,
        "-1.328-0.406i",
        Less,
        Less,
    );
    test(
        "-20.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.113e-9+1.69e-9i",
        Less,
        Less,
    );
    test(
        "-1000.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.745e-435+4.1e-435i",
        Greater,
        Less,
    );
    test(
        "-1000.0-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1007.0-0.88i",
        Less,
        Less,
    );
    test(
        "1000.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "993.00+4.75i",
        Less,
        Less,
    );
    test(
        "2.0+100.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.5898+96.0i",
        Less,
        Less,
    );
    test("-Infinity+2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.88i",
        Equal,
        Less,
    );
    test("-Infinity-3.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 20, 20, Exact, Exact, "1.0", Equal, Equal);
    test("1.0-0.0i", 20, 20, Exact, Exact, "1.0", Equal, Equal);
    test("-Infinity+2.0i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test(
        "Infinity-3.0i",
        20,
        20,
        Exact,
        Exact,
        "Infinity-3.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("NaN", 20, 20, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_wright_omega_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.wright_omega_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().wright_omega_prec(prec_re, prec_im),
                x.wright_omega_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.12-1.0i", Greater, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.12-1.239504889518743045067354306838i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.1143815366405673296053237860106-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.1143816-1.2395048895187430i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("NaN-Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-2.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.56738", Greater, Equal);
    test("-0.0", 10, 5, "0.56738", Greater, Equal);
    test("-0.0i", 10, 5, "0.56738", Greater, Equal);
    test("-0.0-0.0i", 10, 5, "0.56738", Greater, Equal);
    test("1.0", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-1.0", 10, 5, "0.2783", Less, Equal);
    test("-1.0-0.0i", 10, 5, "0.2783", Less, Equal);
    test("1.0i", 10, 5, "0.49170+0.359i", Less, Less);
    test("-1.0i", 10, 5, "0.49170-0.359i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "0.21021+0.211i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.21021-0.211i", Greater, Greater);
    test("-2.0", 10, 5, "0.12000", Less, Equal);
    test("-2.0-0.0i", 10, 5, "0.12000", Less, Equal);
    test("-3.0-0.0i", 10, 5, "0.04749", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "0.07764+0.0977i", Less, Less);
    test("2.0", 10, 5, "1.5566", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.74902-0.22i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "0.56738-3.57e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "0.40479", Greater, Equal);
    test("3.0+4.0i", 10, 5, "1.762+3.0i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.77637+0.38i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "0.383+0.242i", Less, Less);
    test("2.0-2.0i", 10, 5, "1.3770-1.2i", Greater, Greater);
    test("-1.5-1.5i", 10, 5, "0.056946-0.203i", Less, Less);
    test("2.5i", 10, 5, "0.03479+0.969i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "-0.23462-1.2i", Greater, Less);
    test("Infinity+1.0i", 10, 5, "Infinity+1.0i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "0.0", Equal, Equal);
    test(
        "2.0+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("1.0+0.0010i", 10, 5, "1.0+0.000519i", Greater, Greater);
    test("-1.0+3.0i", 10, 5, "-0.6270+0.281i", Greater, Less);
    test("-1.0+3.25i", 10, 5, "-1.328+0.406i", Less, Greater);
    test("-1.0-3.25i", 10, 5, "-1.328-0.406i", Less, Less);
    test("-20.0+1.0i", 10, 5, "1.113e-9+1.75e-9i", Less, Greater);
    test(
        "-1000.0+1.0i",
        10,
        5,
        "2.745e-435+4.37e-435i",
        Greater,
        Greater,
    );
    test("-1000.0-4.0i", 10, 5, "-1007.0-0.844i", Less, Greater);
    test("1000.0+5.0i", 10, 5, "993.00+5.0i", Less, Greater);
    test("2.0+100.0i", 10, 5, "-2.5898+100.0i", Less, Greater);
    test("-Infinity+2.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-4.0i", 10, 5, "-Infinity-0.844i", Equal, Greater);
    test("-Infinity-3.0i", 10, 5, "0.0", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn wright_omega_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec(0, 10);
}

#[test]
#[should_panic]
fn wright_omega_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn wright_omega_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn wright_omega_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec(10, 0);
}

#[test]
#[should_panic]
fn wright_omega_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn wright_omega_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.wright_omega_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.wright_omega_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.wright_omega_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .wright_omega_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 && !x.real.is_nan() {
        // - agrees with the real function
        let (y, o) = x.real.wright_omega_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real.is_finite() && x.imaginary.is_finite() && x != 1u32 {
        // - w + ln(w) = x
        let w = x.wright_omega_prec_ref(100, 100).0;
        let sum = w.ln_prec_ref(100, 100).0.add_prec_val_ref(&w, 100, 100).0;
        let small = max(x.real.get_exponent(), x.imaginary.get_exponent())
            .map_or_else(|| Integer::from(3), |e| max(e.clone(), Integer::from(3)))
            - Integer::from(90);
        for difference in [
            x.real.sub_prec_ref_ref(&sum.real, 100).0,
            x.imaginary.sub_prec_ref_ref(&sum.imaginary, 100).0,
        ] {
            assert!(difference.get_exponent().is_none_or(|e| *e <= small));
        }
    }
}

#[test]
fn wright_omega_prec_round_properties() {
    complex_big_exponent_float_wright_omega_part_precs_and_rms_gen()
        .test_properties(wright_omega_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn wright_omega_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.wright_omega_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.wright_omega_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().wright_omega_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.wright_omega_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn wright_omega_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_3().test_properties(wright_omega_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn wright_omega_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.wright_omega_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long if the imaginary part is extremely close to pi, or if it is huge
        // and the real part is infinite.
        if !s.contains("a308d313198a2e") && !s.starts_with("-Infinity") {
            oracle_row!(
                "azurite",
                "az_complex_big_exponent_float",
                "({:#x}).wright_omega_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
                {o_im:?})",
                ComplexBigExponentFloat::from_string_base(16, s).unwrap()
            );
        }
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test("1.0i", Floor, Ceiling, "0.7c+0.5d2i", Less, Greater);
    test("1.0i", Ceiling, Floor, "0.8+0.5di", Greater, Less);
    test("1.0i", Down, Up, "0.7c+0.5d2i", Less, Greater);
    test("1.0i", Up, Down, "0.8+0.5di", Greater, Less);
    test("1.0i", Nearest, Nearest, "0.7c+0.5di", Less, Less);
    test(
        "3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.5+1.56i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a308di",
        Down,
        Up,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test("3.243f6a8885a308di", Up, Down, "-0.54+1.56i", Less, Less);
    test(
        "3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test(
        "3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-0.5+1.56i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a308ei",
        Down,
        Up,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test("3.243f6a8885a308ei", Up, Down, "-0.54+1.56i", Less, Less);
    test(
        "3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test("4.0i", Floor, Ceiling, "-0.d+2.1i", Less, Greater);
    test("4.0i", Ceiling, Floor, "-0.c8+2.0fi", Greater, Less);
    test("4.0i", Down, Up, "-0.c8+2.1i", Greater, Greater);
    test("4.0i", Up, Down, "-0.d+2.0fi", Less, Less);
    test("4.0i", Nearest, Nearest, "-0.c8+2.1i", Greater, Greater);
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9+1.16E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98+1.158E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9+1.16E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98+1.158E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9+1.16E-10000000000000000000000i",
        Less,
        Greater,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.e8+0.818i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.f+0.814i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.e8+0.818i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.f+0.814i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.f+0.818i", Greater, Greater);
    test(
        "1.0+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "0.64+1.cai",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Down,
        Up,
        "0.64+1.cai",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Up,
        Down,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "0.64+1.cai",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "0.64+1.cai",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Down,
        Up,
        "0.64+1.cai",
        Less,
        Greater,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Up,
        Down,
        "0.68+1.c98i",
        Greater,
        Less,
    );
    test(
        "1.0+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "0.64+1.cai",
        Less,
        Greater,
    );
    test("1.0+4.0i", Floor, Ceiling, "0.18+2.78i", Less, Greater);
    test("1.0+4.0i", Ceiling, Floor, "0.19+2.77i", Greater, Less);
    test("1.0+4.0i", Down, Up, "0.18+2.78i", Less, Greater);
    test("1.0+4.0i", Up, Down, "0.19+2.77i", Greater, Less);
    test("1.0+4.0i", Nearest, Nearest, "0.19+2.78i", Greater, Greater);
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+1.808E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+1.8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+1.808E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+1.8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", Floor, Ceiling, "0.34+0.363i", Less, Greater);
    test("-1.0+1.0i", Ceiling, Floor, "0.36+0.362i", Greater, Less);
    test("-1.0+1.0i", Down, Up, "0.34+0.363i", Less, Greater);
    test("-1.0+1.0i", Up, Down, "0.36+0.362i", Greater, Less);
    test("-1.0+1.0i", Nearest, Nearest, "0.36+0.362i", Greater, Less);
    test(
        "-1.0+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-1.0+1.c1E-8i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.f8+1.c08E-8i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Down,
        Up,
        "-0.f8+1.c1E-8i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Up,
        Down,
        "-1.0+1.c08E-8i",
        Less,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-1.0+1.c1E-8i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-1.1+3.99E-8i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-1.0+3.98E-8i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Down,
        Up,
        "-1.0+3.99E-8i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Up,
        Down,
        "-1.1+3.98E-8i",
        Less,
        Less,
    );
    test(
        "-1.0+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-1.0+3.98E-8i",
        Greater,
        Less,
    );
    test("-1.0+4.0i", Floor, Ceiling, "-1.f+1.8bi", Less, Greater);
    test("-1.0+4.0i", Ceiling, Floor, "-1.e+1.8a8i", Greater, Less);
    test("-1.0+4.0i", Down, Up, "-1.e+1.8bi", Greater, Greater);
    test("-1.0+4.0i", Up, Down, "-1.f+1.8a8i", Less, Less);
    test(
        "-1.0+4.0i",
        Nearest,
        Nearest,
        "-1.e+1.8bi",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.44+a.78E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.48+a.74E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.44+a.78E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.48+a.74E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.48+a.74E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "f.8E+9999999999999999999999+1.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.0E+10000000000000000000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+1.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308di",
        Down,
        Up,
        "f.8E+9999999999999999999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308di",
        Up,
        Down,
        "1.0E+10000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Down,
        Up,
        "f.8E+9999999999999999999999+3.25i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Up,
        Down,
        "1.0E+10000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+4.0i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+4.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+4.0i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+3.ffi",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+4.0i",
        Down,
        Up,
        "f.8E+9999999999999999999999+4.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+4.0i",
        Up,
        Down,
        "1.0E+10000000000000000000000+3.ffi",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+4.0i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+4.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E+9999999999999999999999-1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E+10000000000000000000000-f.fcE+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E+9999999999999999999999+3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E+10000000000000000000000+2.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-1.1E+10000000000000000000000+c.fE-16i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000+c.ecE-16i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Down,
        Up,
        "-1.0E+10000000000000000000000+c.fE-16i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Up,
        Down,
        "-1.1E+10000000000000000000000+c.ecE-16i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000+c.ecE-16i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+4.0i",
        Floor,
        Ceiling,
        "-1.1E+10000000000000000000000+0.dci",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+4.0i",
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000+0.dbci",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+4.0i",
        Down,
        Up,
        "-1.0E+10000000000000000000000+0.dci",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+4.0i",
        Up,
        Down,
        "-1.1E+10000000000000000000000+0.dbci",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+4.0i",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000+0.dbci",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1E+10000000000000000000000-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Down,
        Up,
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Up,
        Down,
        "-1.1E+10000000000000000000000-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.7c+0.5d2i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.8+0.5di",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.7c+0.5d2i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.8+0.5di",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.7c+0.5di",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308di",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308di",
        Ceiling,
        Floor,
        "-0.5+1.56i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308di",
        Down,
        Up,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308di",
        Up,
        Down,
        "-0.54+1.56i",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308di",
        Nearest,
        Nearest,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308ei",
        Floor,
        Ceiling,
        "-0.54+1.568i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308ei",
        Ceiling,
        Floor,
        "-0.5+1.56i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308ei",
        Down,
        Up,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308ei",
        Up,
        Down,
        "-0.54+1.56i",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.243f6a8885a308ei",
        Nearest,
        Nearest,
        "-0.5+1.568i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+4.0i",
        Floor,
        Ceiling,
        "-0.d+2.1i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+4.0i",
        Ceiling,
        Floor,
        "-0.c8+2.0fi",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+4.0i",
        Down,
        Up,
        "-0.c8+2.1i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+4.0i",
        Up,
        Down,
        "-0.d+2.0fi",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+4.0i",
        Nearest,
        Nearest,
        "-0.c8+2.1i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000-1.0E+10000000000000000000000i",
        Down,
        Up,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000-1.0E+10000000000000000000000i",
        Up,
        Down,
        "-6.0E+18-f.fcE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.cE+18-1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9+1.16E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98+1.158E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9+1.16E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98+1.158E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9+1.16E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+5+1.0i",
        Floor,
        Ceiling,
        "d.0E-378195+1.48E-378194i",
        Less,
        Greater,
    );
    test(
        "-1.0E+5+1.0i",
        Ceiling,
        Floor,
        "d.8E-378195+1.478E-378194i",
        Greater,
        Less,
    );
    test(
        "-1.0E+5+1.0i",
        Down,
        Up,
        "d.0E-378195+1.48E-378194i",
        Less,
        Greater,
    );
    test(
        "-1.0E+5+1.0i",
        Up,
        Down,
        "d.8E-378195+1.478E-378194i",
        Greater,
        Less,
    );
    test(
        "-1.0E+5+1.0i",
        Nearest,
        Nearest,
        "d.0E-378195+1.478E-378194i",
        Less,
        Less,
    );
    test(
        "-1.0E+4+3.243f6a8885a308d313198a2e0i",
        Floor,
        Ceiling,
        "-c.0E-23638+2.8E-23663i",
        Less,
        Greater,
    );
    test(
        "-1.0E+4+3.243f6a8885a308d313198a2e0i",
        Ceiling,
        Floor,
        "-b.8E-23638+2.7fE-23663i",
        Greater,
        Less,
    );
    test(
        "-1.0E+4+3.243f6a8885a308d313198a2e0i",
        Down,
        Up,
        "-b.8E-23638+2.8E-23663i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+4+3.243f6a8885a308d313198a2e0i",
        Up,
        Down,
        "-c.0E-23638+2.7fE-23663i",
        Less,
        Less,
    );
    test(
        "-1.0E+4+3.243f6a8885a308d313198a2e0i",
        Nearest,
        Nearest,
        "-b.8E-23638+2.7fE-23663i",
        Greater,
        Less,
    );
    test(
        "0.8+0.0001i",
        Floor,
        Ceiling,
        "0.c+0.00006f2i",
        Less,
        Greater,
    );
    test(
        "0.8+0.0001i",
        Ceiling,
        Floor,
        "0.c8+0.00006fi",
        Greater,
        Less,
    );
    test("0.8+0.0001i", Down, Up, "0.c+0.00006f2i", Less, Greater);
    test("0.8+0.0001i", Up, Down, "0.c8+0.00006fi", Greater, Less);
    test(
        "0.8+0.0001i",
        Nearest,
        Nearest,
        "0.c8+0.00006fi",
        Greater,
        Less,
    );
    test(
        "-Infinity+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-Infinity+1.0E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-Infinity+f.fcE+9999999999999999999999i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0E+10000000000000000000000i",
        Down,
        Up,
        "-Infinity+1.0E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+1.0E+10000000000000000000000i",
        Up,
        Down,
        "-Infinity+f.fcE+9999999999999999999999i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-Infinity+1.0E+10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity-3.243f6a8885a308d313198a2ei",
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn wright_omega_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.wright_omega_prec_round(prec_re, prec_im, rm_re, rm_im);
        // Azurite takes too long if the imaginary part is extremely close to pi, or if it is huge
        // and the real part is infinite.
        if !s.contains("a308d313198a2e") && !s.starts_with("-Infinity") {
            oracle_row!(
                "azurite",
                "az_complex_big_exponent_float",
                "({:#x}).wright_omega_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
                {z:#x}, {o_re:?}, {o_im:?})",
                ComplexBigExponentFloat::from_string_base(16, s).unwrap()
            );
        }
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the smallest of v, t, and pi - t is v
    test(
        "-3.0+2.0i",
        20,
        30,
        Nearest,
        Floor,
        "-0.04d7ee8+0.0c0d55e64i",
        Greater,
        Less,
    );
    // - the smallest of v, t, and pi - t is t
    test(
        "100.0+2.0i",
        20,
        30,
        Nearest,
        Floor,
        "fa.7a+1.fdf6cd28i",
        Less,
        Less,
    );
    // - the smallest of v, t, and pi - t is pi - t
    test(
        "-100.0+4.0i",
        20,
        30,
        Nearest,
        Floor,
        "-105.912+0.dc987be4i",
        Less,
        Less,
    );
    // - z is close to -1 + pi i, on either side of the discontinuity
    test(
        "-1.0001+3.243f6a8885a3i",
        20,
        30,
        Nearest,
        Floor,
        "-0.fe96a+6.37872d4E-12i",
        Greater,
        Less,
    );
    test(
        "-1.0001+3.243f6a8885a4i",
        20,
        30,
        Nearest,
        Floor,
        "-1.016ac+a.f6c70bcE-11i",
        Less,
        Less,
    );
    // - Newton's method tries a number for which H is not defined
    test(
        "-0.5bd6afa3df9bbe1+3.243f6a8885a308d316i",
        71,
        20,
        Floor,
        Nearest,
        "-0.90f8a8b0afc4a65f26+1.17b66i",
        Less,
        Greater,
    );
    test(
        "-0.5bbb5e66430e55c20f8-3.243f6a8885a308d313198a2e0370738i",
        31,
        4,
        Floor,
        Up,
        "-0.90e5ea2a-1.2i",
        Less,
        Less,
    );
    // - z is close to 1, but not enough for the power series
    test(
        "1.0-3.0E-12i",
        116,
        36,
        Nearest,
        Nearest,
        "0.ffffffffffffffffffffffff7-1.8E-12i",
        Greater,
        Greater,
    );
    // - the first working precision is not enough
    test(
        "-1.000000000000bfd7+3.243f6a8885a308d313198a2e03707344a409382229a0i",
        24,
        48,
        Up,
        Down,
        "-1.000002+a.86beaf3efcdE-39i",
        Less,
        Less,
    );
    // - w is close to e^z
    test(
        "-100.0+1.0i",
        20,
        30,
        Nearest,
        Floor,
        "3.7055cE-93+5.5b0a3e6E-93i",
        Greater,
        Less,
    );
    test(
        "-100.0+3.1i",
        20,
        30,
        Nearest,
        Floor,
        "-6.583e8E-93+8.0bbfa58E-94i",
        Less,
        Less,
    );
}

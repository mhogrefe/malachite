// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, Conjugate, DivI, MulI, Square};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen_var_4, complex_big_exponent_float_part_precs_and_rms_gen_var_6,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;
use std::mem::swap;

// Lower and upper bounds of the absolute values of the parts of sqrt(x), in the order u, v, where u
// = sqrt((|x| + |a|) / 2) and v = |b| / (2u). The parts of x are finite and not both zero.
fn bounds(x: &ComplexBigExponentFloat, prec: u64) -> [[BigExponentFloat; 2]; 2] {
    let a = (&x.real).abs();
    let b = (&x.imaginary).abs();
    let u = [Floor, Ceiling].map(|rm| {
        let r = a.hypot_prec_round_ref_ref(&b, prec, rm).0;
        (r.add_prec_round_val_ref(&a, prec, rm).0 >> 1u32)
            .sqrt_prec_round(prec, rm)
            .0
    });
    let v = [
        b.div_prec_round_ref_ref(&u[1], prec, Floor).0 >> 1u32,
        b.div_prec_round_ref_ref(&u[0], prec, Ceiling).0 >> 1u32,
    ];
    [u, v]
}

// Checks a part of a result by rounding a lower and an upper bound of its absolute value.
fn check_part(
    part: &BigExponentFloat,
    o: Ordering,
    [lower, upper]: &[BigExponentFloat; 2],
    negative: bool,
    prec: u64,
    rm: RoundingMode,
) {
    let (part, o, rm) = if negative {
        (-part, o.reverse(), -rm)
    } else {
        (part.clone(), o, rm)
    };
    if lower == upper {
        assert_eq!(lower.round_to_prec_round_ref(prec, rm), (part, o));
    } else {
        // If the bounds round differently, there is a value with `prec` + 1 bits between them, and
        // the exact part may be equal to it.
        let rm = if rm == Exact { Nearest } else { rm };
        let (lower, o_lower) = lower.round_to_prec_round_ref(prec, rm);
        let (upper, o_upper) = upper.round_to_prec_round_ref(prec, rm);
        assert!(part >= lower);
        assert!(part <= upper);
        if lower == upper && o_lower == o_upper {
            assert_eq!(o, o_lower);
        }
    }
}

#[test]
fn test_sqrt_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sqrt_prec_round(prec_re, prec_im, rm_re, rm_im),
            (z_alt, o_re_alt, o_im_alt),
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
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.0966562733712193108850758793029i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.096656273371219310885075879305i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-1.096656273371219310885075879305i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-1.0966562733712193108850758793029i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.096656273371219310885075879305i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.2393499547305958985562385997499-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.239349954730595898556238599752-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.2393499547305958985562385997499-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.239349954730595898556238599752-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.2393499547305958985562385997499-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.23935-1.0966562733712193i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.2393513-1.0966562733712195i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.23935-1.0966562733712195i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.2393513-1.0966562733712193i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.23935-1.0966562733712193i",
        Less,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.2393499547305958985562385997499i",
        Less,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.096656273371219310885075879305-1.0i",
        Greater,
        Greater,
    );
    test(
        "-0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.096657-1.2393499547305959i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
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
        "Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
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
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("4.0", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("4.0-0.0i", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("-4.0", 10, 5, Nearest, Floor, "2.0i", Equal, Equal);
    test("-4.0-0.0i", 10, 5, Nearest, Floor, "2.0i", Equal, Equal);
    test("2.0", 10, 5, Nearest, Floor, "1.414", Less, Equal);
    test("-2.0", 10, 5, Nearest, Floor, "1.38i", Equal, Less);
    test("2.0i", 10, 5, Nearest, Floor, "1.0+1.0i", Equal, Equal);
    test("-2.0i", 10, 5, Nearest, Floor, "1.0-1.0i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "1.0+1.0i", Equal, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.7070+0.688i", Less, Less);
    test("-3.0+4.0i", 10, 5, Nearest, Floor, "1.0+2.0i", Equal, Equal);
    test("-3.0-4.0i", 10, 5, Nearest, Floor, "1.0-2.0i", Equal, Equal);
    test("3.0+4.0i", 10, 5, Nearest, Floor, "2.0+1.0i", Equal, Equal);
    test("3.0-4.0i", 10, 5, Nearest, Floor, "2.0-1.0i", Equal, Equal);
    test(
        "1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0996+0.453i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.4551+1.06i",
        Less,
        Less,
    );
    test("-3.0+4.0i", 1, 1, Exact, Exact, "1.0+2.0i", Equal, Equal);
    test("-4.0", 1, 1, Exact, Exact, "2.0i", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("2.0i", 1, 1, Exact, Exact, "1.0+1.0i", Equal, Equal);
    test("21.0+20.0i", 2, 2, Floor, Ceiling, "4.0+2.0i", Less, Equal);
    test(
        "21.0+20.0i",
        2,
        2,
        Ceiling,
        Floor,
        "6.0+2.0i",
        Greater,
        Equal,
    );
    test("21.0+20.0i", 2, 2, Down, Up, "4.0+2.0i", Less, Equal);
    test("21.0+20.0i", 2, 2, Up, Down, "6.0+2.0i", Greater, Equal);
    test(
        "21.0+20.0i",
        2,
        2,
        Nearest,
        Nearest,
        "4.0+2.0i",
        Less,
        Equal,
    );
    test(
        "-21.0-20.0i",
        2,
        2,
        Floor,
        Ceiling,
        "2.0-4.0i",
        Equal,
        Greater,
    );
    test("-21.0-20.0i", 2, 2, Ceiling, Floor, "2.0-6.0i", Equal, Less);
    test("-21.0-20.0i", 2, 2, Down, Up, "2.0-6.0i", Equal, Less);
    test("-21.0-20.0i", 2, 2, Up, Down, "2.0-4.0i", Equal, Greater);
    test(
        "-21.0-20.0i",
        2,
        2,
        Nearest,
        Nearest,
        "2.0-4.0i",
        Equal,
        Greater,
    );
    test(
        "32.0+126.0i",
        2,
        2,
        Floor,
        Ceiling,
        "8.0+8.0i",
        Less,
        Greater,
    );
    test(
        "32.0+126.0i",
        2,
        2,
        Ceiling,
        Floor,
        "12.0+6.0i",
        Greater,
        Less,
    );
    test("32.0+126.0i", 2, 2, Down, Up, "8.0+8.0i", Less, Greater);
    test("32.0+126.0i", 2, 2, Up, Down, "12.0+6.0i", Greater, Less);
    test(
        "32.0+126.0i",
        2,
        2,
        Nearest,
        Nearest,
        "8.0+8.0i",
        Less,
        Greater,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Floor,
        Ceiling,
        "8.0+8.0i",
        Less,
        Greater,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Ceiling,
        Floor,
        "12.0+6.0i",
        Greater,
        Less,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Down,
        Up,
        "8.0+8.0i",
        Less,
        Greater,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Up,
        Down,
        "12.0+6.0i",
        Greater,
        Less,
    );
    test(
        "32.00000000000000000000000000000000000000000000001+126.0i",
        2,
        2,
        Nearest,
        Nearest,
        "8.0+6.0i",
        Less,
        Less,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Floor,
        Ceiling,
        "8.0-6.0i",
        Less,
        Greater,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Ceiling,
        Floor,
        "12.0-8.0i",
        Greater,
        Less,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Down,
        Up,
        "8.0-8.0i",
        Less,
        Less,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Up,
        Down,
        "12.0-6.0i",
        Greater,
        Greater,
    );
    test(
        "31.99999999999999999999999999999999999999999999999-126.0i",
        2,
        2,
        Nearest,
        Nearest,
        "8.0-8.0i",
        Less,
        Less,
    );
}

#[test]
fn test_sqrt_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sqrt_prec_ref(prec_re, prec_im),
                x.sqrt_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0-1.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0-1.096656273371219310885075879305i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.2393499547305958985562385997499-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.23935-1.0966562733712193i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-1.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("4.0", 10, 5, "2.0", Equal, Equal);
    test("4.0-0.0i", 10, 5, "2.0", Equal, Equal);
    test("-4.0", 10, 5, "2.0i", Equal, Equal);
    test("-4.0-0.0i", 10, 5, "2.0i", Equal, Equal);
    test("2.0", 10, 5, "1.414", Less, Equal);
    test("-2.0", 10, 5, "1.44i", Equal, Greater);
    test("2.0i", 10, 5, "1.0+1.0i", Equal, Equal);
    test("-2.0i", 10, 5, "1.0-1.0i", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "1.0+1.0i", Equal, Equal);
    test("1.0i", 10, 5, "0.7070+0.719i", Less, Greater);
    test("-3.0+4.0i", 10, 5, "1.0+2.0i", Equal, Equal);
    test("-3.0-4.0i", 10, 5, "1.0-2.0i", Equal, Equal);
    test("3.0+4.0i", 10, 5, "2.0+1.0i", Equal, Equal);
    test("3.0-4.0i", 10, 5, "2.0-1.0i", Equal, Equal);
    test("1.0+1.0i", 10, 5, "1.0996+0.453i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "0.4551+1.12i", Less, Greater);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sqrt_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sqrt_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec(0, 10);
}

#[test]
#[should_panic]
fn sqrt_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sqrt_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sqrt_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec(10, 0);
}

#[test]
#[should_panic]
fn sqrt_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sqrt_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.sqrt_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the square root of the conjugate is the conjugate of the square root
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .sqrt_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the square root of the opposite is a quarter turn away
    if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 {
        let (r_1, r_2) = (rm_re, rm_im);
        let (p_1, p_2) = (prec_re, prec_im);
        if x.imaginary > 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, r_2, -r_1);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&(&z).div_i())
            );
            assert_eq!(o_re_alt, o_im);
            assert_eq!(o_im_alt, o_re.reverse());
        } else {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, -r_2, r_1);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&(&z).mul_i())
            );
            assert_eq!(o_re_alt, o_im.reverse());
            assert_eq!(o_im_alt, o_re);
        }
    }
    // - the real part is never negative
    assert!(!z.real.is_sign_negative());
    if x.real.is_finite() && x.imaginary.is_finite() && x != 0u32 {
        let [mut real, mut imaginary] = bounds(&x, max(prec_re, prec_im) + 100);
        if x.real < 0u32 {
            swap(&mut real, &mut imaginary);
        }
        check_part(&z.real, o_re, &real, false, prec_re, rm_re);
        check_part(
            &z.imaginary,
            o_im,
            &imaginary,
            x.imaginary < 0u32,
            prec_im,
            rm_im,
        );
    }
    // - the square of an exact square root
    if o_re == Equal && o_im == Equal && x.real.is_finite() && x.imaginary.is_finite() {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(&z * &z)),
            ComparableComplexBigExponentFloatRef(&x)
        );
    }
}

#[test]
fn sqrt_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_6()
        .test_properties(sqrt_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sqrt_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sqrt_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sqrt_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sqrt_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sqrt_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the square root of the conjugate is the conjugate of the square root
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().sqrt_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the square root of the opposite is a quarter turn away
    if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 {
        let (r_1, r_2) = (Nearest, Nearest);
        let (p_1, p_2) = (prec_re, prec_im);
        if x.imaginary > 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, r_2, -r_1);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&(&z).div_i())
            );
            assert_eq!(o_re_alt, o_im);
            assert_eq!(o_im_alt, o_re.reverse());
        } else {
            let (z_alt, o_re_alt, o_im_alt) = (-&x).sqrt_prec_round(p_2, p_1, -r_2, r_1);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&(&z).mul_i())
            );
            assert_eq!(o_re_alt, o_im.reverse());
            assert_eq!(o_im_alt, o_re);
        }
    }
    // - the real part is never negative
    assert!(!z.real.is_sign_negative());
}

#[test]
fn sqrt_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(sqrt_prec_helper);
}

// The square roots of squares, which are exact.
#[test]
fn sqrt_square_properties() {
    complex_big_exponent_float_gen_var_4().test_properties(|x| {
        if !x.real.is_finite()
            || !x.imaginary.is_finite()
            || x.real < 0u32
            || x.real == 0u32 && x.imaginary < 0u32
        {
            return;
        }
        let prec = max(
            x.real.get_prec().unwrap_or(1),
            x.imaginary.get_prec().unwrap_or(1),
        );
        let square = (&x).square();
        let (z, o_re, o_im) = square.sqrt_prec_round(prec, prec, Exact, Exact);
        assert_eq!(z, x);
        assert_eq!(o_re, Equal);
        assert_eq!(o_im, Equal);
    });
}

#[test]
fn sqrt_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sqrt_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sqrt_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E+5000000000000000000000+8.0E-15000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E+5000000000000000000000+7.feE-15000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E+5000000000000000000000+8.0E-15000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E+5000000000000000000000+7.feE-15000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+5000000000000000000000+8.0E-15000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-4.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "b.8E-15000000000000000000001-2.0E+5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-4.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "c.0E-15000000000000000000001-2.01E+5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-4.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Down,
        Up,
        "b.8E-15000000000000000000001-2.01E+5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-4.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Up,
        Down,
        "c.0E-15000000000000000000001-2.0E+5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-4.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "c.0E-15000000000000000000001-2.0E+5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "b.0E-5000000000000000000001+b.54E-5000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "b.8E-5000000000000000000001+b.5E-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "b.0E-5000000000000000000001+b.54E-5000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "b.8E-5000000000000000000001+b.5E-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "b.8E-5000000000000000000001+b.5E-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "b.0E+4999999999999999999999+b.54E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "b.8E+4999999999999999999999+b.5E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "b.0E+4999999999999999999999+b.54E+4999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "b.8E+4999999999999999999999+b.5E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "b.8E+4999999999999999999999+b.5E+4999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-4.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E+5000000000000000000000-1.0E+5000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "3.0E+10000000000000000000000-4.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "2.0E+5000000000000000000000-1.0E+5000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "3.0E+10000000000000000000000-4.0E+10000000000000000000000i",
        Down,
        Up,
        "2.0E+5000000000000000000000-1.0E+5000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "3.0E+10000000000000000000000-4.0E+10000000000000000000000i",
        Up,
        Down,
        "2.0E+5000000000000000000000-1.0E+5000000000000000000000i",
        Equal,
        Equal,
    );
    test(
        "3.0E+10000000000000000000000-4.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E+5000000000000000000000-1.0E+5000000000000000000000i",
        Equal,
        Equal,
    );
}

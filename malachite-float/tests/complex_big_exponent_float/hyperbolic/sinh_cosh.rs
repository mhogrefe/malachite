// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::NaN;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_gen_var_2,
    complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_sinh_cosh_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                sinh_out: &str,
                cosh_out: &str,
                os_sinh_out: (Ordering, Ordering),
                os_cosh_out: (Ordering, Ordering)| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexBigExponentFloat::NAN;
        let (os_sinh_alt, os_cosh_alt) =
            sinh_alt.sinh_cosh_prec_round_assign(&mut cosh_alt, prec_re, prec_im, rm_re, rm_im);
        for (sinh, cosh, os_sinh, os_cosh) in [
            x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im),
            (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(sinh.to_string(), sinh_out);
            assert_eq!(cosh.to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "-0.50-0.25i",
        "-1.0-0.12i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-0.25-0.50i",
        "-0.50-0.25i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-0.25-0.50i",
        "-0.50-0.25i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-0.50-0.25i",
        "-1.0-0.12i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-0.25-0.50i",
        "-1.0-0.12i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-0.50-0.4338145861297556969234229724613i",
        "-1.0-0.1394769132356909573156234834836i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-0.25-0.43381458612975569692342297246167i",
        "-0.50-0.13947691323569095731562348348383i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-0.25-0.43381458612975569692342297246167i",
        "-0.50-0.13947691323569095731562348348383i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-0.50-0.4338145861297556969234229724613i",
        "-1.0-0.1394769132356909573156234834836i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-0.25-0.43381458612975569692342297246167i",
        "-1.0-0.13947691323569095731562348348383i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-0.3095706335134131035878342741700-0.25i",
        "-0.96285652686198329973644265790952-0.12i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-0.30957063351341310358783427416964-0.50i",
        "-0.962856526861983299736442657909-0.25i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-0.30957063351341310358783427416964-0.50i",
        "-0.962856526861983299736442657909-0.25i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-0.3095706335134131035878342741700-0.25i",
        "-0.96285652686198329973644265790952-0.12i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-0.30957063351341310358783427416964-0.50i",
        "-0.96285652686198329973644265790952-0.12i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.30957079-0.43381458612975565i",
        "-0.96285725-0.13947691323569095i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-0.3096-0.43381458612975571i",
        "-0.9628563-0.13947691323569097i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-0.3096-0.43381458612975571i",
        "-0.9628563-0.13947691323569097i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-0.30957079-0.43381458612975565i",
        "-0.96285725-0.13947691323569095i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-0.30957079-0.43381458612975571i",
        "-0.9628563-0.13947691323569095i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "NaN",
        10,
        5,
        Nearest,
        Floor,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "1.176",
        "1.543",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.176",
        "1.543",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.176",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.176",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.812i",
        "0.54004",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.844i",
        "0.54004",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6348+1.2i",
        "0.8340-1.0i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6348-1.31i",
        "0.8340+0.969i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-3.62",
        "3.7617",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.62",
        "3.7617",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-10.016",
        "10.06",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.9590+3.12i",
        "2.031-3.12i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "3.62",
        "3.7617",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.45752-0.562i",
        "0.98926-0.25i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        "1.0-1.01e-60i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.5215",
        "1.1270",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-6.547-7.75i",
        "-6.578-7.75i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.45850+0.844i",
        "0.8262+0.469i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.2871+0.781i",
        "0.74512-0.31i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.906i",
        "-0.4160",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.938i",
        "-0.4160",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        "-Infinity+Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        "-Infinity+Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-0.50488+0.266i",
        "1.0918-0.133i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.0",
        10,
        1,
        Exact,
        Exact,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
        10,
        1,
        Exact,
        Exact,
        "Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN",
        10,
        1,
        Exact,
        Exact,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity+1.0i",
        10,
        1,
        Exact,
        Exact,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0+NaN*i",
        10,
        1,
        Exact,
        Exact,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0",
        10,
        1,
        Floor,
        Exact,
        "3.62",
        "3.7617",
        (Less, Equal),
        (Less, Equal),
    );
}

#[test]
fn test_sinh_cosh_prec() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                sinh_out: &str,
                cosh_out: &str,
                os_sinh_out: (Ordering, Ordering),
                os_cosh_out: (Ordering, Ordering)| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexBigExponentFloat::NAN;
        let (os_sinh_alt, os_cosh_alt) =
            sinh_alt.sinh_cosh_prec_assign(&mut cosh_alt, prec_re, prec_im);
        for (sinh, cosh, os_sinh, os_cosh) in [
            x.sinh_cosh_prec_ref(prec_re, prec_im),
            x.sinh_cosh_prec(prec_re, prec_im),
            (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(sinh.to_string(), sinh_out);
            assert_eq!(cosh.to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "-0.25-0.50i",
        "-1.0-0.12i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-0.25-0.43381458612975569692342297246167i",
        "-1.0-0.13947691323569095731562348348383i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-0.30957063351341310358783427416964-0.50i",
        "-0.96285652686198329973644265790952-0.12i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-0.30957079-0.43381458612975571i",
        "-0.9628563-0.13947691323569095i",
        (Less, Less),
        (Greater, Greater),
    );
    test("NaN", 10, 5, "NaN", "NaN", (Equal, Equal), (Equal, Equal));
    test(
        "NaN-0.0i",
        10,
        5,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN+NaN*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0+NaN*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN+1.0i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0+Infinity*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
        10,
        5,
        "Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        "Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity",
        10,
        5,
        "-Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        "-Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test("0.0", 10, 5, "0.0", "1.0", (Equal, Equal), (Equal, Equal));
    test("-0.0", 10, 5, "0.0", "1.0", (Equal, Equal), (Equal, Equal));
    test("-0.0i", 10, 5, "0.0", "1.0", (Equal, Equal), (Equal, Equal));
    test(
        "-0.0-0.0i",
        10,
        5,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        10,
        5,
        "1.176",
        "1.543",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        "1.176",
        "1.543",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        "-1.176",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        "-1.176",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        "0.844i",
        "0.54004",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        "-0.844i",
        "0.54004",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        "-0.6348+1.31i",
        "0.8340-1.0i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        "-0.6348-1.31i",
        "0.8340+1.0i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-2.0",
        10,
        5,
        "-3.62",
        "3.7617",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        "-3.62",
        "3.7617",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        "-10.016",
        "10.06",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        "-1.9590+3.12i",
        "2.031-3.0i",
        (Greater, Less),
        (Less, Greater),
    );
    test("2.0", 10, 5, "3.62", "3.7617", (Less, Equal), (Less, Equal));
    test(
        "0.5-0.5i",
        10,
        5,
        "0.45752-0.531i",
        "0.98926-0.25i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        "1.0-1.01e-60i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-0.5",
        10,
        5,
        "-0.5215",
        "1.1270",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        "-6.547-7.50i",
        "-6.578-7.50i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        "0.45850+0.88i",
        "0.8262+0.484i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        "-0.2871+0.781i",
        "0.74512-0.297i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        "NaN*i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        "NaN*i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+NaN*i",
        10,
        5,
        "NaN*i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-1.0-Infinity*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        "0.906i",
        "-0.4160",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        "-0.906i",
        "-0.4160",
        (Equal, Greater),
        (Greater, Equal),
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+2.0i",
        10,
        5,
        "-Infinity+Infinity*i",
        "-Infinity+Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        "Infinity-Infinity*i",
        "-Infinity+Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        "-0.50488+0.281i",
        "1.0918-0.133i",
        (Greater, Greater),
        (Less, Less),
    );
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexBigExponentFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexBigExponentFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexBigExponentFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexBigExponentFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec(0, 10);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexBigExponentFloat::NAN;
    x.sinh_cosh_prec_assign(&mut cosh, 0, 10);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec(10, 0);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexBigExponentFloat::NAN;
    x.sinh_cosh_prec_assign(&mut cosh, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) = x
        .clone()
        .sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let mut sinh_alt = x.clone();
    let mut cosh_alt = ComplexBigExponentFloat::NAN;
    let (os_sinh_alt, os_cosh_alt) =
        sinh_alt.sinh_cosh_prec_round_assign(&mut cosh_alt, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    // - agrees with the separate functions
    let (sinh_alt, o_re, o_im) = x.sinh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!((o_re, o_im), os_sinh);
    let (cosh_alt, o_re, o_im) = x.cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!((o_re, o_im), os_cosh);
}

#[test]
fn sinh_cosh_prec_round_properties() {
    complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
        .test_properties(sinh_cosh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(prec_re, prec_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) = x.clone().sinh_cosh_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let mut sinh_alt = x.clone();
    let mut cosh_alt = ComplexBigExponentFloat::NAN;
    let (os_sinh_alt, os_cosh_alt) =
        sinh_alt.sinh_cosh_prec_assign(&mut cosh_alt, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        x.sinh_cosh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
}

#[test]
fn sinh_cosh_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(sinh_cosh_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sinh_cosh_extreme() {
    let test = |s,
                rm_re,
                rm_im,
                sinh_out: &str,
                cosh_out: &str,
                os_sinh_out: (Ordering, Ordering),
                os_cosh_out: (Ordering, Ordering)| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sinh_cosh_prec_round(5, 10, {rm_re}, {rm_im}) = \
             ({sinh:#x}, {cosh:#x}, {os_sinh:?}, {os_cosh:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(sinh.is_valid());
        assert!(cosh.is_valid());
        assert_eq!(sinh.to_string_base(16), sinh_out);
        assert_eq!(cosh.to_string_base(16), cosh_out);
        assert_eq!(os_sinh, os_sinh_out);
        assert_eq!(os_cosh, os_cosh_out);
    };
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        "0.f8+1.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0+1.0E-20000000000000000000000i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        "1.0+2.01E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0+2.0E-20000000000000000000000i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+2.0E-10000000000000000000000i",
        "0.f8+2.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        "1.0+2.0E-20000000000000000000000i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.eE-10000000000000000000000+2.01E-10000000000000000000000i",
        "1.0+6.02E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        "1.0+6.0E-20000000000000000000000i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-10000000000000000000000+3.01E-10000000000000000000000i",
        "0.f8+6.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        "1.0+6.0E-20000000000000000000000i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        "0.f8-f.fcE-20000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0-1.0E-20000000000000000000000i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        "1.0-1.0E-30000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        "1.0-1.0E-30000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        "0.f8+1.0E-30000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        "1.0+1.0E-30000000000000000000000i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "8.8E-10000000000000000000001+0.d78i",
        "0.88+d.78E-10000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "8.8E-10000000000000000000001+0.d78i",
        "0.88+d.78E-10000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.2+1.8b8E-10000000000000000000000i",
        "1.8+1.2dE-10000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.3+1.8bE-10000000000000000000000i",
        "1.9+1.2dE-10000000000000000000000i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000i",
        "0.f8",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        "1.0",
        (Equal, Greater),
        (Greater, Equal),
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000",
        "1.0",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        "1.0",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.88-1.208E-10000000000000000000000i",
        "1.2+8.58E-10000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-0.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.88-1.208E-10000000000000000000000i",
        "1.2+8.58E-10000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        "0.f8+1.0E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        "1.0+1.0E-10i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001008i",
        "1.0+1.008E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        "1.0+1.0E-10i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        "0.f8+1.0E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        "1.0+1.0E-10i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "2.eE-10-5.0E-10i",
        "0.f8-e.fcE-20i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "3.0E-10-5.0E-10i",
        "1.0-f.0E-20i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "f.8E-6+0.00002i",
        "0.f8+2.0E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "0.00001+0.00002i",
        "1.0+2.0E-10i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0+1.0i",
        Floor,
        Ceiling,
        "0.a+1.4c8i",
        "0.d+0.fd4i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "0.a+1.4c8i",
        "0.d8+0.fd4i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "1.0i",
        Floor,
        Ceiling,
        "0.d78i",
        "0.88",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.0i",
        Nearest,
        Nearest,
        "0.d78i",
        "0.88",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.8",
        Floor,
        Ceiling,
        "2.2",
        "2.4",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.8",
        Nearest,
        Nearest,
        "2.2",
        "2.6",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "4.0+3.0i",
        Floor,
        Ceiling,
        "-1c.0+3.dbi",
        "-1c.0+3.dai",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "4.0+3.0i",
        Nearest,
        Nearest,
        "-1b.0+3.dbi",
        "-1b.0+3.dai",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0+1.0E+20i",
        Floor,
        Ceiling,
        "0.98-1.53i",
        "0.c8-1.02i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E+20i",
        Nearest,
        Nearest,
        "0.98-1.53i",
        "0.c8-1.02i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+6+1.0i",
        Floor,
        Ceiling,
        "1.5E+6051101+2.1bE+6051101i",
        "1.5E+6051101+2.1bE+6051101i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+6+1.0i",
        Nearest,
        Nearest,
        "1.6E+6051101+2.1bE+6051101i",
        "1.6E+6051101+2.1bE+6051101i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0E+30+1.0E+30i",
        Floor,
        Ceiling,
        "-1.0E+479417659432418521236688814732512927+6.5aE+479417659432418521236688814732512926i",
        "-1.0E+479417659432418521236688814732512927+6.5aE+479417659432418521236688814732512926i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+30+1.0E+30i",
        Nearest,
        Nearest,
        "-f.8E+479417659432418521236688814732512926+6.58E+479417659432418521236688814732512926i",
        "-f.8E+479417659432418521236688814732512926+6.58E+479417659432418521236688814732512926i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1E+479417659432418521236688814732512927+1.0dE+479417659432408521236688814732512927i",
        "1.0E+479417659432418521236688814732512927-1.0c8E+479417659432408521236688814732512927i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E+30+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        "1.1E+479417659432418521236688814732512927-1.0c8E+479417659432408521236688814732512927i",
        (Less, Less),
        (Greater, Greater),
    );
}

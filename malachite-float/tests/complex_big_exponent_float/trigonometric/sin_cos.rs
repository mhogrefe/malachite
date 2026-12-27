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
fn test_sin_cos_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                sin_out: &str,
                cos_out: &str,
                os_sin_out: (Ordering, Ordering),
                os_cos_out: (Ordering, Ordering)| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexBigExponentFloat::NAN;
        let (os_sin_alt, os_cos_alt) =
            sin_alt.sin_cos_prec_round_assign(&mut cos_alt, prec_re, prec_im, rm_re, rm_im);
        for (sin, cos, os_sin, os_cos) in [
            x.sin_cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sin_cos_prec_round(prec_re, prec_im, rm_re, rm_im),
            (sin_alt, cos_alt, os_sin_alt, os_cos_alt),
        ] {
            assert!(sin.is_valid());
            assert!(cos.is_valid());
            assert_eq!(sin.to_string(), sin_out);
            assert_eq!(cos.to_string(), cos_out);
            assert_eq!(os_sin, os_sin_out);
            assert_eq!(os_cos, os_cos_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "2.0-4.0i",
        "4.0+4.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0-8.0i",
        "8.0+2.0i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0-8.0i",
        "4.0+4.0i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0-4.0i",
        "8.0+2.0i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-8.0i",
        "8.0+2.0i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0-7.128884606524257276854319191062i",
        "4.0+2.4684015594054684414172608225572i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0-7.1288846065242572768543191910684i",
        "8.0+2.468401559405468441417260822554i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0-7.1288846065242572768543191910684i",
        "4.0+2.4684015594054684414172608225572i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0-7.128884606524257276854319191062i",
        "8.0+2.468401559405468441417260822554i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-7.1288846065242572768543191910684i",
        "8.0+2.468401559405468441417260822554i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.4899924949717013812485298156481-4.0i",
        "7.191240460907872083252106814951+4.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.489992494971701381248529815651-8.0i",
        "7.1912404609078720832521068149569+2.0i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.4899924949717013812485298156481-8.0i",
        "7.191240460907872083252106814951+4.0i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.489992494971701381248529815651-4.0i",
        "7.1912404609078720832521068149569+2.0i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.4899924949717013812485298156481-8.0i",
        "7.1912404609078720832521068149569+2.0i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.48999-7.1288846065242568i",
        "7.191238+2.4684015594054687i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.4899940-7.1288846065242577i",
        "7.1912460+2.4684015594054682i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.48999-7.1288846065242577i",
        "7.191238+2.4684015594054687i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.4899940-7.1288846065242568i",
        "7.1912460+2.4684015594054682i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.4899940-7.1288846065242577i",
        "7.191238+2.4684015594054682i",
        (Greater, Less),
        (Less, Less),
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
        "Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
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
        "Infinity-0.0i",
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
        "Infinity-2.0i",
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
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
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
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity",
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
        "-Infinity-0.0i",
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
        "-Infinity+1.0i",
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
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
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
        "0.8418",
        "0.54004",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8418",
        "0.54004",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.12i",
        "1.543",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.19i",
        "1.543",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988+0.62i",
        "0.8340+0.969i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988-0.656i",
        "0.8340-1.0i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918",
        "-0.4160",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918",
        "-0.4160",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.1411",
        "-0.9902",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.402-0.50i",
        "-0.6426+1.06i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.90918",
        "-0.4160",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.5410-0.469i",
        "0.98926+0.242i",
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
        "1.0+9.72e-61i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.4795",
        "0.87793",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.8555-28.0i",
        "-27.031-3.88i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.7891+0.719i",
        "1.09-0.531i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.5332+0.812i",
        "1.238+0.344i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        "Infinity",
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
        "-Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.62i",
        "3.7617",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.75i",
        "3.7617",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+2.0i",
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
        "-Infinity-2.0i",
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
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "-0.49463+0.22i",
        "0.90527+0.121i",
        (Less, Less),
        (Greater, Less),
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
        "NaN",
        "NaN",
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
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "NaN-Infinity*i",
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
        "0.90918",
        "-0.41650",
        (Less, Equal),
        (Less, Equal),
    );
}

#[test]
fn test_sin_cos_prec() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                sin_out: &str,
                cos_out: &str,
                os_sin_out: (Ordering, Ordering),
                os_cos_out: (Ordering, Ordering)| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexBigExponentFloat::NAN;
        let (os_sin_alt, os_cos_alt) = sin_alt.sin_cos_prec_assign(&mut cos_alt, prec_re, prec_im);
        for (sin, cos, os_sin, os_cos) in [
            x.sin_cos_prec_ref(prec_re, prec_im),
            x.sin_cos_prec(prec_re, prec_im),
            (sin_alt, cos_alt, os_sin_alt, os_cos_alt),
        ] {
            assert!(sin.is_valid());
            assert!(cos.is_valid());
            assert_eq!(sin.to_string(), sin_out);
            assert_eq!(cos.to_string(), cos_out);
            assert_eq!(os_sin, os_sin_out);
            assert_eq!(os_cos, os_cos_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "2.0-8.0i",
        "8.0+2.0i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0-7.1288846065242572768543191910684i",
        "8.0+2.468401559405468441417260822554i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.4899924949717013812485298156481-8.0i",
        "7.1912404609078720832521068149569+2.0i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.4899940-7.1288846065242577i",
        "7.191238+2.4684015594054682i",
        (Greater, Less),
        (Less, Less),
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
        "Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        "NaN-Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
        10,
        5,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "NaN+Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity",
        10,
        5,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "NaN-Infinity*i",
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
        "0.8418",
        "0.54004",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        "0.8418",
        "0.54004",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        "1.19i",
        "1.543",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        "-1.19i",
        "1.543",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        "-1.2988+0.62i",
        "0.8340+1.0i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        "-1.2988-0.62i",
        "0.8340-1.0i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-2.0",
        10,
        5,
        "-0.90918",
        "-0.4160",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        "-0.90918",
        "-0.4160",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        "-0.1411",
        "-0.9902",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        "-1.402-0.484i",
        "-0.6426+1.06i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "2.0",
        10,
        5,
        "0.90918",
        "-0.4160",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        "0.5410-0.453i",
        "0.98926+0.25i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        "1.0+1.01e-60i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "-0.5",
        10,
        5,
        "-0.4795",
        "0.87793",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        "3.8555-27.0i",
        "-27.031-3.88i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        "0.7891+0.719i",
        "1.09-0.531i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        "-0.5332+0.844i",
        "1.238+0.359i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        "Infinity*i",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        "-Infinity*i",
        "Infinity",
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
        "-Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        "3.62i",
        "3.7617",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        "-3.62i",
        "3.7617",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        "NaN+Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+2.0i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "-Infinity+Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        "-0.49463+0.22i",
        "0.90527+0.121i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexBigExponentFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexBigExponentFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexBigExponentFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexBigExponentFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec(0, 10);
}

#[test]
#[should_panic]
fn sin_cos_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sin_cos_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexBigExponentFloat::NAN;
    x.sin_cos_prec_assign(&mut cos, 0, 10);
}

#[test]
#[should_panic]
fn sin_cos_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec(10, 0);
}

#[test]
#[should_panic]
fn sin_cos_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sin_cos_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexBigExponentFloat::NAN;
    x.sin_cos_prec_assign(&mut cos, 10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        x.clone().sin_cos_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let mut sin_alt = x.clone();
    let mut cos_alt = ComplexBigExponentFloat::NAN;
    let (os_sin_alt, os_cos_alt) =
        sin_alt.sin_cos_prec_round_assign(&mut cos_alt, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    // - agrees with the separate functions
    let (sin_alt, o_re, o_im) = x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!((o_re, o_im), os_sin);
    let (cos_alt, o_re, o_im) = x.cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
    );
    assert_eq!((o_re, o_im), os_cos);
}

#[test]
fn sin_cos_prec_round_properties() {
    complex_big_exponent_float_sinh_with_cosh_part_precs_and_rms_gen()
        .test_properties(sin_cos_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_ref(prec_re, prec_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) = x.clone().sin_cos_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let mut sin_alt = x.clone();
    let mut cos_alt = ComplexBigExponentFloat::NAN;
    let (os_sin_alt, os_cos_alt) = sin_alt.sin_cos_prec_assign(&mut cos_alt, prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        x.sin_cos_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
}

#[test]
fn sin_cos_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(sin_cos_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sin_cos_extreme() {
    let test = |s,
                rm_re,
                rm_im,
                sin_out: &str,
                cos_out: &str,
                os_sin_out: (Ordering, Ordering),
                os_cos_out: (Ordering, Ordering)| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).sin_cos_prec_round(5, 10, {rm_re}, {rm_im}) = \
             ({sin:#x}, {cos:#x}, {os_sin:?}, {os_cos:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(sin.is_valid());
        assert!(cos.is_valid());
        assert_eq!(sin.to_string_base(16), sin_out);
        assert_eq!(cos.to_string_base(16), cos_out);
        assert_eq!(os_sin, os_sin_out);
        assert_eq!(os_cos, os_cos_out);
    };
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        "0.f8-f.fcE-20000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0-1.0E-20000000000000000000000i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+2.01E-10000000000000000000000i",
        "1.0-2.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        "1.0-2.0E-20000000000000000000000i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.fE-10000000000000000000000+1.0E-10000000000000000000000i",
        "0.f8-1.ff8E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        "1.0-2.0E-20000000000000000000000i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        "1.0-6.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        "1.0-6.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        "0.f8-5.feE-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+2.0E-10000000000000000000000i",
        "1.0-6.0E-20000000000000000000000i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000-f.fcE-10000000000000000000001i",
        "0.f8+1.0E-20000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        "1.0+1.0E-20000000000000000000000i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.1E-20000000000000000000000+1.008E-10000000000000000000000i",
        "1.0+1.008E-30000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        "1.0+1.0E-30000000000000000000000i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.0E-20000000000000000000000i",
        "0.f8-f.fcE-30000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        "1.0-1.0E-30000000000000000000000i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.d+8.a8E-10000000000000000000001i",
        "0.88-d.74E-10000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.d8+8.a4E-10000000000000000000001i",
        "0.88-d.78E-10000000000000000000001i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.8E-10000000000000000000000+1.2di",
        "1.8-1.2c8E-10000000000000000000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9E-10000000000000000000000+1.2di",
        "1.9-1.2dE-10000000000000000000000i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001",
        "0.f8",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        "1.0",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.008E-10000000000000000000000i",
        "1.0",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        "1.0",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Floor,
        Ceiling,
        "-1.3E-10000000000000000000000-0.854i",
        "1.2-8.54E-10000000000000000000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-10000000000000000000000-0.8i",
        Nearest,
        Nearest,
        "-1.2E-10000000000000000000000-0.858i",
        "1.2-8.58E-10000000000000000000001i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        "0.f8-f.fcE-11i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        "1.0-1.0E-10i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "0.00001+0.00001008i",
        "1.0-1.0E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        "1.0-1.0E-10i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.00001+0.00001i",
        "0.f8-f.fcE-11i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "0.00001+0.00001i",
        "1.0-1.0E-10i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-5.4E-10+3.0E-10i",
        "0.f8+f.0E-20i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-5.0E-10+3.0E-10i",
        "1.0+f.0E-20i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.00001f+0.00001i",
        "0.f8-1.ff8E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "0.00002+0.00001i",
        "1.0-2.0E-10i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1.0+1.0i",
        Floor,
        Ceiling,
        "1.4+0.a2ci",
        "0.d-0.fdi",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "1.5+0.a28i",
        "0.d8-0.fd4i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0",
        Floor,
        Ceiling,
        "0.d",
        "0.88",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0",
        Nearest,
        Nearest,
        "0.d8",
        "0.88",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.8i",
        Floor,
        Ceiling,
        "2.22i",
        "2.4",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.8i",
        Nearest,
        Nearest,
        "2.21i",
        "2.6",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        Floor,
        Ceiling,
        "3.c-1b.0i",
        "-1c.0-3.d9i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0+4.0i",
        Nearest,
        Nearest,
        "3.e-1b.08i",
        "-1b.0-3.dai",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0E+20+1.0i",
        Floor,
        Ceiling,
        "-1.6+0.9a8i",
        "0.c8+1.028i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+20+1.0i",
        Nearest,
        Nearest,
        "-1.5+0.9a8i",
        "0.c8+1.02i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "2.0E+6051101+1.5a8E+6051101i",
        "1.5E+6051101-2.1aE+6051101i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "2.2E+6051101+1.5aE+6051101i",
        "1.6E+6051101-2.1bE+6051101i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0E+30+1.0E+30i",
        Floor,
        Ceiling,
        "6.4E+479417659432418521236688814732512926-f.8cE+479417659432418521236688814732512926i",
        "-1.0E+479417659432418521236688814732512927-6.58E+479417659432418521236688814732512926i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+30+1.0E+30i",
        Nearest,
        Nearest,
        "6.4E+479417659432418521236688814732512926-f.8cE+479417659432418521236688814732512926i",
        "-f.8E+479417659432418521236688814732512926-6.58E+479417659432418521236688814732512926i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Floor,
        Ceiling,
        "1.0E+479417659432408521236688814732512927-1.0c8E+479417659432418521236688814732512927i",
        "1.0E+479417659432418521236688814732512927+1.0dE+479417659432408521236688814732512927i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-10000000000000000000000-1.0E+30i",
        Nearest,
        Nearest,
        "1.1E+479417659432408521236688814732512927-1.0c8E+479417659432418521236688814732512927i",
        "1.1E+479417659432418521236688814732512927+1.0c8E+479417659432408521236688814732512927i",
        (Greater, Greater),
        (Greater, Less),
    );
}

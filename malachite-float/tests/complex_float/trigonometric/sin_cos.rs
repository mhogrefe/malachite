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
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::{SinCos, SinCosAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_gen,
    complex_float_sinh_with_cosh_part_precs_and_rms_gen, complex_float_sinh_with_cosh_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexFloat::NAN;
        let (os_sin_alt, os_cos_alt) =
            sin_alt.sin_cos_prec_round_assign(&mut cos_alt, prec_re, prec_im, rm_re, rm_im);
        for (sin, cos, os_sin, os_cos) in [
            x.sin_cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sin_cos_prec_round(prec_re, prec_im, rm_re, rm_im),
            (sin_alt, cos_alt, os_sin_alt, os_cos_alt),
        ] {
            assert!(sin.is_valid());
            assert!(cos.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sin).to_string(), sin_out);
            assert_eq!(ComparableComplexFloatRef(&cos).to_string(), cos_out);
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
        "2.0#1-4.0#1i",
        "4.0#1+4.0#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "4.0#1-8.0#1i",
        "8.0#1+2.0#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "2.0#1-8.0#1i",
        "4.0#1+4.0#1i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "4.0#1-4.0#1i",
        "8.0#1+2.0#1i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0#1-8.0#1i",
        "8.0#1+2.0#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "2.0#1-7.1288846065242572768543191910621#100i",
        "4.0#1+2.4684015594054684414172608225572#100i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "4.0#1-7.1288846065242572768543191910684#100i",
        "8.0#1+2.4684015594054684414172608225540#100i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "2.0#1-7.1288846065242572768543191910684#100i",
        "4.0#1+2.4684015594054684414172608225572#100i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "4.0#1-7.1288846065242572768543191910621#100i",
        "8.0#1+2.4684015594054684414172608225540#100i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0#1-7.1288846065242572768543191910684#100i",
        "8.0#1+2.4684015594054684414172608225540#100i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "2.4899924949717013812485298156481#100-4.0#1i",
        "7.1912404609078720832521068149506#100+4.0#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "2.4899924949717013812485298156512#100-8.0#1i",
        "7.1912404609078720832521068149569#100+2.0#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "2.4899924949717013812485298156481#100-8.0#1i",
        "7.1912404609078720832521068149506#100+4.0#1i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "2.4899924949717013812485298156512#100-4.0#1i",
        "7.1912404609078720832521068149569#100+2.0#1i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "2.4899924949717013812485298156481#100-8.0#1i",
        "7.1912404609078720832521068149569#100+2.0#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "2.4899902#20-7.1288846065242568#53i",
        "7.1912384#20+2.4684015594054687#53i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "2.4899940#20-7.1288846065242577#53i",
        "7.1912460#20+2.4684015594054682#53i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "2.4899902#20-7.1288846065242577#53i",
        "7.1912384#20+2.4684015594054687#53i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "2.4899940#20-7.1288846065242568#53i",
        "7.1912460#20+2.4684015594054682#53i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "2.4899940#20-7.1288846065242577#53i",
        "7.1912384#20+2.4684015594054682#53i",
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
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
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
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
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
        "NaN-0.0i",
        "NaN-0.0i",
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
        "1.0000#10-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        "1.0000#10-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "0.84180#10",
        "0.54004#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.84180#10-0.0i",
        "0.54004#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.84180#10",
        "0.54004#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.84180#10-0.0i",
        "0.54004#10-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.12#5i",
        "1.5430#10-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.19#5i",
        "1.5430#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988#10+0.625#5i",
        "0.83398#10+0.969#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2988#10-0.656#5i",
        "0.83398#10-1.00#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918#10-0.0i",
        "-0.41602#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.90918#10",
        "-0.41602#10-0.0i",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.14111#10",
        "-0.99023#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.4023#10-0.500#5i",
        "-0.64258#10+1.06#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "0.90918#10-0.0i",
        "-0.41602#10-0.0i",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.54102#10-0.469#5i",
        "0.98926#10+0.242#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.9840e-31#10-1.04e-30#5i",
        "1.0000#10+9.72e-61#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.47949#10",
        "0.87793#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.8555#10-28.0#5i",
        "-27.031#10-3.88#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.78906#10+0.719#5i",
        "1.0938#10-0.531#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.53320#10+0.812#5i",
        "1.2383#10+0.344#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0+Infinity*i",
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
        "-0.0+NaN*i",
        "NaN-0.0i",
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
        "-0.0+3.62#5i",
        "3.7617#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.75#5i",
        "3.7617#10",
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
        "-0.49463#10+0.219#5i",
        "0.90527#10+0.121#5i",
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
        "1.0000#10-0.0i",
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
        "NaN-0.0i",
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
        "NaN-0.0i",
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
        "0.90918#10-0.0i",
        "-0.41650#10-0.0i",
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
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexFloat::NAN;
        let (os_sin_alt, os_cos_alt) = sin_alt.sin_cos_prec_assign(&mut cos_alt, prec_re, prec_im);
        for (sin, cos, os_sin, os_cos) in [
            x.sin_cos_prec_ref(prec_re, prec_im),
            x.sin_cos_prec(prec_re, prec_im),
            (sin_alt, cos_alt, os_sin_alt, os_cos_alt),
        ] {
            assert!(sin.is_valid());
            assert!(cos.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sin).to_string(), sin_out);
            assert_eq!(ComparableComplexFloatRef(&cos).to_string(), cos_out);
            assert_eq!(os_sin, os_sin_out);
            assert_eq!(os_cos, os_cos_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "2.0#1-8.0#1i",
        "8.0#1+2.0#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0#1-7.1288846065242572768543191910684#100i",
        "8.0#1+2.4684015594054684414172608225540#100i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "2.4899924949717013812485298156481#100-8.0#1i",
        "7.1912404609078720832521068149569#100+2.0#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "2.4899940#20-7.1288846065242577#53i",
        "7.1912384#20+2.4684015594054682#53i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "NaN",
        10,
        5,
        "NaN",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-0.0i",
        10,
        5,
        "NaN-0.0i",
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
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        "NaN-0.0i",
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
        "NaN-0.0i",
        "NaN-0.0i",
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
    test(
        "0.0",
        10,
        5,
        "0.0",
        "1.0000#10-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0",
        10,
        5,
        "-0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0i",
        10,
        5,
        "-0.0i",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        "-0.0-0.0i",
        "1.0000#10-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        10,
        5,
        "0.84180#10",
        "0.54004#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        "0.84180#10-0.0i",
        "0.54004#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        "-0.84180#10",
        "0.54004#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        "-0.84180#10-0.0i",
        "0.54004#10-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        "1.19#5i",
        "1.5430#10-0.0i",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        "-1.19#5i",
        "1.5430#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        "-1.2988#10+0.625#5i",
        "0.83398#10+1.00#5i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        "-1.2988#10-0.625#5i",
        "0.83398#10-1.00#5i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-2.0",
        10,
        5,
        "-0.90918#10-0.0i",
        "-0.41602#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        "-0.90918#10",
        "-0.41602#10-0.0i",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        "-0.14111#10",
        "-0.99023#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        "-1.4023#10-0.484#5i",
        "-0.64258#10+1.06#5i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "2.0",
        10,
        5,
        "0.90918#10-0.0i",
        "-0.41602#10-0.0i",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        "0.54102#10-0.453#5i",
        "0.98926#10+0.250#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        "1.0000#10+1.01e-60#5i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "-0.5",
        10,
        5,
        "-0.47949#10",
        "0.87793#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        "3.8555#10-27.0#5i",
        "-27.031#10-3.88#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        "0.78906#10+0.719#5i",
        "1.0938#10-0.531#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        "-0.53320#10+0.844#5i",
        "1.2383#10+0.359#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        "-0.0+Infinity*i",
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
        "-0.0+NaN*i",
        "NaN-0.0i",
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
        "-0.0+3.62#5i",
        "3.7617#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        "-3.62#5i",
        "3.7617#10",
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
        "-0.49463#10+0.219#5i",
        "0.90527#10+0.121#5i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
fn test_sin_cos_round() {
    let test = |s,
                rm_re,
                rm_im,
                sin_out: &str,
                cos_out: &str,
                os_sin_out: (Ordering, Ordering),
                os_cos_out: (Ordering, Ordering)| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexFloat::NAN;
        let (os_sin_alt, os_cos_alt) = sin_alt.sin_cos_round_assign(&mut cos_alt, rm_re, rm_im);
        for (sin, cos, os_sin, os_cos) in [
            x.sin_cos_round_ref(rm_re, rm_im),
            x.sin_cos_round(rm_re, rm_im),
            (sin_alt, cos_alt, os_sin_alt, os_cos_alt),
        ] {
            assert!(sin.is_valid());
            assert!(cos.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sin).to_string(), sin_out);
            assert_eq!(ComparableComplexFloatRef(&cos).to_string(), cos_out);
            assert_eq!(os_sin, os_sin_out);
            assert_eq!(os_cos, os_cos_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "2.489992470#27-7.128884554#27i",
        "7.191240430#27+2.468401581#27i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "2.489992499#27-7.128884614#27i",
        "7.191240489#27+2.468401551#27i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "2.489992470#27-7.128884614#27i",
        "7.191240430#27+2.468401581#27i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "2.489992499#27-7.128884554#27i",
        "7.191240489#27+2.468401551#27i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "2.489992499#27-7.128884614#27i",
        "7.191240489#27+2.468401551#27i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "NaN",
        Nearest,
        Floor,
        "NaN",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-0.0i",
        Nearest,
        Floor,
        "NaN-0.0i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN+NaN*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0+NaN*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN+1.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "NaN-Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
        Nearest,
        Floor,
        "NaN",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "NaN-0.0i",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity",
        Nearest,
        Floor,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "NaN-0.0i",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN-Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0",
        Nearest,
        Floor,
        "0.0",
        "1.0#1-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0",
        Nearest,
        Floor,
        "-0.0",
        "1.0#1",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0i",
        Nearest,
        Floor,
        "-0.0i",
        "1.0#1",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0-0.0i",
        Nearest,
        Floor,
        "-0.0-0.0i",
        "1.0#1-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        Nearest,
        Floor,
        "1.0#1",
        "0.50#1-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        Nearest,
        Floor,
        "1.0#1-0.0i",
        "0.50#1",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        Nearest,
        Floor,
        "-1.0#1",
        "0.50#1",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        "0.50#1-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        Nearest,
        Floor,
        "1.0#1i",
        "2.0#1-0.0i",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "-1.0i",
        Nearest,
        Floor,
        "-2.0#1i",
        "2.0#1",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "-1.0+1.0i",
        Nearest,
        Floor,
        "-1.0#1+0.50#1i",
        "1.0#1+0.50#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        Nearest,
        Floor,
        "-1.0#1-1.0#1i",
        "1.0#1-1.0#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-2.0",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        "-0.50#1",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-2.0-0.0i",
        Nearest,
        Floor,
        "-1.0#1",
        "-0.50#1-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-3.0-0.0i",
        Nearest,
        Floor,
        "-0.12#2",
        "-1.0#2-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        Nearest,
        Floor,
        "-1.0#1-0.50#1i",
        "-0.50#1+1.0#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "2.0",
        Nearest,
        Floor,
        "1.0#1-0.0i",
        "-0.50#1-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "0.5-0.5i",
        Nearest,
        Floor,
        "0.50#1-0.50#1i",
        "1.0#1+0.12#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-9.984e-31#7i",
        "1.000#7+9.918e-61#7i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.5",
        Nearest,
        Floor,
        "-0.50#1",
        "1.0#1",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        Nearest,
        Floor,
        "4.0#2-32.0#2i",
        "-24.0#2-4.0#2i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.812#4+0.688#4i",
        "1.12#4-0.562#4i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.562#4+0.812#4i",
        "1.25#4+0.344#4i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-0.0+Infinity*i",
        Nearest,
        Floor,
        "-0.0+Infinity*i",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity*i",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+NaN*i",
        Nearest,
        Floor,
        "-0.0+NaN*i",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-1.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        Nearest,
        Floor,
        "-0.0+2.0#1i",
        "4.0#1",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "0.0-2.0i",
        Nearest,
        Floor,
        "-4.0#1i",
        "4.0#1",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "NaN+Infinity*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+2.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-2.0i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.5+0.25i",
        Nearest,
        Floor,
        "-0.50#1+0.12#1i",
        "1.0#1+0.062#1i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_prec_round_assign(&mut cos, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec(0, 10);
}

#[test]
#[should_panic]
fn sin_cos_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sin_cos_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_prec_assign(&mut cos, 0, 10);
}

#[test]
#[should_panic]
fn sin_cos_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec(10, 0);
}

#[test]
#[should_panic]
fn sin_cos_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sin_cos_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_prec_assign(&mut cos, 10, 0);
}

#[test]
#[should_panic]
fn sin_cos_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_round(Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_round_assign(&mut cos, Exact, Floor);
}

#[test]
#[should_panic]
fn sin_cos_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_round(Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sin_cos_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn sin_cos_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cos = ComplexFloat::NAN;
    x.sin_cos_round_assign(&mut cos, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        x.clone().sin_cos_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let mut sin_alt = x.clone();
    let mut cos_alt = ComplexFloat::NAN;
    let (os_sin_alt, os_cos_alt) =
        sin_alt.sin_cos_prec_round_assign(&mut cos_alt, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    // - agrees with the separate functions
    let (sin_alt, o_re, o_im) = x.sin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!((o_re, o_im), os_sin);
    let (cos_alt, o_re, o_im) = x.cos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!((o_re, o_im), os_cos);
}

#[test]
fn sin_cos_prec_round_properties() {
    complex_float_sinh_with_cosh_part_precs_and_rms_gen()
        .test_properties(sin_cos_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_ref(prec_re, prec_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) = x.clone().sin_cos_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let mut sin_alt = x.clone();
    let mut cos_alt = ComplexFloat::NAN;
    let (os_sin_alt, os_cos_alt) = sin_alt.sin_cos_prec_assign(&mut cos_alt, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        x.sin_cos_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
}

#[test]
fn sin_cos_prec_properties() {
    complex_float_part_precs_gen().test_properties(sin_cos_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (sin, cos, os_sin, os_cos) = x.sin_cos_round_ref(rm_re, rm_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) = x.clone().sin_cos_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let mut sin_alt = x.clone();
    let mut cos_alt = ComplexFloat::NAN;
    let (os_sin_alt, os_cos_alt) = sin_alt.sin_cos_round_assign(&mut cos_alt, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        x.sin_cos_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!(os_sin_alt, os_sin);
    assert_eq!(os_cos_alt, os_cos);
}

#[test]
fn sin_cos_round_properties() {
    complex_float_sinh_with_cosh_rms_gen().test_properties(sin_cos_round_helper);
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
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (sin, cos, os_sin, os_cos) = x.sin_cos_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).sin_cos_prec_round(5, 10, {rm_re}, {rm_im}) = \
             ({:#x}, {:#x}, {os_sin:?}, {os_cos:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&sin),
            ComparableComplexFloatRef(&cos)
        );
        assert!(sin.is_valid());
        assert!(cos.is_valid());
        assert_eq!(ComparableComplexFloatRef(&sin).to_string_base(16), sin_out);
        assert_eq!(ComparableComplexFloatRef(&cos).to_string_base(16), cos_out);
        assert_eq!(os_sin, os_sin_out);
        assert_eq!(os_cos, os_cos_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-100000000+1.000E-100000000i",
        "0.f8-f.fcE-200000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        "1.0-1.000E-200000000i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-100000000+2.01E-100000000i",
        "1.0-2.00E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+2.00E-100000000i",
        "1.0-2.00E-200000000i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.fE-100000000+1.000E-100000000i",
        "0.f8-1.ff8E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+1.000E-100000000i",
        "1.0-2.00E-200000000i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "2.0E-100000000+3.00E-100000000i",
        "1.0-6.00E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+3.00E-100000000i",
        "1.0-6.00E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "3.0E-100000000+2.00E-100000000i",
        "0.f8-5.feE-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.0E-100000000+2.00E-100000000i",
        "1.0-6.00E-200000000i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0E-100000000-f.fcE-100000001i",
        "0.f8+1.000E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.000E-100000000i",
        "1.0+1.000E-200000000i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.1E-200000000+1.008E-100000000i",
        "1.0+1.000E-268435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.0E-200000000+1.000E-100000000i",
        "1.0",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.000E-200000000i",
        "0.f8-0.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-200000000i",
        "1.0-0.0i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.d0+8.a8E-100000001i",
        "0.88-d.74E-100000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.d8+8.a4E-100000001i",
        "0.88-d.78E-100000001i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "1.8E-100000000+1.2d0i",
        "1.8-1.2c8E-100000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "1.9E-100000000+1.2d0i",
        "1.9-1.2d0E-100000000i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "f.8E-100000001",
        "0.f8-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E-100000000",
        "1.0-0.0i",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "1.008E-100000000i",
        "1.0-0.0i",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.000E-100000000i",
        "1.0-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0E-100000000-0.8i",
        Floor,
        Ceiling,
        "-1.3E-100000000-0.854i",
        "1.2-8.54E-100000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-100000000-0.8i",
        Nearest,
        Nearest,
        "-1.2E-100000000-0.858i",
        "1.2-8.58E-100000001i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        "0.f8-f.fcE-11i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        "1.0-1.000E-10i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "0.000010+0.00001008i",
        "1.0-1.000E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        "1.0-1.000E-10i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.000010+0.00001000i",
        "0.f8-f.fcE-11i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        "1.0-1.000E-10i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "-5.4E-10+3.00E-10i",
        "0.f8+f.00E-20i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "-5.0E-10+3.00E-10i",
        "1.0+f.00E-20i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "0.00001f+0.00001000i",
        "0.f8-1.ff8E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "0.000020+0.00001000i",
        "1.0-2.00E-10i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1.0+1.0i",
        Floor,
        Ceiling,
        "1.4+0.a2ci",
        "0.d0-0.fd0i",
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
        "0.d0",
        "0.88-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0",
        Nearest,
        Nearest,
        "0.d8",
        "0.88-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.8i",
        Floor,
        Ceiling,
        "2.22i",
        "2.4-0.0i",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.8i",
        Nearest,
        Nearest,
        "2.21i",
        "2.6-0.0i",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "3.0+4.0i",
        Floor,
        Ceiling,
        "3.c-1b.00i",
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
        "0.c8+1.020i",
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
        "2.2E+6051101+1.5a0E+6051101i",
        "1.6E+6051101-2.1bE+6051101i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0+2c5c85fd.0i",
        Floor,
        Ceiling,
        "2.8E+268435455+1.aa0E+268435455i",
        "1.aE+268435455-2.97E+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+2c5c85fd.0i",
        Nearest,
        Nearest,
        "2.aE+268435455+1.aa0E+268435455i",
        "1.bE+268435455-2.97E+268435455i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0+2c5c85fe.0i",
        Floor,
        Ceiling,
        "7.0E+268435455+4.86E+268435455i",
        "4.8E+268435455-7.0aE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+2c5c85fe.0i",
        Nearest,
        Nearest,
        "7.0E+268435455+4.86E+268435455i",
        "4.8E+268435455-7.0aE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0-2c5c8600.0i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        "7.cE+268435455+Infinity*i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0-2c5c8600.0i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        "Infinity+Infinity*i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Floor,
        Ceiling,
        "3.cE+168435456+Infinity*i",
        "7.cE+268435455-3.ddE+168435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Nearest,
        Nearest,
        "3.eE+168435456+Infinity*i",
        "Infinity-3.ddE+168435456i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        "7.cE+268435455+Infinity*i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        "Infinity+Infinity*i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.0E-268435456+1.000E-268435456i",
        "0.f8-0.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        "1.0-0.0i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "4.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "-0.c8-0.0i",
        "-0.a8+1.000E-268435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "4.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "-0.c0-1.000E-268435456i",
        "-0.a8+1.000E-268435456i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "1.0E-150000000+1.000E-150000000i",
        "0.f8-0.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "1.0E-150000000+1.000E-150000000i",
        "1.0-0.0i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "-1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        "7.cE+268435455-7.feE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0-1.0E+100000000i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        "-Infinity-7.feE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+30+1.0E+100000000i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Greater, Less),
        (Less, Less),
    );
}

#[test]
fn test_sin_cos() {
    let test = |s, sin_out: &str, cos_out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexFloat::NAN;
        sin_alt.sin_cos_assign(&mut cos_alt);
        for (sin, cos) in [(&x).sin_cos(), x.sin_cos(), (sin_alt, cos_alt)] {
            assert!(sin.is_valid());
            assert!(cos.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sin).to_string(), sin_out);
            assert_eq!(ComparableComplexFloatRef(&cos).to_string(), cos_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "2.489992499#27-7.128884614#27i",
        "7.191240489#27+2.468401551#27i",
    );
    test("NaN", "NaN", "NaN-0.0i");
    test("NaN-0.0i", "NaN-0.0i", "NaN");
    test("NaN+NaN*i", "NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i", "NaN+NaN*i");
    test(
        "1.0+Infinity*i",
        "Infinity+Infinity*i",
        "Infinity-Infinity*i",
    );
    test("NaN-Infinity*i", "NaN-Infinity*i", "Infinity+NaN*i");
    test("Infinity", "NaN", "NaN-0.0i");
    test("Infinity-0.0i", "NaN-0.0i", "NaN");
    test("Infinity-2.0i", "NaN+NaN*i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "NaN+Infinity*i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "NaN+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN", "NaN");
    test("-Infinity-0.0i", "NaN-0.0i", "NaN-0.0i");
    test("-Infinity+1.0i", "NaN+NaN*i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "NaN-Infinity*i", "Infinity+NaN*i");
    test("0.0", "0.0", "1.0#1-0.0i");
    test("-0.0", "-0.0", "1.0#1");
    test("-0.0i", "-0.0i", "1.0#1");
    test("-0.0-0.0i", "-0.0-0.0i", "1.0#1-0.0i");
    test("1.0", "1.0#1", "0.50#1-0.0i");
    test("1.0-0.0i", "1.0#1-0.0i", "0.50#1");
    test("-1.0", "-1.0#1", "0.50#1");
    test("-1.0-0.0i", "-1.0#1-0.0i", "0.50#1-0.0i");
    test("1.0i", "1.0#1i", "2.0#1-0.0i");
    test("-1.0i", "-1.0#1i", "2.0#1");
    test("-1.0+1.0i", "-1.0#1+0.50#1i", "1.0#1+1.0#1i");
    test("-1.0-1.0i", "-1.0#1-0.50#1i", "1.0#1-1.0#1i");
    test("-2.0", "-1.0#1-0.0i", "-0.50#1");
    test("-2.0-0.0i", "-1.0#1", "-0.50#1-0.0i");
    test("-3.0-0.0i", "-0.12#2", "-1.0#2-0.0i");
    test("-2.0+1.0i", "-1.0#1-0.50#1i", "-0.50#1+1.0#1i");
    test("2.0", "1.0#1-0.0i", "-0.50#1-0.0i");
    test("0.5-0.5i", "0.50#1-0.50#1i", "1.0#1+0.25#1i");
    test(
        "1.0e-30-1.0e-30i",
        "9.984e-31#7-9.984e-31#7i",
        "1.000#7+1.002e-60#7i",
    );
    test("-0.5", "-0.50#1", "1.0#1");
    test("3.0+4.0i", "4.0#2-24.0#2i", "-24.0#2-4.0#2i");
    test("0.6+0.8i", "0.812#4+0.750#4i", "1.12#4-0.500#4i");
    test("-0.4+0.8i", "-0.562#4+0.812#4i", "1.25#4+0.344#4i");
}

#[test]
fn sin_cos_properties() {
    complex_float_gen().test_properties(|x| {
        let (sin, cos) = (&x).sin_cos();
        assert!(sin.is_valid());
        assert!(cos.is_valid());
        let (sin_alt, cos_alt) = x.clone().sin_cos();
        assert_eq!(
            ComparableComplexFloatRef(&sin_alt),
            ComparableComplexFloatRef(&sin)
        );
        assert_eq!(
            ComparableComplexFloatRef(&cos_alt),
            ComparableComplexFloatRef(&cos)
        );
        let mut sin_alt = x.clone();
        let mut cos_alt = ComplexFloat::NAN;
        sin_alt.sin_cos_assign(&mut cos_alt);
        assert_eq!(
            ComparableComplexFloatRef(&sin_alt),
            ComparableComplexFloatRef(&sin)
        );
        assert_eq!(
            ComparableComplexFloatRef(&cos_alt),
            ComparableComplexFloatRef(&cos)
        );
        let (sin_alt, cos_alt, _, _) = x.sin_cos_round_ref(Nearest, Nearest);
        assert_eq!(
            ComparableComplexFloatRef(&sin_alt),
            ComparableComplexFloatRef(&sin)
        );
        assert_eq!(
            ComparableComplexFloatRef(&cos_alt),
            ComparableComplexFloatRef(&cos)
        );
    });
}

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
use malachite_base::num::hyperbolic::traits::{SinhCosh, SinhCoshAssign};
use malachite_base::num::logic::traits::SignificantBits;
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
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexFloat::NAN;
        let (os_sinh_alt, os_cosh_alt) =
            sinh_alt.sinh_cosh_prec_round_assign(&mut cosh_alt, prec_re, prec_im, rm_re, rm_im);
        for (sinh, cosh, os_sinh, os_cosh) in [
            x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im),
            (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sinh).to_string(), sinh_out);
            assert_eq!(ComparableComplexFloatRef(&cosh).to_string(), cosh_out);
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
        "-0.50#1-0.25#1i",
        "-1.0#1-0.12#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-0.25#1-0.50#1i",
        "-0.50#1-0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-0.25#1-0.50#1i",
        "-0.50#1-0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-0.50#1-0.25#1i",
        "-1.0#1-0.12#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-0.25#1-0.50#1i",
        "-1.0#1-0.12#1i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-0.50#1-0.43381458612975569692342297246127#100i",
        "-1.0#1-0.13947691323569095731562348348364#100i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-0.25#1-0.43381458612975569692342297246167#100i",
        "-0.50#1-0.13947691323569095731562348348383#100i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-0.25#1-0.43381458612975569692342297246167#100i",
        "-0.50#1-0.13947691323569095731562348348383#100i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-0.50#1-0.43381458612975569692342297246127#100i",
        "-1.0#1-0.13947691323569095731562348348364#100i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-0.25#1-0.43381458612975569692342297246167#100i",
        "-1.0#1-0.13947691323569095731562348348383#100i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-0.30957063351341310358783427417003#100-0.25#1i",
        "-0.96285652686198329973644265790952#100-0.12#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-0.30957063351341310358783427416964#100-0.50#1i",
        "-0.96285652686198329973644265790873#100-0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-0.30957063351341310358783427416964#100-0.50#1i",
        "-0.96285652686198329973644265790873#100-0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-0.30957063351341310358783427417003#100-0.25#1i",
        "-0.96285652686198329973644265790952#100-0.12#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-0.30957063351341310358783427416964#100-0.50#1i",
        "-0.96285652686198329973644265790952#100-0.12#1i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.30957079#20-0.43381458612975565#53i",
        "-0.96285725#20-0.13947691323569095#53i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-0.30957031#20-0.43381458612975571#53i",
        "-0.96285629#20-0.13947691323569097#53i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-0.30957031#20-0.43381458612975571#53i",
        "-0.96285629#20-0.13947691323569097#53i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-0.30957079#20-0.43381458612975565#53i",
        "-0.96285725#20-0.13947691323569095#53i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-0.30957079#20-0.43381458612975571#53i",
        "-0.96285629#20-0.13947691323569095#53i",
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
        "NaN-0.0i",
        "NaN-0.0i",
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
        "Infinity-0.0i",
        "Infinity-0.0i",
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
        "Infinity-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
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
        "1.0000#10",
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
        "1.0000#10-0.0i",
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
        "1.0000#10-0.0i",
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
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        10,
        5,
        Nearest,
        Floor,
        "1.1758#10",
        "1.5430#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1758#10-0.0i",
        "1.5430#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "-1.1758#10",
        "1.5430#10-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1758#10-0.0i",
        "1.5430#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.812#5i",
        "0.54004#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.844#5i",
        "0.54004#10-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.63477#10+1.25#5i",
        "0.83398#10-1.00#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.63477#10-1.31#5i",
        "0.83398#10+0.969#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-3.6250#10",
        "3.7617#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.6250#10-0.0i",
        "3.7617#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-10.016#10-0.0i",
        "10.062#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.9590#10+3.12#5i",
        "2.0312#10-3.12#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "2.0",
        10,
        5,
        Nearest,
        Floor,
        "3.6250#10",
        "3.7617#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.45752#10-0.562#5i",
        "0.98926#10-0.250#5i",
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
        "1.0000#10-1.01e-60#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-0.52148#10",
        "1.1270#10-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-6.5469#10-7.75#5i",
        "-6.5781#10-7.75#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.45850#10+0.844#5i",
        "0.82617#10+0.469#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.28711#10+0.781#5i",
        "0.74512#10-0.312#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-0.0+Infinity*i",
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
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        "NaN-0.0i",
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
        "0.906#5i",
        "-0.41602#10-0.0i",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.938#5i",
        "-0.41602#10-0.0i",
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
        "-0.50488#10+0.266#5i",
        "1.0918#10-0.133#5i",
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
        "1.0000#10",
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
        "3.6250#10",
        "3.7617#10",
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
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexFloat::NAN;
        let (os_sinh_alt, os_cosh_alt) =
            sinh_alt.sinh_cosh_prec_assign(&mut cosh_alt, prec_re, prec_im);
        for (sinh, cosh, os_sinh, os_cosh) in [
            x.sinh_cosh_prec_ref(prec_re, prec_im),
            x.sinh_cosh_prec(prec_re, prec_im),
            (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sinh).to_string(), sinh_out);
            assert_eq!(ComparableComplexFloatRef(&cosh).to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "-0.25#1-0.50#1i",
        "-1.0#1-0.12#1i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-0.25#1-0.43381458612975569692342297246167#100i",
        "-1.0#1-0.13947691323569095731562348348383#100i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-0.30957063351341310358783427416964#100-0.50#1i",
        "-0.96285652686198329973644265790952#100-0.12#1i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-0.30957079#20-0.43381458612975571#53i",
        "-0.96285629#20-0.13947691323569095#53i",
        (Less, Less),
        (Greater, Greater),
    );
    test("NaN", 10, 5, "NaN", "NaN", (Equal, Equal), (Equal, Equal));
    test(
        "NaN-0.0i",
        10,
        5,
        "NaN-0.0i",
        "NaN-0.0i",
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
        "Infinity-0.0i",
        "Infinity-0.0i",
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
        "Infinity-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        "-Infinity-0.0i",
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
    test(
        "0.0",
        10,
        5,
        "0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0",
        10,
        5,
        "-0.0",
        "1.0000#10-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0i",
        10,
        5,
        "-0.0i",
        "1.0000#10-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        "-0.0-0.0i",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        10,
        5,
        "1.1758#10",
        "1.5430#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1.0-0.0i",
        10,
        5,
        "1.1758#10-0.0i",
        "1.5430#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1.0",
        10,
        5,
        "-1.1758#10",
        "1.5430#10-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        "-1.1758#10-0.0i",
        "1.5430#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0i",
        10,
        5,
        "0.844#5i",
        "0.54004#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1.0i",
        10,
        5,
        "-0.844#5i",
        "0.54004#10-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        "-0.63477#10+1.31#5i",
        "0.83398#10-1.00#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        "-0.63477#10-1.31#5i",
        "0.83398#10+1.00#5i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-2.0",
        10,
        5,
        "-3.6250#10",
        "3.7617#10-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        "-3.6250#10-0.0i",
        "3.7617#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        "-10.016#10-0.0i",
        "10.062#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        "-1.9590#10+3.12#5i",
        "2.0312#10-3.00#5i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "2.0",
        10,
        5,
        "3.6250#10",
        "3.7617#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "0.5-0.5i",
        10,
        5,
        "0.45752#10-0.531#5i",
        "0.98926#10-0.250#5i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.9840e-31#10-9.86e-31#5i",
        "1.0000#10-1.01e-60#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-0.5",
        10,
        5,
        "-0.52148#10",
        "1.1270#10-0.0i",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3.0+4.0i",
        10,
        5,
        "-6.5469#10-7.50#5i",
        "-6.5781#10-7.50#5i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "0.6+0.8i",
        10,
        5,
        "0.45850#10+0.875#5i",
        "0.82617#10+0.484#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        "-0.28711#10+0.781#5i",
        "0.74512#10-0.297#5i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        "-0.0+NaN*i",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        "NaN*i",
        "NaN-0.0i",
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
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        "0.906#5i",
        "-0.41602#10-0.0i",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "0.0-2.0i",
        10,
        5,
        "-0.0-0.906#5i",
        "-0.41602#10-0.0i",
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
        "-0.50488#10+0.281#5i",
        "1.0918#10-0.133#5i",
        (Greater, Greater),
        (Less, Less),
    );
}

#[test]
fn test_sinh_cosh_round() {
    let test = |s,
                rm_re,
                rm_im,
                sinh_out: &str,
                cosh_out: &str,
                os_sinh_out: (Ordering, Ordering),
                os_cosh_out: (Ordering, Ordering)| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexFloat::NAN;
        let (os_sinh_alt, os_cosh_alt) =
            sinh_alt.sinh_cosh_round_assign(&mut cosh_alt, rm_re, rm_im);
        for (sinh, cosh, os_sinh, os_cosh) in [
            x.sinh_cosh_round_ref(rm_re, rm_im),
            x.sinh_cosh_round(rm_re, rm_im),
            (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sinh).to_string(), sinh_out);
            assert_eq!(ComparableComplexFloatRef(&cosh).to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "-0.3095706366#27-0.4338145852#27i",
        "-0.9628565311#27-0.1394769121#27i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "-0.3095706329#27-0.4338145889#27i",
        "-0.9628565237#27-0.1394769140#27i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-0.3095706329#27-0.4338145889#27i",
        "-0.9628565237#27-0.1394769140#27i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "-0.3095706366#27-0.4338145852#27i",
        "-0.9628565311#27-0.1394769121#27i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "-0.3095706329#27-0.4338145852#27i",
        "-0.9628565237#27-0.1394769140#27i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "NaN",
        Nearest,
        Floor,
        "NaN",
        "NaN",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-0.0i",
        Nearest,
        Floor,
        "NaN-0.0i",
        "NaN-0.0i",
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
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "NaN-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity",
        Nearest,
        Floor,
        "Infinity",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        "Infinity-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity",
        Nearest,
        Floor,
        "-Infinity",
        "Infinity-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-0.0i",
        Nearest,
        Floor,
        "-Infinity-0.0i",
        "Infinity",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity+1.0i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-Infinity+NaN*i",
        "Infinity+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0",
        Nearest,
        Floor,
        "0.0",
        "1.0#1",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0",
        Nearest,
        Floor,
        "-0.0",
        "1.0#1-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0i",
        Nearest,
        Floor,
        "-0.0i",
        "1.0#1-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0-0.0i",
        Nearest,
        Floor,
        "-0.0-0.0i",
        "1.0#1",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1.0",
        Nearest,
        Floor,
        "1.0#1",
        "2.0#1",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1.0-0.0i",
        Nearest,
        Floor,
        "1.0#1-0.0i",
        "2.0#1-0.0i",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1.0",
        Nearest,
        Floor,
        "-1.0#1",
        "2.0#1-0.0i",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-1.0-0.0i",
        Nearest,
        Floor,
        "-1.0#1-0.0i",
        "2.0#1",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "1.0i",
        Nearest,
        Floor,
        "0.50#1i",
        "0.50#1",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0i",
        Nearest,
        Floor,
        "-1.0#1i",
        "0.50#1-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "-1.0+1.0i",
        Nearest,
        Floor,
        "-0.50#1+1.0#1i",
        "1.0#1-1.0#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1.0-1.0i",
        Nearest,
        Floor,
        "-0.50#1-2.0#1i",
        "1.0#1+0.50#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-2.0",
        Nearest,
        Floor,
        "-4.0#1",
        "4.0#1-0.0i",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-2.0-0.0i",
        Nearest,
        Floor,
        "-4.0#1-0.0i",
        "4.0#1",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-3.0-0.0i",
        Nearest,
        Floor,
        "-12.0#2-0.0i",
        "12.0#2",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-2.0+1.0i",
        Nearest,
        Floor,
        "-2.0#1+2.0#1i",
        "2.0#1-4.0#1i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "2.0",
        Nearest,
        Floor,
        "4.0#1",
        "4.0#1",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "0.5-0.5i",
        Nearest,
        Floor,
        "0.50#1-1.0#1i",
        "1.0#1-0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "9.984e-31#7-1.011e-30#7i",
        "1.000#7-1.002e-60#7i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-0.5",
        Nearest,
        Floor,
        "-0.50#1",
        "1.0#1-0.0i",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "3.0+4.0i",
        Nearest,
        Floor,
        "-6.0#2-8.0#2i",
        "-6.0#2-8.0#2i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.469#4+0.812#4i",
        "0.812#4+0.469#4i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.281#4+0.750#4i",
        "0.750#4-0.312#4i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-0.0+Infinity*i",
        Nearest,
        Floor,
        "-0.0+NaN*i",
        "NaN-0.0i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0.0-Infinity*i",
        Nearest,
        Floor,
        "NaN*i",
        "NaN-0.0i",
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
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.0+2.0i",
        Nearest,
        Floor,
        "0.50#1i",
        "-0.50#1-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "0.0-2.0i",
        Nearest,
        Floor,
        "-0.0-1.0#1i",
        "-0.50#1-0.0i",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "NaN+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "Infinity+2.0i",
        Nearest,
        Floor,
        "-Infinity+Infinity*i",
        "-Infinity+Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-Infinity-2.0i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        "-Infinity+Infinity*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        "NaN+NaN*i",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "-0.5+0.25i",
        Nearest,
        Floor,
        "-0.50#1+0.25#1i",
        "1.0#1-0.25#1i",
        (Greater, Less),
        (Less, Less),
    );
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_prec_round_assign(&mut cosh, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec(0, 10);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_prec_assign(&mut cosh, 0, 10);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec(10, 0);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sinh_cosh_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_prec_assign(&mut cosh, 10, 0);
}

#[test]
#[should_panic]
fn sinh_cosh_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_round(Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_round_assign(&mut cosh, Exact, Floor);
}

#[test]
#[should_panic]
fn sinh_cosh_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_round(Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sinh_cosh_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn sinh_cosh_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    let mut cosh = ComplexFloat::NAN;
    x.sinh_cosh_round_assign(&mut cosh, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) = x
        .clone()
        .sinh_cosh_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let mut sinh_alt = x.clone();
    let mut cosh_alt = ComplexFloat::NAN;
    let (os_sinh_alt, os_cosh_alt) =
        sinh_alt.sinh_cosh_prec_round_assign(&mut cosh_alt, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    // - agrees with the separate functions
    let (sinh_alt, o_re, o_im) = x.sinh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!((o_re, o_im), os_sinh);
    let (cosh_alt, o_re, o_im) = x.cosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!((o_re, o_im), os_cosh);
}

#[test]
fn sinh_cosh_prec_round_properties() {
    complex_float_sinh_with_cosh_part_precs_and_rms_gen()
        .test_properties(sinh_cosh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(prec_re, prec_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) = x.clone().sinh_cosh_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let mut sinh_alt = x.clone();
    let mut cosh_alt = ComplexFloat::NAN;
    let (os_sinh_alt, os_cosh_alt) =
        sinh_alt.sinh_cosh_prec_assign(&mut cosh_alt, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        x.sinh_cosh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
}

#[test]
fn sinh_cosh_prec_properties() {
    complex_float_part_precs_gen().test_properties(sinh_cosh_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_round_ref(rm_re, rm_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) = x.clone().sinh_cosh_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let mut sinh_alt = x.clone();
    let mut cosh_alt = ComplexFloat::NAN;
    let (os_sinh_alt, os_cosh_alt) = sinh_alt.sinh_cosh_round_assign(&mut cosh_alt, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        x.sinh_cosh_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
}

#[test]
fn sinh_cosh_round_properties() {
    complex_float_sinh_with_cosh_rms_gen().test_properties(sinh_cosh_round_helper);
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
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).sinh_cosh_prec_round(5, 10, {rm_re}, {rm_im}) = \
             ({:#x}, {:#x}, {os_sinh:?}, {os_cosh:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&sinh),
            ComparableComplexFloatRef(&cosh)
        );
        assert!(sinh.is_valid());
        assert!(cosh.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&sinh).to_string_base(16),
            sinh_out
        );
        assert_eq!(
            ComparableComplexFloatRef(&cosh).to_string_base(16),
            cosh_out
        );
        assert_eq!(os_sinh, os_sinh_out);
        assert_eq!(os_cosh, os_cosh_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+1.008E-100000000i",
        "0.f8+1.000E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+1.000E-100000000i",
        "1.0+1.000E-200000000i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0E-100000000+1.008E-100000000i",
        "1.0+2.01E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+1.000E-100000000i",
        "1.0+2.00E-200000000i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-100000001+2.00E-100000000i",
        "0.f8+2.00E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000000+2.00E-100000000i",
        "1.0+2.00E-200000000i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "2.eE-100000000+2.01E-100000000i",
        "1.0+6.02E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "3.0E-100000000+2.00E-100000000i",
        "1.0+6.00E-200000000i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "1.fE-100000000+3.01E-100000000i",
        "0.f8+6.00E-200000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "2.0E-100000000+3.00E-100000000i",
        "1.0+6.00E-200000000i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "-1.0E-100000000+1.008E-100000000i",
        "0.f8-f.fcE-200000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "-1.0E-100000000+1.000E-100000000i",
        "1.0-1.000E-200000000i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Floor,
        Ceiling,
        "1.0E-100000000-1.000E-200000000i",
        "1.0-0.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000-1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0E-100000000-1.000E-200000000i",
        "1.0-0.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-200000001+1.000E-100000000i",
        "0.f8+1.000E-268435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-200000000+1.000E-100000000i",
        "1.0",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "8.8E-100000001+0.d78i",
        "0.88+d.78E-100000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "8.8E-100000001+0.d78i",
        "0.88+d.78E-100000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.2+1.8b8E-100000000i",
        "1.8+1.2d0E-100000000i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.3+1.8b0E-100000000i",
        "1.9+1.2d0E-100000000i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "1.000E-100000000i",
        "0.f8",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.000E-100000000i",
        "1.0",
        (Equal, Greater),
        (Greater, Equal),
    );
    test(
        "1.0E-100000000",
        Floor,
        Ceiling,
        "1.0E-100000000",
        "1.0",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1.0E-100000000",
        Nearest,
        Nearest,
        "1.0E-100000000",
        "1.0",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-0.8-1.0E-100000000i",
        Floor,
        Ceiling,
        "-0.88-1.208E-100000000i",
        "1.2+8.58E-100000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-0.8-1.0E-100000000i",
        Nearest,
        Nearest,
        "-0.88-1.208E-100000000i",
        "1.2+8.58E-100000001i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        "0.f8+1.000E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        "1.0+1.000E-10i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "0.000010000000001+0.00001i",
        Floor,
        Ceiling,
        "0.000010+0.00001008i",
        "1.0+1.008E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.000010000000001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        "1.0+1.000E-10i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Floor,
        Ceiling,
        "f.8E-6+0.00001008i",
        "0.f8+1.000E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.0000100000000000000000000001+0.00001i",
        Nearest,
        Nearest,
        "0.000010+0.00001000i",
        "1.0+1.000E-10i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "3.0E-10-5.0E-10i",
        Floor,
        Ceiling,
        "2.eE-10-5.00E-10i",
        "0.f8-e.fcE-20i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3.0E-10-5.0E-10i",
        Nearest,
        Nearest,
        "3.0E-10-5.00E-10i",
        "1.0-f.00E-20i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "0.00001+0.00002i",
        Floor,
        Ceiling,
        "f.8E-6+0.0000200i",
        "0.f8+2.00E-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "0.00001+0.00002i",
        Nearest,
        Nearest,
        "0.000010+0.0000200i",
        "1.0+2.00E-10i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1.0+1.0i",
        Floor,
        Ceiling,
        "0.a0+1.4c8i",
        "0.d0+0.fd4i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0i",
        Nearest,
        Nearest,
        "0.a0+1.4c8i",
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
        "0.98-1.530i",
        "0.c8-1.020i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0+1.0E+20i",
        Nearest,
        Nearest,
        "0.98-1.530i",
        "0.c8-1.020i",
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
        "2c5c85fd.0+1.0i",
        Floor,
        Ceiling,
        "1.aE+268435455+2.98E+268435455i",
        "1.aE+268435455+2.98E+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2c5c85fd.0+1.0i",
        Nearest,
        Nearest,
        "1.bE+268435455+2.97E+268435455i",
        "1.bE+268435455+2.97E+268435455i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "2c5c85fe.0+1.0i",
        Floor,
        Ceiling,
        "4.8E+268435455+7.0cE+268435455i",
        "4.8E+268435455+7.0cE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2c5c85fe.0+1.0i",
        Nearest,
        Nearest,
        "4.8E+268435455+7.0aE+268435455i",
        "4.8E+268435455+7.0aE+268435455i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "-2c5c8600.0+1.0i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        "7.cE+268435455-7.feE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-2c5c8600.0+1.0i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE+268435455+3.deE+168435456i",
        "7.cE+268435455+3.deE+168435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "2c5c8600.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "Infinity+3.ddE+168435456i",
        "Infinity+3.ddE+168435456i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        "7.cE+268435455-7.feE+268435455i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+8-1.0E-268435456i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.008E-268435456i",
        "0.f8+1.000E-268435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        "1.0",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "1.0E-268435456+4.0i",
        Floor,
        Ceiling,
        "-1.0E-268435456-0.c18i",
        "-0.a8-0.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-268435456+4.0i",
        Nearest,
        Nearest,
        "-1.0E-268435456-0.c1ci",
        "-0.a8-1.000E-268435456i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "f.8E-150000001+1.008E-150000000i",
        "0.f8+1.000E-268435456i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "1.0E-150000000+1.000E-150000000i",
        "1.0",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1.0E+100000000-1.0i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        "7.cE+268435455+Infinity*i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1.0E+100000000-1.0i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        "Infinity+Infinity*i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "1.0E+100000000+1.0E+30i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        "-Infinity+Infinity*i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1.0E+100000000+1.0E+30i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        "-Infinity+Infinity*i",
        (Less, Greater),
        (Less, Greater),
    );
}

#[test]
fn test_sinh_cosh() {
    let test = |s, sinh_out: &str, cosh_out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexFloat::NAN;
        sinh_alt.sinh_cosh_assign(&mut cosh_alt);
        for (sinh, cosh) in [(&x).sinh_cosh(), x.sinh_cosh(), (sinh_alt, cosh_alt)] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sinh).to_string(), sinh_out);
            assert_eq!(ComparableComplexFloatRef(&cosh).to_string(), cosh_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "-0.3095706329#27-0.4338145852#27i",
        "-0.9628565237#27-0.1394769140#27i",
    );
    test("NaN", "NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i", "NaN+NaN*i");
    test("Infinity", "Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i", "Infinity-0.0i");
    test(
        "Infinity-2.0i",
        "-Infinity-Infinity*i",
        "-Infinity-Infinity*i",
    );
    test("Infinity+Infinity*i", "Infinity+NaN*i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "-Infinity", "Infinity-0.0i");
    test("-Infinity-0.0i", "-Infinity-0.0i", "Infinity");
    test(
        "-Infinity+1.0i",
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
    );
    test("-Infinity-Infinity*i", "-Infinity+NaN*i", "Infinity+NaN*i");
    test("0.0", "0.0", "1.0#1");
    test("-0.0", "-0.0", "1.0#1-0.0i");
    test("-0.0i", "-0.0i", "1.0#1-0.0i");
    test("-0.0-0.0i", "-0.0-0.0i", "1.0#1");
    test("1.0", "1.0#1", "2.0#1");
    test("1.0-0.0i", "1.0#1-0.0i", "2.0#1-0.0i");
    test("-1.0", "-1.0#1", "2.0#1-0.0i");
    test("-1.0-0.0i", "-1.0#1-0.0i", "2.0#1");
    test("1.0i", "1.0#1i", "0.50#1");
    test("-1.0i", "-1.0#1i", "0.50#1-0.0i");
    test("-1.0+1.0i", "-0.50#1+1.0#1i", "1.0#1-1.0#1i");
    test("-1.0-1.0i", "-0.50#1-1.0#1i", "1.0#1+1.0#1i");
    test("-2.0", "-4.0#1", "4.0#1-0.0i");
    test("-2.0-0.0i", "-4.0#1-0.0i", "4.0#1");
    test("-3.0-0.0i", "-12.0#2-0.0i", "12.0#2");
    test("-2.0+1.0i", "-2.0#1+4.0#1i", "2.0#1-4.0#1i");
    test("2.0", "4.0#1", "4.0#1");
    test("0.5-0.5i", "0.50#1-0.50#1i", "1.0#1-0.25#1i");
    test(
        "1.0e-30-1.0e-30i",
        "9.984e-31#7-9.984e-31#7i",
        "1.000#7-1.002e-60#7i",
    );
    test("-0.5", "-0.50#1", "1.0#1-0.0i");
    test("3.0+4.0i", "-6.0#2-8.0#2i", "-6.0#2-8.0#2i");
    test("0.6+0.8i", "0.469#4+0.875#4i", "0.812#4+0.469#4i");
    test("-0.4+0.8i", "-0.281#4+0.812#4i", "0.750#4-0.312#4i");
}

#[test]
fn sinh_cosh_properties() {
    complex_float_gen().test_properties(|x| {
        let (sinh, cosh) = (&x).sinh_cosh();
        assert!(sinh.is_valid());
        assert!(cosh.is_valid());
        let (sinh_alt, cosh_alt) = x.clone().sinh_cosh();
        assert_eq!(
            ComparableComplexFloatRef(&sinh_alt),
            ComparableComplexFloatRef(&sinh)
        );
        assert_eq!(
            ComparableComplexFloatRef(&cosh_alt),
            ComparableComplexFloatRef(&cosh)
        );
        let mut sinh_alt = x.clone();
        let mut cosh_alt = ComplexFloat::NAN;
        sinh_alt.sinh_cosh_assign(&mut cosh_alt);
        assert_eq!(
            ComparableComplexFloatRef(&sinh_alt),
            ComparableComplexFloatRef(&sinh)
        );
        assert_eq!(
            ComparableComplexFloatRef(&cosh_alt),
            ComparableComplexFloatRef(&cosh)
        );
        let (sinh_alt, cosh_alt, _, _) = x.sinh_cosh_round_ref(Nearest, Nearest);
        assert_eq!(
            ComparableComplexFloatRef(&sinh_alt),
            ComparableComplexFloatRef(&sinh)
        );
        assert_eq!(
            ComparableComplexFloatRef(&cosh_alt),
            ComparableComplexFloatRef(&cosh)
        );
    });
}

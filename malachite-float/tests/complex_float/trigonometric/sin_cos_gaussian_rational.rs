// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sin_cos_gaussian_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                sin_out: &str,
                cos_out: &str,
                os_sin_out: (Ordering, Ordering),
                os_cos_out: (Ordering, Ordering)| {
        let x = GaussianRational::from_str(s).unwrap();
        for (sin, cos, os_sin, os_cos) in [
            ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::sin_cos_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im),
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
        "3/5-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50#1-0.25#1i",
        "0.50#1+0.50#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-0.50#1i",
        "1.0#1+0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Down,
        Up,
        "0.50#1-0.50#1i",
        "0.50#1+0.50#1i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "1.0#1-0.25#1i",
        "1.0#1+0.25#1i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1-0.50#1i",
        "1.0#1+0.25#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-0.49770908123455523226939734946545#100i",
        "0.50#1+0.34050110231848468509876072088759#100i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-0.49770908123455523226939734946585#100i",
        "1.0#1+0.34050110231848468509876072088719#100i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50#1-0.49770908123455523226939734946585#100i",
        "0.50#1+0.34050110231848468509876072088759#100i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0#1-0.49770908123455523226939734946545#100i",
        "1.0#1+0.34050110231848468509876072088719#100i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1-0.49770908123455523226939734946585#100i",
        "1.0#1+0.34050110231848468509876072088759#100i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.65936493949994519539110846401042#100-0.25#1i",
        "0.96379105971246791186495065203332#100+0.50#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.65936493949994519539110846401121#100-0.50#1i",
        "0.96379105971246791186495065203411#100+0.25#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.65936493949994519539110846401042#100-0.50#1i",
        "0.96379105971246791186495065203332#100+0.50#1i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.65936493949994519539110846401121#100-0.25#1i",
        "0.96379105971246791186495065203411#100+0.25#1i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.65936493949994519539110846401042#100-0.50#1i",
        "0.96379105971246791186495065203332#100+0.25#1i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.65936470#20-0.49770908123455521#53i",
        "0.96379089#20+0.34050110231848474#53i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.65936565#20-0.49770908123455526#53i",
        "0.96379185#20+0.34050110231848468#53i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.65936470#20-0.49770908123455526#53i",
        "0.96379089#20+0.34050110231848474#53i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.65936565#20-0.49770908123455521#53i",
        "0.96379185#20+0.34050110231848468#53i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.65936470#20-0.49770908123455521#53i",
        "0.96379089#20+0.34050110231848468#53i",
        (Less, Greater),
        (Less, Less),
    );
    test(
        "0",
        10,
        5,
        Floor,
        Ceiling,
        "0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1",
        10,
        5,
        Floor,
        Ceiling,
        "0.84082#10",
        "0.54004#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1",
        10,
        5,
        Nearest,
        Nearest,
        "0.84180#10",
        "0.54004#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Floor,
        Ceiling,
        "-0.84180#10",
        "0.54004#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Nearest,
        "-0.84180#10",
        "0.54004#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "1.19#5i",
        "1.5430#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "1.19#5i",
        "1.5430#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.2988#10+0.656#5i",
        "0.83301#10+1.00#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2988#10+0.625#5i",
        "0.83398#10+1.00#5i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.2988#10-0.625#5i",
        "0.83301#10-0.969#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2988#10-0.625#5i",
        "0.83398#10-1.00#5i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-2",
        10,
        5,
        Floor,
        Ceiling,
        "-0.91016#10",
        "-0.41650#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-2",
        10,
        5,
        Nearest,
        Nearest,
        "-0.90918#10",
        "-0.41602#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "2",
        10,
        5,
        Floor,
        Ceiling,
        "0.90918#10",
        "-0.41650#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        Nearest,
        Nearest,
        "0.90918#10",
        "-0.41602#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.75488#10+0.750#5i",
        "1.1035#10-0.500#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.75488#10+0.719#5i",
        "1.1035#10-0.500#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.52148#10+0.844#5i",
        "1.2305#10+0.359#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.52051#10+0.812#5i",
        "1.2324#10+0.344#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.3379#10+0.0264#5i",
        "-0.039062#10-0.875#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.3359#10+0.0264#5i",
        "-0.039062#10-0.875#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "1/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.32715#10",
        "0.94434#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.32715#10",
        "0.94531#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.32764#10",
        "0.94434#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.32715#10",
        "0.94531#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.97266#10",
        "0.23511#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.97168#10",
        "0.23535#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.0013371#10+0.344#5i",
        "-1.0566#10-0.000427#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0013351#10+0.344#5i",
        "-1.0566#10-0.000427#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.02e-10#5i",
        "1.0000#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.82e-11#5i",
        "1.0000#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.84082#10+5.46e-11#5i",
        "0.54004#10-8.37e-11#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.84180#10+5.46e-11#5i",
        "0.54004#10-8.37e-11#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.89e-31#5i",
        "1.0000#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.89e-31#5i",
        "1.0000#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.84082#10+4.44e-31#5i",
        "0.54004#10-6.41e-31#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.84180#10+4.19e-31#5i",
        "0.54004#10-6.66e-31#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.8886e-31#10",
        "0.99902#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.8886e-31#10",
        "1.0000#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.095215#10+0.344#5i",
        "-1.0527#10-0.0303#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.095215#10+0.344#5i",
        "-1.0527#10-0.0303#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.095093#10-0.328#5i",
        "-1.0527#10-0.0303#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.095215#10-0.344#5i",
        "-1.0527#10-0.0303#5i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.75488#10+0.750#5i",
        "1.1035#10-0.500#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.75488#10+0.719#5i",
        "1.1035#10-0.500#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.14111#10-7.64e-31#5i",
        "-0.99023#10-1.11e-31#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.14111#10-7.89e-31#5i",
        "-0.99023#10-1.11e-31#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.3319e-31#10+1.05e-15#5i",
        "1.0000#10-3.28e-46#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.3319e-31#10+9.99e-16#5i",
        "1.0000#10-3.28e-46#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "9.9994e-31#10+1.04e-30#5i",
        "0.99902#10-9.72e-61#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.9994e-31#10+9.86e-31#5i",
        "1.0000#10-1.01e-60#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.45e-31#5i",
        "1.0000#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.33e-31#5i",
        "1.0000#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.8886e-31#10+2.47e-30#5i",
        "1.0000#10-1.87e-60#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.8886e-31#10+2.37e-30#5i",
        "1.0000#10-1.87e-60#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5367e-7#10+9.54e-7#5i",
        "0.99902#10-8.81e-13#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10-9.09e-13#5i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/4",
        10,
        5,
        Floor,
        Ceiling,
        "0.68066#10",
        "0.73145#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/4",
        10,
        5,
        Nearest,
        Nearest,
        "0.68164#10",
        "0.73145#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.9055e-6#10+9.54e-7#5i",
        "0.99902#10-1.76e-12#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.9073e-6#10+9.54e-7#5i",
        "1.0000#10-1.82e-12#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5367e-7#10+9.54e-7#5i",
        "0.99902#10-9.09e-13#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10-9.09e-13#5i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.000013202#10+7.63e-6#5i",
        "0.99902#10-9.82e-11#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "0.000013217#10+7.63e-6#5i",
        "1.0000#10-1.02e-10#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.24927#10+0.125#5i",
        "0.97559#10-0.0303#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.24927#10+0.121#5i",
        "0.97656#10-0.0312#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0",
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
        "1/3",
        10,
        1,
        Floor,
        Exact,
        "0.32715#10",
        "0.94434#10",
        (Less, Equal),
        (Less, Equal),
    );
}

#[test]
fn test_sin_cos_gaussian_rational_prec() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                sin_out: &str,
                cos_out: &str,
                os_sin_out: (Ordering, Ordering),
                os_cos_out: (Ordering, Ordering)| {
        let x = GaussianRational::from_str(s).unwrap();
        for (sin, cos, os_sin, os_cos) in [
            ComplexFloat::sin_cos_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ComplexFloat::sin_cos_gaussian_rational_prec(x, prec_re, prec_im),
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
        "3/5-4i/7",
        1,
        1,
        "0.50#1-0.50#1i",
        "1.0#1+0.25#1i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50#1-0.49770908123455523226939734946585#100i",
        "1.0#1+0.34050110231848468509876072088759#100i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.65936493949994519539110846401042#100-0.50#1i",
        "0.96379105971246791186495065203332#100+0.25#1i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.65936470#20-0.49770908123455521#53i",
        "0.96379089#20+0.34050110231848468#53i",
        (Less, Greater),
        (Less, Less),
    );
    test(
        "0",
        10,
        5,
        "0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1",
        10,
        5,
        "0.84180#10",
        "0.54004#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        "-0.84180#10",
        "0.54004#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        "1.19#5i",
        "1.5430#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        "-1.2988#10+0.625#5i",
        "0.83398#10+1.00#5i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        "-1.2988#10-0.625#5i",
        "0.83398#10-1.00#5i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-2",
        10,
        5,
        "-0.90918#10",
        "-0.41602#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "2",
        10,
        5,
        "0.90918#10",
        "-0.41602#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        "0.75488#10+0.719#5i",
        "1.1035#10-0.500#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        "-0.52051#10+0.812#5i",
        "1.2324#10+0.344#5i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        "-1.3359#10+0.0264#5i",
        "-0.039062#10-0.875#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "1/3",
        10,
        5,
        "0.32715#10",
        "0.94531#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        "-0.32715#10",
        "0.94531#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        "-0.97168#10",
        "0.23535#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        "-0.0013351#10+0.344#5i",
        "-1.0566#10-0.000427#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        "9.82e-11#5i",
        "1.0000#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "0.84180#10+5.46e-11#5i",
        "0.54004#10-8.37e-11#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-7.89e-31#5i",
        "1.0000#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "0.84180#10+4.19e-31#5i",
        "0.54004#10-6.66e-31#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-7.8886e-31#10",
        "1.0000#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "-0.095215#10+0.344#5i",
        "-1.0527#10-0.0303#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "0.095215#10-0.344#5i",
        "-1.0527#10-0.0303#5i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.75488#10+0.719#5i",
        "1.1035#10-0.500#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.14111#10-7.89e-31#5i",
        "-0.99023#10-1.11e-31#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "3.3319e-31#10+9.99e-16#5i",
        "1.0000#10-3.28e-46#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "9.9994e-31#10+9.86e-31#5i",
        "1.0000#10-1.01e-60#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "3.33e-31#5i",
        "1.0000#10",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "7.8886e-31#10+2.37e-30#5i",
        "1.0000#10-1.87e-60#5i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10-9.09e-13#5i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/4",
        10,
        5,
        "0.68164#10",
        "0.73145#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        "1.9073e-6#10+9.54e-7#5i",
        "1.0000#10-1.82e-12#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10-9.09e-13#5i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "0.000013217#10+7.63e-6#5i",
        "1.0000#10-1.02e-10#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1/4+i/8",
        10,
        5,
        "0.24927#10+0.121#5i",
        "0.97656#10-0.0312#5i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_fail_1() {
    ComplexFloat::sin_cos_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::sin_cos_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_fail_2() {
    ComplexFloat::sin_cos_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::sin_cos_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (sin, cos, os_sin, os_cos) =
        ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        ComplexFloat::sin_cos_gaussian_rational_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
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
    let (sin_alt, o_re, o_im) =
        ComplexFloat::sin_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sin_alt),
        ComparableComplexFloatRef(&sin)
    );
    assert_eq!((o_re, o_im), os_sin);
    let (cos_alt, o_re, o_im) =
        ComplexFloat::cos_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&cos_alt),
        ComparableComplexFloatRef(&cos)
    );
    assert_eq!((o_re, o_im), os_cos);
}

#[test]
fn sin_cos_gaussian_rational_prec_round_properties() {
    gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
        .test_properties(sin_cos_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sin_cos_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (sin, cos, os_sin, os_cos) =
        ComplexFloat::sin_cos_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        ComplexFloat::sin_cos_gaussian_rational_prec(x.clone(), prec_re, prec_im);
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
        ComplexFloat::sin_cos_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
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
fn sin_cos_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(sin_cos_gaussian_rational_prec_helper);
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
};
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
            ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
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
        "3/5-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50-0.25i",
        "0.50+0.50i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0-0.50i",
        "1.0+0.25i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Down,
        Up,
        "0.50-0.50i",
        "0.50+0.50i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "1.0-0.25i",
        "1.0+0.25i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.50i",
        "1.0+0.25i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.49770908123455523226939734946545i",
        "0.50+0.3405011023184846850987607208876i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.4977090812345552322693973494658i",
        "1.0+0.34050110231848468509876072088719i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50-0.4977090812345552322693973494658i",
        "0.50+0.3405011023184846850987607208876i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0-0.49770908123455523226939734946545i",
        "1.0+0.34050110231848468509876072088719i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.4977090812345552322693973494658i",
        "1.0+0.3405011023184846850987607208876i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.65936493949994519539110846401042-0.25i",
        "0.96379105971246791186495065203332+0.50i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.6593649394999451953911084640112-0.50i",
        "0.9637910597124679118649506520341+0.25i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.65936493949994519539110846401042-0.50i",
        "0.96379105971246791186495065203332+0.50i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.6593649394999451953911084640112-0.25i",
        "0.9637910597124679118649506520341+0.25i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.65936493949994519539110846401042-0.50i",
        "0.96379105971246791186495065203332+0.25i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.6593647-0.49770908123455521i",
        "0.963791+0.34050110231848474i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.65936565-0.49770908123455526i",
        "0.96379185+0.34050110231848468i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.6593647-0.49770908123455526i",
        "0.963791+0.34050110231848474i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.65936565-0.49770908123455521i",
        "0.96379185+0.34050110231848468i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.6593647-0.49770908123455521i",
        "0.963791+0.34050110231848468i",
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
        "1.0",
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
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1",
        10,
        5,
        Floor,
        Ceiling,
        "0.84082",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1",
        10,
        5,
        Nearest,
        Nearest,
        "0.8418",
        "0.54004",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Floor,
        Ceiling,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Nearest,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "1.19i",
        "1.543",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "1.19i",
        "1.543",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.2988+0.656i",
        "0.83301+1.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2988+0.62i",
        "0.8340+1.0i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-1.2988-0.62i",
        "0.83301-0.969i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2988-0.62i",
        "0.8340-1.0i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-2",
        10,
        5,
        Floor,
        Ceiling,
        "-0.9102",
        "-0.41650",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-2",
        10,
        5,
        Nearest,
        Nearest,
        "-0.90918",
        "-0.4160",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "2",
        10,
        5,
        Floor,
        Ceiling,
        "0.90918",
        "-0.41650",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        Nearest,
        Nearest,
        "0.90918",
        "-0.4160",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.75488+0.75i",
        "1.1035-0.50i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.75488+0.719i",
        "1.1035-0.50i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.5215+0.844i",
        "1.230+0.359i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.52051+0.812i",
        "1.2324+0.344i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.3379+0.0264i",
        "-0.039-0.88i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.336+0.0264i",
        "-0.039-0.88i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "1/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.3271",
        "0.94434",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.3271",
        "0.9453",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.32764",
        "0.94434",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.3271",
        "0.9453",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.9727",
        "0.23511",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.97168",
        "0.2354",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.0013371+0.344i",
        "-1.0566-0.00043i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.001335+0.344i",
        "-1.0566-0.00043i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.0e-10i",
        "1.0",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.82e-11i",
        "1.0",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.84082+5.46e-11i",
        "0.54004-8.37e-11i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.8418+5.46e-11i",
        "0.54004-8.37e-11i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9e-31i",
        "1.0",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31i",
        "1.0",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.84082+4.44e-31i",
        "0.54004-6.41e-31i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.8418+4.19e-31i",
        "0.54004-6.66e-31i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9e-31",
        "0.99902",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31",
        "1.0",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.09521+0.344i",
        "-1.0527-0.0303i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.09521+0.344i",
        "-1.0527-0.0303i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.095093-0.328i",
        "-1.0527-0.0303i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.09521-0.344i",
        "-1.0527-0.0303i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.75488+0.75i",
        "1.1035-0.50i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.75488+0.719i",
        "1.1035-0.50i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "0.1411-7.64e-31i",
        "-0.9902-1.11e-31i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.1411-7.9e-31i",
        "-0.9902-1.11e-31i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.3319e-31+1.05e-15i",
        "1.0-3.28e-46i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.3319e-31+9.99e-16i",
        "1.0-3.28e-46i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "9.9994e-31+1.04e-30i",
        "0.99902-9.72e-61i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.9994e-31+9.9e-31i",
        "1.0-1.01e-60i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.5e-31i",
        "1.0",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.33e-31i",
        "1.0",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.9e-31+2.47e-30i",
        "1.0-1.9e-60i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.9e-31+2.4e-30i",
        "1.0-1.9e-60i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5e-7+9.5e-7i",
        "0.99902-8.81e-13i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        "1.0-9.1e-13i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/4",
        10,
        5,
        Floor,
        Ceiling,
        "0.68066",
        "0.73145",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/4",
        10,
        5,
        Nearest,
        Nearest,
        "0.6816",
        "0.73145",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.9055e-6+9.5e-7i",
        "0.99902-1.76e-12i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.9e-6+9.5e-7i",
        "1.0-1.8e-12i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5e-7+9.5e-7i",
        "0.99902-9.1e-13i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        "1.0-9.1e-13i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.00001320+7.6e-6i",
        "0.99902-9.82e-11i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "0.000013217+7.6e-6i",
        "1.0-1.0e-10i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.24927+0.12i",
        "0.97559-0.0303i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.24927+0.121i",
        "0.9766-0.031i",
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
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1/3",
        10,
        1,
        Floor,
        Exact,
        "0.3271",
        "0.94434",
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
            ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ComplexBigExponentFloat::sin_cos_gaussian_rational_prec(x, prec_re, prec_im),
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
        "3/5-4i/7",
        1,
        1,
        "0.50-0.50i",
        "1.0+0.25i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50-0.4977090812345552322693973494658i",
        "1.0+0.3405011023184846850987607208876i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.65936493949994519539110846401042-0.50i",
        "0.96379105971246791186495065203332+0.25i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.6593647-0.49770908123455521i",
        "0.963791+0.34050110231848468i",
        (Less, Greater),
        (Less, Less),
    );
    test("0", 10, 5, "0.0", "1.0", (Equal, Equal), (Equal, Equal));
    test(
        "1",
        10,
        5,
        "0.8418",
        "0.54004",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        "-0.8418",
        "0.54004",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        "1.19i",
        "1.543",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        "-1.2988+0.62i",
        "0.8340+1.0i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        "-1.2988-0.62i",
        "0.8340-1.0i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "-2",
        10,
        5,
        "-0.90918",
        "-0.4160",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "2",
        10,
        5,
        "0.90918",
        "-0.4160",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        "0.75488+0.719i",
        "1.1035-0.50i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        "-0.52051+0.812i",
        "1.2324+0.344i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        "-1.336+0.0264i",
        "-0.039-0.88i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "1/3",
        10,
        5,
        "0.3271",
        "0.9453",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        "-0.3271",
        "0.9453",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        "-0.97168",
        "0.2354",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        "-0.001335+0.344i",
        "-1.0566-0.00043i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        "9.82e-11i",
        "1.0",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "0.8418+5.46e-11i",
        "0.54004-8.37e-11i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31i",
        "1.0",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "0.8418+4.19e-31i",
        "0.54004-6.66e-31i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31",
        "1.0",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "-0.09521+0.344i",
        "-1.0527-0.0303i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "0.09521-0.344i",
        "-1.0527-0.0303i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.75488+0.719i",
        "1.1035-0.50i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "0.1411-7.9e-31i",
        "-0.9902-1.11e-31i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "3.3319e-31+9.99e-16i",
        "1.0-3.28e-46i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "9.9994e-31+9.9e-31i",
        "1.0-1.01e-60i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "3.33e-31i",
        "1.0",
        (Equal, Less),
        (Less, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "7.9e-31+2.4e-30i",
        "1.0-1.9e-60i",
        (Less, Less),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        "1.0-9.1e-13i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/4",
        10,
        5,
        "0.6816",
        "0.73145",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        "1.9e-6+9.5e-7i",
        "1.0-1.8e-12i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        "1.0-9.1e-13i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "0.000013217+7.6e-6i",
        "1.0-1.0e-10i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "1/4+i/8",
        10,
        5,
        "0.24927+0.121i",
        "0.9766-0.031i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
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
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn sin_cos_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref(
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
        ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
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
    let (sin_alt, o_re, o_im) = ComplexBigExponentFloat::sin_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sin_alt),
        ComparableComplexBigExponentFloatRef(&sin)
    );
    assert_eq!((o_re, o_im), os_sin);
    let (cos_alt, o_re, o_im) = ComplexBigExponentFloat::cos_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cos_alt),
        ComparableComplexBigExponentFloatRef(&cos)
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
        ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(sin.is_valid());
    assert!(cos.is_valid());
    let (sin_alt, cos_alt, os_sin_alt, os_cos_alt) =
        ComplexBigExponentFloat::sin_cos_gaussian_rational_prec(x.clone(), prec_re, prec_im);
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
        ComplexBigExponentFloat::sin_cos_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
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
fn sin_cos_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(sin_cos_gaussian_rational_prec_helper);
}

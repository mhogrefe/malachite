// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, IsPowerOf2};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::exponential::traits::{LogBaseOf1PlusX, LogBaseOf1PlusXAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_base_pair_gen, complex_float_base_part_precs_and_rms_gen_var_2,
    complex_float_base_part_precs_gen, complex_float_base_rms_gen_var_2,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_log_base_1_plus_x_prec_round() {
    let test = |s,
                base: u64,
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
            z_alt.log_base_1_plus_x_prec_round_assign(base, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_1_plus_x_prec_round_ref(base, prec_re, prec_im, rm_re, rm_im),
            x.log_base_1_plus_x_prec_round(base, prec_re, prec_im, rm_re, rm_im),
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
        3,
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Down,
        Up,
        "1.0#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Up,
        Down,
        "2.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.0147099176115464211414805029578#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.0147099176115464211414805029593#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Down,
        Up,
        "1.0#1-1.0147099176115464211414805029593#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Up,
        Down,
        "2.0#1-1.0147099176115464211414805029578#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.0147099176115464211414805029593#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "1.0083593478493674573383257266215#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "1.0083593478493674573383257266231#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Down,
        Up,
        "1.0083593478493674573383257266215#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Up,
        Down,
        "1.0083593478493674573383257266231#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "1.0083593478493674573383257266215#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Floor,
        Ceiling,
        "1.0083580#20-1.0147099176115464#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Ceiling,
        Floor,
        "1.0083599#20-1.0147099176115466#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Down,
        Up,
        "1.0083580#20-1.0147099176115466#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Up,
        Down,
        "1.0083599#20-1.0147099176115464#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        Nearest,
        Nearest,
        "1.0083599#20-1.0147099176115464#53i",
        Greater,
        Greater,
    );
    test("NaN", 3, 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+NaN*i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.38#5i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", 3, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test(
        "Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+0.688#5i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        3,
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
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.75#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.88#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.75#5i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.25#5i",
        Equal,
        Less,
    );
    test("0.0", 3, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "-0.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 3, 10, 5, Nearest, Floor, "0.63086#10", Less, Equal);
    test(
        "1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.63086#10-0.0i",
        Less,
        Equal,
    );
    test("-1.0", 3, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.31543#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.31543#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.38#5i",
        Equal,
        Less,
    );
    test(
        "-1.0-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-1.44#5i",
        Equal,
        Less,
    );
    test("-2.0", 3, 10, 5, Nearest, Floor, "2.75#5i", Equal, Less);
    test(
        "-2.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-2.88#5i",
        Equal,
        Less,
    );
    test(
        "-3.0-0.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.63086#10-2.88#5i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.31543#10+2.12#5i",
        Less,
        Less,
    );
    test("2.0", 3, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "0.5-0.5i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.41699#10-0.297#5i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "62.875#10-9.37e-31#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "9.0904e-31#10-9.37e-31#5i",
        Greater,
        Less,
    );
    test(
        "-0.5",
        3,
        10,
        5,
        Nearest,
        Floor,
        "-0.63086#10",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.5781#10+0.688#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.54395#10+0.422#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "0.0057449#10+0.844#5i",
        Greater,
        Less,
    );
    test("8.0", 3, 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "-1.0-3.0i",
        3,
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-1.44#5i",
        Equal,
        Less,
    );
    test("80.0", 3, 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test(
        "-28.0",
        3,
        10,
        5,
        Nearest,
        Floor,
        "3.0000#10+2.75#5i",
        Equal,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        Nearest,
        Floor,
        "1.5977#10-1.62#5i",
        Less,
        Less,
    );
    test("8.0", 2, 10, 5, Nearest, Floor, "3.1719#10", Greater, Equal);
    test("4.0", 2, 10, 5, Nearest, Floor, "2.3203#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        4,
        10,
        5,
        Nearest,
        Floor,
        "0.79883#10-0.812#5i",
        Less,
        Less,
    );
    test("8.0", 4, 10, 5, Nearest, Floor, "1.5859#10", Greater, Equal);
    test("4.0", 4, 10, 5, Nearest, Floor, "1.1602#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        5,
        10,
        5,
        Nearest,
        Floor,
        "0.68848#10-0.719#5i",
        Greater,
        Less,
    );
    test("8.0", 5, 10, 5, Nearest, Floor, "1.3652#10", Greater, Equal);
    test("4.0", 5, 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.48096#10-0.484#5i",
        Less,
        Less,
    );
    test("8.0", 10, 10, 5, Nearest, Floor, "0.95410#10", Less, Equal);
    test(
        "4.0",
        10,
        10,
        5,
        Nearest,
        Floor,
        "0.69922#10",
        Greater,
        Equal,
    );
    test(
        "Infinity", 10, 10, 5, Nearest, Floor, "Infinity", Equal, Equal,
    );
    test("0.0", 10, 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        10,
        5,
        Nearest,
        Floor,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 10, 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        25,
        10,
        5,
        Nearest,
        Floor,
        "0.34424#10-0.359#5i",
        Greater,
        Less,
    );
    test(
        "8.0",
        25,
        10,
        5,
        Nearest,
        Floor,
        "0.68262#10",
        Greater,
        Equal,
    );
    test("4.0", 25, 10, 5, Nearest, Floor, "0.50000#10", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "0.16040#10-0.164#5i",
        Greater,
        Less,
    );
    test(
        "8.0",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "0.31787#10",
        Less,
        Equal,
    );
    test(
        "4.0",
        1000,
        10,
        5,
        Nearest,
        Floor,
        "0.23291#10",
        Less,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.024963#10-0.0254#5i",
        Less,
        Less,
    );
    test(
        "8.0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.049561#10",
        Greater,
        Equal,
    );
    test(
        "4.0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Floor,
        "0.036255#10",
        Less,
        Equal,
    );
    test("0.0", 3, 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 3, 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 3, 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 3, 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("8.0", 3, 2, 1, Exact, Exact, "2.0#2", Equal, Equal);
}

#[test]
fn test_log_base_1_plus_x_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_1_plus_x_prec_assign(base, prec_re, prec_im);
        for (z, o_re, o_im) in [
            x.log_base_1_plus_x_prec_ref(base, prec_re, prec_im),
            x.log_base_1_plus_x_prec(base, prec_re, prec_im),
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
        3,
        1,
        1,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        1,
        100,
        "1.0#1-1.0147099176115464211414805029593#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        100,
        1,
        "1.0083593478493674573383257266215#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        20,
        53,
        "1.0083599#20-1.0147099176115464#53i",
        Greater,
        Greater,
    );
    test("NaN", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        3,
        10,
        5,
        "Infinity+1.44#5i",
        Equal,
        Greater,
    );
    test("NaN-Infinity*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 3, 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 3, 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        3,
        10,
        5,
        "Infinity+0.719#5i",
        Equal,
        Greater,
    );
    test("Infinity+NaN*i", 3, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 3, 10, 5, "Infinity+2.88#5i", Equal, Greater);
    test("-Infinity-0.0i", 3, 10, 5, "Infinity-2.88#5i", Equal, Less);
    test(
        "-Infinity+1.0i",
        3,
        10,
        5,
        "Infinity+2.88#5i",
        Equal,
        Greater,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        10,
        5,
        "Infinity-2.12#5i",
        Equal,
        Greater,
    );
    test("0.0", 3, 10, 5, "0.0", Equal, Equal);
    test("-0.0", 3, 10, 5, "-0.0", Equal, Equal);
    test("-0.0i", 3, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", 3, 10, 5, "0.63086#10", Less, Equal);
    test("1.0-0.0i", 3, 10, 5, "0.63086#10-0.0i", Less, Equal);
    test("-1.0", 3, 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 3, 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("1.0i", 3, 10, 5, "0.31543#10+0.719#5i", Less, Greater);
    test("-1.0i", 3, 10, 5, "0.31543#10-0.719#5i", Less, Less);
    test("-1.0+1.0i", 3, 10, 5, "1.44#5i", Equal, Greater);
    test("-1.0-1.0i", 3, 10, 5, "-1.44#5i", Equal, Less);
    test("-2.0", 3, 10, 5, "2.88#5i", Equal, Greater);
    test("-2.0-0.0i", 3, 10, 5, "-2.88#5i", Equal, Less);
    test("-3.0-0.0i", 3, 10, 5, "0.63086#10-2.88#5i", Less, Less);
    test("-2.0+1.0i", 3, 10, 5, "0.31543#10+2.12#5i", Less, Less);
    test("2.0", 3, 10, 5, "1.0000#10", Equal, Equal);
    test("0.5-0.5i", 3, 10, 5, "0.41699#10-0.297#5i", Less, Less);
    test(
        "1.0e30-1.0i",
        3,
        10,
        5,
        "62.875#10-8.87e-31#5i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        10,
        5,
        "9.0904e-31#10-8.87e-31#5i",
        Greater,
        Greater,
    );
    test("-0.5", 3, 10, 5, "-0.63086#10", Greater, Equal);
    test("3.0+4.0i", 3, 10, 5, "1.5781#10+0.719#5i", Greater, Greater);
    test("0.6+0.8i", 3, 10, 5, "0.54395#10+0.422#5i", Greater, Less);
    test(
        "-0.4+0.8i",
        3,
        10,
        5,
        "0.0057449#10+0.844#5i",
        Greater,
        Less,
    );
    test("8.0", 3, 10, 5, "2.0000#10", Equal, Equal);
    test("-1.0-3.0i", 3, 10, 5, "1.0000#10-1.44#5i", Equal, Less);
    test("80.0", 3, 10, 5, "4.0000#10", Equal, Equal);
    test("-28.0", 3, 10, 5, "3.0000#10+2.88#5i", Equal, Greater);
    test(
        "0.33333333-2.7182818i",
        2,
        10,
        5,
        "1.5977#10-1.62#5i",
        Less,
        Less,
    );
    test("8.0", 2, 10, 5, "3.1719#10", Greater, Equal);
    test("4.0", 2, 10, 5, "2.3203#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        4,
        10,
        5,
        "0.79883#10-0.812#5i",
        Less,
        Less,
    );
    test("8.0", 4, 10, 5, "1.5859#10", Greater, Equal);
    test("4.0", 4, 10, 5, "1.1602#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        5,
        10,
        5,
        "0.68848#10-0.688#5i",
        Greater,
        Greater,
    );
    test("8.0", 5, 10, 5, "1.3652#10", Greater, Equal);
    test("4.0", 5, 10, 5, "1.0000#10", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        10,
        10,
        5,
        "0.48096#10-0.484#5i",
        Less,
        Less,
    );
    test("8.0", 10, 10, 5, "0.95410#10", Less, Equal);
    test("4.0", 10, 10, 5, "0.69922#10", Greater, Equal);
    test("Infinity", 10, 10, 5, "Infinity", Equal, Equal);
    test("0.0", 10, 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-1.0", 10, 10, 5, "-Infinity", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        25,
        10,
        5,
        "0.34424#10-0.344#5i",
        Greater,
        Greater,
    );
    test("8.0", 25, 10, 5, "0.68262#10", Greater, Equal);
    test("4.0", 25, 10, 5, "0.50000#10", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        1000,
        10,
        5,
        "0.16040#10-0.164#5i",
        Greater,
        Less,
    );
    test("8.0", 1000, 10, 5, "0.31787#10", Less, Equal);
    test("4.0", 1000, 10, 5, "0.23291#10", Less, Equal);
    test(
        "0.33333333-2.7182818i",
        18446744073709551615,
        10,
        5,
        "0.024963#10-0.0254#5i",
        Less,
        Less,
    );
    test(
        "8.0",
        18446744073709551615,
        10,
        5,
        "0.049561#10",
        Greater,
        Equal,
    );
    test(
        "4.0",
        18446744073709551615,
        10,
        5,
        "0.036255#10",
        Less,
        Equal,
    );
}

#[test]
fn test_log_base_1_plus_x_round() {
    let test = |s, base: u64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_1_plus_x_round_assign(base, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_1_plus_x_round_ref(base, rm_re, rm_im),
            x.log_base_1_plus_x_round(base, rm_re, rm_im),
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
        3,
        Floor,
        Ceiling,
        "1.008359343#27-1.014709905#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Ceiling,
        Floor,
        "1.008359358#27-1.014709920#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Down,
        Up,
        "1.008359343#27-1.014709920#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Up,
        Down,
        "1.008359358#27-1.014709905#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        3,
        Nearest,
        Nearest,
        "1.008359343#27-1.014709920#27i",
        Less,
        Less,
    );
    test("NaN", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 3, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 3, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        3,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        3,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity+0.50#1i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        3,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        3,
        Nearest,
        Floor,
        "Infinity+2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        3,
        Nearest,
        Floor,
        "Infinity-4.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        3,
        Nearest,
        Floor,
        "Infinity+2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        3,
        Nearest,
        Floor,
        "Infinity-4.0#1i",
        Equal,
        Less,
    );
    test("0.0", 3, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 3, Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.0i", 3, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", 3, Nearest, Floor, "-0.0-0.0i", Equal, Equal);
    test("1.0", 3, Nearest, Floor, "0.50#1", Less, Equal);
    test("1.0-0.0i", 3, Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("-1.0", 3, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        3,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("1.0i", 3, Nearest, Floor, "0.25#1+0.50#1i", Less, Less);
    test("-1.0i", 3, Nearest, Floor, "0.25#1-1.0#1i", Less, Less);
    test("-1.0+1.0i", 3, Nearest, Floor, "1.0#1i", Equal, Less);
    test("-1.0-1.0i", 3, Nearest, Floor, "-2.0#1i", Equal, Less);
    test("-2.0", 3, Nearest, Floor, "2.0#1i", Equal, Less);
    test("-2.0-0.0i", 3, Nearest, Floor, "-4.0#1i", Equal, Less);
    test(
        "-3.0-0.0i",
        3,
        Nearest,
        Floor,
        "0.75#2-3.0#2i",
        Greater,
        Less,
    );
    test("-2.0+1.0i", 3, Nearest, Floor, "0.25#1+2.0#1i", Less, Less);
    test("2.0", 3, Nearest, Floor, "1.0#1", Equal, Equal);
    test(
        "0.5-0.5i",
        3,
        Nearest,
        Floor,
        "0.50#1-0.50#1i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        3,
        Nearest,
        Floor,
        "63.00#7-9.121e-31#7i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        3,
        Nearest,
        Floor,
        "9.121e-31#7-9.121e-31#7i",
        Greater,
        Less,
    );
    test("-0.5", 3, Nearest, Floor, "-0.50#1", Greater, Equal);
    test("3.0+4.0i", 3, Nearest, Floor, "1.5#2+0.50#2i", Less, Less);
    test(
        "0.6+0.8i",
        3,
        Nearest,
        Floor,
        "0.562#4+0.406#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        3,
        Nearest,
        Floor,
        "0.00586#4+0.812#4i",
        Greater,
        Less,
    );
    test("8.0", 3, Nearest, Floor, "2.0#1", Equal, Equal);
    test("-1.0-3.0i", 3, Nearest, Floor, "1.0#2-1.5#2i", Equal, Less);
    test("80.0", 3, Nearest, Floor, "4.0#3", Equal, Equal);
    test("-28.0", 3, Nearest, Floor, "3.0#3+2.5#3i", Equal, Less);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_ref(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_assign(3, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_ref(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_assign(3, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_ref(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_assign(3, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_ref(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_assign(3, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_ref(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_assign(3, 0, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_ref(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_assign(3, 10, 0);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round(3, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_ref(3, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_assign(3, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round(3, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_ref(3, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_assign(3, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_fail_5() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_ref_fail_5() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_ref(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_assign_fail_5() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_assign(0, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_ref(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_assign(0, 10, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round(0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_ref(0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_assign(0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_fail_6() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round(1, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_ref_fail_6() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_ref(1, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_round_assign_fail_6() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_round_assign(1, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec(1, 10, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_ref(1, 10, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_prec_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_prec_assign(1, 10, 10);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round(1, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_ref(1, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_1_plus_x_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_1_plus_x_round_assign(1, Floor, Floor);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_1_plus_x_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round_ref(base, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_1_plus_x_prec_round(base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_1_plus_x_prec_round_assign(base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_1_plus_x_prec_round(base, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_power_of_2_1_plus_x`, if the base is a power of 2
    if base.is_power_of_2() {
        let (z_alt, o_re_alt, o_im_alt) = x.log_base_power_of_2_1_plus_x_prec_round_ref(
            i64::from(base.trailing_zeros()),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_1_plus_x_prec_round_ref(base, prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        if x.imaginary != 0u32 || q.real() >= -1i32 {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexFloat::log_base_1_plus_x_gaussian_rational_prec_round(
                    q, base, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with `ComplexBigExponentFloat`
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .log_base_1_plus_x_prec_round(base, prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
            );
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn log_base_1_plus_x_prec_round_properties() {
    complex_float_base_part_precs_and_rms_gen_var_2()
        .test_properties(log_base_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_1_plus_x_prec_helper((x, base, prec_re, prec_im): (ComplexFloat, u64, u64, u64)) {
    let (z, o_re, o_im) = x.log_base_1_plus_x_prec_ref(base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_1_plus_x_prec(base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_1_plus_x_prec_assign(base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_1_plus_x_prec_round_ref(base, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_1_plus_x_prec(base, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_1_plus_x_prec_properties() {
    complex_float_base_part_precs_gen().test_properties(log_base_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_1_plus_x_round_helper(
    (x, base, rm_re, rm_im): (ComplexFloat, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_1_plus_x_round_ref(base, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_1_plus_x_round(base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_1_plus_x_round_assign(base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_1_plus_x_prec_round_ref(base, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .log_base_1_plus_x_round(base, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_1_plus_x_round_properties() {
    complex_float_base_rms_gen_var_2().test_properties(log_base_1_plus_x_round_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_1_plus_x_prec_round(3, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "8.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0+1.9e8E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.2+1.9e0E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-100000000i",
        Down,
        Up,
        "2.0+1.9e8E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        Up,
        Down,
        "2.2+1.9e0E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0+1.9e8E-100000001i",
        Less,
        Greater,
    );
    test(
        "-a.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0-2.dci",
        Less,
        Greater,
    );
    test(
        "-a.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "2.2-2.ddi",
        Greater,
        Less,
    );
    test("-a.0-1.0E-100000000i", Down, Up, "2.0-2.ddi", Less, Less);
    test(
        "-a.0-1.0E-100000000i",
        Up,
        Down,
        "2.2-2.dci",
        Greater,
        Greater,
    );
    test(
        "-a.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "2.0-2.dci",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "e.8E-100000001+e.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "f.0E-100000001+e.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "e.8E-100000001+e.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "f.0E-100000001+e.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "e.8E-100000001+e.90E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "7.4E-200000001+e.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "7.8E-200000001+e.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "7.4E-200000001+e.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "7.8E-200000001+e.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "7.4E-200000001+e.90E-100000001i",
        Less,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "e.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456+e.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Down,
        Up,
        "e.94E-100000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0E-268435456+e.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "e.90E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.a0+7.4aE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.a8+7.48E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.a0+7.4aE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "0.a8+7.48E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.a0+7.48E-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "-f.8E+6+1.6e8i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "-f.0E+6+1.6e0i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "-f.0E+6+1.6e8i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "-f.8E+6+1.6e0i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "-f.0E+6+1.6e0i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.4E-200000001+2.ddi",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "7.8E-200000001+2.dci",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Down,
        Up,
        "7.4E-200000001+2.ddi",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Up,
        Down,
        "7.8E-200000001+2.dci",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "7.4E-200000001+2.dci",
        Less,
        Less,
    );
    test("-1.0+9.0i", Floor, Ceiling, "2.0+1.6e8i", Equal, Greater);
    test("-1.0+9.0i", Ceiling, Floor, "2.0+1.6e0i", Equal, Less);
    test("-1.0+9.0i", Down, Up, "2.0+1.6e8i", Equal, Greater);
    test("-1.0+9.0i", Up, Down, "2.0+1.6e0i", Equal, Less);
    test("-1.0+9.0i", Nearest, Nearest, "2.0+1.6e0i", Equal, Less);
    test("2.0+1.0i", Floor, Ceiling, "1.0+0.4b0i", Less, Greater);
    test("2.0+1.0i", Ceiling, Floor, "1.1+0.4aei", Greater, Less);
    test("2.0+1.0i", Down, Up, "1.0+0.4b0i", Less, Greater);
    test("2.0+1.0i", Up, Down, "1.1+0.4aei", Greater, Less);
    test("2.0+1.0i", Nearest, Nearest, "1.1+0.4b0i", Greater, Greater);
    test("1.0+1.0i", Floor, Ceiling, "0.b8+0.6c2i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.c0+0.6c0i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.b8+0.6c2i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.c0+0.6c0i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.b8+0.6c0i", Less, Less);
    test(
        "1.0E-100000000+2.0i",
        Floor,
        Ceiling,
        "0.b8+1.020i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Ceiling,
        Floor,
        "0.c0+1.018i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Down,
        Up,
        "0.b8+1.020i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Up,
        Down,
        "0.c0+1.018i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0i",
        Nearest,
        Nearest,
        "0.b8+1.020i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456i", Up, Down, "1.0E-268435456", Greater, Less);
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        Ceiling,
        "2.8E+7-0.b70i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        Floor,
        "2.aE+7-0.b74i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        Up,
        "2.8E+7-0.b74i",
        Less,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Up,
        Down,
        "2.aE+7-0.b70i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        Nearest,
        "2.8E+7-0.b70i",
        Less,
        Greater,
    );
}

#[test]
fn test_log_base_1_plus_x() {
    let test = |s, base: u64, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_1_plus_x_assign(base);
        for z in [(&x).log_base_1_plus_x(base), x.log_base_1_plus_x(base), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", 3, "1.008359343#27-1.014709920#27i");
    test("NaN", 3, "NaN+NaN*i");
    test("NaN-0.0i", 3, "NaN+NaN*i");
    test("NaN+NaN*i", 3, "NaN+NaN*i");
    test("1.0+NaN*i", 3, "NaN+NaN*i");
    test("NaN+1.0i", 3, "NaN+NaN*i");
    test("1.0+Infinity*i", 3, "Infinity+1.0#1i");
    test("NaN-Infinity*i", 3, "Infinity+NaN*i");
    test("Infinity", 3, "Infinity");
    test("Infinity-0.0i", 3, "Infinity-0.0i");
    test("Infinity-2.0i", 3, "Infinity-0.0i");
    test("Infinity+Infinity*i", 3, "Infinity+0.50#1i");
    test("Infinity+NaN*i", 3, "Infinity+NaN*i");
    test("-Infinity", 3, "Infinity+2.0#1i");
    test("-Infinity-0.0i", 3, "Infinity-2.0#1i");
    test("-Infinity+1.0i", 3, "Infinity+2.0#1i");
    test("-Infinity-Infinity*i", 3, "Infinity-2.0#1i");
    test("0.0", 3, "0.0");
    test("-0.0", 3, "-0.0");
    test("-0.0i", 3, "-0.0i");
    test("-0.0-0.0i", 3, "-0.0-0.0i");
    test("1.0", 3, "0.50#1");
    test("1.0-0.0i", 3, "0.50#1-0.0i");
    test("-1.0", 3, "-Infinity");
    test("-1.0-0.0i", 3, "-Infinity-0.0i");
    test("1.0i", 3, "0.25#1+0.50#1i");
    test("-1.0i", 3, "0.25#1-0.50#1i");
    test("-1.0+1.0i", 3, "1.0#1i");
    test("-1.0-1.0i", 3, "-1.0#1i");
    test("-2.0", 3, "2.0#1i");
    test("-2.0-0.0i", 3, "-2.0#1i");
    test("-3.0-0.0i", 3, "0.75#2-3.0#2i");
    test("-2.0+1.0i", 3, "0.25#1+2.0#1i");
    test("2.0", 3, "1.0#1");
    test("0.5-0.5i", 3, "0.50#1-0.25#1i");
    test("1.0e30-1.0i", 3, "63.00#7-9.121e-31#7i");
    test("1.0e-30-1.0e-30i", 3, "9.121e-31#7-9.121e-31#7i");
    test("-0.5", 3, "-0.50#1");
    test("3.0+4.0i", 3, "1.5#2+0.75#2i");
    test("0.6+0.8i", 3, "0.562#4+0.438#4i");
    test("-0.4+0.8i", 3, "0.00586#4+0.875#4i");
}

#[test]
fn log_base_1_plus_x_properties() {
    complex_float_base_pair_gen().test_properties(|(x, base)| {
        let z = (&x).log_base_1_plus_x(base);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().log_base_1_plus_x(base)),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.log_base_1_plus_x_assign(base);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.log_base_1_plus_x_round_ref(base, Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

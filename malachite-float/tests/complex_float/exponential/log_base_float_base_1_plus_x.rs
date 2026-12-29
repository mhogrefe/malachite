// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, ToStringBase};
use malachite_base::num::exponential::traits::{LogBaseOf1PlusX, LogBaseOf1PlusXAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_float_base_pair_gen, complex_float_float_base_part_precs_gen,
    complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen,
    complex_float_log_base_float_base_1_plus_x_rms_gen,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat,
    ComplexFloat, Float,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_log_base_float_base_1_plus_x_prec_round() {
    let test = |s,
                base,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Float::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt
            .log_base_float_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_float_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im),
            x.log_base_float_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im),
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
        "2.5",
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
        "2.5",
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
        "2.5",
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
        "2.5",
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
        "2.5",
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
        "2.5",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-1.2166147120590485662529120106841#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Down,
        Up,
        "1.0#1-1.2166147120590485662529120106841#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Up,
        Down,
        "2.0#1-1.2166147120590485662529120106825#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Floor,
        Ceiling,
        "1.2090005196001728258760970784293#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Ceiling,
        Floor,
        "1.2090005196001728258760970784309#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Down,
        Up,
        "1.2090005196001728258760970784293#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Up,
        Down,
        "1.2090005196001728258760970784309#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        Nearest,
        Nearest,
        "1.2090005196001728258760970784293#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.2090#10-1.2166138#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Ceiling,
        Floor,
        "1.2109#10-1.2166157#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Down,
        Up,
        "1.2090#10-1.2166157#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Up,
        Down,
        "1.2109#10-1.2166138#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.2090#10-1.2166138#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Floor,
        Ceiling,
        "1.2090005196001728258760970784293#100-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Ceiling,
        Floor,
        "1.2090005196001728258760970784309#100-1.2166147120590485662529120106841#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Down,
        Up,
        "1.2090005196001728258760970784293#100-1.2166147120590485662529120106841#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Up,
        Down,
        "1.2090005196001728258760970784309#100-1.2166147120590485662529120106825#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        Nearest,
        Nearest,
        "1.2090005196001728258760970784293#100-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        10,
        20,
        Floor,
        Ceiling,
        "1.0078#10-1.0147095#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        10,
        20,
        Nearest,
        Nearest,
        "1.0078#10-1.0147095#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        10,
        20,
        Floor,
        Ceiling,
        "1.5977#10-1.6082764#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        10,
        20,
        Nearest,
        Nearest,
        "1.5977#10-1.6082764#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.5996#10+1.6082783#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.5977#10+1.6082764#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        10,
        20,
        Floor,
        Ceiling,
        "-3.8516#10+3.8750191#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        10,
        20,
        Nearest,
        Nearest,
        "-3.8516#10+3.8750153#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.48096#10-0.48413944#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.48096#10-0.48413944#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        10,
        20,
        Floor,
        Ceiling,
        "0.016022#10-0.016137928#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        10,
        20,
        Nearest,
        Nearest,
        "0.016022#10-0.016137928#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        10,
        20,
        Floor,
        Ceiling,
        "-0.016052#10+0.016137630#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        10,
        20,
        Nearest,
        Nearest,
        "-0.016022#10+0.016137630#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        10,
        20,
        Floor,
        Ceiling,
        "1.1612e6#10-1168924.0#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        10,
        20,
        Nearest,
        Nearest,
        "1.1612e6#10-1168924.0#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "5.25",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "5.25",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "5.25",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-2.6445#10-0.0i",
        Less,
        Equal,
    );
    test(
        "5.25",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-2.6445#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.5",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.75684#10",
        Less,
        Equal,
    );
    test(
        "-0.5",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.75684#10",
        Less,
        Equal,
    );
    test(
        "7.0",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "7.0",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "7.0",
        "4.0",
        10,
        20,
        Floor,
        Ceiling,
        "1.5000#10",
        Equal,
        Equal,
    );
    test(
        "7.0",
        "4.0",
        10,
        20,
        Nearest,
        Nearest,
        "1.5000#10",
        Equal,
        Equal,
    );
    test(
        "2.0+4.0i",
        "0.2",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0098#10-0.58176517#20i",
        Less,
        Greater,
    );
    test(
        "2.0+4.0i",
        "0.2",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0098#10-0.58176517#20i",
        Less,
        Greater,
    );
    test("0.0", "2.5", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "2.5", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0", "2.5", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal);
    test(
        "-0.0", "2.5", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test("-0.0", "0.5", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal);
    test(
        "-0.0", "0.5", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0-0.0i", "2.5", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal,
    );
    test(
        "0.0-0.0i", "2.5", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "0.0-0.0i", "0.5", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal,
    );
    test(
        "0.0-0.0i", "0.5", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "1.0",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.75586#10",
        Less,
        Equal,
    );
    test(
        "1.0",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684#10",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.75586#10-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.37793#10+0.85715008#20i",
        Less,
        Greater,
    );
    test(
        "1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842#10+0.85714912#20i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50000#10-1.1330891#20i",
        Equal,
        Greater,
    );
    test(
        "1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50000#10-1.1330910#20i",
        Equal,
        Less,
    );
    test(
        "-1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.37793#10-0.85714912#20i",
        Less,
        Greater,
    );
    test(
        "-1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842#10-0.85714912#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.50000#10+1.1330910#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.50000#10+1.1330910#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.7143002#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.7142982#20i",
        Equal,
        Less,
    );
    test(
        "-1.0+1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-2.2661781#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-2.2661819#20i",
        Equal,
        Less,
    );
    test(
        "-2.0",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "3.4286003#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-2.0",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-4.5323563#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-4.5323639#20i",
        Equal,
        Less,
    );
    test(
        "-2.0-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "-3.4285965#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "-3.4285965#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0+4.5323639#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0+4.5323639#20i",
        Equal,
        Greater,
    );
    test(
        "NaN",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "2.5", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "2.5", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+3.4286003#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-4.5323563#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-4.5323639#20i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+2.5714493#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+2.5714493#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-3.3992691#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-3.3992691#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+2.2661819#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+2.2661819#20i",
        Equal,
        Greater,
    );
    test(
        "0.6+0.8i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.65137#10+0.50600529#20i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.65137#10+0.50600529#20i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.86230#10-0.66890144#20i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.86133#10-0.66890240#20i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "0.50000#10-0.35114431#20i",
        Equal,
        Greater,
    );
    test(
        "0.5-0.5i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "0.50000#10-0.35114479#20i",
        Equal,
        Less,
    );
    test(
        "0.5-0.5i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-0.66113#10+0.46418810#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-0.66113#10+0.46418810#20i",
        Less,
        Greater,
    );
    test(
        "2.5",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.3672#10",
        Less,
        Equal,
    );
    test(
        "2.5",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.3672#10",
        Less,
        Equal,
    );
    test(
        "2.5",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.8086#10-0.0i",
        Less,
        Equal,
    );
    test(
        "2.5",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.8066#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "1.0893e-30#10-1.0896114e-30#20i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "1.0893e-30#10-1.0896129e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-1.4406e-30#10+1.4403910e-30#20i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-1.4406e-30#10+1.4403895e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "2.5",
        10,
        20,
        Floor,
        Ceiling,
        "75.375#10-1.0910769e-30#20i",
        Less,
        Greater,
    );
    test(
        "1.0e30-1.0i",
        "2.5",
        10,
        20,
        Nearest,
        Nearest,
        "75.375#10-1.0910784e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "0.5",
        10,
        20,
        Floor,
        Ceiling,
        "-99.750#10+1.4423274e-30#20i",
        Less,
        Greater,
    );
    test(
        "1.0e30-1.0i",
        "0.5",
        10,
        20,
        Nearest,
        Nearest,
        "-99.625#10+1.4423259e-30#20i",
        Greater,
        Less,
    );
    test(
        "0.0",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "1.0",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "1.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.5",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.5",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.5", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.5", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "2.0",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.0",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.0", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "2.0", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.5-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.5-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.5", "0.0", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal);
    test(
        "-0.5", "0.0", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-0.5", "Infinity", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal,
    );
    test(
        "-0.5", "Infinity", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test("-1.5", "0.0", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal);
    test(
        "-1.5", "0.0", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-1.5", "Infinity", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal,
    );
    test(
        "-1.5", "Infinity", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-1.5-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.5-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.5i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.5i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.5i", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "0.5i", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-2.0-3.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-3.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-3.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0-3.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i", "Infinity", 10, 20, Floor, Ceiling, "0.0", Equal, Equal,
    );
    test(
        "1.0i", "Infinity", 10, 20, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "NaN",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 10, 20, Floor, Ceiling, "NaN-0.0i", Equal, Equal,
    );
    test(
        "Infinity", "0.0", 10, 20, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test(
        "Infinity", "Infinity", 10, 20, Floor, Ceiling, "NaN", Equal, Equal,
    );
    test(
        "Infinity", "Infinity", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "-Infinity-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-Infinity*i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0", "0.0", 10, 20, Floor, Ceiling, "NaN-0.0i", Equal, Equal,
    );
    test(
        "-1.0", "0.0", 10, 20, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test(
        "-1.0", "Infinity", 10, 20, Floor, Ceiling, "NaN", Equal, Equal,
    );
    test(
        "-1.0", "Infinity", 10, 20, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test("-0.0", "0.0", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal);
    test(
        "-0.0", "0.0", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-0.0", "Infinity", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "Infinity", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "0.0",
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "Infinity",
        10,
        20,
        Floor,
        Ceiling,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        "Infinity",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "5.25",
        "2.5",
        10,
        20,
        Exact,
        Exact,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "7.0",
        "0.5",
        10,
        20,
        Exact,
        Exact,
        "-3.0000#10-0.0i",
        Equal,
        Equal,
    );
}

#[test]
fn test_log_base_float_base_1_plus_x_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let base = Float::from_str(base).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.log_base_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im),
                x.log_base_float_base_1_plus_x_prec(&base, prec_re, prec_im),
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
        "2.5",
        1,
        1,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        1,
        100,
        "1.0#1-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        1,
        "1.2090005196001728258760970784293#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        100,
        100,
        "1.2090005196001728258760970784293#100-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        10,
        20,
        "1.0078#10-1.0147095#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        10,
        20,
        "1.5977#10-1.6082764#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        10,
        20,
        "-1.5977#10+1.6082764#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        10,
        20,
        "-3.8516#10+3.8750153#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        10,
        20,
        "0.48096#10-0.48413944#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        10,
        20,
        "0.016022#10-0.016137928#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        10,
        20,
        "-0.016022#10+0.016137630#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        10,
        20,
        "1.1612e6#10-1168924.0#20i",
        Less,
        Greater,
    );
    test("0.33333333-2.7182818i", "0.0", 10, 20, "-0.0", Equal, Equal);
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        10,
        20,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        10,
        20,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("5.25", "2.5", 10, 20, "2.0000#10", Equal, Equal);
    test("5.25", "0.5", 10, 20, "-2.6445#10-0.0i", Less, Equal);
    test("-0.5", "2.5", 10, 20, "-0.75684#10", Less, Equal);
    test("7.0", "0.5", 10, 20, "-3.0000#10-0.0i", Equal, Equal);
    test("7.0", "4.0", 10, 20, "1.5000#10", Equal, Equal);
    test(
        "2.0+4.0i",
        "0.2",
        10,
        20,
        "-1.0098#10-0.58176517#20i",
        Less,
        Greater,
    );
    test("0.0", "2.5", 10, 20, "0.0", Equal, Equal);
    test("0.0", "0.5", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "2.5", 10, 20, "-0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 20, "-0.0i", Equal, Equal);
    test("-0.0-0.0i", "2.5", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", "0.5", 10, 20, "0.0", Equal, Equal);
    test("0.0-0.0i", "2.5", 10, 20, "-0.0i", Equal, Equal);
    test("0.0-0.0i", "0.5", 10, 20, "-0.0", Equal, Equal);
    test("1.0", "2.5", 10, 20, "0.75684#10", Greater, Equal);
    test("1.0", "0.5", 10, 20, "-1.0000#10-0.0i", Equal, Equal);
    test("-1.0", "2.5", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0", "0.5", 10, 20, "Infinity-0.0i", Equal, Equal);
    test("-1.0-0.0i", "2.5", 10, 20, "-Infinity-0.0i", Equal, Equal);
    test("-1.0-0.0i", "0.5", 10, 20, "Infinity", Equal, Equal);
    test("1.0-0.0i", "2.5", 10, 20, "0.75684#10-0.0i", Greater, Equal);
    test("1.0-0.0i", "0.5", 10, 20, "-1.0000#10", Equal, Equal);
    test(
        "1.0i",
        "2.5",
        10,
        20,
        "0.37842#10+0.85714912#20i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        "0.5",
        10,
        20,
        "-0.50000#10-1.1330910#20i",
        Equal,
        Less,
    );
    test(
        "-1.0i",
        "2.5",
        10,
        20,
        "0.37842#10-0.85714912#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "0.5",
        10,
        20,
        "-0.50000#10+1.1330910#20i",
        Equal,
        Greater,
    );
    test("-1.0+1.0i", "2.5", 10, 20, "1.7142982#20i", Equal, Less);
    test(
        "-1.0+1.0i",
        "0.5",
        10,
        20,
        "-0.0-2.2661819#20i",
        Equal,
        Less,
    );
    test("-2.0", "2.5", 10, 20, "3.4285965#20i", Equal, Less);
    test("-2.0", "0.5", 10, 20, "-0.0-4.5323639#20i", Equal, Less);
    test("-2.0-0.0i", "2.5", 10, 20, "-3.4285965#20i", Equal, Greater);
    test(
        "-2.0-0.0i",
        "0.5",
        10,
        20,
        "-0.0+4.5323639#20i",
        Equal,
        Greater,
    );
    test("NaN", "2.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "2.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "0.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        "2.5",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "0.5",
        10,
        20,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1.0+NaN*i", "2.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", "0.5", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "2.5", 10, 20, "Infinity", Equal, Equal);
    test("Infinity", "0.5", 10, 20, "-Infinity-0.0i", Equal, Equal);
    test(
        "-Infinity",
        "2.5",
        10,
        20,
        "Infinity+3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        20,
        "-Infinity-4.5323639#20i",
        Equal,
        Less,
    );
    test(
        "Infinity-0.0i",
        "2.5",
        10,
        20,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("Infinity-0.0i", "0.5", 10, 20, "-Infinity", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "2.5",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "0.5",
        10,
        20,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "2.5",
        10,
        20,
        "Infinity+2.5714493#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "0.5",
        10,
        20,
        "-Infinity-3.3992691#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "2.5",
        10,
        20,
        "Infinity-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "0.5",
        10,
        20,
        "-Infinity+2.2661819#20i",
        Equal,
        Greater,
    );
    test(
        "0.6+0.8i",
        "2.5",
        10,
        20,
        "0.65137#10+0.50600529#20i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "0.5",
        10,
        20,
        "-0.86133#10-0.66890240#20i",
        Greater,
        Less,
    );
    test(
        "0.5-0.5i",
        "2.5",
        10,
        20,
        "0.50000#10-0.35114479#20i",
        Equal,
        Less,
    );
    test(
        "0.5-0.5i",
        "0.5",
        10,
        20,
        "-0.66113#10+0.46418810#20i",
        Less,
        Greater,
    );
    test("2.5", "2.5", 10, 20, "1.3672#10", Less, Equal);
    test("2.5", "0.5", 10, 20, "-1.8066#10-0.0i", Greater, Equal);
    test(
        "1.0e-30-1.0e-30i",
        "2.5",
        10,
        20,
        "1.0893e-30#10-1.0896129e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        "0.5",
        10,
        20,
        "-1.4406e-30#10+1.4403895e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "2.5",
        10,
        20,
        "75.375#10-1.0910784e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "0.5",
        10,
        20,
        "-99.625#10+1.4423259e-30#20i",
        Greater,
        Less,
    );
    test("0.0", "0.0", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("0.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("1.0", "0.0", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("1.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("0.5", "0.0", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("0.5", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("2.0", "0.0", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("2.0", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-0.5-0.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-0.5-0.0i", "Infinity", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("-0.5", "0.0", 10, 20, "-0.0i", Equal, Equal);
    test("-0.5", "Infinity", 10, 20, "-0.0", Equal, Equal);
    test("-1.5", "0.0", 10, 20, "-0.0i", Equal, Equal);
    test("-1.5", "Infinity", 10, 20, "-0.0", Equal, Equal);
    test("-1.5-0.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-1.5-0.0i", "Infinity", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("0.5i", "0.0", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("0.5i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("-2.0-3.0i", "0.0", 10, 20, "-0.0", Equal, Equal);
    test("-2.0-3.0i", "Infinity", 10, 20, "-0.0i", Equal, Equal);
    test("1.0i", "0.0", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("1.0i", "Infinity", 10, 20, "0.0", Equal, Equal);
    test("NaN", "0.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN", "Infinity", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "0.0", 10, 20, "NaN-0.0i", Equal, Equal);
    test("Infinity", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("-Infinity-0.0i", "0.0", 10, 20, "NaN", Equal, Equal);
    test(
        "-Infinity-0.0i",
        "Infinity",
        10,
        20,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test("1.0-Infinity*i", "0.0", 10, 20, "NaN", Equal, Equal);
    test(
        "1.0-Infinity*i",
        "Infinity",
        10,
        20,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", "0.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+NaN*i",
        "Infinity",
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1.0", "0.0", 10, 20, "NaN-0.0i", Equal, Equal);
    test("-1.0", "Infinity", 10, 20, "NaN", Equal, Equal);
    test("-0.0", "0.0", 10, 20, "-0.0i", Equal, Equal);
    test("-0.0", "Infinity", 10, 20, "-0.0", Equal, Equal);
    test("-0.0-0.0i", "0.0", 10, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", "Infinity", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("0.0", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("0.0", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "1.0", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "-2.0", 10, 20, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_log_base_float_base_1_plus_x_round() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Float::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_float_base_1_plus_x_round_assign(&base, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_float_base_1_plus_x_round_ref(&base, rm_re, rm_im),
            x.log_base_float_base_1_plus_x_round(&base, rm_re, rm_im),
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
        "2.5",
        Floor,
        Ceiling,
        "1.209000513#27-1.216614708#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        Ceiling,
        Floor,
        "1.209000528#27-1.216614723#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        Down,
        Up,
        "1.209000513#27-1.216614723#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        Up,
        Down,
        "1.209000528#27-1.216614708#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.5",
        Nearest,
        Nearest,
        "1.209000513#27-1.216614708#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        Floor,
        Ceiling,
        "1.008359343#27-1.014709905#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        Nearest,
        Nearest,
        "1.008359343#27-1.014709920#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        Floor,
        Ceiling,
        "1.598211750#27-1.608277157#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        Nearest,
        Nearest,
        "1.598211750#27-1.608277172#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        Floor,
        Ceiling,
        "-1.598211765#27+1.608277172#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        Nearest,
        Nearest,
        "-1.598211750#27+1.608277172#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        Floor,
        Ceiling,
        "-3.850764722#27+3.875016540#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        Nearest,
        Nearest,
        "-3.850764692#27+3.875016540#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        Floor,
        Ceiling,
        "0.4811096750#27-0.4841396660#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        Nearest,
        Nearest,
        "0.4811096787#27-0.4841396697#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        Floor,
        Ceiling,
        "0.01603692980#27-0.01613792917#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        Nearest,
        Nearest,
        "0.01603693003#27-0.01613792917#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        Floor,
        Ceiling,
        "-0.01603661804#27+0.01613761554#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        Nearest,
        Nearest,
        "-0.01603661804#27+0.01613761531#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        Floor,
        Ceiling,
        "1161608.812#27-1168924.531#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        Nearest,
        Nearest,
        "1161608.828#27-1168924.547#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        Floor,
        Ceiling,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "0.0",
        Nearest,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        Floor,
        Ceiling,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-0.0",
        Nearest,
        Nearest,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        Floor,
        Ceiling,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "Infinity",
        Nearest,
        Nearest,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "1.0",
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-2.0",
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "-Infinity",
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "0.33333333-2.7182818i",
        "NaN",
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("5.25", "2.5", Floor, Ceiling, "2.00#5", Equal, Equal);
    test("5.25", "2.5", Nearest, Nearest, "2.00#5", Equal, Equal);
    test("5.25", "0.5", Floor, Ceiling, "-2.75#5-0.0i", Less, Equal);
    test(
        "5.25",
        "0.5",
        Nearest,
        Nearest,
        "-2.62#5-0.0i",
        Greater,
        Equal,
    );
    test("-0.5", "2.5", Floor, Ceiling, "-1.0#1", Less, Equal);
    test("-0.5", "2.5", Nearest, Nearest, "-1.0#1", Less, Equal);
    test("7.0", "0.5", Floor, Ceiling, "-3.0#3-0.0i", Equal, Equal);
    test("7.0", "0.5", Nearest, Nearest, "-3.0#3-0.0i", Equal, Equal);
    test("7.0", "4.0", Floor, Ceiling, "1.5#3", Equal, Equal);
    test("7.0", "4.0", Nearest, Nearest, "1.5#3", Equal, Equal);
    test(
        "2.0+4.0i",
        "0.2",
        Floor,
        Ceiling,
        "-2.0#1-0.50#1i",
        Less,
        Greater,
    );
    test(
        "2.0+4.0i",
        "0.2",
        Nearest,
        Nearest,
        "-1.0#1-0.50#1i",
        Greater,
        Greater,
    );
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_ref_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_ref(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_assign_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_assign(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_ref_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_ref(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_assign_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_assign(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_fail_3() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_ref_fail_3() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_ref(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_assign_fail_3() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_assign(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_fail_4() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_ref_fail_4() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_ref(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_round_assign_fail_4() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_round_assign(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_ref_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_ref(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_assign_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_assign(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_ref_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_ref(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_prec_assign_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_prec_assign(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_round_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_round(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_round_ref_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_round_ref(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_round_assign_fail_1() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_round_assign(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_round_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_round(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_round_ref_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_round_ref(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_float_base_1_plus_x_round_assign_fail_2() {
    let base = Float::from_str("2.5").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_float_base_1_plus_x_round_assign(&base, Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_float_base_1_plus_x_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.log_base_float_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_float_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_float_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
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
            .log_base_float_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`, if the base is a `u64` greater than 1
    if let Ok(b) = u64::try_from(&base)
        && b > 1
    {
        let (z_alt, o_re_alt, o_im_alt) =
            x.log_base_1_plus_x_prec_round_ref(b, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `log_base_rational_base_1_plus_x`, if the base is finite and greater than 1
    if base.is_finite() && base > 1u32 {
        let (z_alt, o_re_alt, o_im_alt) = x.log_base_rational_base_1_plus_x_prec_round_ref(
            &Rational::exact_from(&base),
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
    // - agrees with `log_base_power_of_2_1_plus_x` for a base of 1/4, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = x.log_base_float_base_1_plus_x_prec_round_ref(
        &Float::from_str("0.25").unwrap(),
        prec_re,
        prec_im,
        Floor,
        Ceiling,
    );
    let (z_alt_2, o_re_alt_2, o_im_alt_2) =
        x.log_base_power_of_2_1_plus_x_prec_round_ref(-2, prec_re, prec_im, Floor, Ceiling);
    if !z_alt.real.is_nan() && !z_alt.imaginary.is_nan() {
        assert_eq!(z_alt, z_alt_2);
    }
    assert_eq!(o_re_alt, o_re_alt_2);
    assert_eq!(o_im_alt, o_im_alt_2);
    // - a base that is not positive, or is 1, or is NaN, gives NaNs
    if base.is_nan() || base < 0u32 || base == 1u32 {
        assert!(z.real.is_nan());
        assert!(z.imaginary.is_nan());
    }
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_float_base_1_plus_x_prec_round_ref(&base, prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
    }
    // - agrees with the function of a `GaussianRational`, except for the signs of zeros
    if x.real.is_finite() && x.imaginary.is_finite() && (x.imaginary != 0u32 || x.real >= -1i32) {
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_float_base_1_plus_x_gaussian_rational_prec_round(
                q, &base, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt.real.is_nan(), z.real.is_nan());
        assert_eq!(z_alt.imaginary.is_nan(), z.imaginary.is_nan());
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, z);
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`
    if x.imaginary != 0u32
        && z.real != 0u32
        && z.imaginary != 0u32
        && z.real.is_finite()
        && z.imaginary.is_finite()
    {
        let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
            .log_base_big_exponent_float_base_1_plus_x_prec_round(
                &BigExponentFloat::from(&base),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_float_base_1_plus_x_prec_round_properties() {
    complex_float_log_base_float_base_1_plus_x_part_precs_and_rms_gen()
        .test_properties(log_base_float_base_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_float_base_1_plus_x_prec_helper(
    (x, base, prec_re, prec_im): (ComplexFloat, Float, u64, u64),
) {
    let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_float_base_1_plus_x_prec(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_float_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_float_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_float_base_1_plus_x_prec_properties() {
    complex_float_float_base_part_precs_gen()
        .test_properties(log_base_float_base_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_float_base_1_plus_x_round_helper(
    (x, base, rm_re, rm_im): (ComplexFloat, Float, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_round_ref(&base, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_float_base_1_plus_x_round(&base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_float_base_1_plus_x_round_assign(&base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_float_base_1_plus_x_prec_round_ref(&base, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_float_base_1_plus_x_round_properties() {
    complex_float_log_base_float_base_1_plus_x_rms_gen()
        .test_properties(log_base_float_base_1_plus_x_round_helper);
}

#[test]
fn test_log_base_float_base_1_plus_x() {
    let test = |s, base, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Float::from_str(base).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_1_plus_x_assign(&base);
        for z in [(&x).log_base_1_plus_x(&base), x.log_base_1_plus_x(&base), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "2.5",
        "1.209000513#27-1.216614708#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "3.0",
        "1.008359343#27-1.014709920#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "2.0",
        "1.598211750#27-1.608277172#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "0.5",
        "-1.598211750#27+1.608277172#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "0.75",
        "-3.850764692#27+3.875016540#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "10.0",
        "0.4811096787#27-0.4841396697#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e30",
        "0.01603693003#27-0.01613792917#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.0e-30",
        "-0.01603661804#27+0.01613761531#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1.000001",
        "1161608.828#27-1168924.547#27i",
    );
    test("0.33333333-2.7182818i", "0.0", "-0.0");
    test("0.33333333-2.7182818i", "-0.0", "-0.0");
    test("0.33333333-2.7182818i", "Infinity", "-0.0i");
    test("0.33333333-2.7182818i", "1.0", "NaN+NaN*i");
    test("0.33333333-2.7182818i", "-2.0", "NaN+NaN*i");
    test("0.33333333-2.7182818i", "-Infinity", "NaN+NaN*i");
    test("0.33333333-2.7182818i", "NaN", "NaN+NaN*i");
    test("5.25", "2.5", "2.00#5");
    test("5.25", "0.5", "-2.62#5-0.0i");
    test("-0.5", "2.5", "-1.0#1");
    test("7.0", "0.5", "-3.0#3-0.0i");
    test("7.0", "4.0", "1.5#3");
    test("2.0+4.0i", "0.2", "-1.0#1-0.50#1i");
    test("0.0", "2.5", "0.0");
    test("0.0", "0.5", "-0.0-0.0i");
    test("-0.0", "2.5", "-0.0");
    test("-0.0", "0.5", "-0.0i");
    test("-0.0-0.0i", "2.5", "-0.0-0.0i");
    test("-0.0-0.0i", "0.5", "0.0");
    test("0.0-0.0i", "2.5", "-0.0i");
    test("0.0-0.0i", "0.5", "-0.0");
    test("1.0", "2.5", "1.0#1");
    test("1.0", "0.5", "-1.0#1-0.0i");
    test("-1.0", "2.5", "-Infinity");
    test("-1.0", "0.5", "Infinity-0.0i");
    test("-1.0-0.0i", "2.5", "-Infinity-0.0i");
    test("-1.0-0.0i", "0.5", "Infinity");
    test("1.0-0.0i", "2.5", "1.0#1-0.0i");
    test("1.0-0.0i", "0.5", "-1.0#1");
    test("1.0i", "2.5", "0.50#1+1.0#1i");
    test("1.0i", "0.5", "-0.50#1-1.0#1i");
    test("-1.0i", "2.5", "0.50#1-1.0#1i");
    test("-1.0i", "0.5", "-0.50#1+1.0#1i");
    test("-1.0+1.0i", "2.5", "2.0#1i");
    test("-1.0+1.0i", "0.5", "-0.0-2.0#1i");
    test("-2.0", "2.5", "4.0#1i");
    test("-2.0", "0.5", "-0.0-4.0#1i");
    test("-2.0-0.0i", "2.5", "-4.0#1i");
    test("-2.0-0.0i", "0.5", "-0.0+4.0#1i");
    test("NaN", "2.5", "NaN+NaN*i");
    test("NaN", "0.5", "NaN+NaN*i");
    test("NaN+1.0i", "2.5", "NaN+NaN*i");
    test("NaN+1.0i", "0.5", "NaN+NaN*i");
    test("NaN+Infinity*i", "2.5", "Infinity+NaN*i");
    test("NaN+Infinity*i", "0.5", "-Infinity+NaN*i");
    test("1.0+NaN*i", "2.5", "NaN+NaN*i");
    test("1.0+NaN*i", "0.5", "NaN+NaN*i");
    test("Infinity", "2.5", "Infinity");
    test("Infinity", "0.5", "-Infinity-0.0i");
    test("-Infinity", "2.5", "Infinity+4.0#1i");
    test("-Infinity", "0.5", "-Infinity-4.0#1i");
    test("Infinity-0.0i", "2.5", "Infinity-0.0i");
    test("Infinity-0.0i", "0.5", "-Infinity");
    test("Infinity+NaN*i", "2.5", "Infinity+NaN*i");
    test("Infinity+NaN*i", "0.5", "-Infinity+NaN*i");
    test("-Infinity+Infinity*i", "2.5", "Infinity+2.0#1i");
    test("-Infinity+Infinity*i", "0.5", "-Infinity-4.0#1i");
    test("1.0-Infinity*i", "2.5", "Infinity-2.0#1i");
    test("1.0-Infinity*i", "0.5", "-Infinity+2.0#1i");
    test("0.6+0.8i", "2.5", "0.625#4+0.500#4i");
    test("0.6+0.8i", "0.5", "-0.875#4-0.688#4i");
    test("0.5-0.5i", "2.5", "0.50#1-0.25#1i");
    test("0.5-0.5i", "0.5", "-0.50#1+0.50#1i");
    test("2.5", "2.5", "1.2#3");
    test("2.5", "0.5", "-1.8#3-0.0i");
    test("1.0e-30-1.0e-30i", "2.5", "1.085e-30#7-1.085e-30#7i");
    test("1.0e-30-1.0e-30i", "0.5", "-1.442e-30#7+1.442e-30#7i");
    test("1.0e30-1.0i", "2.5", "75.00#7-1.097e-30#7i");
    test("1.0e30-1.0i", "0.5", "-100.0#7+1.442e-30#7i");
    test("0.0", "0.0", "-0.0-0.0i");
    test("0.0", "Infinity", "0.0");
    test("1.0", "0.0", "-0.0-0.0i");
    test("1.0", "Infinity", "0.0");
    test("0.5", "0.0", "-0.0-0.0i");
    test("0.5", "Infinity", "0.0");
    test("2.0", "0.0", "-0.0-0.0i");
    test("2.0", "Infinity", "0.0");
    test("-0.5-0.0i", "0.0", "0.0");
    test("-0.5-0.0i", "Infinity", "-0.0-0.0i");
    test("-0.5", "0.0", "-0.0i");
    test("-0.5", "Infinity", "-0.0");
    test("-1.5", "0.0", "-0.0i");
    test("-1.5", "Infinity", "-0.0");
    test("-1.5-0.0i", "0.0", "0.0");
    test("-1.5-0.0i", "Infinity", "-0.0-0.0i");
    test("0.5i", "0.0", "-0.0-0.0i");
    test("0.5i", "Infinity", "0.0");
    test("-2.0-3.0i", "0.0", "-0.0");
    test("-2.0-3.0i", "Infinity", "-0.0i");
    test("1.0i", "0.0", "-0.0-0.0i");
    test("1.0i", "Infinity", "0.0");
    test("NaN", "0.0", "NaN+NaN*i");
    test("NaN", "Infinity", "NaN+NaN*i");
    test("Infinity", "0.0", "NaN-0.0i");
    test("Infinity", "Infinity", "NaN");
    test("-Infinity-0.0i", "0.0", "NaN");
    test("-Infinity-0.0i", "Infinity", "NaN-0.0i");
    test("1.0-Infinity*i", "0.0", "NaN");
    test("1.0-Infinity*i", "Infinity", "NaN-0.0i");
    test("Infinity+NaN*i", "0.0", "NaN+NaN*i");
    test("Infinity+NaN*i", "Infinity", "NaN+NaN*i");
    test("-1.0", "0.0", "NaN-0.0i");
    test("-1.0", "Infinity", "NaN");
    test("-0.0", "0.0", "-0.0i");
    test("-0.0", "Infinity", "-0.0");
    test("-0.0-0.0i", "0.0", "0.0");
    test("-0.0-0.0i", "Infinity", "-0.0-0.0i");
    test("0.0", "1.0", "NaN+NaN*i");
    test("0.0", "-2.0", "NaN+NaN*i");
    test("Infinity", "1.0", "NaN+NaN*i");
    test("Infinity", "-2.0", "NaN+NaN*i");
}

#[test]
fn log_base_float_base_1_plus_x_properties() {
    complex_float_float_base_pair_gen().test_properties(|(x, base)| {
        let z = (&x).log_base_1_plus_x(&base);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().log_base_1_plus_x(&base)),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.log_base_1_plus_x_assign(&base);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &x.log_base_float_base_1_plus_x_round_ref(&base, Nearest, Nearest)
                    .0
            ),
            ComparableComplexFloatRef(&z)
        );
    });
}

// Inputs for which a part of the result is extremely large or small, or extremely close to a number
// with few bits.
#[test]
fn log_base_float_base_1_plus_x_extreme() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let base = Float::from_string_base(16, base).unwrap();
        let (z, o_re, o_im) = x.log_base_float_base_1_plus_x_prec_round(&base, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        "2.8",
        Floor,
        Ceiling,
        "1.1E-100000000+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "2.8",
        Ceiling,
        Floor,
        "1.2E-100000000+1.170E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "2.8",
        Down,
        Up,
        "1.1E-100000000+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "2.8",
        Up,
        Down,
        "1.2E-100000000+1.170E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "2.8",
        Nearest,
        Nearest,
        "1.1E-100000000+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Floor,
        Ceiling,
        "1.0E-99999939+1.008E-99999939i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        Floor,
        "1.1E-99999939+1.000E-99999939i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Down,
        Up,
        "1.0E-99999939+1.008E-99999939i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Up,
        Down,
        "1.1E-99999939+1.000E-99999939i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        Nearest,
        "1.0E-99999939+1.000E-99999939i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Floor,
        Ceiling,
        "-1.0E-99999940-f.fcE-99999941i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Ceiling,
        Floor,
        "-f.8E-99999941-1.000E-99999940i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Down,
        Up,
        "-f.8E-99999941-1.000E-99999940i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Up,
        Down,
        "-1.0E-99999940-f.fcE-99999941i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Nearest,
        Nearest,
        "-1.0E-99999940-1.000E-99999940i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E-100000000",
        Floor,
        Ceiling,
        "-f.8E-100000008-f.7cE-100000008i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E-100000000",
        Ceiling,
        Floor,
        "-f.0E-100000008-f.80E-100000008i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E-100000000",
        Down,
        Up,
        "-f.0E-100000008-f.80E-100000008i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E-100000000",
        Up,
        Down,
        "-f.8E-100000008-f.7cE-100000008i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E-100000000",
        Nearest,
        Nearest,
        "-f.8E-100000008-f.7cE-100000008i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E+100000000",
        Floor,
        Ceiling,
        "f.0E-100000008+f.80E-100000008i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E+100000000",
        Ceiling,
        Floor,
        "f.8E-100000008+f.7cE-100000008i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E+100000000",
        Down,
        Up,
        "f.0E-100000008+f.80E-100000008i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E+100000000",
        Up,
        Down,
        "f.8E-100000008+f.7cE-100000008i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1.0E+100000000",
        Nearest,
        Nearest,
        "f.8E-100000008+f.7cE-100000008i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "2.8",
        Floor,
        Ceiling,
        "1.2E+7-0.db4i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "2.8",
        Ceiling,
        Floor,
        "1.3E+7-0.db8i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "2.8",
        Down,
        Up,
        "1.2E+7-0.db8i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "2.8",
        Up,
        Down,
        "1.3E+7-0.db4i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "2.8",
        Nearest,
        Nearest,
        "1.2E+7-0.db8i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Floor,
        Ceiling,
        "1.0E+68-c.90E+60i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        Floor,
        "1.1E+68-c.94E+60i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Down,
        Up,
        "1.0E+68-c.94E+60i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Up,
        Down,
        "1.1E+68-c.90E+60i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        Nearest,
        "1.1E+68-c.90E+60i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Floor,
        Ceiling,
        "-1.1E+67+c.94E+59i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Ceiling,
        Floor,
        "-1.0E+67+c.90E+59i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Down,
        Up,
        "-1.0E+67+c.94E+59i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Up,
        Down,
        "-1.1E+67+c.90E+59i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Nearest,
        Nearest,
        "-1.1E+67+c.90E+59i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E-100000000",
        Floor,
        Ceiling,
        "-1.1+c.2cE-8i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E-100000000",
        Ceiling,
        Floor,
        "-1.0+c.28E-8i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E-100000000",
        Down,
        Up,
        "-1.0+c.2cE-8i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E-100000000",
        Up,
        Down,
        "-1.1+c.28E-8i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E-100000000",
        Nearest,
        Nearest,
        "-1.0+c.2cE-8i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E+100000000",
        Floor,
        Ceiling,
        "1.0-c.28E-8i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E+100000000",
        Ceiling,
        Floor,
        "1.1-c.2cE-8i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E+100000000",
        Down,
        Up,
        "1.0-c.2cE-8i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E+100000000",
        Up,
        Down,
        "1.1-c.28E-8i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1.0E+100000000",
        Nearest,
        Nearest,
        "1.0-c.2cE-8i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "2.8",
        Floor,
        Ceiling,
        "2.0-0.6a4i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "2.8",
        Ceiling,
        Floor,
        "2.2-0.6a6i",
        Greater,
        Less,
    );
    test("5.4-2.8i", "2.8", Down, Up, "2.0-0.6a6i", Less, Less);
    test("5.4-2.8i", "2.8", Up, Down, "2.2-0.6a4i", Greater, Greater);
    test(
        "5.4-2.8i",
        "2.8",
        Nearest,
        Nearest,
        "2.2-0.6a4i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Floor,
        Ceiling,
        "1.eE+61-6.16E+60i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        Floor,
        "1.fE+61-6.18E+60i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Down,
        Up,
        "1.eE+61-6.18E+60i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Up,
        Down,
        "1.fE+61-6.16E+60i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        Nearest,
        "1.fE+61-6.16E+60i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Floor,
        Ceiling,
        "-1.fE+60+6.18E+59i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Ceiling,
        Floor,
        "-1.eE+60+6.16E+59i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Down,
        Up,
        "-1.eE+60+6.18E+59i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Up,
        Down,
        "-1.fE+60+6.16E+59i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "0.ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        Nearest,
        Nearest,
        "-1.fE+60+6.16E+59i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E-100000000",
        Floor,
        Ceiling,
        "-1.eE-7+5.e6E-8i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E-100000000",
        Ceiling,
        Floor,
        "-1.dE-7+5.e4E-8i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E-100000000",
        Down,
        Up,
        "-1.dE-7+5.e6E-8i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E-100000000",
        Up,
        Down,
        "-1.eE-7+5.e4E-8i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E-100000000",
        Nearest,
        Nearest,
        "-1.eE-7+5.e4E-8i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E+100000000",
        Floor,
        Ceiling,
        "1.dE-7-5.e4E-8i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E+100000000",
        Ceiling,
        Floor,
        "1.eE-7-5.e6E-8i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E+100000000",
        Down,
        Up,
        "1.dE-7-5.e6E-8i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1.0E+100000000",
        Up,
        Down,
        "1.eE-7-5.e4E-8i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1.0E+100000000",
        Nearest,
        Nearest,
        "1.eE-7-5.e4E-8i",
        Greater,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "4.0",
        Floor,
        Ceiling,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "4.0",
        Ceiling,
        Floor,
        "1.9+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "4.0",
        Down,
        Up,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "4.0",
        Up,
        Down,
        "1.9+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "4.0",
        Nearest,
        Nearest,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "0.4",
        Floor,
        Ceiling,
        "-1.9-1.710E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "0.4",
        Ceiling,
        Floor,
        "-1.8-1.718E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "0.4",
        Down,
        Up,
        "-1.8-1.718E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "0.4",
        Up,
        Down,
        "-1.9-1.710E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "0.4",
        Nearest,
        Nearest,
        "-1.8-1.718E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "2.8",
        Floor,
        Ceiling,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "2.8",
        Ceiling,
        Floor,
        "2.6+2.2eE-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "2.8",
        Down,
        Up,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "2.8",
        Up,
        Down,
        "2.6+2.2eE-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "2.8",
        Nearest,
        Nearest,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-100000000i",
        "0.4",
        Floor,
        Ceiling,
        "-1.9+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-100000000i",
        "0.4",
        Ceiling,
        Floor,
        "-1.8+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-100000000i",
        "0.4",
        Down,
        Up,
        "-1.8+1.718E-100000001i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-100000000i",
        "0.4",
        Up,
        Down,
        "-1.9+1.710E-100000001i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-100000000i",
        "0.4",
        Nearest,
        Nearest,
        "-1.8+1.718E-100000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-268435455",
        "1.0E-100000000",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E-268435455",
        "1.0E-100000000",
        Ceiling,
        Floor,
        "1.0E-268435456-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0E-268435455",
        "1.0E-100000000",
        Down,
        Up,
        "-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E-268435455",
        "1.0E-100000000",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0E-268435455",
        "1.0E-100000000",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-268435455",
        "1.0E-100000000",
        Floor,
        Ceiling,
        "-1.0E-268435456-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-268435455",
        "1.0E-100000000",
        Ceiling,
        Floor,
        "-0.0-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435455",
        "1.0E-100000000",
        Down,
        Up,
        "-0.0-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435455",
        "1.0E-100000000",
        Up,
        Down,
        "-1.0E-268435456-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-268435455",
        "1.0E-100000000",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Equal,
    );
}

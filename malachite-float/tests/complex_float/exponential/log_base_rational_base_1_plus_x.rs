// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::exponential::traits::{LogBaseOf1PlusX, LogBaseOf1PlusXAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen,
    complex_float_log_base_rational_base_1_plus_x_rms_gen, complex_float_rational_base_pair_gen,
    complex_float_rational_base_part_precs_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_log_base_rational_base_1_plus_x_prec_round() {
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
        let base = Rational::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_rational_base_1_plus_x_prec_round_assign(
            &base, prec_re, prec_im, rm_re, rm_im,
        );
        for (z, o_re, o_im) in [
            x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im),
            x.log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im),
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "5/2",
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
        "3",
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
        "3",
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
        "2",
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
        "2",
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
        "10",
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
        "10",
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
        "1000001/1000000",
        10,
        20,
        Floor,
        Ceiling,
        "1.1059e6#10-1114772.0#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        10,
        20,
        Nearest,
        Nearest,
        "1.1080e6#10-1114774.0#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        Floor,
        Ceiling,
        "0.015961#10-0.016082764#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        Nearest,
        Nearest,
        "0.015991#10-0.016082764#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "3.8477#10-3.8750153#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "3.8516#10-3.8750153#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        Floor,
        Ceiling,
        "0.016266#10-0.016398787#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        Nearest,
        Nearest,
        "0.016296#10-0.016398787#20i",
        Greater,
        Greater,
    );
    test(
        "5.25",
        "5/2",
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
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "2.0000#10",
        Equal,
        Equal,
    );
    test(
        "7.0",
        "4",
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
        "4",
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
        "25",
        10,
        20,
        Floor,
        Ceiling,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test(
        "2.0+4.0i",
        "25",
        10,
        20,
        Nearest,
        Nearest,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test(
        "2.0+4.0i",
        "125",
        10,
        20,
        Floor,
        Ceiling,
        "0.33301#10+0.19205379#20i",
        Less,
        Greater,
    );
    test(
        "2.0+4.0i",
        "125",
        10,
        20,
        Nearest,
        Nearest,
        "0.33350#10+0.19205356#20i",
        Greater,
        Less,
    );
    test("0.0", "5/2", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "5/2", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", "4/3", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", "4/3", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "5/2", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal);
    test(
        "-0.0", "5/2", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test("-0.0", "4/3", 10, 20, Floor, Ceiling, "-0.0", Equal, Equal);
    test(
        "-0.0", "4/3", 10, 20, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0-0.0i", "5/2", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal,
    );
    test(
        "0.0-0.0i", "5/2", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "0.0-0.0i", "4/3", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal,
    );
    test(
        "0.0-0.0i", "4/3", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "1.0",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.4062#10",
        Less,
        Equal,
    );
    test(
        "1.0",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.4102#10",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-1.0-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.4062#10-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0-0.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.4102#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.2031#10+2.7300911#20i",
        Less,
        Greater,
    );
    test(
        "1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051#10+2.7300911#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.2031#10-2.7300873#20i",
        Less,
        Greater,
    );
    test(
        "-1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051#10-2.7300911#20i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "5.4601822#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "5.4601822#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "-10.920349#20i",
        Equal,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-10.920364#20i",
        Equal,
        Less,
    );
    test(
        "NaN",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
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
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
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
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0+NaN*i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "5/2", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "5/2", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "4/3", 10, 20, Floor, Ceiling, "Infinity", Equal, Equal,
    );
    test(
        "Infinity", "4/3", 10, 20, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-Infinity",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "Infinity-0.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "5/2",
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
        "5/2",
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
        "4/3",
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
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity+8.1902771#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity+8.1902771#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "Infinity-5.4601746#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "Infinity-5.4601822#20i",
        Equal,
        Less,
    );
    test(
        "0.6+0.8i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.0742#10+1.6116676#20i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.0742#10+1.6116657#20i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.5918#10-1.1184235#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.5918#10-1.1184235#20i",
        Less,
        Greater,
    );
    test(
        "2.5",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "4.3516#10",
        Less,
        Equal,
    );
    test(
        "2.5",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "4.3516#10",
        Less,
        Equal,
    );
    test(
        "1.0e-30-1.0e-30i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "3.4698e-30#10-3.4705017e-30#20i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "3.4698e-30#10-3.4705077e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "5/2",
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
        "5/2",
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
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "240.00#10-3.4751660e-30#20i",
        Less,
        Greater,
    );
    test(
        "1.0e30-1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "240.00#10-3.4751721e-30#20i",
        Less,
        Less,
    );
    test(
        "5.25",
        "5/2",
        10,
        20,
        Exact,
        Exact,
        "2.0000#10",
        Equal,
        Equal,
    );
    test("7.0", "4", 10, 20, Exact, Exact, "1.5000#10", Equal, Equal);
}

#[test]
fn test_log_base_rational_base_1_plus_x_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let base = Rational::from_str(base).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.log_base_rational_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_rational_base_1_plus_x_prec_ref(&base, prec_re, prec_im),
                x.log_base_rational_base_1_plus_x_prec(&base, prec_re, prec_im),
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
        "5/2",
        1,
        1,
        "1.0#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        1,
        100,
        "1.0#1-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        1,
        "1.2090005196001728258760970784293#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        100,
        "1.2090005196001728258760970784293#100-1.2166147120590485662529120106825#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        10,
        20,
        "1.0078#10-1.0147095#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        10,
        20,
        "1.5977#10-1.6082764#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        10,
        20,
        "0.48096#10-0.48413944#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        10,
        20,
        "1.1080e6#10-1114774.0#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        "0.015991#10-0.016082764#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        "3.8516#10-3.8750153#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        "0.016296#10-0.016398787#20i",
        Greater,
        Greater,
    );
    test("5.25", "5/2", 10, 20, "2.0000#10", Equal, Equal);
    test("7.0", "4", 10, 20, "1.5000#10", Equal, Equal);
    test(
        "2.0+4.0i",
        "25",
        10,
        20,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test(
        "2.0+4.0i",
        "125",
        10,
        20,
        "0.33350#10+0.19205356#20i",
        Greater,
        Less,
    );
    test("0.0", "5/2", 10, 20, "0.0", Equal, Equal);
    test("0.0", "4/3", 10, 20, "0.0", Equal, Equal);
    test("-0.0", "5/2", 10, 20, "-0.0", Equal, Equal);
    test("-0.0", "4/3", 10, 20, "-0.0", Equal, Equal);
    test("-0.0-0.0i", "5/2", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("-0.0-0.0i", "4/3", 10, 20, "-0.0-0.0i", Equal, Equal);
    test("0.0-0.0i", "5/2", 10, 20, "-0.0i", Equal, Equal);
    test("0.0-0.0i", "4/3", 10, 20, "-0.0i", Equal, Equal);
    test("1.0", "5/2", 10, 20, "0.75684#10", Greater, Equal);
    test("1.0", "4/3", 10, 20, "2.4102#10", Greater, Equal);
    test("-1.0", "5/2", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0", "4/3", 10, 20, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", "5/2", 10, 20, "-Infinity-0.0i", Equal, Equal);
    test("-1.0-0.0i", "4/3", 10, 20, "-Infinity-0.0i", Equal, Equal);
    test("1.0-0.0i", "5/2", 10, 20, "0.75684#10-0.0i", Greater, Equal);
    test("1.0-0.0i", "4/3", 10, 20, "2.4102#10-0.0i", Greater, Equal);
    test(
        "1.0i",
        "5/2",
        10,
        20,
        "0.37842#10+0.85714912#20i",
        Greater,
        Less,
    );
    test(
        "1.0i",
        "4/3",
        10,
        20,
        "1.2051#10+2.7300911#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "5/2",
        10,
        20,
        "0.37842#10-0.85714912#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0i",
        "4/3",
        10,
        20,
        "1.2051#10-2.7300911#20i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", "5/2", 10, 20, "1.7142982#20i", Equal, Less);
    test("-1.0+1.0i", "4/3", 10, 20, "5.4601822#20i", Equal, Greater);
    test("-2.0", "5/2", 10, 20, "3.4285965#20i", Equal, Less);
    test("-2.0", "4/3", 10, 20, "10.920364#20i", Equal, Greater);
    test("-2.0-0.0i", "5/2", 10, 20, "-3.4285965#20i", Equal, Greater);
    test("-2.0-0.0i", "4/3", 10, 20, "-10.920364#20i", Equal, Less);
    test("NaN", "5/2", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN", "4/3", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "5/2", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", "4/3", 10, 20, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+Infinity*i",
        "5/2",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        "4/3",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1.0+NaN*i", "5/2", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", "4/3", 10, 20, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "5/2", 10, 20, "Infinity", Equal, Equal);
    test("Infinity", "4/3", 10, 20, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "5/2",
        10,
        20,
        "Infinity+3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-Infinity",
        "4/3",
        10,
        20,
        "Infinity+10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "Infinity-0.0i",
        "5/2",
        10,
        20,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        "4/3",
        10,
        20,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "5/2",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        "4/3",
        10,
        20,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        "5/2",
        10,
        20,
        "Infinity+2.5714493#20i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+Infinity*i",
        "4/3",
        10,
        20,
        "Infinity+8.1902771#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "5/2",
        10,
        20,
        "Infinity-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "1.0-Infinity*i",
        "4/3",
        10,
        20,
        "Infinity-5.4601822#20i",
        Equal,
        Less,
    );
    test(
        "0.6+0.8i",
        "5/2",
        10,
        20,
        "0.65137#10+0.50600529#20i",
        Less,
        Greater,
    );
    test(
        "0.6+0.8i",
        "4/3",
        10,
        20,
        "2.0742#10+1.6116657#20i",
        Less,
        Less,
    );
    test(
        "0.5-0.5i",
        "5/2",
        10,
        20,
        "0.50000#10-0.35114479#20i",
        Equal,
        Less,
    );
    test(
        "0.5-0.5i",
        "4/3",
        10,
        20,
        "1.5918#10-1.1184235#20i",
        Less,
        Greater,
    );
    test("2.5", "5/2", 10, 20, "1.3672#10", Less, Equal);
    test("2.5", "4/3", 10, 20, "4.3516#10", Less, Equal);
    test(
        "1.0e-30-1.0e-30i",
        "5/2",
        10,
        20,
        "1.0893e-30#10-1.0896129e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        "4/3",
        10,
        20,
        "3.4698e-30#10-3.4705077e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "5/2",
        10,
        20,
        "75.375#10-1.0910784e-30#20i",
        Less,
        Less,
    );
    test(
        "1.0e30-1.0i",
        "4/3",
        10,
        20,
        "240.00#10-3.4751721e-30#20i",
        Less,
        Less,
    );
}

#[test]
fn test_log_base_rational_base_1_plus_x_round() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_rational_base_1_plus_x_round_assign(&base, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_rational_base_1_plus_x_round_ref(&base, rm_re, rm_im),
            x.log_base_rational_base_1_plus_x_round(&base, rm_re, rm_im),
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
        "5/2",
        Floor,
        Ceiling,
        "1.209000513#27-1.216614708#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Ceiling,
        Floor,
        "1.209000528#27-1.216614723#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Down,
        Up,
        "1.209000513#27-1.216614723#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Up,
        Down,
        "1.209000528#27-1.216614708#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Nearest,
        Nearest,
        "1.209000513#27-1.216614708#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        Floor,
        Ceiling,
        "1.008359343#27-1.014709905#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        Nearest,
        Nearest,
        "1.008359343#27-1.014709920#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        Floor,
        Ceiling,
        "1.598211750#27-1.608277157#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        Nearest,
        Nearest,
        "1.598211750#27-1.608277172#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        Floor,
        Ceiling,
        "0.4811096750#27-0.4841396660#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        Nearest,
        Nearest,
        "0.4811096787#27-0.4841396697#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        Floor,
        Ceiling,
        "1107796.516#27-1114773.328#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        Nearest,
        Nearest,
        "1107796.531#27-1114773.344#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        Floor,
        Ceiling,
        "0.01598211750#27-0.01608277159#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        Nearest,
        Nearest,
        "0.01598211750#27-0.01608277159#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        Floor,
        Ceiling,
        "3.850764692#27-3.875016510#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        Nearest,
        Nearest,
        "3.850764692#27-3.875016540#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        Floor,
        Ceiling,
        "0.01629616390#27-0.01639879588#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        Nearest,
        Nearest,
        "0.01629616413#27-0.01639879611#27i",
        Greater,
        Less,
    );
    test("5.25", "5/2", Floor, Ceiling, "2.00#5", Equal, Equal);
    test("5.25", "5/2", Nearest, Nearest, "2.00#5", Equal, Equal);
    test("7.0", "4", Floor, Ceiling, "1.5#3", Equal, Equal);
    test("7.0", "4", Nearest, Nearest, "1.5#3", Equal, Equal);
    test(
        "2.0+4.0i",
        "25",
        Floor,
        Ceiling,
        "0.50#1+0.50#1i",
        Equal,
        Greater,
    );
    test(
        "2.0+4.0i",
        "25",
        Nearest,
        Nearest,
        "0.50#1+0.25#1i",
        Equal,
        Less,
    );
    test(
        "2.0+4.0i",
        "125",
        Floor,
        Ceiling,
        "0.25#1+0.25#1i",
        Less,
        Greater,
    );
    test(
        "2.0+4.0i",
        "125",
        Nearest,
        Nearest,
        "0.25#1+0.25#1i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_ref(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_assign(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_ref(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_assign(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_ref_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_assign_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_assign(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_ref_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_assign_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_assign(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_ref_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_assign_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_assign(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_ref_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_round_assign_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_ref_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_prec_assign_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_ref_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_1_plus_x_round_assign_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_1_plus_x_round_assign(&base, Floor, Floor);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        ComplexFloat,
        Rational,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt
        .log_base_rational_base_1_plus_x_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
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
            .log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, -rm_im);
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
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x
            .real
            .log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
    }
    // - agrees with the function of a `GaussianRational`, except for the signs of zeros
    if x.real.is_finite() && x.imaginary.is_finite() && (x.imaginary != 0u32 || x.real >= -1i32) {
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_rational_base_1_plus_x_gaussian_rational_prec_round(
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
            .log_base_rational_base_1_plus_x_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_rational_base_1_plus_x_prec_round_properties() {
    complex_float_log_base_rational_base_1_plus_x_part_precs_and_rms_gen()
        .test_properties(log_base_rational_base_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_prec_helper(
    (x, base, prec_re, prec_im): (ComplexFloat, Rational, u64, u64),
) {
    let (z, o_re, o_im) = x.log_base_rational_base_1_plus_x_prec_ref(&base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_1_plus_x_prec(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_rational_base_1_plus_x_prec_assign(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_rational_base_1_plus_x_prec_properties() {
    complex_float_rational_base_part_precs_gen()
        .test_properties(log_base_rational_base_1_plus_x_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_1_plus_x_round_helper(
    (x, base, rm_re, rm_im): (ComplexFloat, Rational, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_rational_base_1_plus_x_round_ref(&base, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_1_plus_x_round(&base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_rational_base_1_plus_x_round_assign(&base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_rational_base_1_plus_x_prec_round_ref(&base, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_rational_base_1_plus_x_round_properties() {
    complex_float_log_base_rational_base_1_plus_x_rms_gen()
        .test_properties(log_base_rational_base_1_plus_x_round_helper);
}

#[test]
fn test_log_base_rational_base_1_plus_x() {
    let test = |s, base, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_1_plus_x_assign(&base);
        for z in [(&x).log_base_1_plus_x(&base), x.log_base_1_plus_x(&base), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "5/2",
        "1.209000513#27-1.216614708#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        "1.008359343#27-1.014709920#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        "1.598211750#27-1.608277172#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        "0.4811096787#27-0.4841396697#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        "1107796.531#27-1114773.344#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        "0.01598211750#27-0.01608277159#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        "3.850764692#27-3.875016540#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        "0.01629616413#27-0.01639879611#27i",
    );
    test("5.25", "5/2", "2.00#5");
    test("7.0", "4", "1.5#3");
    test("2.0+4.0i", "25", "0.50#1+0.25#1i");
    test("2.0+4.0i", "125", "0.25#1+0.25#1i");
    test("0.0", "5/2", "0.0");
    test("0.0", "4/3", "0.0");
    test("-0.0", "5/2", "-0.0");
    test("-0.0", "4/3", "-0.0");
    test("-0.0-0.0i", "5/2", "-0.0-0.0i");
    test("-0.0-0.0i", "4/3", "-0.0-0.0i");
    test("0.0-0.0i", "5/2", "-0.0i");
    test("0.0-0.0i", "4/3", "-0.0i");
    test("1.0", "5/2", "1.0#1");
    test("1.0", "4/3", "2.0#1");
    test("-1.0", "5/2", "-Infinity");
    test("-1.0", "4/3", "-Infinity");
    test("-1.0-0.0i", "5/2", "-Infinity-0.0i");
    test("-1.0-0.0i", "4/3", "-Infinity-0.0i");
    test("1.0-0.0i", "5/2", "1.0#1-0.0i");
    test("1.0-0.0i", "4/3", "2.0#1-0.0i");
    test("1.0i", "5/2", "0.50#1+1.0#1i");
    test("1.0i", "4/3", "1.0#1+2.0#1i");
    test("-1.0i", "5/2", "0.50#1-1.0#1i");
    test("-1.0i", "4/3", "1.0#1-2.0#1i");
    test("-1.0+1.0i", "5/2", "2.0#1i");
    test("-1.0+1.0i", "4/3", "4.0#1i");
    test("-2.0", "5/2", "4.0#1i");
    test("-2.0", "4/3", "8.0#1i");
    test("-2.0-0.0i", "5/2", "-4.0#1i");
    test("-2.0-0.0i", "4/3", "-8.0#1i");
    test("NaN", "5/2", "NaN+NaN*i");
    test("NaN", "4/3", "NaN+NaN*i");
    test("NaN+1.0i", "5/2", "NaN+NaN*i");
    test("NaN+1.0i", "4/3", "NaN+NaN*i");
    test("NaN+Infinity*i", "5/2", "Infinity+NaN*i");
    test("NaN+Infinity*i", "4/3", "Infinity+NaN*i");
    test("1.0+NaN*i", "5/2", "NaN+NaN*i");
    test("1.0+NaN*i", "4/3", "NaN+NaN*i");
    test("Infinity", "5/2", "Infinity");
    test("Infinity", "4/3", "Infinity");
    test("-Infinity", "5/2", "Infinity+4.0#1i");
    test("-Infinity", "4/3", "Infinity+8.0#1i");
    test("Infinity-0.0i", "5/2", "Infinity-0.0i");
    test("Infinity-0.0i", "4/3", "Infinity-0.0i");
    test("Infinity+NaN*i", "5/2", "Infinity+NaN*i");
    test("Infinity+NaN*i", "4/3", "Infinity+NaN*i");
    test("-Infinity+Infinity*i", "5/2", "Infinity+2.0#1i");
    test("-Infinity+Infinity*i", "4/3", "Infinity+8.0#1i");
    test("1.0-Infinity*i", "5/2", "Infinity-2.0#1i");
    test("1.0-Infinity*i", "4/3", "Infinity-4.0#1i");
    test("0.6+0.8i", "5/2", "0.625#4+0.500#4i");
    test("0.6+0.8i", "4/3", "2.00#4+1.62#4i");
    test("0.5-0.5i", "5/2", "0.50#1-0.25#1i");
    test("0.5-0.5i", "4/3", "2.0#1-1.0#1i");
    test("2.5", "5/2", "1.2#3");
    test("2.5", "4/3", "4.0#3");
    test("1.0e-30-1.0e-30i", "5/2", "1.085e-30#7-1.085e-30#7i");
    test("1.0e-30-1.0e-30i", "4/3", "3.451e-30#7-3.451e-30#7i");
    test("1.0e30-1.0i", "5/2", "75.00#7-1.097e-30#7i");
    test("1.0e30-1.0i", "4/3", "240.0#7-3.451e-30#7i");
}

#[test]
fn log_base_rational_base_1_plus_x_properties() {
    complex_float_rational_base_pair_gen().test_properties(|(x, base)| {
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
                &x.log_base_rational_base_1_plus_x_round_ref(&base, Nearest, Nearest)
                    .0
            ),
            ComparableComplexFloatRef(&z)
        );
    });
}

// Inputs for which a part of the result is extremely large or small, or extremely close to a number
// with few bits.
#[test]
fn log_base_rational_base_1_plus_x_extreme() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let (z, o_re, o_im) =
            x.log_base_rational_base_1_plus_x_prec_round(&base, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        "5/2",
        Floor,
        Ceiling,
        "1.1E-100000000+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "5/2",
        Ceiling,
        Floor,
        "1.2E-100000000+1.170E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "5/2",
        Down,
        Up,
        "1.1E-100000000+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "5/2",
        Up,
        Down,
        "1.2E-100000000+1.170E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "5/2",
        Nearest,
        Nearest,
        "1.1E-100000000+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "4.0E-99999973+4.02E-99999973i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "4.4E-99999973+4.00E-99999973i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "4.0E-99999973+4.02E-99999973i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "4.4E-99999973+4.00E-99999973i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "4.0E-99999973+4.00E-99999973i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "1.dE-100000002+1.d90E-100000002i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "1.eE-100000002+1.d88E-100000002i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "1.dE-100000002+1.d90E-100000002i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "1.eE-100000002+1.d88E-100000002i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "1.eE-100000002+1.d88E-100000002i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "5/2",
        Floor,
        Ceiling,
        "1.2E+7-0.db4i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "5/2",
        Ceiling,
        Floor,
        "1.3E+7-0.db8i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "5/2",
        Down,
        Up,
        "1.2E+7-0.db8i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "5/2",
        Up,
        Down,
        "1.3E+7-0.db4i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "5/2",
        Nearest,
        Nearest,
        "1.2E+7-0.db8i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "4.0E+34-3.24E+27i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "4.4E+34-3.25E+27i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "4.0E+34-3.25E+27i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "4.4E+34-3.24E+27i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "4.4E+34-3.24E+27i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "1.eE+5-0.01730i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "1.fE+5-0.01738i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "1.eE+5-0.01738i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "1.fE+5-0.01730i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "1.fE+5-0.01738i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "5/2",
        Floor,
        Ceiling,
        "2.0-0.6a4i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "5/2",
        Ceiling,
        Floor,
        "2.2-0.6a6i",
        Greater,
        Less,
    );
    test("5.4-2.8i", "5/2", Down, Up, "2.0-0.6a6i", Less, Less);
    test("5.4-2.8i", "5/2", Up, Down, "2.2-0.6a4i", Greater, Greater);
    test(
        "5.4-2.8i",
        "5/2",
        Nearest,
        Nearest,
        "2.2-0.6a4i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "7.8E+27-1.858E+27i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "7.cE+27-1.860E+27i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "7.8E+27-1.860E+27i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "7.cE+27-1.858E+27i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "7.cE+27-1.858E+27i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "0.038-0.00b3ci",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "0.03a-0.00b40i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "0.038-0.00b40i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "0.03a-0.00b3ci",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "0.038-0.00b40i",
        Less,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "4",
        Floor,
        Ceiling,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "4",
        Ceiling,
        Floor,
        "1.9+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "4",
        Down,
        Up,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "4",
        Up,
        Down,
        "1.9+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "4",
        Nearest,
        Nearest,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "5/2",
        Floor,
        Ceiling,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "5/2",
        Ceiling,
        Floor,
        "2.6+2.2eE-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "5/2",
        Down,
        Up,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0+1.0E-100000000i",
        "5/2",
        Up,
        Down,
        "2.6+2.2eE-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0+1.0E-100000000i",
        "5/2",
        Nearest,
        Nearest,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-100000000i",
        "4",
        Floor,
        Ceiling,
        "1.8-1.710E-100000001i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-100000000i",
        "4",
        Ceiling,
        Floor,
        "1.9-1.718E-100000001i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-100000000i",
        "4",
        Down,
        Up,
        "1.8-1.718E-100000001i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-100000000i",
        "4",
        Up,
        Down,
        "1.9-1.710E-100000001i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-100000000i",
        "4",
        Nearest,
        Nearest,
        "1.8-1.718E-100000001i",
        Less,
        Less,
    );
}

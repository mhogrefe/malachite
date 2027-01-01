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
use malachite_base::num::exponential::traits::{LogBase, LogBaseAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_log_base_rational_base_part_precs_and_rms_gen,
    complex_float_log_base_rational_base_rms_gen, complex_float_rational_base_pair_gen,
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
fn test_log_base_rational_base_prec_round() {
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
        let (o_re_alt, o_im_alt) =
            z_alt.log_base_rational_base_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_rational_base_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im),
            x.log_base_rational_base_prec_round(&base, prec_re, prec_im, rm_re, rm_im),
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
        "1.0#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-1.5811346390333755518111564156773#100i",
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
        "2.0#1-1.5811346390333755518111564156789#100i",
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
        "1.0#1-1.5811346390333755518111564156789#100i",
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
        "2.0#1-1.5811346390333755518111564156773#100i",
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
        "1.0#1-1.5811346390333755518111564156773#100i",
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
        "1.0995010796257930621524880495449#100-1.0#1i",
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
        "1.0995010796257930621524880495465#100-2.0#1i",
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
        "1.0995010796257930621524880495449#100-2.0#1i",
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
        "1.0995010796257930621524880495465#100-1.0#1i",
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
        "1.0995010796257930621524880495465#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "1.0977#10-1.5811329#20i",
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
        "1.0996#10-1.5811348#20i",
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
        "1.0977#10-1.5811348#20i",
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
        "1.0996#10-1.5811329#20i",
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
        "1.0996#10-1.5811348#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        100,
        Floor,
        Ceiling,
        "1.0995010796257930621524880495449#100-1.5811346390333755518111564156773#100i",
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
        "1.0995010796257930621524880495465#100-1.5811346390333755518111564156789#100i",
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
        "1.0995010796257930621524880495449#100-1.5811346390333755518111564156789#100i",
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
        "1.0995010796257930621524880495465#100-1.5811346390333755518111564156773#100i",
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
        "1.0995010796257930621524880495465#100-1.5811346390333755518111564156773#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        10,
        20,
        Floor,
        Ceiling,
        "0.91699#10-1.3187351#20i",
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
        "0.91699#10-1.3187351#20i",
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
        "1.4531#10-2.0901451#20i",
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
        "1.4531#10-2.0901451#20i",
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
        "0.43750#10-0.62919617#20i",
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
        "0.43750#10-0.62919712#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        10,
        20,
        Floor,
        Ceiling,
        "1.0066e6#10-1448778.0#20i",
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
        "1.0076e6#10-1448780.0#20i",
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
        "0.014526#10-0.020901442#20i",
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
        "0.014542#10-0.020901471#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "3.5000#10-5.0360413#20i",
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
        "3.5039#10-5.0360413#20i",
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
        "0.014816#10-0.021312147#20i",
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
        "0.014816#10-0.021312177#20i",
        Less,
        Less,
    );
    test(
        "6.25",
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
        "6.25",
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
        "8.0",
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
        "8.0",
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
        "3.0+4.0i",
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
        "3.0+4.0i",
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
        "3.0+4.0i",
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
        "3.0+4.0i",
        "125",
        10,
        20,
        Nearest,
        Nearest,
        "0.33350#10+0.19205356#20i",
        Greater,
        Less,
    );
    test(
        "0.0",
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
        "0.0",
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
        "0.0",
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
        "0.0",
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
        "-0.0",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+3.4286003#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-0.0",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity+10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity+10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0-0.0i",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-3.4285965#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0-0.0i",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-3.4285965#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0-0.0i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "-Infinity-10.920349#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0-0.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-10.920364#20i",
        Equal,
        Less,
    );
    test(
        "0.0-0.0i",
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
        "0.0-0.0i",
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
        "0.0-0.0i",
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
        "0.0-0.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("1.0", "5/2", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1.0", "5/2", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1.0", "4/3", 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1.0", "4/3", 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-1.0",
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
        "-1.0",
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
        "-1.0",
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
        "-1.0",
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
        "-1.0-0.0i",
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
        "-1.0-0.0i",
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
        "-1.0-0.0i",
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
        "-1.0-0.0i",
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
        "1.0-0.0i", "5/2", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal,
    );
    test(
        "1.0-0.0i", "5/2", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "1.0-0.0i", "4/3", 10, 20, Floor, Ceiling, "-0.0i", Equal, Equal,
    );
    test(
        "1.0-0.0i", "4/3", 10, 20, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "1.0i",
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
        "1.0i",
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
        "1.0i",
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
        "1.0i",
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
        "-1.0i",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0i",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "-1.7142982#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "-5.4601746#20i",
        Equal,
        Greater,
    );
    test(
        "-1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "-5.4601822#20i",
        Equal,
        Less,
    );
    test(
        "-1.0+1.0i",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "0.37793#10+2.5714493#20i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "0.37842#10+2.5714493#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "1.2031#10+8.1902771#20i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "1.2051#10+8.1902771#20i",
        Greater,
        Greater,
    );
    test(
        "-2.0",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "0.75586#10+3.4286003#20i",
        Less,
        Greater,
    );
    test(
        "-2.0",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684#10+3.4285965#20i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.4062#10+10.920364#20i",
        Less,
        Greater,
    );
    test(
        "-2.0",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.4102#10+10.920364#20i",
        Greater,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "0.75586#10-3.4285965#20i",
        Less,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "0.75684#10-3.4285965#20i",
        Greater,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "2.4062#10-10.920349#20i",
        Less,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "4/3",
        10,
        20,
        Nearest,
        Nearest,
        "2.4102#10-10.920364#20i",
        Greater,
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
        "0.027008#10+0.99870205#20i",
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
        "0.027039#10+0.99870110#20i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "0.086060#10+3.1809464#20i",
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
        "0.086060#10+3.1809464#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "-0.37842#10-0.85714912#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "-0.37842#10-0.85714912#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "-1.2051#10-2.7300873#20i",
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
        "-1.2051#10-2.7300911#20i",
        Less,
        Less,
    );
    test(
        "2.5",
        "5/2",
        10,
        20,
        Floor,
        Ceiling,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "2.5",
        "5/2",
        10,
        20,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "2.5",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "3.1836#10",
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
        "3.1836#10",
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
        "-75.125#10-0.85714912#20i",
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
        "-75.000#10-0.85714912#20i",
        Greater,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "4/3",
        10,
        20,
        Floor,
        Ceiling,
        "-239.00#10-2.7300873#20i",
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
        "-239.00#10-2.7300911#20i",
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
        "6.25",
        "5/2",
        10,
        20,
        Exact,
        Exact,
        "2.0000#10",
        Equal,
        Equal,
    );
    test("8.0", "4", 10, 20, Exact, Exact, "1.5000#10", Equal, Equal);
}

#[test]
fn test_log_base_rational_base_prec() {
    let test =
        |s, base, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let base = Rational::from_str(base).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.log_base_rational_base_prec_assign(&base, prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_rational_base_prec_ref(&base, prec_re, prec_im),
                x.log_base_rational_base_prec(&base, prec_re, prec_im),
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
        "1.0#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        1,
        100,
        "1.0#1-1.5811346390333755518111564156773#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        1,
        "1.0995010796257930621524880495465#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        100,
        100,
        "1.0995010796257930621524880495465#100-1.5811346390333755518111564156773#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        10,
        20,
        "0.91699#10-1.3187351#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        10,
        20,
        "1.4531#10-2.0901451#20i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        10,
        20,
        "0.43750#10-0.62919712#20i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        10,
        20,
        "1.0076e6#10-1448780.0#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        10,
        20,
        "0.014542#10-0.020901471#20i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        10,
        20,
        "3.5039#10-5.0360413#20i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        10,
        20,
        "0.014816#10-0.021312177#20i",
        Less,
        Less,
    );
    test("6.25", "5/2", 10, 20, "2.0000#10", Equal, Equal);
    test("8.0", "4", 10, 20, "1.5000#10", Equal, Equal);
    test(
        "3.0+4.0i",
        "25",
        10,
        20,
        "0.50000#10+0.28808069#20i",
        Equal,
        Greater,
    );
    test(
        "3.0+4.0i",
        "125",
        10,
        20,
        "0.33350#10+0.19205356#20i",
        Greater,
        Less,
    );
    test("0.0", "5/2", 10, 20, "-Infinity", Equal, Equal);
    test("0.0", "4/3", 10, 20, "-Infinity", Equal, Equal);
    test(
        "-0.0",
        "5/2",
        10,
        20,
        "-Infinity+3.4285965#20i",
        Equal,
        Less,
    );
    test(
        "-0.0",
        "4/3",
        10,
        20,
        "-Infinity+10.920364#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0-0.0i",
        "5/2",
        10,
        20,
        "-Infinity-3.4285965#20i",
        Equal,
        Greater,
    );
    test(
        "-0.0-0.0i",
        "4/3",
        10,
        20,
        "-Infinity-10.920364#20i",
        Equal,
        Less,
    );
    test("0.0-0.0i", "5/2", 10, 20, "-Infinity-0.0i", Equal, Equal);
    test("0.0-0.0i", "4/3", 10, 20, "-Infinity-0.0i", Equal, Equal);
    test("1.0", "5/2", 10, 20, "0.0", Equal, Equal);
    test("1.0", "4/3", 10, 20, "0.0", Equal, Equal);
    test("-1.0", "5/2", 10, 20, "3.4285965#20i", Equal, Less);
    test("-1.0", "4/3", 10, 20, "10.920364#20i", Equal, Greater);
    test("-1.0-0.0i", "5/2", 10, 20, "-3.4285965#20i", Equal, Greater);
    test("-1.0-0.0i", "4/3", 10, 20, "-10.920364#20i", Equal, Less);
    test("1.0-0.0i", "5/2", 10, 20, "-0.0i", Equal, Equal);
    test("1.0-0.0i", "4/3", 10, 20, "-0.0i", Equal, Equal);
    test("1.0i", "5/2", 10, 20, "1.7142982#20i", Equal, Less);
    test("1.0i", "4/3", 10, 20, "5.4601822#20i", Equal, Greater);
    test("-1.0i", "5/2", 10, 20, "-1.7142982#20i", Equal, Greater);
    test("-1.0i", "4/3", 10, 20, "-5.4601822#20i", Equal, Less);
    test(
        "-1.0+1.0i",
        "5/2",
        10,
        20,
        "0.37842#10+2.5714493#20i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0i",
        "4/3",
        10,
        20,
        "1.2051#10+8.1902771#20i",
        Greater,
        Greater,
    );
    test(
        "-2.0",
        "5/2",
        10,
        20,
        "0.75684#10+3.4285965#20i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        "4/3",
        10,
        20,
        "2.4102#10+10.920364#20i",
        Greater,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "5/2",
        10,
        20,
        "0.75684#10-3.4285965#20i",
        Greater,
        Greater,
    );
    test(
        "-2.0-0.0i",
        "4/3",
        10,
        20,
        "2.4102#10-10.920364#20i",
        Greater,
        Less,
    );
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
        "0.027039#10+0.99870110#20i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        "4/3",
        10,
        20,
        "0.086060#10+3.1809464#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "5/2",
        10,
        20,
        "-0.37842#10-0.85714912#20i",
        Less,
        Greater,
    );
    test(
        "0.5-0.5i",
        "4/3",
        10,
        20,
        "-1.2051#10-2.7300911#20i",
        Less,
        Less,
    );
    test("2.5", "5/2", 10, 20, "1.0000#10", Equal, Equal);
    test("2.5", "4/3", 10, 20, "3.1836#10", Less, Equal);
    test(
        "1.0e-30-1.0e-30i",
        "5/2",
        10,
        20,
        "-75.000#10-0.85714912#20i",
        Greater,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        "4/3",
        10,
        20,
        "-239.00#10-2.7300911#20i",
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
fn test_log_base_rational_base_round() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.log_base_rational_base_round_assign(&base, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_rational_base_round_ref(&base, rm_re, rm_im),
            x.log_base_rational_base_round(&base, rm_re, rm_im),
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
        "1.099501073#27-1.581134632#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Ceiling,
        Floor,
        "1.099501088#27-1.581134647#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Down,
        Up,
        "1.099501073#27-1.581134647#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Up,
        Down,
        "1.099501088#27-1.581134632#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "5/2",
        Nearest,
        Nearest,
        "1.099501073#27-1.581134632#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        Floor,
        Ceiling,
        "0.9170320183#27-1.318735480#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        Nearest,
        Nearest,
        "0.9170320258#27-1.318735495#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        Floor,
        Ceiling,
        "1.453461364#27-2.090146273#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        Nearest,
        Nearest,
        "1.453461364#27-2.090146303#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        Floor,
        Ceiling,
        "0.4375354685#27-0.6291967258#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        Nearest,
        Nearest,
        "0.4375354685#27-0.6291967332#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        Floor,
        Ceiling,
        "1007463.148#27-1448779.734#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        Nearest,
        Nearest,
        "1007463.156#27-1448779.734#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        Floor,
        Ceiling,
        "0.01453461358#27-0.02090146299#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        Nearest,
        Nearest,
        "0.01453461370#27-0.02090146299#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        Floor,
        Ceiling,
        "3.502000093#27-5.036042035#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        Nearest,
        Nearest,
        "3.502000123#27-5.036042035#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        Floor,
        Ceiling,
        "0.01482021692#27-0.02131217392#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        Nearest,
        Nearest,
        "0.01482021704#27-0.02131217415#27i",
        Greater,
        Less,
    );
    test("6.25", "5/2", Floor, Ceiling, "2.00#5", Equal, Equal);
    test("6.25", "5/2", Nearest, Nearest, "2.00#5", Equal, Equal);
    test("8.0", "4", Floor, Ceiling, "1.0#1", Less, Equal);
    test("8.0", "4", Nearest, Nearest, "2.0#1", Greater, Equal);
    test(
        "3.0+4.0i",
        "25",
        Floor,
        Ceiling,
        "0.50#2+0.38#2i",
        Equal,
        Greater,
    );
    test(
        "3.0+4.0i",
        "25",
        Nearest,
        Nearest,
        "0.50#2+0.25#2i",
        Equal,
        Less,
    );
    test(
        "3.0+4.0i",
        "125",
        Floor,
        Ceiling,
        "0.25#2+0.25#2i",
        Less,
        Greater,
    );
    test(
        "3.0+4.0i",
        "125",
        Nearest,
        Nearest,
        "0.38#2+0.19#2i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_3() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_4() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_ref(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_assign(&base, 0, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_ref(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_assign(&base, 10, 0);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_ref_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_ref(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_assign_fail_1() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_assign(&base, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_ref_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_ref(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_assign_fail_2() {
    let base = Rational::from_str("5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_assign(&base, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_5() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_ref_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_assign_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_ref_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_assign_fail_3() {
    let base = Rational::from_str("1").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_assign(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_6() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_ref_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_assign_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_ref_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_assign_fail_4() {
    let base = Rational::from_str("1/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_assign(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_7() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_ref_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_assign_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_ref_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_assign_fail_5() {
    let base = Rational::from_str("0").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_assign(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_ref_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_ref(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_round_assign_fail_8() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_round_assign(&base, 10, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_ref_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_ref(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_prec_assign_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_prec_assign(&base, 10, 10);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_ref_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_ref(&base, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_rational_base_round_assign_fail_6() {
    let base = Rational::from_str("-5/2").unwrap();
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_rational_base_round_assign(&base, Floor, Floor);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_prec_round_helper(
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
        x.log_base_rational_base_prec_round_ref(&base, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_rational_base_prec_round_assign(&base, prec_re, prec_im, rm_re, rm_im);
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
            .log_base_rational_base_prec_round(&base, prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base`, if the base is a `u64` greater than 1
    if let Ok(b) = u64::try_from(&base)
        && b > 1
    {
        let (z_alt, o_re_alt, o_im_alt) =
            x.log_base_prec_round_ref(b, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the logarithm of a `Float`, if the input is real and has a real logarithm
    if x.imaginary == 0u32 && x.real > 0u32 {
        let (real, o) = x
            .real
            .log_base_rational_base_prec_round_ref(&base, prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
    }
    // - agrees with the function of a `GaussianRational`, except for the signs of zeros
    if x.real.is_finite() && x.imaginary.is_finite() && (x.imaginary != 0u32 || x.real > 0u32) {
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_gaussian_rational_rational_base_prec_round(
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
            .log_base_rational_base_prec_round(&base, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_rational_base_prec_round_properties() {
    complex_float_log_base_rational_base_part_precs_and_rms_gen()
        .test_properties(log_base_rational_base_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_prec_helper(
    (x, base, prec_re, prec_im): (ComplexFloat, Rational, u64, u64),
) {
    let (z, o_re, o_im) = x.log_base_rational_base_prec_ref(&base, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_rational_base_prec(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_rational_base_prec_assign(&base, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_rational_base_prec_round_ref(&base, prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_rational_base_prec_properties() {
    complex_float_rational_base_part_precs_gen()
        .test_properties(log_base_rational_base_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_rational_base_round_helper(
    (x, base, rm_re, rm_im): (ComplexFloat, Rational, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.log_base_rational_base_round_ref(&base, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_rational_base_round(&base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_rational_base_round_assign(&base, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_rational_base_prec_round_ref(&base, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_rational_base_round_properties() {
    complex_float_log_base_rational_base_rms_gen()
        .test_properties(log_base_rational_base_round_helper);
}

#[test]
fn test_log_base_rational_base() {
    let test = |s, base, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let mut z_alt = x.clone();
        z_alt.log_base_assign(&base);
        for z in [(&x).log_base(&base), x.log_base(&base), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "5/2",
        "1.099501073#27-1.581134632#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "3",
        "0.9170320258#27-1.318735495#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "2",
        "1.453461364#27-2.090146303#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "10",
        "0.4375354685#27-0.6291967332#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1000001/1000000",
        "1007463.156#27-1448779.734#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1267650600228229401496703205376",
        "0.01453461370#27-0.02090146299#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "4/3",
        "3.502000123#27-5.036042035#27i",
    );
    test(
        "0.33333333-2.7182818i",
        "1000000000000000000000000000000/3",
        "0.01482021704#27-0.02131217415#27i",
    );
    test("6.25", "5/2", "2.00#5");
    test("8.0", "4", "2.0#1");
    test("3.0+4.0i", "25", "0.50#2+0.25#2i");
    test("3.0+4.0i", "125", "0.38#2+0.19#2i");
    test("0.0", "5/2", "-Infinity");
    test("0.0", "4/3", "-Infinity");
    test("-0.0", "5/2", "-Infinity+4.0#1i");
    test("-0.0", "4/3", "-Infinity+8.0#1i");
    test("-0.0-0.0i", "5/2", "-Infinity-4.0#1i");
    test("-0.0-0.0i", "4/3", "-Infinity-8.0#1i");
    test("0.0-0.0i", "5/2", "-Infinity-0.0i");
    test("0.0-0.0i", "4/3", "-Infinity-0.0i");
    test("1.0", "5/2", "0.0");
    test("1.0", "4/3", "0.0");
    test("-1.0", "5/2", "4.0#1i");
    test("-1.0", "4/3", "8.0#1i");
    test("-1.0-0.0i", "5/2", "-4.0#1i");
    test("-1.0-0.0i", "4/3", "-8.0#1i");
    test("1.0-0.0i", "5/2", "-0.0i");
    test("1.0-0.0i", "4/3", "-0.0i");
    test("1.0i", "5/2", "2.0#1i");
    test("1.0i", "4/3", "4.0#1i");
    test("-1.0i", "5/2", "-2.0#1i");
    test("-1.0i", "4/3", "-4.0#1i");
    test("-1.0+1.0i", "5/2", "0.50#1+2.0#1i");
    test("-1.0+1.0i", "4/3", "1.0#1+8.0#1i");
    test("-2.0", "5/2", "1.0#1+4.0#1i");
    test("-2.0", "4/3", "2.0#1+8.0#1i");
    test("-2.0-0.0i", "5/2", "1.0#1-4.0#1i");
    test("-2.0-0.0i", "4/3", "2.0#1-8.0#1i");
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
    test("0.6+0.8i", "5/2", "0.0273#4+1.00#4i");
    test("0.6+0.8i", "4/3", "0.0859#4+3.25#4i");
    test("0.5-0.5i", "5/2", "-0.50#1-1.0#1i");
    test("0.5-0.5i", "4/3", "-1.0#1-2.0#1i");
    test("2.5", "5/2", "1.0#3");
    test("2.5", "4/3", "3.0#3");
    test("1.0e-30-1.0e-30i", "5/2", "-75.00#7-0.8594#7i");
    test("1.0e-30-1.0e-30i", "4/3", "-238.0#7-2.719#7i");
    test("1.0e30-1.0i", "5/2", "75.00#7-1.097e-30#7i");
    test("1.0e30-1.0i", "4/3", "240.0#7-3.451e-30#7i");
}

#[test]
fn log_base_rational_base_properties() {
    complex_float_rational_base_pair_gen().test_properties(|(x, base)| {
        let z = (&x).log_base(&base);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().log_base(&base)),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.log_base_assign(&base);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &x.log_base_rational_base_round_ref(&base, Nearest, Nearest)
                    .0
            ),
            ComparableComplexFloatRef(&z)
        );
    });
}

// Inputs for which a part of the result is extremely large or small, or extremely close to a number
// with few bits.
#[test]
fn log_base_rational_base_extreme() {
    let test = |s, base, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let base = Rational::from_str(base).unwrap();
        let (z, o_re, o_im) = x.log_base_rational_base_prec_round(&base, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-100000000i",
        "5/2",
        Floor,
        Ceiling,
        "8.8E-200000001+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/2",
        Ceiling,
        Floor,
        "9.0E-200000001+1.170E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/2",
        Down,
        Up,
        "8.8E-200000001+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/2",
        Up,
        Down,
        "9.0E-200000001+1.170E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "5/2",
        Nearest,
        Nearest,
        "8.8E-200000001+1.178E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "2.0E-199999973+4.02E-99999973i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "2.2E-199999973+4.00E-99999973i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "2.0E-199999973+4.02E-99999973i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "2.2E-199999973+4.00E-99999973i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "2.0E-199999973+4.00E-99999973i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "e.8E-200000003+1.d90E-100000002i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "f.0E-200000003+1.d88E-100000002i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "e.8E-200000003+1.d90E-100000002i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "f.0E-200000003+1.d88E-100000002i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "f.0E-200000003+1.d88E-100000002i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "5/2",
        Floor,
        Ceiling,
        "1.2E+7-1.170E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "5/2",
        Ceiling,
        Floor,
        "1.3E+7-1.178E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "5/2",
        Down,
        Up,
        "1.2E+7-1.178E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "5/2",
        Up,
        Down,
        "1.3E+7-1.170E-200000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "5/2",
        Nearest,
        Nearest,
        "1.2E+7-1.178E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "4.0E+34-4.00E-199999973i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "4.4E+34-4.02E-199999973i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "4.0E+34-4.02E-199999973i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "4.4E+34-4.00E-199999973i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "4.4E+34-4.00E-199999973i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "1.eE+5-1.d88E-200000002i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "1.fE+5-1.d90E-200000002i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "1.eE+5-1.d90E-200000002i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "1.fE+5-1.d88E-200000002i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000-1.0E-100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "1.fE+5-1.d88E-200000002i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "5/2",
        Floor,
        Ceiling,
        "1.2E+7-1.b68i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "5/2",
        Ceiling,
        Floor,
        "1.3E+7-1.b70i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "5/2",
        Down,
        Up,
        "1.2E+7-1.b70i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "5/2",
        Up,
        Down,
        "1.3E+7-1.b68i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "5/2",
        Nearest,
        Nearest,
        "1.2E+7-1.b70i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "4.0E+34-6.48E+27i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "4.4E+34-6.4aE+27i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "4.0E+34-6.4aE+27i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "4.4E+34-6.48E+27i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "4.4E+34-6.48E+27i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "1.eE+5-0.02e6i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "1.fE+5-0.02e7i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "1.eE+5-0.02e7i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "1.fE+5-0.02e6i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E+100000000i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "1.fE+5-0.02e7i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "5/2",
        Floor,
        Ceiling,
        "1.e-0.7c2i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "5/2",
        Ceiling,
        Floor,
        "1.f-0.7c4i",
        Greater,
        Less,
    );
    test("5.4-2.8i", "5/2", Down, Up, "1.e-0.7c4i", Less, Less);
    test("5.4-2.8i", "5/2", Up, Down, "1.f-0.7c2i", Greater, Greater);
    test(
        "5.4-2.8i",
        "5/2",
        Nearest,
        Nearest,
        "1.f-0.7c2i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Floor,
        Ceiling,
        "7.0E+27-1.c70E+27i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Ceiling,
        Floor,
        "7.4E+27-1.c78E+27i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Down,
        Up,
        "7.0E+27-1.c78E+27i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Up,
        Down,
        "7.4E+27-1.c70E+27i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1298074214633706907132624082305025/1298074214633706907132624082305024",
        Nearest,
        Nearest,
        "7.0E+27-1.c70E+27i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Floor,
        Ceiling,
        "0.034-0.00d20i",
        Less,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Ceiling,
        Floor,
        "0.036-0.00d24i",
        Greater,
        Less,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Down,
        Up,
        "0.034-0.00d24i",
        Less,
        Less,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Up,
        Down,
        "0.036-0.00d20i",
        Greater,
        Greater,
    );
    test(
        "5.4-2.8i",
        "1606938044258990275541962092341162602522202993782792835301376",
        Nearest,
        Nearest,
        "0.034-0.00d20i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        "4",
        Floor,
        Ceiling,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        "4",
        Ceiling,
        Floor,
        "1.9+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-100000000i",
        "4",
        Down,
        Up,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        "4",
        Up,
        Down,
        "1.9+1.710E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-100000000i",
        "4",
        Nearest,
        Nearest,
        "1.8+1.718E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        "5/2",
        Floor,
        Ceiling,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        "5/2",
        Ceiling,
        Floor,
        "2.6+2.2eE-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-100000000i",
        "5/2",
        Down,
        Up,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0+1.0E-100000000i",
        "5/2",
        Up,
        Down,
        "2.6+2.2eE-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0+1.0E-100000000i",
        "5/2",
        Nearest,
        Nearest,
        "2.4+2.2fE-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        "4",
        Floor,
        Ceiling,
        "1.8-1.710E-100000001i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        "4",
        Ceiling,
        Floor,
        "1.9-1.718E-100000001i",
        Greater,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        "4",
        Down,
        Up,
        "1.8-1.718E-100000001i",
        Less,
        Less,
    );
    test(
        "8.0-1.0E-100000000i",
        "4",
        Up,
        Down,
        "1.9-1.710E-100000001i",
        Greater,
        Greater,
    );
    test(
        "8.0-1.0E-100000000i",
        "4",
        Nearest,
        Nearest,
        "1.8-1.718E-100000001i",
        Less,
        Less,
    );
}

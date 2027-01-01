// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::gamma::traits::{Gamma, GammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_gamma_part_precs_and_rms_gen, complex_float_gamma_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_gamma_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Floor,
        Ceiling,
        "0.016#1+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.031#1+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.016#1+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.031#1+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.031#1+0.0078#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.016#1+0.0073903993359179798517092420424486#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.031#1+0.0073903993359179798517092420424424#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.016#1+0.0073903993359179798517092420424486#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.031#1+0.0073903993359179798517092420424424#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031#1+0.0073903993359179798517092420424486#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.028761791710712880751430697711567#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.028761791710712880751430697711591#100+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.028761791710712880751430697711567#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.028761791710712880751430697711591#100+0.0039#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.028761791710712880751430697711567#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.028761774#20+0.0073903993359179807#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.028761804#20+0.0073903993359179798#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.028761774#20+0.0073903993359179807#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.028761804#20+0.0073903993359179798#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.028761804#20+0.0073903993359179798#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "NaN+NaN*i",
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+1.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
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
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.0000#10-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.15503#10-0.500#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.15503#10+0.484#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.17163#10+0.312#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.17163#10-0.328#5i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.13379#10-0.0977#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.81836#10+0.750#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "-3.5430#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0052261#10-0.180#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.49707#10-0.469#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.70898#10-0.242#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.11230#10-0.328#5i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.027557#10-0.0664#5i",
        Greater,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.016144#10-0.0273#5i",
        Greater,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.011292#10+0.00635#5i",
        Less,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("2.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0099030#10-0.0781#5i",
        Greater,
        Less,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0099030#10+0.0742#5i",
        Greater,
        Less,
    );
    test(
        "0.5+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.021454#10+0.00684#5i",
        Greater,
        Less,
    );
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0010681#10+0.00732#5i",
        Greater,
        Less,
    );
    test(
        "1.0+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.4375-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574#10",
        Less,
        Equal,
    );
    test(
        "1.46875-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10+1.82e-10#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "-0.42285#10+9.66e9#5i",
        Less,
        Less,
    );
    test(
        "-7.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.5430#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-3.5430#10",
        Greater,
        Equal,
    );
    test(
        "-1.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.3633#10",
        Greater,
        Equal,
    );
    test(
        "-1.625+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.3320#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.7422#10",
        Greater,
        Equal,
    );
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0039#10",
        Greater,
        Equal,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.8495e-13#10-6.82e-13#5i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.7386e30#10+5.39e30#5i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "-4.3755e-33#10-4.43e-33#5i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.5363e-16#10+1.17e-15#5i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1165e362#10+7.32e361#5i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "4.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("5.0", 20, 20, Exact, Exact, "24.000000#20", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_gamma_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.gamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().gamma_prec(prec_re, prec_im),
                x.gamma_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        "0.031#1+0.0078#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.031#1+0.0073903993359179798517092420424486#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.028761791710712880751430697711567#100+0.0078#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.028761804#20+0.0073903993359179798#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("1.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0i", 10, 5, "-0.15503#10-0.500#5i", Less, Less);
    test("-1.0i", 10, 5, "-0.15503#10+0.500#5i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "-0.17163#10+0.328#5i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-0.17163#10-0.328#5i", Less, Less);
    test("-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "0.13379#10-0.0977#5i", Less, Less);
    test("2.0", 10, 5, "1.0000#10", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.81836#10+0.750#5i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "5.0075e29#10+4.95e29#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, "-3.5430#10-0.0i", Greater, Equal);
    test("3.0+4.0i", 10, 5, "0.0052261#10-0.172#5i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.49707#10-0.453#5i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.70898#10-0.234#5i", Greater, Greater);
    test("2.0-2.0i", 10, 5, "0.11230#10-0.328#5i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "0.027557#10-0.0664#5i", Greater, Less);
    test("2.5i", 10, 5, "0.016144#10-0.0264#5i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "0.011292#10+0.00635#5i", Less, Less);
    test("Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "-0.0i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("2.0i", 10, 5, "0.0099030#10-0.0742#5i", Greater, Greater);
    test("-2.0i", 10, 5, "0.0099030#10+0.0742#5i", Greater, Less);
    test("0.5+3.0i", 10, 5, "0.021454#10+0.00684#5i", Greater, Less);
    test("-0.5-3.0i", 10, 5, "0.0010681#10+0.00732#5i", Greater, Less);
    test("1.0+0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.4375-0.0i", 10, 5, "0.88574#10", Less, Equal);
    test("1.46875-0.0i", 10, 5, "0.88574#10-0.0i", Greater, Equal);
    test("1.453125+0.0i", 10, 5, "0.88574#10-0.0i", Greater, Equal);
    test("2.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        "2.0000#10+1.82e-10#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        "-0.42285#10+1.02e10#5i",
        Less,
        Greater,
    );
    test("-7.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "-3.5430#10-0.0i", Greater, Equal);
    test("-0.5-0.0i", 10, 5, "-3.5430#10", Greater, Equal);
    test("-1.5+0.0i", 10, 5, "2.3633#10", Greater, Equal);
    test("-1.625+0.0i", 10, 5, "2.3320#10-0.0i", Less, Equal);
    test("-2.25-0.0i", 10, 5, "-1.7422#10", Greater, Equal);
    test("-2.75+0.0i", 10, 5, "-1.0039#10", Greater, Equal);
    test(
        "-10.0+5.0i",
        10,
        5,
        "-4.8495e-13#10-6.54e-13#5i",
        Greater,
        Greater,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        "3.7386e30#10+5.70e30#5i",
        Greater,
        Greater,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        "-4.3755e-33#10-4.43e-33#5i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        "-4.5363e-16#10+1.22e-15#5i",
        Less,
        Greater,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        "1.1165e362#10+7.32e361#5i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", 10, 5, "0.0", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_gamma_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.gamma_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().gamma_round(rm_re, rm_im),
            x.gamma_round_ref(rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "0.02876179153#27+0.007390399347#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.02876179176#27+0.007390399289#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.02876179153#27+0.007390399347#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.02876179176#27+0.007390399289#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.02876179176#27+0.007390399347#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", Nearest, Floor, "-Infinity-0.0i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "-Infinity", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-1.0", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0i", Nearest, Floor, "-0.12#1-0.50#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "-0.12#1+0.25#1i", Greater, Less);
    test(
        "-1.0+1.0i",
        Nearest,
        Floor,
        "-0.12#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        Nearest,
        Floor,
        "-0.12#1-0.50#1i",
        Greater,
        Less,
    );
    test("-2.0", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0+1.0i", Nearest, Floor, "0.12#1-0.12#1i", Less, Less);
    test("2.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.50#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "5.001e29#7+5.001e29#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-4.0#1-0.0i", Less, Equal);
    test(
        "3.0+4.0i",
        Nearest,
        Floor,
        "0.0059#2-0.19#2i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.500#4-0.469#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "-0.688#4-0.250#4i",
        Greater,
        Less,
    );
    test("2.0-2.0i", Nearest, Floor, "0.12#1-0.50#1i", Greater, Less);
    test(
        "-1.5-1.5i",
        Nearest,
        Floor,
        "0.031#2-0.094#2i",
        Greater,
        Less,
    );
    test("2.5i", Nearest, Floor, "0.016#3-0.027#3i", Less, Less);
    test(
        "-0.0-3.0i",
        Nearest,
        Floor,
        "0.012#2+0.0059#2i",
        Greater,
        Less,
    );
    test("Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-1.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("2.0i", Nearest, Floor, "0.0078#1-0.12#1i", Less, Less);
    test("-2.0i", Nearest, Floor, "0.0078#1+0.062#1i", Less, Less);
    test(
        "0.5+3.0i",
        Nearest,
        Floor,
        "0.023#2+0.0059#2i",
        Greater,
        Less,
    );
    test(
        "-0.5-3.0i",
        Nearest,
        Floor,
        "0.00098#2+0.0059#2i",
        Less,
        Less,
    );
    test("1.0+0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.4375-0.0i", Nearest, Floor, "0.875#5", Less, Equal);
    test(
        "1.46875-0.0i",
        Nearest,
        Floor,
        "0.891#6-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        Nearest,
        Floor,
        "0.8828#7-0.0i",
        Less,
        Equal,
    );
    test("2.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        Nearest,
        Floor,
        "2.000#7+1.837e-10#7i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        Nearest,
        Floor,
        "-0.4219#7+9.932e9#7i",
        Greater,
        Less,
    );
    test("-7.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.0i", Nearest, Floor, "-4.0#1-0.0i", Less, Equal);
    test("-0.5-0.0i", Nearest, Floor, "-4.0#1", Less, Equal);
    test("-1.5+0.0i", Nearest, Floor, "2.0#2", Less, Equal);
    test("-1.625+0.0i", Nearest, Floor, "2.25#4-0.0i", Less, Equal);
    test("-2.25-0.0i", Nearest, Floor, "-1.75#4", Less, Equal);
    test("-2.75+0.0i", Nearest, Floor, "-1.00#4", Greater, Equal);
    test(
        "-10.0+5.0i",
        Nearest,
        Floor,
        "-4.5e-13#3-6.8e-13#3i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        Nearest,
        Floor,
        "3.80e30#4+5.07e30#4i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        Nearest,
        Floor,
        "-4.381e-33#7-4.381e-33#7i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        Nearest,
        Floor,
        "-4.44e-16#4+1.11e-15#4i",
        Greater,
        Less,
    );
    test(
        "200.0-100.0i",
        Nearest,
        Floor,
        "1.12e362#5+7.32e361#5i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("4.0-Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec(0, 10);
}

#[test]
#[should_panic]
fn gamma_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn gamma_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn gamma_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec(10, 0);
}

#[test]
#[should_panic]
fn gamma_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn gamma_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn gamma_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_round(Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn gamma_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_round(Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn gamma_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.gamma_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gamma_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.real.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .gamma_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 {
        // - agrees with the real function on the real axis
        let (y, o) = x.real.gamma_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real.is_nan(), y.is_nan());
        assert_eq!(o_re, o);
        if !y.is_nan() {
            assert_eq!(z.real, y);
            assert_eq!(z.imaginary, 0u32);
        }
        assert_eq!(o_im, Equal);
    }
    if x.real.lt_abs(&1000000u32) && x.imaginary.lt_abs(&1000000u32) && x != 0u32 {
        // - agrees with `ComplexBigExponentFloat`, if there is no overflow or underflow
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        if !z.real.is_nan() {
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn gamma_prec_round_properties() {
    complex_float_gamma_part_precs_and_rms_gen().test_properties(gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.gamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().gamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.gamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gamma_prec_properties() {
    complex_float_part_precs_gen().test_properties(gamma_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.gamma_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.gamma_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [x.clone().gamma_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.gamma_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn gamma_round_properties() {
    complex_float_gamma_rms_gen().test_properties(gamma_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn gamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.gamma_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long for some of the inputs that are very large.
        if !s.contains("E+") {
            oracle_row!(
                "azurite",
                "az_complex_float",
                "({:#x}).gamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
                ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
                ComparableComplexFloatRef(&z)
            );
        }
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-8000000",
        Floor,
        Ceiling,
        "f.8E+7999999-0.0i",
        Less,
        Equal,
    );
    test(
        "1.0E-8000000",
        Ceiling,
        Floor,
        "1.0E+8000000-0.0i",
        Greater,
        Equal,
    );
    test("1.0E-8000000", Down, Up, "f.8E+7999999-0.0i", Less, Equal);
    test(
        "1.0E-8000000",
        Up,
        Down,
        "1.0E+8000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-8000000",
        Nearest,
        Nearest,
        "1.0E+8000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0E-8000000",
        Floor,
        Ceiling,
        "-1.1E+8000000-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.0E-8000000",
        Ceiling,
        Floor,
        "-1.0E+8000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0E-8000000",
        Down,
        Up,
        "-1.0E+8000000-0.0i",
        Greater,
        Equal,
    );
    test("-1.0E-8000000", Up, Down, "-1.1E+8000000-0.0i", Less, Equal);
    test(
        "-1.0E-8000000",
        Nearest,
        Nearest,
        "-1.0E+8000000-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.98-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.90-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000i",
        Down,
        Up,
        "-0.90-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000i",
        Up,
        Down,
        "-0.98-f.fcE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.90-1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "7.cE+7999999-7.feE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "8.0E+7999999-8.00E+7999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Down,
        Up,
        "7.cE+7999999-8.00E+7999999i",
        Less,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Up,
        Down,
        "8.0E+7999999-7.feE+7999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "8.0E+7999999-8.00E+7999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Floor,
        Ceiling,
        "-5.8E+7999999-1.c68E+7999998i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Ceiling,
        Floor,
        "-5.4E+7999999-1.c70E+7999998i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Down,
        Up,
        "-5.4E+7999999-1.c70E+7999998i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Up,
        Down,
        "-5.8E+7999999-1.c68E+7999998i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+1.0E-8000001i",
        Nearest,
        Nearest,
        "-5.4E+7999999-1.c70E+7999998i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Floor,
        Ceiling,
        "5.0E+7999997+2.4aE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Ceiling,
        Floor,
        "5.4E+7999997+2.49E+7999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Down,
        Up,
        "5.0E+7999997+2.4aE+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Up,
        Down,
        "5.4E+7999997+2.49E+7999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000001-7.0E-8000000i",
        Nearest,
        Nearest,
        "5.4E+7999997+2.49E+7999999i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.f8-9.3cE-8000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.0-9.40E-8000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Down,
        Up,
        "0.f8-9.40E-8000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Up,
        Down,
        "1.0-9.3cE-8000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0-9.3cE-8000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.f8+6.c4E-8000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.0+6.c2E-8000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Down,
        Up,
        "0.f8+6.c4E-8000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-8000000i",
        Up,
        Down,
        "1.0+6.c2E-8000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.0+6.c4E-8000001i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "2.cE+2-5.44E-7999998i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "2.eE+2-5.46E-7999998i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Down,
        Up,
        "2.cE+2-5.46E-7999998i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-8000000i",
        Up,
        Down,
        "2.eE+2-5.44E-7999998i",
        Greater,
        Greater,
    );
    test(
        "7.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "2.cE+2-5.44E-7999998i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.70+1.000E+8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.6c+f.fcE+7999999i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-8000000i",
        Down,
        Up,
        "-0.6c+1.000E+8000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-8000000i",
        Up,
        Down,
        "-0.70+f.fcE+7999999i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.6c+1.000E+8000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Floor,
        Ceiling,
        "-0.70+5.56E+7999999i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Ceiling,
        Floor,
        "-0.6c+5.54E+7999999i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Down,
        Up,
        "-0.6c+5.56E+7999999i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-8000000i",
        Up,
        Down,
        "-0.70+5.54E+7999999i",
        Less,
        Less,
    );
    test(
        "-1.0+3.0E-8000000i",
        Nearest,
        Nearest,
        "-0.6c+5.56E+7999999i",
        Greater,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.74+8.00E+7999999i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.78+7.feE+7999999i",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-8000000i",
        Down,
        Up,
        "0.74+8.00E+7999999i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-8000000i",
        Up,
        Down,
        "0.78+7.feE+7999999i",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.78+8.00E+7999999i",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.36+2.abE+7999999i",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.34+2.aaE+7999999i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-8000000i",
        Down,
        Up,
        "-0.34+2.abE+7999999i",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-8000000i",
        Up,
        Down,
        "-0.36+2.aaE+7999999i",
        Less,
        Less,
    );
    test(
        "-3.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.36+2.abE+7999999i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.c-3.7aE-8000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.d-3.7bE-8000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Down,
        Up,
        "1.c-3.7bE-8000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-8000000i",
        Up,
        Down,
        "1.d-3.7aE-8000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.c-3.7bE-8000000i",
        Less,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "-3.a-2.11E-8000001i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "-3.8-2.12E-8000001i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Down,
        Up,
        "-3.8-2.12E-8000001i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Up,
        Down,
        "-3.a-2.11E-8000001i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "-3.8-2.12E-8000001i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.000e8-1.e80E-8000003i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.000f0-1.e88E-8000003i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-8000000i",
        Down,
        Up,
        "0.000e8-1.e88E-8000003i",
        Less,
        Less,
    );
    test(
        "-7.8-1.0E-8000000i",
        Up,
        Down,
        "0.000f0-1.e80E-8000003i",
        Greater,
        Greater,
    );
    test(
        "-7.8-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.000e8-1.e80E-8000003i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.e0+5.e6E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.e8+5.e4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Down,
        Up,
        "0.e0+5.e6E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Up,
        Down,
        "0.e8+5.e4E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.e0+5.e6E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Floor,
        Ceiling,
        "0.e0-7.d0E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Ceiling,
        Floor,
        "0.e8-7.d2E-8000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Down,
        Up,
        "0.e0-7.d2E-8000014i",
        Less,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Up,
        Down,
        "0.e8-7.d0E-8000014i",
        Greater,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-8000000i",
        Nearest,
        Nearest,
        "0.e0-7.d0E-8000014i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Floor,
        Ceiling,
        "-0.28-0.7f6i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0i",
        Ceiling,
        Floor,
        "-0.26-0.7f8i",
        Greater,
        Less,
    );
    test("1.0E-8000000+1.0i", Down, Up, "-0.26-0.7f8i", Greater, Less);
    test("1.0E-8000000+1.0i", Up, Down, "-0.28-0.7f6i", Less, Greater);
    test(
        "1.0E-8000000+1.0i",
        Nearest,
        Nearest,
        "-0.28-0.7f8i",
        Less,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Floor,
        Ceiling,
        "1.fE+5-1.ff8E+5i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Ceiling,
        Floor,
        "2.0E+5-2.00E+5i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Down,
        Up,
        "1.fE+5-2.00E+5i",
        Less,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Up,
        Down,
        "2.0E+5-1.ff8E+5i",
        Greater,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Nearest,
        Nearest,
        "2.0E+5-2.00E+5i",
        Greater,
        Less,
    );
    test("0.000004i", Floor, Ceiling, "-0.98-3.ffE+5i", Less, Greater);
    test("0.000004i", Ceiling, Floor, "-0.90-4.00E+5i", Greater, Less);
    test("0.000004i", Down, Up, "-0.90-4.00E+5i", Greater, Less);
    test("0.000004i", Up, Down, "-0.98-3.ffE+5i", Less, Greater);
    test(
        "0.000004i",
        Nearest,
        Nearest,
        "-0.90-4.00E+5i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0i",
        Floor,
        Ceiling,
        "-0.28-0.7f6i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0i",
        Ceiling,
        Floor,
        "-0.26-0.7f8i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0i", Down, Up, "-0.26-0.7f8i", Greater, Less);
    test("1.0E-10+1.0i", Up, Down, "-0.28-0.7f6i", Less, Greater);
    test("1.0E-10+1.0i", Nearest, Nearest, "-0.28-0.7f8i", Less, Less);
    test(
        "1.0E+268435000+1.0i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000+1.0E-268435000i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Floor,
        Ceiling,
        "7.cE+268435455-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Down,
        Up,
        "7.cE+268435455-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Up,
        Down,
        "Infinity-7.feE+268435455i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435000-1.0E-8000000i",
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0i",
        Ceiling,
        Floor,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0i",
        Up,
        Down,
        "-1.0E-268435456",
        Less,
        Less,
    );
    test(
        "-1.0E+268435000+1.0i",
        Nearest,
        Nearest,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+268435000+1.0E-268435000i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+100+1.0E+90i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100+1.0E+90i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0E+100+1.0E+90i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-1.0E+100+3.0E+90i", Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "-1.0E+100+3.0E+90i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Up,
        Down,
        "-1.0E-268435456",
        Less,
        Less,
    );
    test(
        "-1.0E+100+3.0E+90i",
        Nearest,
        Nearest,
        "-0.0",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+100i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0+1.0E+100i", Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "1.0+1.0E+100i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("1.0+1.0E+100i", Up, Down, "-1.0E-268435456", Less, Less);
    test("1.0+1.0E+100i", Nearest, Nearest, "-0.0", Greater, Less);
    test(
        "1.0E+100i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E+100i", Ceiling, Floor, "1.0E-268435456", Greater, Less);
    test("1.0E+100i", Down, Up, "1.000E-268435456i", Less, Greater);
    test("1.0E+100i", Up, Down, "1.0E-268435456", Greater, Less);
    test("1.0E+100i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "a.0E+20+3.0i",
        Floor,
        Ceiling,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Down,
        Up,
        "-7.cE+268435455-Infinity*i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Up,
        Down,
        "-Infinity-7.feE+268435455i",
        Less,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Less,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Floor,
        Ceiling,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Ceiling,
        Floor,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Down,
        Up,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Up,
        Down,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Floor,
        Ceiling,
        "0.e0-0.0i",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Ceiling,
        Floor,
        "0.e8-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Down,
        Up,
        "0.e0-0.0i",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Up,
        Down,
        "0.e8-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18+0.0i",
        Nearest,
        Nearest,
        "0.e0-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Floor,
        Ceiling,
        "-3.a",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Ceiling,
        Floor,
        "-3.8",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Down,
        Up,
        "-3.8",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Up,
        Down,
        "-3.a",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8+0.0i",
        Nearest,
        Nearest,
        "-3.8",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Floor,
        Ceiling,
        "2.4-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Ceiling,
        Floor,
        "2.6-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Down,
        Up,
        "2.4-0.0i",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Up,
        Down,
        "2.6-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2+0.0i",
        Nearest,
        Nearest,
        "2.4-0.0i",
        Less,
        Equal,
    );
    test("-28.4+0.0i", Floor, Ceiling, "-3.4E-40-0.0i", Less, Equal);
    test(
        "-28.4+0.0i",
        Ceiling,
        Floor,
        "-3.2E-40-0.0i",
        Greater,
        Equal,
    );
    test("-28.4+0.0i", Down, Up, "-3.2E-40-0.0i", Greater, Equal);
    test("-28.4+0.0i", Up, Down, "-3.4E-40-0.0i", Less, Equal);
    test(
        "-28.4+0.0i",
        Nearest,
        Nearest,
        "-3.2E-40-0.0i",
        Greater,
        Equal,
    );
    test("30.8+0.0i", Floor, Ceiling, "1.1E+50", Less, Equal);
    test("30.8+0.0i", Ceiling, Floor, "1.2E+50", Greater, Equal);
    test("30.8+0.0i", Down, Up, "1.1E+50", Less, Equal);
    test("30.8+0.0i", Up, Down, "1.2E+50", Greater, Equal);
    test("30.8+0.0i", Nearest, Nearest, "1.2E+50", Greater, Equal);
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Floor,
        Ceiling,
        "0.e0",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Ceiling,
        Floor,
        "0.e8",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Down,
        Up,
        "0.e0",
        Less,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Up,
        Down,
        "0.e8",
        Greater,
        Equal,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18-0.0i",
        Nearest,
        Nearest,
        "0.e0",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Floor,
        Ceiling,
        "-3.a-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Ceiling,
        Floor,
        "-3.8-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Down,
        Up,
        "-3.8-0.0i",
        Greater,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Up,
        Down,
        "-3.a-0.0i",
        Less,
        Equal,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8-0.0i",
        Nearest,
        Nearest,
        "-3.8-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Floor,
        Ceiling,
        "2.4",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Ceiling,
        Floor,
        "2.6",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Down,
        Up,
        "2.4",
        Less,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Up,
        Down,
        "2.6",
        Greater,
        Equal,
    );
    test(
        "-1.92d0cbc289d4a12262d144a30e3ebeec2e41697ab4d99b825e2-0.0i",
        Nearest,
        Nearest,
        "2.4",
        Less,
        Equal,
    );
    test("-28.4-0.0i", Floor, Ceiling, "-3.4E-40", Less, Equal);
    test("-28.4-0.0i", Ceiling, Floor, "-3.2E-40", Greater, Equal);
    test("-28.4-0.0i", Down, Up, "-3.2E-40", Greater, Equal);
    test("-28.4-0.0i", Up, Down, "-3.4E-40", Less, Equal);
    test("-28.4-0.0i", Nearest, Nearest, "-3.2E-40", Greater, Equal);
    test("30.8-0.0i", Floor, Ceiling, "1.1E+50-0.0i", Less, Equal);
    test("30.8-0.0i", Ceiling, Floor, "1.2E+50-0.0i", Greater, Equal);
    test("30.8-0.0i", Down, Up, "1.1E+50-0.0i", Less, Equal);
    test("30.8-0.0i", Up, Down, "1.2E+50-0.0i", Greater, Equal);
    test(
        "30.8-0.0i",
        Nearest,
        Nearest,
        "1.2E+50-0.0i",
        Greater,
        Equal,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Floor,
        Ceiling,
        "1.dE+311-3.6fE+310i",
        Less,
        Greater,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Ceiling,
        Floor,
        "1.eE+311-3.70E+310i",
        Greater,
        Less,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Down,
        Up,
        "1.dE+311-3.70E+310i",
        Less,
        Less,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Up,
        Down,
        "1.eE+311-3.6fE+310i",
        Greater,
        Greater,
    );
    test(
        "4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        Nearest,
        "1.dE+311-3.6fE+310i",
        Less,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "-4.0E+17+8.478199b5d909d0cE+18i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
}

#[test]
fn test_gamma() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.gamma_assign();
        for z in [x.clone().gamma(), (&x).gamma(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        "0.02876179176#27+0.007390399347#27i",
    );
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "0.0");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "NaN+NaN*i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN+NaN*i");
    test("-Infinity-0.0i", "NaN+NaN*i");
    test("-Infinity+1.0i", "0.0");
    test("-Infinity-Infinity*i", "-0.0i");
    test("0.0", "Infinity-0.0i");
    test("-0.0", "-Infinity-0.0i");
    test("-0.0i", "Infinity");
    test("-0.0-0.0i", "-Infinity");
    test("1.0", "1.0#1-0.0i");
    test("1.0-0.0i", "1.0#1");
    test("-1.0", "NaN+NaN*i");
    test("-1.0-0.0i", "NaN+NaN*i");
    test("1.0i", "-0.12#1-0.50#1i");
    test("-1.0i", "-0.12#1+0.50#1i");
    test("-1.0+1.0i", "-0.12#1+0.25#1i");
    test("-1.0-1.0i", "-0.12#1-0.25#1i");
    test("-2.0", "NaN+NaN*i");
    test("-2.0-0.0i", "NaN+NaN*i");
    test("-3.0-0.0i", "NaN+NaN*i");
    test("-2.0+1.0i", "0.12#1-0.12#1i");
    test("2.0", "1.0#1");
    test("0.5-0.5i", "1.0#1+1.0#1i");
    test("-0.5", "-4.0#1-0.0i");
    test("3.0+4.0i", "0.0059#2-0.19#2i");
    test("0.6+0.8i", "0.500#4-0.469#4i");
    test("-0.4+0.8i", "-0.688#4-0.234#4i");
    test("2.0-2.0i", "0.12#1-0.25#1i");
    test("-1.5-1.5i", "0.031#2-0.062#2i");
    test("2.5i", "0.016#3-0.027#3i");
    test("-0.0-3.0i", "0.012#2+0.0059#2i");
    test("Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-1.0i", "-0.0i");
    test("2.0+Infinity*i", "0.0");
    test("-2.0-Infinity*i", "-0.0i");
    test("-Infinity+Infinity*i", "0.0");
    test("2.0i", "0.0078#1-0.062#1i");
    test("-2.0i", "0.0078#1+0.062#1i");
    test("0.5+3.0i", "0.023#2+0.0078#2i");
    test("-0.5-3.0i", "0.00098#2+0.0078#2i");
    test("1.0+0.0i", "1.0#1-0.0i");
    test("1.4375-0.0i", "0.875#5");
    test("1.46875-0.0i", "0.891#6-0.0i");
    test("1.453125+0.0i", "0.8828#7-0.0i");
    test("2.0-0.0i", "1.0#1-0.0i");
    test("-7.0-0.0i", "NaN+NaN*i");
    test("-0.5+0.0i", "-4.0#1-0.0i");
    test("-0.5-0.0i", "-4.0#1");
    test("-1.5+0.0i", "2.0#2");
    test("-1.625+0.0i", "2.25#4-0.0i");
    test("-2.25-0.0i", "-1.75#4");
    test("-2.75+0.0i", "-1.00#4");
    test("-10.0+5.0i", "-4.5e-13#3-6.8e-13#3i");
    test("30.0+4.0i", "3.80e30#4+5.70e30#4i");
    test("-30.25+0.125i", "-4.381e-33#7-4.381e-33#7i");
    test("4.0+30.0i", "-4.44e-16#4+1.22e-15#4i");
    test("200.0-100.0i", "1.12e362#5+7.32e361#5i");
    test("-Infinity+4.0i", "0.0");
    test("4.0-Infinity*i", "-0.0i");
    test("Infinity-Infinity*i", "NaN+NaN*i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_helper(x: ComplexFloat) {
    let z = (&x).gamma();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.gamma_assign();
    for z_alt in [x.clone().gamma(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.gamma_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn gamma_properties() {
    complex_float_gen().test_properties(gamma_helper);
}

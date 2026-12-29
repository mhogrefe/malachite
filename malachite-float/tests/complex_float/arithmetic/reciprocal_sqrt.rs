// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, ReciprocalSqrt, ReciprocalSqrtAssign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_12, complex_float_part_precs_gen,
    complex_float_rms_gen_var_11,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_reciprocal_sqrt_prec_round() {
    let test = |s,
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
            z_alt.reciprocal_sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.reciprocal_sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        1,
        1,
        Floor,
        Ceiling,
        "0.25#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25#1+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50#1+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25#1+0.40043779213180307268500018080738#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50#1+0.40043779213180307268500018080699#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25#1+0.40043779213180307268500018080738#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50#1+0.40043779213180307268500018080699#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1+0.40043779213180307268500018080738#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.45254157715740138406011620935209#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.45254157715740138406011620935248#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.45254157715740138406011620935209#100+0.50#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.45254157715740138406011620935248#100+0.25#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.45254157715740138406011620935248#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.45254135#20+0.40043779213180308#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.45254183#20+0.40043779213180303#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.45254135#20+0.40043779213180308#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.45254183#20+0.40043779213180303#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.45254135#20+0.40043779213180308#53i",
        Less,
        Greater,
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
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("NaN-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", 10, 5, Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "-Infinity*i", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.0000#10-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.00#5i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "1.00#5i", Equal, Equal);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10-0.719#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.70703#10+0.688#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.32178#10-0.781#5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.32178#10+0.750#5i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.719#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "0.688#5i", Equal, Less);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "0.562#5i", Equal, Less);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15356#10-0.656#5i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.70703#10-0.0i", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0996#10+0.453#5i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "9.9920e-16#10+4.82e-46#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "7.7735e14#10+3.17e14#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.44#5i", Equal, Less);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.39990#10-0.203#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.88574#10-0.438#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.55176#10-0.906#5i",
        Greater,
        Less,
    );
    test(
        "4.0",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.500#5i",
        Equal,
        Equal,
    );
    test(
        "-8.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10+0.250#5i",
        Equal,
        Equal,
    );
    test("-0.25", 10, 5, Nearest, Floor, "-2.00#5i", Equal, Equal);
    test(
        "0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "9.0",
        10,
        5,
        Nearest,
        Floor,
        "0.33350#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.19995#10-0.406#5i",
        Less,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "Infinity-0.0i", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-1.0#1i", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "-0.0i", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_reciprocal_sqrt_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.reciprocal_sqrt_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.reciprocal_sqrt_prec_ref(prec_re, prec_im),
                x.reciprocal_sqrt_prec(prec_re, prec_im),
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
        1,
        1,
        "0.50#1+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.50#1+0.40043779213180307268500018080738#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.45254157715740138406011620935248#100+0.50#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.45254135#20+0.40043779213180308#53i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-0.0", 10, 5, "-Infinity*i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("1.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", 10, 5, "-1.00#5i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "1.00#5i", Equal, Equal);
    test("1.0i", 10, 5, "0.70703#10-0.719#5i", Less, Less);
    test("-1.0i", 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "0.32178#10-0.781#5i", Less, Less);
    test("-1.0-1.0i", 10, 5, "0.32178#10+0.781#5i", Less, Greater);
    test("-2.0", 10, 5, "-0.719#5i", Equal, Less);
    test("-2.0-0.0i", 10, 5, "0.719#5i", Equal, Greater);
    test("-3.0-0.0i", 10, 5, "0.562#5i", Equal, Less);
    test("-2.0+1.0i", 10, 5, "0.15356#10-0.656#5i", Less, Less);
    test("2.0", 10, 5, "0.70703#10-0.0i", Less, Equal);
    test("0.5-0.5i", 10, 5, "1.0996#10+0.453#5i", Greater, Less);
    test(
        "1.0e30-1.0i",
        10,
        5,
        "9.9920e-16#10+5.04e-46#5i",
        Less,
        Greater,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "7.7735e14#10+3.17e14#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, "-1.44#5i", Equal, Less);
    test("3.0+4.0i", 10, 5, "0.39990#10-0.203#5i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.88574#10-0.438#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "0.55176#10-0.906#5i", Greater, Less);
    test("4.0", 10, 5, "0.50000#10-0.0i", Equal, Equal);
    test("2.0i", 10, 5, "0.50000#10-0.500#5i", Equal, Equal);
    test("-8.0i", 10, 5, "0.25000#10+0.250#5i", Equal, Equal);
    test("-0.25", 10, 5, "-2.00#5i", Equal, Equal);
    test("0.5i", 10, 5, "1.0000#10-1.00#5i", Equal, Equal);
    test("9.0", 10, 5, "0.33350#10-0.0i", Greater, Equal);
    test("-3.0+4.0i", 10, 5, "0.19995#10-0.406#5i", Less, Less);
}

#[test]
fn test_reciprocal_sqrt_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.reciprocal_sqrt_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.reciprocal_sqrt_round_ref(rm_re, rm_im),
            x.reciprocal_sqrt_round(rm_re, rm_im),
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
        Floor,
        Ceiling,
        "0.4525415748#27+0.4004377946#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.4525415786#27+0.4004377909#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.4525415748#27+0.4004377946#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.4525415786#27+0.4004377909#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.4525415786#27+0.4004377909#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity+NaN*i", Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("-0.0", Nearest, Floor, "-Infinity*i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "Infinity*i", Equal, Equal);
    test("1.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-1.0", Nearest, Floor, "-1.0#1i", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "1.0#1i", Equal, Equal);
    test("1.0i", Nearest, Floor, "0.50#1-1.0#1i", Less, Less);
    test("-1.0i", Nearest, Floor, "0.50#1+0.50#1i", Less, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.25#1-1.0#1i", Less, Less);
    test("-1.0-1.0i", Nearest, Floor, "0.25#1+0.50#1i", Less, Less);
    test("-2.0", Nearest, Floor, "-1.0#1i", Equal, Less);
    test("-2.0-0.0i", Nearest, Floor, "0.50#1i", Equal, Less);
    test("-3.0-0.0i", Nearest, Floor, "0.50#2i", Equal, Less);
    test("-2.0+1.0i", Nearest, Floor, "0.12#1-1.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1+0.25#1i", Less, Less);
    test(
        "1.0e30-1.0i",
        Nearest,
        Floor,
        "9.992e-16#7+4.981e-46#7i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "7.741e14#7+3.211e14#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "-2.0#1i", Equal, Less);
    test("3.0+4.0i", Nearest, Floor, "0.38#2-0.25#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "0.875#4-0.438#4i", Less, Less);
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "0.562#4-0.938#4i",
        Greater,
        Less,
    );
    test("4.0", Nearest, Floor, "0.50#1-0.0i", Equal, Equal);
    test("2.0i", Nearest, Floor, "0.50#1-0.50#1i", Equal, Equal);
    test("-8.0i", Nearest, Floor, "0.25#1+0.25#1i", Equal, Equal);
    test("-0.25", Nearest, Floor, "-2.0#1i", Equal, Equal);
    test("0.5i", Nearest, Floor, "1.0#1-1.0#1i", Equal, Equal);
    test("9.0", Nearest, Floor, "0.344#4-0.0i", Greater, Equal);
    test("-3.0+4.0i", Nearest, Floor, "0.19#2-0.50#2i", Less, Less);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_round(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_round(Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_sqrt_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_sqrt_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.reciprocal_sqrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the root for n = -2
    let (z_alt, o_re_alt, o_im_alt) = x.root_s_prec_round_ref(-2, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the reciprocal square root of a `Float`, if the input is real and positive
    if x.imaginary == 0u32 && x.real > 0u32 {
        let (real, o) = x.real.reciprocal_sqrt_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x != 0u32 && x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexFloat::reciprocal_sqrt_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with `ComplexBigExponentFloat`
        if x.imaginary != 0u32 {
            let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from(&x)
                .reciprocal_sqrt_prec_round(prec_re, prec_im, rm_re, rm_im);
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
fn reciprocal_sqrt_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_12()
        .test_properties(reciprocal_sqrt_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.reciprocal_sqrt_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().reciprocal_sqrt_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.reciprocal_sqrt_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.reciprocal_sqrt_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().reciprocal_sqrt_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn reciprocal_sqrt_prec_properties() {
    complex_float_part_precs_gen().test_properties(reciprocal_sqrt_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_sqrt_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.reciprocal_sqrt_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().reciprocal_sqrt_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.reciprocal_sqrt_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.reciprocal_sqrt_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = (&x).conjugate().reciprocal_sqrt_round(rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn reciprocal_sqrt_round_properties() {
    complex_float_rms_gen_var_11().test_properties(reciprocal_sqrt_round_helper);
}

// Inputs for which the result is extremely close to a number with few bits, and other values that
// need care.
#[test]
fn reciprocal_sqrt_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_sqrt_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-7.feE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-8.00E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "0.f8-8.00E-100000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.0-7.feE-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-8.00E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.b0-0.b50i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.b8-0.b54i",
        Greater,
        Less,
    );
    test("1.0E-100000000+1.0i", Down, Up, "0.b0-0.b54i", Less, Less);
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.b8-0.b50i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.b8-0.b50i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE-100000001+1.000i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0E-100000001+0.ffci",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Down,
        Up,
        "7.cE-100000001+1.000i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Up,
        Down,
        "8.0E-100000001+0.ffci",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E-100000001+1.000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Floor,
        Ceiling,
        "0.b0+0.b54i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Ceiling,
        Floor,
        "0.b8+0.b50i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0i",
        Down,
        Up,
        "0.b0+0.b54i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0i",
        Up,
        Down,
        "0.b8+0.b50i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0i",
        Nearest,
        Nearest,
        "0.b8+0.b50i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "c.0E+49999999-5.26E+49999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "c.8E+49999999-5.28E+49999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "c.0E+49999999-5.28E+49999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "c.8E+49999999-5.26E+49999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "c.8E+49999999-5.26E+49999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "b.0E+49999999-b.50E+49999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "b.8E+49999999-b.54E+49999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "b.0E+49999999-b.54E+49999999i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "b.8E+49999999-b.50E+49999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "b.8E+49999999-b.50E+49999999i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "b.0E+49999999-b.50E+49999999i",
        Less,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "b.8E+49999999-b.54E+49999999i",
        Greater,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Down,
        Up,
        "b.0E+49999999-b.54E+49999999i",
        Less,
        Less,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Up,
        Down,
        "b.8E+49999999-b.50E+49999999i",
        Greater,
        Greater,
    );
    test(
        "-8.0E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "b.8E+49999999-b.50E+49999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-50000001-7.feE-150000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-50000000-8.00E-150000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "f.8E-50000001-8.00E-150000001i",
        Less,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Up,
        Down,
        "1.0E-50000000-7.feE-150000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-50000000-8.00E-150000001i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.cE-100000001-0.b50i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.eE-100000001-0.b54i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Down,
        Up,
        "2.cE-100000001-0.b54i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0E-100000000i",
        Up,
        Down,
        "2.eE-100000001-0.b50i",
        Greater,
        Greater,
    );
    test(
        "-2.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.eE-100000001-0.b50i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.cE-100000001-0.ffci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0E-100000001-1.000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Down,
        Up,
        "7.cE-100000001-1.000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-100000000i",
        Up,
        Down,
        "8.0E-100000001-0.ffci",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0E-100000001-1.000i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", Floor, Ceiling, "0.50-0.c6ci", Less, Greater);
    test("-1.0+1.0i", Ceiling, Floor, "0.54-0.c70i", Greater, Less);
    test("-1.0+1.0i", Down, Up, "0.50-0.c70i", Less, Less);
    test("-1.0+1.0i", Up, Down, "0.54-0.c6ci", Greater, Greater);
    test("-1.0+1.0i", Nearest, Nearest, "0.54-0.c70i", Greater, Less);
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "c.0E+134217727-5.26E+134217727i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "c.8E+134217727-5.28E+134217727i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "c.0E+134217727-5.28E+134217727i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "c.8E+134217727-5.26E+134217727i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "c.8E+134217727-5.26E+134217727i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-268435456i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-268435456i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "b.0E+134217727-b.50E+134217727i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "b.8E+134217727-b.54E+134217727i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "b.0E+134217727-b.54E+134217727i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456i",
        Up,
        Down,
        "b.8E+134217727-b.50E+134217727i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "b.8E+134217727-b.50E+134217727i",
        Greater,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Floor,
        Ceiling,
        "1.2E-134217728+7.caE-134217729i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Ceiling,
        Floor,
        "1.3E-134217728+7.c8E-134217729i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Down,
        Up,
        "1.2E-134217728+7.caE-134217729i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Up,
        Down,
        "1.3E-134217728+7.c8E-134217729i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455-7.0E+268435455i",
        Nearest,
        Nearest,
        "1.3E-134217728+7.c8E-134217729i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "-1.830E-134217728i",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.838E-134217728i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "-1.838E-134217728i",
        Less,
        Less,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "1.0E-268435456-1.830E-134217728i",
        Greater,
        Greater,
    );
    test(
        "-7.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "-1.830E-134217728i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Floor,
        Ceiling,
        "3.eE-134217728-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Ceiling,
        Floor,
        "4.0E-134217728-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Down,
        Up,
        "3.eE-134217728-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Up,
        Down,
        "4.0E-134217728-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E+268435455+1.0E-268435456i",
        Nearest,
        Nearest,
        "4.0E-134217728-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0000001-0.0000001i",
        Floor,
        Ceiling,
        "0.f8+8.00E-8i",
        Less,
        Greater,
    );
    test(
        "1.0000001-0.0000001i",
        Ceiling,
        Floor,
        "1.0+7.feE-8i",
        Greater,
        Less,
    );
    test(
        "1.0000001-0.0000001i",
        Down,
        Up,
        "0.f8+8.00E-8i",
        Less,
        Greater,
    );
    test(
        "1.0000001-0.0000001i",
        Up,
        Down,
        "1.0+7.feE-8i",
        Greater,
        Less,
    );
    test(
        "1.0000001-0.0000001i",
        Nearest,
        Nearest,
        "1.0+8.00E-8i",
        Greater,
        Greater,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Floor,
        Ceiling,
        "0.50+0.c70i",
        Less,
        Greater,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Ceiling,
        Floor,
        "0.54+0.c6ci",
        Greater,
        Less,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Down,
        Up,
        "0.50+0.c70i",
        Less,
        Greater,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Up,
        Down,
        "0.54+0.c6ci",
        Greater,
        Less,
    );
    test(
        "-0.ffffffe-1.0000002i",
        Nearest,
        Nearest,
        "0.54+0.c70i",
        Greater,
        Greater,
    );
    test(
        "-1.fffffff-0.0000001i",
        Floor,
        Ceiling,
        "2.cE-8+0.b54i",
        Less,
        Greater,
    );
    test(
        "-1.fffffff-0.0000001i",
        Ceiling,
        Floor,
        "2.eE-8+0.b50i",
        Greater,
        Less,
    );
    test(
        "-1.fffffff-0.0000001i",
        Down,
        Up,
        "2.cE-8+0.b54i",
        Less,
        Greater,
    );
    test(
        "-1.fffffff-0.0000001i",
        Up,
        Down,
        "2.eE-8+0.b50i",
        Greater,
        Less,
    );
    test(
        "-1.fffffff-0.0000001i",
        Nearest,
        Nearest,
        "2.eE-8+0.b50i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.7c-f.fcE-100000002i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "0.80-1.000E-100000001i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-100000000i",
        Down,
        Up,
        "0.7c-1.000E-100000001i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-100000000i",
        Up,
        Down,
        "0.80-f.fcE-100000002i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "0.80-1.000E-100000001i",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "f.8E-100000002+0.800i",
        Less,
        Greater,
    );
    test(
        "-4.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0E-100000001+0.7fei",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E-100000000i",
        Down,
        Up,
        "f.8E-100000002+0.800i",
        Less,
        Greater,
    );
    test(
        "-4.0-1.0E-100000000i",
        Up,
        Down,
        "1.0E-100000001+0.7fei",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0E-100000001+0.800i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Floor,
        Ceiling,
        "0.80-0.7fei",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Ceiling,
        Floor,
        "0.88-0.800i",
        Greater,
        Less,
    );
    test("1.0E-100000000+2.0i", Down, Up, "0.80-0.800i", Less, Less);
    test(
        "1.0E-100000000+2.0i",
        Up,
        Down,
        "0.88-0.7fei",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0i",
        Nearest,
        Nearest,
        "0.80-0.800i",
        Less,
        Less,
    );
    test("2.0i", Floor, Ceiling, "0.80-0.800i", Equal, Equal);
    test("2.0i", Ceiling, Floor, "0.80-0.800i", Equal, Equal);
    test("2.0i", Down, Up, "0.80-0.800i", Equal, Equal);
    test("2.0i", Up, Down, "0.80-0.800i", Equal, Equal);
    test("2.0i", Nearest, Nearest, "0.80-0.800i", Equal, Equal);
}

#[test]
fn test_reciprocal_sqrt() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.reciprocal_sqrt_assign();
        for z in [(&x).reciprocal_sqrt(), x.reciprocal_sqrt(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.4525415786#27+0.4004377909#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "-0.0i");
    test("NaN-Infinity*i", "0.0");
    test("Infinity", "-0.0i");
    test("Infinity-0.0i", "0.0");
    test("Infinity-2.0i", "0.0");
    test("Infinity+Infinity*i", "-0.0i");
    test("Infinity+NaN*i", "0.0");
    test("-Infinity", "-0.0i");
    test("-Infinity-0.0i", "0.0");
    test("-Infinity+1.0i", "-0.0i");
    test("-Infinity-Infinity*i", "0.0");
    test("0.0", "Infinity-0.0i");
    test("-0.0", "-Infinity*i");
    test("-0.0i", "Infinity");
    test("-0.0-0.0i", "Infinity*i");
    test("1.0", "1.0#1-0.0i");
    test("1.0-0.0i", "1.0#1");
    test("-1.0", "-1.0#1i");
    test("-1.0-0.0i", "1.0#1i");
    test("1.0i", "0.50#1-0.50#1i");
    test("-1.0i", "0.50#1+0.50#1i");
    test("-1.0+1.0i", "0.25#1-1.0#1i");
    test("-1.0-1.0i", "0.25#1+1.0#1i");
    test("-2.0", "-0.50#1i");
    test("-2.0-0.0i", "0.50#1i");
    test("-3.0-0.0i", "0.50#2i");
    test("-2.0+1.0i", "0.12#1-0.50#1i");
    test("2.0", "0.50#1-0.0i");
    test("0.5-0.5i", "1.0#1+0.50#1i");
    test("1.0e30-1.0i", "9.992e-16#7+4.981e-46#7i");
    test("1.0e-30-1.0e-30i", "7.741e14#7+3.211e14#7i");
    test("-0.5", "-1.0#1i");
    test("3.0+4.0i", "0.38#2-0.19#2i");
    test("0.6+0.8i", "0.875#4-0.438#4i");
    test("-0.4+0.8i", "0.562#4-0.875#4i");
    test("4.0", "0.50#1-0.0i");
    test("2.0i", "0.50#1-0.50#1i");
    test("-8.0i", "0.25#1+0.25#1i");
    test("-0.25", "-2.0#1i");
    test("0.5i", "1.0#1-1.0#1i");
    test("9.0", "0.344#4-0.0i");
    test("-3.0+4.0i", "0.19#2-0.38#2i");
}

#[test]
fn reciprocal_sqrt_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).reciprocal_sqrt();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().reciprocal_sqrt()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.reciprocal_sqrt_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.reciprocal_sqrt_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

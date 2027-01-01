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
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::{Sec, SecAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_cosh_part_precs_and_rms_gen, complex_float_cosh_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_sec_prec_round() {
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
        let (o_re_alt, o_im_alt) = z_alt.sec_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.sec_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.sec_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.062#1-0.031#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.12#1-0.062#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.062#1-0.062#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.12#1-0.031#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.12#1-0.031#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.062#1-0.042700778128204668913108705939095#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.12#1-0.042700778128204668913108705939144#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.062#1-0.042700778128204668913108705939144#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.12#1-0.042700778128204668913108705939095#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.12#1-0.042700778128204668913108705939144#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.12440097609635104624239841658304#100-0.031#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.12440097609635104624239841658314#100-0.062#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.12440097609635104624239841658304#100-0.062#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.12440097609635104624239841658314#100-0.031#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.12440097609635104624239841658314#100-0.031#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.12440097#20-0.042700778128204664#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.12440109#20-0.042700778128204671#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.12440097#20-0.042700778128204671#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.12440109#20-0.042700778128204664#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.12440097#20-0.042700778128204671#53i",
        Less,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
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
        "-0.0i",
        Equal,
        Equal,
    );
    test("Infinity", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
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
        "0.0",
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
    test("-Infinity", 10, 5, Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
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
    test("0.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.8516#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.8516#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        10,
        5,
        Nearest,
        Floor,
        "1.8516#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.8516#10",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "0.64844#10", Greater, Equal);
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.64844#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49854#10-0.594#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.49854#10+0.562#5i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-2.4023#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.4023#10",
        Greater,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0098#10",
        Greater,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.41309#10-0.719#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "-2.4023#10", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.95020#10-0.242#5i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-1.01e-60#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "1.1387#10-0.0i", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.036255#10+0.00513#5i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.74121#10+0.344#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.74512#10-0.219#5i",
        Greater,
        Less,
    );
    test(
        "-0.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.26562#10-0.0i",
        Less,
        Equal,
    );
    test(
        "0.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.26562#10-0.0i",
        Less,
        Equal,
    );
    test("NaN+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.25i",
        10,
        5,
        Nearest,
        Floor,
        "1.0859#10-0.148#5i",
        Greater,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0000#10", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        10,
        1,
        Exact,
        Exact,
        "-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity*i", 10, 1, Exact, Exact, "-0.0i", Equal, Equal);
    test("1.0+Infinity*i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN+2.0i", 10, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("2.0", 10, 1, Floor, Exact, "-2.4062#10", Less, Equal);
    test("2.0i", 10, 1, Floor, Exact, "0.26562#10", Less, Equal);
}

#[test]
fn test_sec_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.sec_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.sec_prec_ref(prec_re, prec_im),
                x.sec_prec(prec_re, prec_im),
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
        "0.12#1-0.031#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.12#1-0.042700778128204668913108705939144#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.12440097609635104624239841658314#100-0.031#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.12440097#20-0.042700778128204671#53i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("Infinity", 10, 5, "NaN", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", 10, 5, "1.8516#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "1.8516#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "1.8516#10-0.0i", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "1.8516#10", Greater, Equal);
    test("1.0i", 10, 5, "0.64844#10", Greater, Equal);
    test("-1.0i", 10, 5, "0.64844#10-0.0i", Greater, Equal);
    test("-1.0+1.0i", 10, 5, "0.49854#10-0.594#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.49854#10+0.594#5i", Greater, Greater);
    test("-2.0", 10, 5, "-2.4023#10-0.0i", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-2.4023#10", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-1.0098#10", Greater, Equal);
    test("-2.0+1.0i", 10, 5, "-0.41309#10-0.688#5i", Greater, Greater);
    test("2.0", 10, 5, "-2.4023#10", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.95020#10-0.242#5i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "1.0000#10-1.01e-60#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, "1.1387#10-0.0i", Less, Equal);
    test("3.0+4.0i", 10, 5, "-0.036255#10+0.00513#5i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.74121#10+0.359#5i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "0.74512#10-0.219#5i", Greater, Less);
    test("-0.0+Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("0.0-Infinity*i", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("-1.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-0.0+2.0i", 10, 5, "0.26562#10-0.0i", Less, Equal);
    test("0.0-2.0i", 10, 5, "0.26562#10-0.0i", Less, Equal);
    test("NaN+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "-0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-0.0", Equal, Equal);
    test("-0.5+0.25i", 10, 5, "1.0859#10-0.148#5i", Greater, Less);
}

#[test]
fn test_sec_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.sec_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in
            [x.sec_round_ref(rm_re, rm_im), x.sec_round(rm_re, rm_im), (z_alt, o_re_alt, o_im_alt)]
        {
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
        "0.1244009752#27-0.04270077776#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.1244009761#27-0.04270077823#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.1244009752#27-0.04270077823#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.1244009761#27-0.04270077776#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.1244009761#27-0.04270077823#27i",
        Greater,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("NaN-Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("Infinity", Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "1.0#1", Equal, Equal);
    test("1.0", Nearest, Floor, "2.0#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "2.0#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "2.0#1-0.0i", Greater, Equal);
    test("-1.0-0.0i", Nearest, Floor, "2.0#1", Greater, Equal);
    test("1.0i", Nearest, Floor, "0.50#1", Less, Equal);
    test("-1.0i", Nearest, Floor, "0.50#1-0.0i", Less, Equal);
    test("-1.0+1.0i", Nearest, Floor, "0.50#1-1.0#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "0.50#1+0.50#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "-2.0#1-0.0i", Greater, Equal);
    test("-2.0-0.0i", Nearest, Floor, "-2.0#1", Greater, Equal);
    test("-3.0-0.0i", Nearest, Floor, "-1.0#2", Greater, Equal);
    test("-2.0+1.0i", Nearest, Floor, "-0.50#1-1.0#1i", Less, Less);
    test("2.0", Nearest, Floor, "-2.0#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1-0.25#1i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "1.000#7-1.002e-60#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "1.0#1-0.0i", Less, Equal);
    test(
        "3.0+4.0i",
        Nearest,
        Floor,
        "-0.031#2+0.0039#2i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "0.750#4+0.344#4i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        Nearest,
        Floor,
        "0.750#4-0.219#4i",
        Greater,
        Less,
    );
    test("-0.0+Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("0.0-Infinity*i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-0.0+NaN*i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("-1.0-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0+2.0i", Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test("0.0-2.0i", Nearest, Floor, "0.25#1-0.0i", Less, Equal);
    test("NaN+Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity+2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-2.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", Nearest, Floor, "-0.0", Equal, Equal);
    test("-2.0-Infinity*i", Nearest, Floor, "-0.0", Equal, Equal);
    test("-0.5+0.25i", Nearest, Floor, "1.0#1-0.25#1i", Less, Less);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn sec_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sec_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sec_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn sec_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec(0, 10);
}

#[test]
#[should_panic]
fn sec_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn sec_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn sec_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec(10, 0);
}

#[test]
#[should_panic]
fn sec_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn sec_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn sec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_round(Exact, Floor);
}

#[test]
#[should_panic]
fn sec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn sec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn sec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_round(Floor, Exact);
}

#[test]
#[should_panic]
fn sec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn sec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();

    x.sec_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn sec_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.sec_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sec_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sec_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if !x.real.is_nan() && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .sec_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
        // - f(-x) = f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).sec_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.imaginary.is_nan() {
        // - sec(x) = sech(ix)
        let ix = ComplexFloat {
            real: -&x.imaginary,
            imaginary: x.real.clone(),
        };
        let (z_alt, o_re_alt, o_im_alt) = ix.sech_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the functions of a `Float` on the axes
    if x.real == 0u32 {
        let (y, o) = x.imaginary.sech_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.imaginary == 0u32 {
        let (y, o) = x.real.sec_prec_round_ref(prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&y));
        assert_eq!(o_re, o);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::sec_gaussian_rational_prec_round(q, prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows
        if x.imaginary.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::from(&x).sec_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
    }
}

#[test]
fn sec_prec_round_properties() {
    complex_float_cosh_part_precs_and_rms_gen().test_properties(sec_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sec_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.sec_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sec_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sec_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = x.sec_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sec_prec_properties() {
    complex_float_part_precs_gen().test_properties(sec_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sec_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.sec_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().sec_round(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.sec_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.sec_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn sec_round_properties() {
    complex_float_cosh_rms_gen().test_properties(sec_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn sec_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.sec_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_float",
            "({:#x}).sec_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, {o_im:?})",
            ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
            ComparableComplexFloatRef(&z)
        );
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+1.000E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0+f.fcE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "0.f8+1.000E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0+f.fcE-200000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+1.000E-200000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+2.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "1.0+1.ff8E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "0.f8+2.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "1.0+1.ff8E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+2.00E-200000000i",
        Greater,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+2.01E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+2.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.0+2.01E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.1+2.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+2.00E-200000000i",
        Less,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+6.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Ceiling,
        Floor,
        "1.0+5.feE-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Down,
        Up,
        "0.f8+6.00E-200000000i",
        Less,
        Greater,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Up,
        Down,
        "1.0+5.feE-200000000i",
        Greater,
        Less,
    );
    test(
        "2.0E-100000000+3.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+6.00E-200000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+6.02E-200000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+6.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Down,
        Up,
        "1.0+6.02E-200000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Up,
        Down,
        "1.1+6.00E-200000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-100000000+2.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+6.00E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-f.fcE-200000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Down,
        Up,
        "0.f8-1.000E-200000000i",
        Less,
        Less,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Up,
        Down,
        "1.0-f.fcE-200000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000-1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-1.000E-200000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Up,
        Down,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-200000000i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.d+2.e2E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.e+2.e1E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Down,
        Up,
        "1.d+2.e2E-100000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-100000000i",
        Up,
        Down,
        "1.e+2.e1E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.e+2.e2E-100000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Floor,
        Ceiling,
        "0.a0+7.e6E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Ceiling,
        Floor,
        "0.a8+7.e4E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Down,
        Up,
        "0.a0+7.e6E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0i",
        Up,
        Down,
        "0.a8+7.e4E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0i",
        Nearest,
        Nearest,
        "0.a8+7.e6E-100000001i",
        Greater,
        Greater,
    );
    test("1.0E-100000000", Floor, Ceiling, "1.0", Less, Equal);
    test("1.0E-100000000", Ceiling, Floor, "1.1", Greater, Equal);
    test("1.0E-100000000", Down, Up, "1.0", Less, Equal);
    test("1.0E-100000000", Up, Down, "1.1", Greater, Equal);
    test("1.0E-100000000", Nearest, Nearest, "1.0", Less, Equal);
    test("1.0E-100000000i", Floor, Ceiling, "0.f8", Less, Equal);
    test("1.0E-100000000i", Ceiling, Floor, "1.0", Greater, Equal);
    test("1.0E-100000000i", Down, Up, "0.f8", Less, Equal);
    test("1.0E-100000000i", Up, Down, "1.0", Greater, Equal);
    test("1.0E-100000000i", Nearest, Nearest, "1.0", Greater, Equal);
    test(
        "-1.0E-100000000-0.8i",
        Floor,
        Ceiling,
        "0.e0+6.90E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Ceiling,
        Floor,
        "0.e8+6.8eE-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Down,
        Up,
        "0.e0+6.90E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000-0.8i",
        Up,
        Down,
        "0.e8+6.8eE-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000-0.8i",
        Nearest,
        Nearest,
        "0.e0+6.8eE-100000001i",
        Less,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Floor,
        Ceiling,
        "0.f8+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00001i",
        Ceiling,
        Floor,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00001i",
        Down,
        Up,
        "0.f8+1.000E-10i",
        Less,
        Greater,
    );
    test("0.00001+0.00001i", Up, Down, "1.0+f.fcE-11i", Greater, Less);
    test(
        "0.00001+0.00001i",
        Nearest,
        Nearest,
        "1.0+1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Floor,
        Ceiling,
        "0.f8+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Ceiling,
        Floor,
        "1.0+1.000E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Down,
        Up,
        "0.f8+1.008E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.000010000000001i",
        Up,
        Down,
        "1.0+1.000E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.000010000000001i",
        Nearest,
        Nearest,
        "1.0+1.000E-10i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Floor,
        Ceiling,
        "0.f8+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Ceiling,
        Floor,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Down,
        Up,
        "0.f8+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Up,
        Down,
        "1.0+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.0000100000000000000000000001i",
        Nearest,
        Nearest,
        "1.0+1.000E-10i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Floor,
        Ceiling,
        "1.0-f.00E-20i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Ceiling,
        Floor,
        "1.1-f.04E-20i",
        Greater,
        Less,
    );
    test("-5.0E-10+3.0E-10i", Down, Up, "1.0-f.04E-20i", Less, Less);
    test(
        "-5.0E-10+3.0E-10i",
        Up,
        Down,
        "1.1-f.00E-20i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10+3.0E-10i",
        Nearest,
        Nearest,
        "1.0-f.00E-20i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Floor,
        Ceiling,
        "1.0+2.01E-10i",
        Less,
        Greater,
    );
    test(
        "0.00002+0.00001i",
        Ceiling,
        Floor,
        "1.1+2.00E-10i",
        Greater,
        Less,
    );
    test("0.00002+0.00001i", Down, Up, "1.0+2.01E-10i", Less, Greater);
    test("0.00002+0.00001i", Up, Down, "1.1+2.00E-10i", Greater, Less);
    test(
        "0.00002+0.00001i",
        Nearest,
        Nearest,
        "1.0+2.00E-10i",
        Less,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "0.7c+0.978i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.80+0.974i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.7c+0.978i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.80+0.974i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.80+0.974i", Greater, Less);
    test("1.0", Floor, Ceiling, "1.d", Less, Equal);
    test("1.0", Ceiling, Floor, "1.e", Greater, Equal);
    test("1.0", Down, Up, "1.d", Less, Equal);
    test("1.0", Up, Down, "1.e", Greater, Equal);
    test("1.0", Nearest, Nearest, "1.e", Greater, Equal);
    test("1.8i", Floor, Ceiling, "0.6c", Less, Equal);
    test("1.8i", Ceiling, Floor, "0.70", Greater, Equal);
    test("1.8i", Down, Up, "0.6c", Less, Equal);
    test("1.8i", Up, Down, "0.70", Greater, Equal);
    test("1.8i", Nearest, Nearest, "0.6c", Less, Equal);
    test("3.0+4.0i", Floor, Ceiling, "-0.098+0.01528i", Less, Greater);
    test("3.0+4.0i", Ceiling, Floor, "-0.090+0.01520i", Greater, Less);
    test("3.0+4.0i", Down, Up, "-0.090+0.01528i", Greater, Greater);
    test("3.0+4.0i", Up, Down, "-0.098+0.01520i", Less, Less);
    test(
        "3.0+4.0i",
        Nearest,
        Nearest,
        "-0.098+0.01528i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Floor,
        Ceiling,
        "3.6E-6051102+5.62E-6051102i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Ceiling,
        Floor,
        "3.8E-6051102+5.60E-6051102i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Down,
        Up,
        "3.6E-6051102+5.62E-6051102i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+6i",
        Up,
        Down,
        "3.8E-6051102+5.60E-6051102i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+6i",
        Nearest,
        Nearest,
        "3.8E-6051102+5.62E-6051102i",
        Greater,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Floor,
        Ceiling,
        "2.cE-268435456+4.60E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Ceiling,
        Floor,
        "2.eE-268435456+4.5eE-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Down,
        Up,
        "2.cE-268435456+4.60E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fd.0i",
        Up,
        Down,
        "2.eE-268435456+4.5eE-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fd.0i",
        Nearest,
        Nearest,
        "2.cE-268435456+4.60E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Floor,
        Ceiling,
        "1.0E-268435456+1.9c0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Ceiling,
        Floor,
        "1.1E-268435456+1.9b8E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Down,
        Up,
        "1.0E-268435456+1.9c0E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0+2c5c85fe.0i",
        Up,
        Down,
        "1.1E-268435456+1.9b8E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0+2c5c85fe.0i",
        Nearest,
        Nearest,
        "1.1E-268435456+1.9c0E-268435456i",
        Greater,
        Greater,
    );
    test("1.0-2c5c8600.0i", Floor, Ceiling, "-0.0i", Less, Greater);
    test(
        "1.0-2c5c8600.0i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "1.0-2c5c8600.0i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test("1.0-2c5c8600.0i", Nearest, Nearest, "-0.0i", Less, Greater);
    test(
        "1.0E-100000000+2c5c8600.0i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+2c5c8600.0i",
        Nearest,
        Nearest,
        "0.0",
        Less,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-268435456+1.0E+8i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Up,
        Down,
        "1.0",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456+1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "-1.9-1.c50E-268435456i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "-1.8-1.c58E-268435456i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Down,
        Up,
        "-1.8-1.c58E-268435456i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-268435456i",
        Up,
        Down,
        "-1.9-1.c50E-268435456i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "-1.8-1.c58E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Up,
        Down,
        "1.0",
        Greater,
        Less,
    );
    test(
        "1.0E-150000000+1.0E-150000000i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E+100000000i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E+100000000i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test("-1.0-1.0E+100000000i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "-1.0E-100000000+0.8i",
        Floor,
        Ceiling,
        "0.e0-6.8eE-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Ceiling,
        Floor,
        "0.e8-6.90E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Down,
        Up,
        "0.e0-6.90E-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-100000000+0.8i",
        Up,
        Down,
        "0.e8-6.8eE-100000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-100000000+0.8i",
        Nearest,
        Nearest,
        "0.e0-6.8eE-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0+100.0i",
        Floor,
        Ceiling,
        "6.cE-93+a.b8E-93i",
        Less,
        Greater,
    );
    test(
        "1.0+100.0i",
        Ceiling,
        Floor,
        "7.0E-93+a.b4E-93i",
        Greater,
        Less,
    );
    test("1.0+100.0i", Down, Up, "6.cE-93+a.b8E-93i", Less, Greater);
    test("1.0+100.0i", Up, Down, "7.0E-93+a.b4E-93i", Greater, Less);
    test(
        "1.0+100.0i",
        Nearest,
        Nearest,
        "7.0E-93+a.b8E-93i",
        Greater,
        Greater,
    );
    test(
        "0.8+100.0i",
        Floor,
        Ceiling,
        "b.0E-93+6.1cE-93i",
        Less,
        Greater,
    );
    test(
        "0.8+100.0i",
        Ceiling,
        Floor,
        "b.8E-93+6.1aE-93i",
        Greater,
        Less,
    );
    test("0.8+100.0i", Down, Up, "b.0E-93+6.1cE-93i", Less, Greater);
    test("0.8+100.0i", Up, Down, "b.8E-93+6.1aE-93i", Greater, Less);
    test(
        "0.8+100.0i",
        Nearest,
        Nearest,
        "b.0E-93+6.1aE-93i",
        Less,
        Less,
    );
    test(
        "2.0+100.0i",
        Floor,
        Ceiling,
        "-5.8E-93+b.94E-93i",
        Less,
        Greater,
    );
    test(
        "2.0+100.0i",
        Ceiling,
        Floor,
        "-5.4E-93+b.90E-93i",
        Greater,
        Less,
    );
    test(
        "2.0+100.0i",
        Down,
        Up,
        "-5.4E-93+b.94E-93i",
        Greater,
        Greater,
    );
    test("2.0+100.0i", Up, Down, "-5.8E-93+b.90E-93i", Less, Less);
    test(
        "2.0+100.0i",
        Nearest,
        Nearest,
        "-5.4E-93+b.94E-93i",
        Greater,
        Greater,
    );
    test(
        "3.0+100.0i",
        Floor,
        Ceiling,
        "-d.0E-93+1.cc0E-93i",
        Less,
        Greater,
    );
    test(
        "3.0+100.0i",
        Ceiling,
        Floor,
        "-c.8E-93+1.cb8E-93i",
        Greater,
        Less,
    );
    test(
        "3.0+100.0i",
        Down,
        Up,
        "-c.8E-93+1.cc0E-93i",
        Greater,
        Greater,
    );
    test("3.0+100.0i", Up, Down, "-d.0E-93+1.cb8E-93i", Less, Less);
    test(
        "3.0+100.0i",
        Nearest,
        Nearest,
        "-c.8E-93+1.cc0E-93i",
        Greater,
        Greater,
    );
    test(
        "1.0-100.0i",
        Floor,
        Ceiling,
        "6.cE-93-a.b4E-93i",
        Less,
        Greater,
    );
    test(
        "1.0-100.0i",
        Ceiling,
        Floor,
        "7.0E-93-a.b8E-93i",
        Greater,
        Less,
    );
    test("1.0-100.0i", Down, Up, "6.cE-93-a.b8E-93i", Less, Less);
    test(
        "1.0-100.0i",
        Up,
        Down,
        "7.0E-93-a.b4E-93i",
        Greater,
        Greater,
    );
    test(
        "1.0-100.0i",
        Nearest,
        Nearest,
        "7.0E-93-a.b8E-93i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Floor,
        Ceiling,
        "c.8E-93-1.1f0E-101i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Ceiling,
        Floor,
        "d.0E-93-1.1f8E-101i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Down,
        Up,
        "c.8E-93-1.1f8E-101i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22+100.0i",
        Up,
        Down,
        "d.0E-93-1.1f0E-101i",
        Greater,
        Greater,
    );
    test(
        "c.90fdaa22+100.0i",
        Nearest,
        Nearest,
        "c.8E-93-1.1f0E-101i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Floor,
        Ceiling,
        "1.eE-26+0.da0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Ceiling,
        Floor,
        "1.fE-26+0.d9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Down,
        Up,
        "1.eE-26+0.da0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Up,
        Down,
        "1.fE-26+0.d9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+1.0i",
        Nearest,
        Nearest,
        "1.fE-26+0.d9ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Floor,
        Ceiling,
        "1.bE-22+100.0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Ceiling,
        Floor,
        "1.cE-22+ff.ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Down,
        Up,
        "1.bE-22+100.0i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Up,
        Down,
        "1.cE-22+ff.ci",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18469898cc517+0.01i",
        Nearest,
        Nearest,
        "1.cE-22+100.0i",
        Greater,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Floor,
        Ceiling,
        "1.bE-6-f.fcE+9i",
        Less,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Ceiling,
        Floor,
        "1.cE-6-1.000E+10i",
        Greater,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Down,
        Up,
        "1.bE-6-1.000E+10i",
        Less,
        Less,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Up,
        Down,
        "1.cE-6-f.fcE+9i",
        Greater,
        Greater,
    );
    test(
        "-1.921fb54442d18469898cc517+0.0000000001i",
        Nearest,
        Nearest,
        "1.cE-6-1.000E+10i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Floor,
        Ceiling,
        "0.f8-d.c0E-36i",
        Less,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Ceiling,
        Floor,
        "1.0-d.c4E-36i",
        Greater,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Down,
        Up,
        "0.f8-d.c4E-36i",
        Less,
        Less,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Up,
        Down,
        "1.0-d.c0E-36i",
        Greater,
        Greater,
    );
    test(
        "c.90fdaa22168c234c4c6628b8+0.0000000001i",
        Nearest,
        Nearest,
        "1.0-d.c0E-36i",
        Greater,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0",
        Greater,
        Less,
    );
    test(
        "6.8E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0",
        Greater,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0",
        Greater,
        Less,
    );
    test(
        "6.9E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Up,
        Down,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.3E-200000001i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Floor,
        Ceiling,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Ceiling,
        Floor,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Down,
        Up,
        "1.0+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Up,
        Down,
        "1.1",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+9.4E-200000001i",
        Nearest,
        Nearest,
        "1.0",
        Less,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8-0.0i",
        Less,
        Greater,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Down,
        Up,
        "0.f8-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Up,
        Down,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test(
        "-6.8E-200000001+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0-0.0i",
        Greater,
        Greater,
    );
    test("0.0", Floor, Ceiling, "1.0", Equal, Equal);
    test("0.0", Ceiling, Floor, "1.0", Equal, Equal);
    test("0.0", Down, Up, "1.0", Equal, Equal);
    test("0.0", Up, Down, "1.0", Equal, Equal);
    test("0.0", Nearest, Nearest, "1.0", Equal, Equal);
}

#[test]
fn test_sec() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.sec_assign();
        for z in [(&x).sec(), x.sec(), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.1244009761#27-0.04270077823#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "0.0");
    test("NaN-Infinity*i", "-0.0i");
    test("Infinity", "NaN");
    test("Infinity-0.0i", "NaN-0.0i");
    test("Infinity-2.0i", "NaN+NaN*i");
    test("Infinity+Infinity*i", "0.0");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN-0.0i");
    test("-Infinity-0.0i", "NaN");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "0.0");
    test("0.0", "1.0#1");
    test("-0.0", "1.0#1-0.0i");
    test("-0.0i", "1.0#1-0.0i");
    test("-0.0-0.0i", "1.0#1");
    test("1.0", "2.0#1");
    test("1.0-0.0i", "2.0#1-0.0i");
    test("-1.0", "2.0#1-0.0i");
    test("-1.0-0.0i", "2.0#1");
    test("1.0i", "0.50#1");
    test("-1.0i", "0.50#1-0.0i");
    test("-1.0+1.0i", "0.50#1-0.50#1i");
    test("-1.0-1.0i", "0.50#1+0.50#1i");
    test("-2.0", "-2.0#1-0.0i");
    test("-2.0-0.0i", "-2.0#1");
    test("-3.0-0.0i", "-1.0#2");
    test("-2.0+1.0i", "-0.50#1-0.50#1i");
    test("2.0", "-2.0#1");
    test("0.5-0.5i", "1.0#1-0.25#1i");
    test("1.0e-30-1.0e-30i", "1.000#7-1.002e-60#7i");
    test("-0.5", "1.0#1-0.0i");
    test("3.0+4.0i", "-0.031#2+0.0059#2i");
    test("0.6+0.8i", "0.750#4+0.344#4i");
    test("-0.4+0.8i", "0.750#4-0.219#4i");
}

#[test]
fn sec_properties() {
    complex_float_gen().test_properties(|x| {
        let z = (&x).sec();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&x.clone().sec()),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.sec_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(&x.sec_round_ref(Nearest, Nearest).0),
            ComparableComplexFloatRef(&z)
        );
    });
}

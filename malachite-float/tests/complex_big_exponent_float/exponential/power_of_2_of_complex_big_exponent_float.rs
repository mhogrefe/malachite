// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_7,
    complex_big_exponent_float_part_precs_gen_var_1,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_power_of_2_of_complex_big_exponent_float_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt
            .power_of_2_of_complex_big_exponent_float_prec_round_assign(
                prec_re, prec_im, rm_re, rm_im,
            );
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
            (z_alt, o_re_alt, o_im_alt),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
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
        "-0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-0.25-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-0.25-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-0.50-1.198561855610627195001230468556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-0.25-1.1985618556106271950012304685576i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-0.25-1.1985618556106271950012304685576i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-0.50-1.198561855610627195001230468556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-0.50-1.198561855610627195001230468556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-0.3883947982567295556336670733207-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-0.38839479825672955563366707332032-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-0.38839479825672955563366707332032-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-0.3883947982567295556336670733207-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-0.38839479825672955563366707332032-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.38839483-1.1985618556106270i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-0.3883944-1.1985618556106272i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-0.3883944-1.1985618556106272i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-0.38839483-1.1985618556106270i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-0.38839483-1.1985618556106272i",
        Less,
        Less,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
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
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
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
    test("0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.7695+0.62i", Greater, Less);
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.7695-0.656i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.3848+0.31i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.3848-0.328i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "0.25", Equal, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "0.12", Equal, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.1924+0.16i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "4.0", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.3301-0.484i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0-7.15e-31i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.7070", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.4609+2.88i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.305+0.812i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.63770+0.391i",
        Less,
        Less,
    );
    test("5.0", 10, 5, Nearest, Floor, "32.0", Equal, Equal);
    test("-3.0", 10, 5, Nearest, Floor, "0.12", Equal, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.414", Less, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.080e300856+2.5e300856i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.5803e-300858-2.5e-300857i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0", Equal, Equal);
    test("3.0", 10, 1, Exact, Exact, "8.0", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test("-7.0", 1, 1, Exact, Exact, "0.0078", Equal, Equal);
}

#[test]
fn test_power_of_2_of_complex_big_exponent_float_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.power_of_2_of_complex_big_exponent_float_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref(
                    &x, prec_re, prec_im,
                ),
                ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(
                    x, prec_re, prec_im,
                ),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "-0.50-1.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-0.50-1.198561855610627195001230468556i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-0.38839479825672955563366707332032-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-0.38839483-1.1985618556106272i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0", 10, 5, "1.0", Equal, Equal);
    test("-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.0", 10, 5, "2.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "2.0", Equal, Equal);
    test("-1.0", 10, 5, "0.50", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "0.50", Equal, Equal);
    test("1.0i", 10, 5, "0.7695+0.62i", Greater, Less);
    test("-1.0i", 10, 5, "0.7695-0.62i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "0.3848+0.31i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.3848-0.31i", Greater, Greater);
    test("-2.0", 10, 5, "0.25", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "0.25", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "0.12", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "0.1924+0.16i", Greater, Less);
    test("2.0", 10, 5, "4.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "1.3301-0.484i", Less, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0-6.9e-31i", Less, Greater);
    test("-0.5", 10, 5, "0.7070", Less, Equal);
    test("3.0+4.0i", 10, 5, "-7.4609+2.88i", Greater, Less);
    test("0.6+0.8i", 10, 5, "1.305+0.812i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "0.63770+0.406i", Less, Greater);
    test("5.0", 10, 5, "32.0", Equal, Equal);
    test("-3.0", 10, 5, "0.12", Equal, Equal);
    test("0.5", 10, 5, "1.414", Less, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        "3.080e300856+2.5e300856i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        "4.5803e-300858-2.42e-300857i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
        x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
        &x, 0, 10, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_big_exponent_float_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
        x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
        &x, 10, 0, Floor, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_big_exponent_float_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
        x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
        &x, 5, 5, Exact, Floor,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_big_exponent_float_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
        x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
        &x, 5, 5, Floor, Exact,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_big_exponent_float_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_big_exponent_float_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref(&x, 10, 0);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_big_exponent_float_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_big_exponent_float_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_of_complex_big_exponent_float_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt
        .power_of_2_of_complex_big_exponent_float_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() && x.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of a `BigExponentFloat`, if the input is real
    if x.imaginary == 0u32 {
        let (real, o) = BigExponentFloat::power_of_2_of_big_exponent_float_prec_round_ref(
            &x.real, prec_re, rm_re,
        );
        assert_eq!(
            ComparableBigExponentFloatRef(&z.real),
            ComparableBigExponentFloatRef(&real)
        );
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite()
        && x.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round(
                q, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - adding 1 to the input multiplies the result by 2
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                &x + ComplexBigExponentFloat::ONE,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, &z << 1u32);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn power_of_2_of_complex_big_exponent_float_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_7()
        .test_properties(power_of_2_of_complex_big_exponent_float_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_of_complex_big_exponent_float_prec_helper(
    (x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref(
            &x, prec_re, prec_im,
        );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(
            x.clone(),
            prec_re,
            prec_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.power_of_2_of_complex_big_exponent_float_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() && x.imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(
                (&x).conjugate(),
                prec_re,
                prec_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_2_of_complex_big_exponent_float_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_1()
        .test_properties(power_of_2_of_complex_big_exponent_float_prec_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn power_of_2_of_complex_big_exponent_float_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                x, 5, 10, rm_re, rm_im,
            );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "7.c+5.8cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0+5.8aE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "7.c+5.8cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "8.0+5.8aE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0+5.8cE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.7c-5.8aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.8-5.8cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.7c-5.8cE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.8-5.8aE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.8-5.8cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.e-2.c5E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "4.0-2.c6E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.e-2.c6E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "4.0-2.c5E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "4.0-2.c6E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E+4+b.18E-9999999999999999999996i",
        Less,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E+5+b.14E-9999999999999999999996i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E+4+b.18E-9999999999999999999996i",
        Less,
        Greater,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E+5+b.14E-9999999999999999999996i",
        Greater,
        Less,
    );
    test(
        "14.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E+5+b.18E-9999999999999999999996i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.f8+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.f8+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b9E-19999999999999999999999+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "5.8b8E-19999999999999999999999+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+b.14E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.c+0.a3ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.c8+0.a38i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.c+0.a3ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.c8+0.a38i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.c8+0.a38i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.6+f.bE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.7+f.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.6+f.bE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.7+f.acE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.7+f.bE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Floor,
        Ceiling,
        "c.0E+302231454903657293676543+a.3cE+302231454903657293676543i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Ceiling,
        Floor,
        "c.8E+302231454903657293676543+a.38E+302231454903657293676543i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Down,
        Up,
        "c.0E+302231454903657293676543+a.3cE+302231454903657293676543i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0i",
        Up,
        Down,
        "c.8E+302231454903657293676543+a.38E+302231454903657293676543i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        Nearest,
        Nearest,
        "c.8E+302231454903657293676543+a.38E+302231454903657293676543i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Floor,
        Ceiling,
        "c.0E-302231454903657293676545+a.3cE-302231454903657293676545i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        Ceiling,
        Floor,
        "c.8E-302231454903657293676545+a.38E-302231454903657293676545i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Down,
        Up,
        "c.0E-302231454903657293676545+a.3cE-302231454903657293676545i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+1.0i",
        Up,
        Down,
        "c.8E-302231454903657293676545+a.38E-302231454903657293676545i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+1.0i",
        Nearest,
        Nearest,
        "c.8E-302231454903657293676545+a.38E-302231454903657293676545i",
        Greater,
        Less,
    );
    test("1.0E+6i", Floor, Ceiling, "-0.f-0.5fi", Less, Greater);
    test("1.0E+6i", Ceiling, Floor, "-0.e8-0.5f2i", Greater, Less);
    test("1.0E+6i", Down, Up, "-0.e8-0.5f2i", Greater, Less);
    test("1.0E+6i", Up, Down, "-0.f-0.5fi", Less, Greater);
    test("1.0E+6i", Nearest, Nearest, "-0.f-0.5fi", Less, Greater);
    test("0.8+1.0E+6i", Floor, Ceiling, "-1.6-0.864i", Less, Greater);
    test("0.8+1.0E+6i", Ceiling, Floor, "-1.5-0.868i", Greater, Less);
    test("0.8+1.0E+6i", Down, Up, "-1.5-0.868i", Greater, Less);
    test("0.8+1.0E+6i", Up, Down, "-1.6-0.864i", Less, Greater);
    test(
        "0.8+1.0E+6i",
        Nearest,
        Nearest,
        "-1.5-0.868i",
        Greater,
        Less,
    );
    test("1.0+1.0i", Floor, Ceiling, "1.8+1.478i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.9+1.47i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.8+1.478i", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.9+1.47i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.9+1.47i", Greater, Less);
    test("1.8", Floor, Ceiling, "2.c", Less, Equal);
    test("1.8", Ceiling, Floor, "2.e", Greater, Equal);
    test("1.8", Down, Up, "2.c", Less, Equal);
    test("1.8", Up, Down, "2.e", Greater, Equal);
    test("1.8", Nearest, Nearest, "2.e", Greater, Equal);
}

// Inputs that reach each branch of the computation of a real part that is close to B^n.
#[test]
fn power_of_2_of_complex_big_exponent_float_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the side of 2^n isn't clear at first; the real part is less than 2^n
    test(
        "5.8b90bfbe8e7bcd5e4f1dE-57+1.0E-28i",
        5,
        10,
        Floor,
        Up,
        "0.f8+b.18E-29i",
        Less,
        Greater,
    );
    // - the side of 2^n isn't clear at first; the real part is greater than 2^n
    test(
        "5.8b90bfbe8e7bcd5e4f1d9cc01f97b58E-57+1.0E-28i",
        5,
        10,
        Floor,
        Up,
        "1.0+b.18E-29i",
        Less,
        Greater,
    );
    // - the side of 2^n is never determined
    test(
        "5.8b90bfbe8eE-9+1.0E-4i",
        5,
        10,
        Floor,
        Up,
        "0.f8+0.0000b18i",
        Less,
        Greater,
    );
    test(
        "5.8b90bfbe8e8E-9+1.0E-4i",
        5,
        10,
        Floor,
        Up,
        "0.f8+0.0000b18i",
        Less,
        Greater,
    );
    // - the real part isn't close enough to 2^n
    test(
        "8.0+1.0E-4i",
        24,
        53,
        Up,
        Up,
        "1.0E+2+0.00b17217f7c399f8i",
        Greater,
        Greater,
    );
}

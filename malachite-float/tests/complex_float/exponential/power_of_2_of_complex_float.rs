// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, PowerOf2, PowerOf2Assign};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_float_gen, complex_float_part_precs_and_rms_gen_var_7, complex_float_part_precs_gen,
    complex_float_rms_gen_var_6,
};
use malachite_float::{
    ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat, ComplexFloat, Float,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_power_of_2_of_complex_float_prec_round() {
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
            z_alt.power_of_2_of_complex_float_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            ComplexFloat::power_of_2_of_complex_float_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::power_of_2_of_complex_float_prec_round(x, prec_re, prec_im, rm_re, rm_im),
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
        "-0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "-0.25#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "-0.25#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "-0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "-0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "-0.50#1-1.1985618556106271950012304685560#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "-0.25#1-1.1985618556106271950012304685576#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "-0.25#1-1.1985618556106271950012304685576#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "-0.50#1-1.1985618556106271950012304685560#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "-0.50#1-1.1985618556106271950012304685560#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "-0.38839479825672955563366707332072#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "-0.38839479825672955563366707332032#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "-0.38839479825672955563366707332032#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "-0.38839479825672955563366707332072#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "-0.38839479825672955563366707332032#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "-0.38839483#20-1.1985618556106270#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "-0.38839436#20-1.1985618556106272#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "-0.38839436#20-1.1985618556106272#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "-0.38839483#20-1.1985618556106270#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "-0.38839483#20-1.1985618556106272#53i",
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
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0i",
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
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.0000#10", Equal, Equal);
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
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "2.0000#10", Equal, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.0000#10-0.0i",
        Equal,
        Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "0.50000#10", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.76953#10+0.625#5i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.76953#10-0.656#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.38477#10+0.312#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.38477#10-0.328#5i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.25000#10", Equal, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.25000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.12500#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.19238#10+0.156#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "4.0000#10", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.3301#10-0.484#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0000#10-7.15e-31#5i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.70703#10", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.4609#10+2.88#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.3047#10+0.812#5i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.63770#10+0.391#5i",
        Less,
        Less,
    );
    test("5.0", 10, 5, Nearest, Floor, "32.000#10", Equal, Equal);
    test("-3.0", 10, 5, Nearest, Floor, "0.12500#10", Equal, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.4141#10", Less, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.0804e300856#10+2.50e300856#5i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.5803e-300858#10-2.50e-300857#5i",
        Less,
        Less,
    );
    test("0.0", 10, 1, Exact, Exact, "1.0000#10", Equal, Equal);
    test("3.0", 10, 1, Exact, Exact, "8.0000#10", Equal, Equal);
    test("Infinity", 10, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("-Infinity+1.0i", 10, 1, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 10, 1, Exact, Exact, "NaN", Equal, Equal);
    test("-7.0", 1, 1, Exact, Exact, "0.0078#1", Equal, Equal);
}

#[test]
fn test_power_of_2_of_complex_float_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) =
                z_alt.power_of_2_of_complex_float_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                ComplexFloat::power_of_2_of_complex_float_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::power_of_2_of_complex_float_prec(x, prec_re, prec_im),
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
        "-0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "-0.50#1-1.1985618556106271950012304685560#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "-0.38839479825672955563366707332032#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "-0.38839483#20-1.1985618556106272#53i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "-0.0i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0", 10, 5, "2.0000#10", Equal, Equal);
    test("1.0-0.0i", 10, 5, "2.0000#10-0.0i", Equal, Equal);
    test("-1.0", 10, 5, "0.50000#10", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "0.50000#10-0.0i", Equal, Equal);
    test("1.0i", 10, 5, "0.76953#10+0.625#5i", Greater, Less);
    test("-1.0i", 10, 5, "0.76953#10-0.625#5i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "0.38477#10+0.312#5i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.38477#10-0.312#5i", Greater, Greater);
    test("-2.0", 10, 5, "0.25000#10", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "0.25000#10-0.0i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "0.12500#10-0.0i", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "0.19238#10+0.156#5i", Greater, Less);
    test("2.0", 10, 5, "4.0000#10", Equal, Equal);
    test("0.5-0.5i", 10, 5, "1.3301#10-0.484#5i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "1.0000#10-6.90e-31#5i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "0.70703#10", Less, Equal);
    test("3.0+4.0i", 10, 5, "-7.4609#10+2.88#5i", Greater, Less);
    test("0.6+0.8i", 10, 5, "1.3047#10+0.812#5i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "0.63770#10+0.406#5i", Less, Greater);
    test("5.0", 10, 5, "32.000#10", Equal, Equal);
    test("-3.0", 10, 5, "0.12500#10", Equal, Equal);
    test("0.5", 10, 5, "1.4141#10", Less, Equal);
    test(
        "1.0e6+1.0i",
        10,
        5,
        "3.0804e300856#10+2.50e300856#5i",
        Greater,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        10,
        5,
        "4.5803e-300858#10-2.42e-300857#5i",
        Less,
        Greater,
    );
}

#[test]
fn test_power_of_2_of_complex_float_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        let (o_re_alt, o_im_alt) = z_alt.power_of_2_of_complex_float_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            ComplexFloat::power_of_2_of_complex_float_round_ref(&x, rm_re, rm_im),
            ComplexFloat::power_of_2_of_complex_float_round(x, rm_re, rm_im),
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
        "-0.3883947991#27-1.198561847#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "-0.3883947954#27-1.198561862#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "-0.3883947954#27-1.198561862#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "-0.3883947991#27-1.198561847#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "-0.3883947991#27-1.198561862#27i",
        Less,
        Less,
    );
    test("NaN", Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN-0.0i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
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
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "-0.0i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", Nearest, Floor, "0.0", Equal, Equal);
    test("0.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0", Nearest, Floor, "1.0#1", Equal, Equal);
    test("-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "1.0#1-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "2.0#1", Equal, Equal);
    test("1.0-0.0i", Nearest, Floor, "2.0#1-0.0i", Equal, Equal);
    test("-1.0", Nearest, Floor, "0.50#1", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "0.50#1-0.0i", Equal, Equal);
    test("1.0i", Nearest, Floor, "1.0#1+0.50#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "1.0#1-1.0#1i", Greater, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.50#1+0.25#1i", Greater, Less);
    test("-1.0-1.0i", Nearest, Floor, "0.50#1-0.50#1i", Greater, Less);
    test("-2.0", Nearest, Floor, "0.25#1", Equal, Equal);
    test("-2.0-0.0i", Nearest, Floor, "0.25#1-0.0i", Equal, Equal);
    test("-3.0-0.0i", Nearest, Floor, "0.12#2-0.0i", Equal, Equal);
    test("-2.0+1.0i", Nearest, Floor, "0.25#1+0.12#1i", Greater, Less);
    test("2.0", Nearest, Floor, "4.0#1", Equal, Equal);
    test("0.5-0.5i", Nearest, Floor, "1.0#1-0.50#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "1.000#7-6.964e-31#7i",
        Less,
        Less,
    );
    test("-0.5", Nearest, Floor, "0.50#1", Less, Equal);
    test("3.0+4.0i", Nearest, Floor, "-8.0#2+2.0#2i", Less, Less);
    test("0.6+0.8i", Nearest, Floor, "1.25#4+0.812#4i", Less, Less);
    test("-0.4+0.8i", Nearest, Floor, "0.625#4+0.375#4i", Less, Less);
    test("5.0", Nearest, Floor, "32.0#3", Equal, Equal);
    test("-3.0", Nearest, Floor, "0.12#2", Equal, Equal);
    test("0.5", Nearest, Floor, "1.0#1", Less, Equal);
    test(
        "1.0e6+1.0i",
        Nearest,
        Floor,
        "3.065e300856#7+2.533e300856#7i",
        Less,
        Less,
    );
    test(
        "-1.0e6-2.0i",
        Nearest,
        Floor,
        "4.586e-300858#7-2.459e-300857#7i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round(x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round_ref(&x, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round(x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round_ref(&x, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round(x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round_ref(&x, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round(x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_round_ref(&x, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec(x, 0, 10);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_ref(&x, 0, 10);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec(x, 10, 0);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_prec_ref(&x, 10, 0);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_round(x, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_round_ref(&x, Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_round(x, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ComplexFloat::power_of_2_of_complex_float_round_ref(&x, Floor, Exact);
}

#[test]
#[should_panic]
fn power_of_2_of_complex_float_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.power_of_2_of_complex_float_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_of_complex_float_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::power_of_2_of_complex_float_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::power_of_2_of_complex_float_prec_round(
        x.clone(),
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
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.power_of_2_of_complex_float_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::power_of_2_of_complex_float_prec_round(
            (&x).conjugate(),
            prec_re,
            prec_im,
            rm_re,
            -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of a `Float`, if the input is real
    if x.imaginary == 0u32 {
        let (real, o) = Float::power_of_2_of_float_prec_round_ref(&x.real, prec_re, rm_re);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&real));
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
    }
    if x.real.is_finite() && x.imaginary.is_finite() {
        // - agrees with the function of a `GaussianRational`, except for the signs of zeros
        let q = GaussianRational::try_from(&x).unwrap();
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::power_of_2_gaussian_rational_prec_round(
            q, prec_re, prec_im, rm_re, rm_im,
        );
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
        // - agrees with `ComplexBigExponentFloat`, unless it overflows or underflows
        if x.real.get_exponent().is_none_or(|e| e < 25) {
            let (z_alt, o_re_alt, o_im_alt) =
                ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
                    ComplexBigExponentFloat::from(&x),
                    prec_re,
                    prec_im,
                    rm_re,
                    rm_im,
                );
            if x.imaginary.get_exponent().is_none_or(|e| e > -1000) {
                assert_eq!(
                    ComparableComplexBigExponentFloatRef(&z_alt),
                    ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
                );
                assert_eq!(o_re_alt, o_re);
                assert_eq!(o_im_alt, o_im);
            }
        }
    }
}

#[test]
fn power_of_2_of_complex_float_prec_round_properties() {
    complex_float_part_precs_and_rms_gen_var_7()
        .test_properties(power_of_2_of_complex_float_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_of_complex_float_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::power_of_2_of_complex_float_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_2_of_complex_float_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.power_of_2_of_complex_float_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::power_of_2_of_complex_float_prec_round_ref(
        &x, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::power_of_2_of_complex_float_prec((&x).conjugate(), prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_2_of_complex_float_prec_properties() {
    complex_float_part_precs_gen().test_properties(power_of_2_of_complex_float_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn power_of_2_of_complex_float_round_helper(
    (x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::power_of_2_of_complex_float_round_ref(&x, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_2_of_complex_float_round(x.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.power_of_2_of_complex_float_round_assign(rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::power_of_2_of_complex_float_prec_round_ref(&x, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary.is_finite() && !x.real.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::power_of_2_of_complex_float_round((&x).conjugate(), rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn power_of_2_of_complex_float_round_properties() {
    complex_float_rms_gen_var_6().test_properties(power_of_2_of_complex_float_round_helper);
}

// Inputs for which a part of the result is extremely close to a number with few bits, and other
// values that need care.
#[test]
fn power_of_2_of_complex_float_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) =
            ComplexFloat::power_of_2_of_complex_float_prec_round(x, 5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Down,
        Up,
        "0.f8+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000i",
        Up,
        Down,
        "1.0+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-100000001i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        Floor,
        Ceiling,
        "7.c+5.8cE-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        Ceiling,
        Floor,
        "8.0+5.8aE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        Down,
        Up,
        "7.c+5.8cE-100000000i",
        Less,
        Greater,
    );
    test(
        "3.0+1.0E-100000000i",
        Up,
        Down,
        "8.0+5.8aE-100000000i",
        Greater,
        Less,
    );
    test(
        "3.0+1.0E-100000000i",
        Nearest,
        Nearest,
        "8.0+5.8cE-100000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "0.7c-5.8aE-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "0.80-5.8cE-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Down,
        Up,
        "0.7c-5.8cE-100000001i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-100000000i",
        Up,
        Down,
        "0.80-5.8aE-100000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "0.80-5.8cE-100000001i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-100000000i",
        Floor,
        Ceiling,
        "3.e-2.c5E-100000000i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-100000000i",
        Ceiling,
        Floor,
        "4.0-2.c6E-100000000i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-100000000i",
        Down,
        Up,
        "3.e-2.c6E-100000000i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-100000000i",
        Up,
        Down,
        "4.0-2.c5E-100000000i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-100000000i",
        Nearest,
        Nearest,
        "4.0-2.c6E-100000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "1.0+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.1+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "0.f8+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.0+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Down,
        Up,
        "0.f8+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Up,
        Down,
        "1.0+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "-1.0E-100000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.0+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.1+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Down,
        Up,
        "1.0+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Up,
        Down,
        "1.1+b.14E-100000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.0+b.18E-100000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Floor,
        Ceiling,
        "1.6+f.b0E-100000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Ceiling,
        Floor,
        "1.7+f.acE-100000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Down,
        Up,
        "1.6+f.b0E-100000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-100000000i",
        Up,
        Down,
        "1.7+f.acE-100000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-100000000i",
        Nearest,
        Nearest,
        "1.7+f.b0E-100000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456i", Ceiling, Floor, "1.0", Greater, Less);
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "0.f8+1.000E-268435456i",
        Less,
        Greater,
    );
    test("1.0E-268435456i", Up, Down, "1.0", Greater, Less);
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "1.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "3fffffff.0+1.0i",
        Floor,
        Ceiling,
        "6.0E+268435455+5.1eE+268435455i",
        Less,
        Greater,
    );
    test(
        "3fffffff.0+1.0i",
        Ceiling,
        Floor,
        "6.4E+268435455+5.1cE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.0+1.0i",
        Down,
        Up,
        "6.0E+268435455+5.1eE+268435455i",
        Less,
        Greater,
    );
    test(
        "3fffffff.0+1.0i",
        Up,
        Down,
        "6.4E+268435455+5.1cE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.0+1.0i",
        Nearest,
        Nearest,
        "6.4E+268435455+5.1cE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.8+1.0i",
        Floor,
        Ceiling,
        "7.cE+268435455+7.3cE+268435455i",
        Less,
        Greater,
    );
    test(
        "3fffffff.8+1.0i",
        Ceiling,
        Floor,
        "Infinity+7.3aE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.8+1.0i",
        Down,
        Up,
        "7.cE+268435455+7.3cE+268435455i",
        Less,
        Greater,
    );
    test(
        "3fffffff.8+1.0i",
        Up,
        Down,
        "Infinity+7.3aE+268435455i",
        Greater,
        Less,
    );
    test(
        "3fffffff.8+1.0i",
        Nearest,
        Nearest,
        "Infinity+7.3aE+268435455i",
        Greater,
        Less,
    );
    test(
        "-3fffffff.0+1.0i",
        Floor,
        Ceiling,
        "1.8E-268435456+1.478E-268435456i",
        Less,
        Greater,
    );
    test(
        "-3fffffff.0+1.0i",
        Ceiling,
        Floor,
        "1.9E-268435456+1.470E-268435456i",
        Greater,
        Less,
    );
    test(
        "-3fffffff.0+1.0i",
        Down,
        Up,
        "1.8E-268435456+1.478E-268435456i",
        Less,
        Greater,
    );
    test(
        "-3fffffff.0+1.0i",
        Up,
        Down,
        "1.9E-268435456+1.470E-268435456i",
        Greater,
        Less,
    );
    test(
        "-3fffffff.0+1.0i",
        Nearest,
        Nearest,
        "1.9E-268435456+1.470E-268435456i",
        Greater,
        Less,
    );
    test(
        "-40000001.0+1.0i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-40000001.0+1.0i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-40000001.0+1.0i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-40000001.0+1.0i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test("-40000001.0+1.0i", Nearest, Nearest, "0.0", Less, Less);
    test(
        "-40000000.0+1.0E-10i",
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-40000000.0+1.0E-10i",
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-40000000.0+1.0E-10i",
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "-40000000.0+1.0E-10i",
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "-40000000.0+1.0E-10i",
        Nearest,
        Nearest,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Floor,
        Ceiling,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Ceiling,
        Floor,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Down,
        Up,
        "7.cE+268435455+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+100000000+1.0i",
        Up,
        Down,
        "Infinity+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+100000000+1.0i",
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100000000-1.0i",
        Floor,
        Ceiling,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100000000-1.0i",
        Ceiling,
        Floor,
        "1.0E-268435456-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100000000-1.0i",
        Down,
        Up,
        "-1.000E-268435456i",
        Less,
        Less,
    );
    test(
        "-1.0E+100000000-1.0i",
        Up,
        Down,
        "1.0E-268435456-0.0i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+100000000-1.0i",
        Nearest,
        Nearest,
        "-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+8+4.0i",
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E+8+4.0i",
        Ceiling,
        Floor,
        "-7.cE+268435455+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E+8+4.0i",
        Down,
        Up,
        "-7.cE+268435455+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8+4.0i",
        Up,
        Down,
        "-Infinity+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0E+8+4.0i",
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8+4.0i",
        Floor,
        Ceiling,
        "-1.0E-268435456+1.000E-268435456i",
        Less,
        Greater,
    );
    test("-1.0E+8+4.0i", Ceiling, Floor, "-0.0", Greater, Less);
    test(
        "-1.0E+8+4.0i",
        Down,
        Up,
        "-0.0+1.000E-268435456i",
        Greater,
        Greater,
    );
    test("-1.0E+8+4.0i", Up, Down, "-1.0E-268435456", Less, Less);
    test("-1.0E+8+4.0i", Nearest, Nearest, "-0.0", Greater, Less);
    test("1.0+1.0i", Floor, Ceiling, "1.8+1.478i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "1.9+1.470i", Greater, Less);
    test("1.0+1.0i", Down, Up, "1.8+1.478i", Less, Greater);
    test("1.0+1.0i", Up, Down, "1.9+1.470i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "1.9+1.470i", Greater, Less);
    test("1.8-0.0i", Floor, Ceiling, "2.c-0.0i", Less, Equal);
    test("1.8-0.0i", Ceiling, Floor, "2.e-0.0i", Greater, Equal);
    test("1.8-0.0i", Down, Up, "2.c-0.0i", Less, Equal);
    test("1.8-0.0i", Up, Down, "2.e-0.0i", Greater, Equal);
    test("1.8-0.0i", Nearest, Nearest, "2.e-0.0i", Greater, Equal);
}

#[test]
fn test_power_of_2() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_alt = x.clone();
        z_alt.power_of_2_assign();
        for z in [ComplexFloat::power_of_2(&x), ComplexFloat::power_of_2(x), z_alt] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "-0.3883947991#27-1.198561862#27i");
    test("NaN", "NaN");
    test("NaN-0.0i", "NaN-0.0i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "NaN+NaN*i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-Infinity*i");
    test("Infinity+Infinity*i", "Infinity+NaN*i");
    test("Infinity+NaN*i", "Infinity+NaN*i");
    test("-Infinity", "0.0");
    test("-Infinity-0.0i", "-0.0i");
    test("-Infinity+1.0i", "0.0");
    test("-Infinity-Infinity*i", "0.0");
    test("0.0", "1.0#1");
    test("-0.0", "1.0#1");
    test("-0.0i", "1.0#1-0.0i");
    test("-0.0-0.0i", "1.0#1-0.0i");
    test("1.0", "2.0#1");
    test("1.0-0.0i", "2.0#1-0.0i");
    test("-1.0", "0.50#1");
    test("-1.0-0.0i", "0.50#1-0.0i");
    test("1.0i", "1.0#1+0.50#1i");
    test("-1.0i", "1.0#1-0.50#1i");
    test("-1.0+1.0i", "0.50#1+0.25#1i");
    test("-1.0-1.0i", "0.50#1-0.25#1i");
    test("-2.0", "0.25#1");
    test("-2.0-0.0i", "0.25#1-0.0i");
    test("-3.0-0.0i", "0.12#2-0.0i");
    test("-2.0+1.0i", "0.25#1+0.12#1i");
    test("2.0", "4.0#1");
    test("0.5-0.5i", "1.0#1-0.50#1i");
    test("1.0e-30-1.0e-30i", "1.000#7-6.903e-31#7i");
    test("-0.5", "0.50#1");
    test("3.0+4.0i", "-8.0#2+3.0#2i");
    test("0.6+0.8i", "1.25#4+0.812#4i");
    test("-0.4+0.8i", "0.625#4+0.406#4i");
}

#[test]
fn power_of_2_properties() {
    complex_float_gen().test_properties(|x| {
        let z = ComplexFloat::power_of_2(&x);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::power_of_2(x.clone())),
            ComparableComplexFloatRef(&z)
        );
        let mut z_alt = x.clone();
        z_alt.power_of_2_assign();
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &ComplexFloat::power_of_2_of_complex_float_round_ref(&x, Nearest, Nearest).0
            ),
            ComparableComplexFloatRef(&z)
        );
    });
}

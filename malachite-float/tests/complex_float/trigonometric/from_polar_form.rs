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
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::trigonometric::traits::FromPolarForm;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    float_pair_gen, float_pair_part_precs_and_rms_gen_var_1,
    float_pair_part_precs_and_rms_gen_var_2, float_pair_part_precs_gen,
    float_pair_period_part_precs_and_rms_gen, float_pair_period_part_precs_gen,
    float_pair_period_rms_gen, float_pair_rms_gen_var_1, float_pair_rms_gen_var_2,
};
use malachite_float::{
    BigExponentFloat, ComparableComplexFloatRef, ComparableFloatRef, ComplexBigExponentFloat,
    ComplexFloat, Float,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

#[test]
fn test_from_polar_form_prec_round() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_prec_round(
                r.clone(),
                theta.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::from_polar_form_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Floor,
        Ceiling,
        "1.0#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Ceiling,
        Floor,
        "2.0#1-4.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Down,
        Up,
        "1.0#1-4.0#1i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Up,
        Down,
        "2.0#1-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Floor,
        Ceiling,
        "1.0#1-2.3541011580806721181129289009382#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Ceiling,
        Floor,
        "2.0#1-2.3541011580806721181129289009414#100i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Down,
        Up,
        "1.0#1-2.3541011580806721181129289009414#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Up,
        Down,
        "2.0#1-2.3541011580806721181129289009382#100i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-2.3541011580806721181129289009414#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Floor,
        Ceiling,
        "1.3591407990781159318364148385013#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Ceiling,
        Floor,
        "1.3591407990781159318364148385028#100-4.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Down,
        Up,
        "1.3591407990781159318364148385013#100-4.0#1i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Up,
        Down,
        "1.3591407990781159318364148385028#100-2.0#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        Nearest,
        Nearest,
        "1.3591407990781159318364148385013#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Floor,
        Ceiling,
        "1.3591404#20-2.3541011580806721#53i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Ceiling,
        Floor,
        "1.3591423#20-2.3541011580806726#53i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Down,
        Up,
        "1.3591404#20-2.3541011580806726#53i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Up,
        Down,
        "1.3591423#20-2.3541011580806721#53i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        Nearest,
        Nearest,
        "1.3591404#20-2.3541011580806721#53i",
        Less,
        Greater,
    );
    test(
        "NaN",
        "NaN",
        10,
        5,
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
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "0.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "NaN", "-0.0", 10, 5, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test(
        "NaN",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "Infinity", 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "-0.0", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test("0.0", "1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "-1.0", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test("0.0", "2.0", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal);
    test(
        "0.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-0.0", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-1.0", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "2.0", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test("-0.0", "-2.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.54004#10+0.844#5i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.54004#10-0.844#5i",
        Less,
        Less,
    );
    test(
        "1.0",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.41602#10+0.906#5i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.41602#10-0.906#5i",
        Greater,
        Greater,
    );
    test(
        "-1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.54004#10-0.844#5i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.54004#10+0.844#5i",
        Greater,
        Greater,
    );
    test(
        "-1.0",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.41602#10-0.906#5i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "0.41602#10+0.906#5i",
        Less,
        Less,
    );
    test(
        "3.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.6211#10+2.50#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.6211#10-2.50#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2480#10+2.75#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-2.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.2480#10-2.75#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "2.88#5+3.06e-30#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "3.00#5+2.96e-30#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "2.88#5+3.06e-30#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "3.00#5+2.96e-30#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "3.00#5+2.96e-30#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0#5-3.16e-29#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0#5-3.31e-29#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "-32.0#5-3.31e-29#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "-34.0#5-3.16e-29#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0#5-3.31e-29#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "2.88#5-2.97e-1000#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "3.00#5-3.09e-1000#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "2.88#5-3.09e-1000#5i",
        Less,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "3.00#5-2.97e-1000#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "3.00#5-2.97e-1000#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0#5+3.42e-999#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0#5+3.23e-999#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "-32.0#5+3.42e-999#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "-34.0#5+3.23e-999#5i",
        Less,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0#5+3.23e-999#5i",
        Greater,
        Less,
    );
    test("3.0", "0.0", 2, 1, Exact, Exact, "3.0#2", Equal, Equal);
    // - real.is_none() && imaginary.is_some()
    test(
        "3.0",
        "1.0e-20",
        200,
        5,
        Floor,
        Ceiling,
        "2.9999999999999999999999999999999999999998514175212307109963358#200+3.05e-20#5i",
        Less,
        Greater,
    );
    // - real.is_some() && imaginary.is_none()
    test(
        "3.0",
        "1.0e-20",
        5,
        200,
        Floor,
        Ceiling,
        "2.88#5+2.9857911390714086952158368148957379162311061025913090990207354e-20#200i",
        Less,
        Greater,
    );
}

#[test]
fn test_from_polar_form_prec() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_prec(r.clone(), theta.clone(), prec_re, prec_im),
            ComplexFloat::from_polar_form_prec_ref(&r, &theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-1.0471976",
        1,
        1,
        "1.0#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        1,
        100,
        "1.0#1-2.3541011580806721181129289009414#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        100,
        1,
        "1.3591407990781159318364148385013#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        20,
        53,
        "1.3591404#20-2.3541011580806721#53i",
        Less,
        Greater,
    );
    test("NaN", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "-0.0", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN", "1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", "NaN", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test(
        "Infinity",
        "Infinity",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0.0", 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "-0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test(
        "Infinity",
        "1.0",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-1.0",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "2.0",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-2.0",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "NaN", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        "Infinity",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-Infinity", "-0.0", 10, 5, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "1.0",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-2.0",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, "0.0", Equal, Equal);
    test("0.0", "Infinity", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-Infinity", 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "1.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-1.0", 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "2.0", 10, 5, "-0.0", Equal, Equal);
    test("0.0", "-2.0", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "NaN", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "Infinity", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-Infinity", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "0.0", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "1.0", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-1.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "2.0", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0", "-2.0", 10, 5, "0.0", Equal, Equal);
    test("1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", "-0.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0", "1.0", 10, 5, "0.54004#10+0.844#5i", Less, Greater);
    test("1.0", "-1.0", 10, 5, "0.54004#10-0.844#5i", Less, Less);
    test("1.0", "2.0", 10, 5, "-0.41602#10+0.906#5i", Greater, Less);
    test(
        "1.0",
        "-2.0",
        10,
        5,
        "-0.41602#10-0.906#5i",
        Greater,
        Greater,
    );
    test("-1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "0.0", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-1.0", "-0.0", 10, 5, "-1.0000#10", Equal, Equal);
    test("-1.0", "1.0", 10, 5, "-0.54004#10-0.844#5i", Greater, Less);
    test(
        "-1.0",
        "-1.0",
        10,
        5,
        "-0.54004#10+0.844#5i",
        Greater,
        Greater,
    );
    test("-1.0", "2.0", 10, 5, "0.41602#10-0.906#5i", Less, Greater);
    test("-1.0", "-2.0", 10, 5, "0.41602#10+0.906#5i", Less, Less);
    test("3.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 10, 5, "3.0000#10", Equal, Equal);
    test("3.0", "-0.0", 10, 5, "3.0000#10-0.0i", Equal, Equal);
    test("3.0", "1.0", 10, 5, "1.6211#10+2.50#5i", Greater, Less);
    test("3.0", "-1.0", 10, 5, "1.6211#10-2.50#5i", Greater, Greater);
    test("3.0", "2.0", 10, 5, "-1.2480#10+2.75#5i", Greater, Greater);
    test("3.0", "-2.0", 10, 5, "-1.2480#10-2.75#5i", Greater, Less);
}

#[test]
fn test_from_polar_form_round() {
    let test = |r, theta, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_round(r.clone(), theta.clone(), rm_re, rm_im),
            ComplexFloat::from_polar_form_round_ref(&r, &theta, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-1.0471976",
        Floor,
        Ceiling,
        "1.359140798#27-2.354101151#27i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        Ceiling,
        Floor,
        "1.359140813#27-2.354101181#27i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        Down,
        Up,
        "1.359140798#27-2.354101181#27i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "-1.0471976",
        Up,
        Down,
        "1.359140813#27-2.354101151#27i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "-1.0471976",
        Nearest,
        Nearest,
        "1.359140798#27-2.354101151#27i",
        Less,
        Greater,
    );
    test("NaN", "NaN", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "Infinity", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", Down, Up, "NaN", Equal, Equal);
    test("NaN", "-0.0", Down, Up, "NaN-0.0i", Equal, Equal);
    test("NaN", "1.0", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-1.0", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "2.0", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-2.0", Down, Up, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        "NaN",
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "Infinity",
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", Down, Up, "-Infinity-0.0i", Equal, Equal);
    test("-Infinity", "-0.0", Down, Up, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "1.0",
        Down,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        Down,
        Up,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "2.0",
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-2.0",
        Down,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0", "NaN", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "Infinity", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-Infinity", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "0.0", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.0", Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "1.0", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-1.0", Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "2.0", Down, Up, "-0.0i", Equal, Equal);
    test("-0.0", "-2.0", Down, Up, "0.0", Equal, Equal);
    test("3.0", "NaN", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "Infinity", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", Down, Up, "3.0#2", Equal, Equal);
    test("3.0", "-0.0", Down, Up, "3.0#2-0.0i", Equal, Equal);
    test("3.0", "1.0", Down, Up, "1.5#2+3.0#2i", Less, Greater);
    test("3.0", "-1.0", Down, Up, "1.5#2-3.0#2i", Less, Less);
    test("3.0", "2.0", Down, Up, "-1.0#2+3.0#2i", Greater, Greater);
    test("3.0", "-2.0", Down, Up, "-1.0#2-3.0#2i", Greater, Less);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round(r, theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round(r, theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_3() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round(r, theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_3() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_fail_4() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round(r, theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_prec_round_ref_fail_4() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_prec_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec(r, theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_prec_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_ref(&r, &theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_prec_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec(r, theta, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_prec_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_prec_ref(&r, &theta, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_round_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_round(r, theta, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_round_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_round_ref(&r, &theta, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_round_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_round(r, theta, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_round_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_round_ref(&r, &theta, Floor, Exact);
}

fn from_polar_form_prec_round_helper(
    (r, theta, prec_re, prec_im, rm_re, rm_im): (
        Float,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_prec_round(
        r.clone(),
        theta.clone(),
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
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_prec_round_ref(
            &r, &-&theta, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_prec_round_ref(
            &-&r, &theta, prec_re, prec_im, -rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec_round(
        BigExponentFloat::from(&r),
        BigExponentFloat::from(&theta),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if r is 1, the parts are the cosine and sine
    if rm_re != Exact && rm_im != Exact {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_round_ref(
            &Float::ONE,
            &theta,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let (c, o_c) = theta.cos_prec_round_ref(prec_re, rm_re);
        let (s, o_s) = theta.sin_prec_round_ref(prec_im, rm_im);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&c));
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&s));
        assert_eq!(o_re, o_c);
        assert_eq!(o_im, o_s);
    }
}

#[test]
fn from_polar_form_prec_round_properties() {
    float_pair_part_precs_and_rms_gen_var_1().test_properties(from_polar_form_prec_round_helper);
}

fn from_polar_form_prec_helper((r, theta, prec_re, prec_im): (Float, Float, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_prec(r.clone(), theta.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_prec_round_ref(
        &r, &theta, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_prec_ref(&r, &-&theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_prec_ref(&-&r, &theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_prec(
        BigExponentFloat::from(&r),
        BigExponentFloat::from(&theta),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if r is 1, the parts are the cosine and sine
    {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_prec_ref(&Float::ONE, &theta, prec_re, prec_im);
        let (c, o_c) = theta.cos_prec_ref(prec_re);
        let (s, o_s) = theta.sin_prec_ref(prec_im);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&c));
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&s));
        assert_eq!(o_re, o_c);
        assert_eq!(o_im, o_s);
    }
}

#[test]
fn from_polar_form_prec_properties() {
    float_pair_part_precs_gen().test_properties(from_polar_form_prec_helper);
}

fn from_polar_form_round_helper(
    (r, theta, rm_re, rm_im): (Float, Float, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_round_ref(&r, &theta, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_round(r.clone(), theta.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(r.significant_bits(), theta.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_round_ref(&r, &-&theta, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_round_ref(&-&r, &theta, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn from_polar_form_round_properties() {
    float_pair_rms_gen_var_1().test_properties(from_polar_form_round_helper);
}

#[test]
fn test_from_polar_form_with_period_prec_round() {
    let test = |r,
                theta,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_with_period_prec_round(
                r.clone(),
                theta.clone(),
                u,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::from_polar_form_with_period_prec_round_ref(
                &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Floor,
        Ceiling,
        "-0.50#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Ceiling,
        Floor,
        "-0.25#1-4.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Down,
        Up,
        "-0.25#1-4.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Up,
        Down,
        "-0.50#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        Nearest,
        Nearest,
        "-0.50#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Floor,
        Ceiling,
        "-0.50#1-2.6745033024419679369608769744996#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Ceiling,
        Floor,
        "-0.25#1-2.6745033024419679369608769745027#100i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Down,
        Up,
        "-0.25#1-2.6745033024419679369608769745027#100i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Up,
        Down,
        "-0.50#1-2.6745033024419679369608769744996#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        Nearest,
        Nearest,
        "-0.50#1-2.6745033024419679369608769744996#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Floor,
        Ceiling,
        "-0.48588893733287291279071623788935#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Ceiling,
        Floor,
        "-0.48588893733287291279071623788895#100-4.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Down,
        Up,
        "-0.48588893733287291279071623788895#100-4.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Up,
        Down,
        "-0.48588893733287291279071623788935#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        Nearest,
        Nearest,
        "-0.48588893733287291279071623788935#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Floor,
        Ceiling,
        "-0.48588896#20-2.6745033024419675#53i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Ceiling,
        Floor,
        "-0.48588848#20-2.6745033024419680#53i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Down,
        Up,
        "-0.48588848#20-2.6745033024419680#53i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Up,
        Down,
        "-0.48588896#20-2.6745033024419675#53i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        Nearest,
        Nearest,
        "-0.48588896#20-2.6745033024419680#53i",
        Less,
        Less,
    );
    test(
        "NaN",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "0.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "NaN", "-0.0", 360, 10, 5, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test(
        "NaN",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "90.0", 360, 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test(
        "NaN", "-90.0", 360, 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test(
        "NaN",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "180.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "NaN", "-180.0", 360, 10, 5, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test(
        "NaN",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "270.0", 360, 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test(
        "NaN",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN", "360.0", 360, 10, 5, Nearest, Nearest, "NaN", Equal, Equal,
    );
    test(
        "Infinity",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 360, 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "270.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "360.0", 360, 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-Infinity",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "270.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "360.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0", "NaN", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "0.0", "0.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-0.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "0.0", "30.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "60.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-60.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "0.0", "90.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "-90.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "0.0", "120.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "0.0", "150.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "0.0", "180.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "0.0",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "0.0", "270.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "0.0", "45.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "1.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "0.0", "360.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-0.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-60.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-90.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "120.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-0.0", "150.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-0.0", "180.0", 360, 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test(
        "-0.0", "-180.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "210.0", 360, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0", "270.0", 360, 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "360.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "1.0", "90.0", 360, 10, 5, Nearest, Nearest, "1.00#5i", Equal, Equal,
    );
    test(
        "1.0", "-90.0", 360, 10, 5, Nearest, Nearest, "-1.00#5i", Equal, Equal,
    );
    test(
        "1.0",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.86621#10+0.500#5i",
        Less,
        Equal,
    );
    test(
        "1.0",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.86621#10-0.500#5i",
        Less,
        Equal,
    );
    test(
        "1.0", "270.0", 360, 10, 5, Nearest, Nearest, "-1.00#5i", Equal, Equal,
    );
    test(
        "1.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.70703#10+0.719#5i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10+0.0176#5i",
        Greater,
        Greater,
    );
    test(
        "1.0",
        "360.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.86621#10-0.500#5i",
        Less,
        Equal,
    );
    test(
        "-1.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test(
        "-1.0",
        "90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-90.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test(
        "-1.0",
        "270.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-0.70703#10-0.719#5i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0176#5i",
        Less,
        Less,
    );
    test(
        "-1.0",
        "360.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "NaN",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-Infinity",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-0.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "30.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "2.5977#10+1.50#5i",
        Less,
        Equal,
    );
    test(
        "3.0",
        "60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.5000#10+2.62#5i",
        Equal,
        Greater,
    );
    test(
        "3.0",
        "-60.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "1.5000#10-2.62#5i",
        Equal,
        Less,
    );
    test(
        "3.0", "90.0", 360, 10, 5, Nearest, Nearest, "3.00#5i", Equal, Equal,
    );
    test(
        "3.0", "-90.0", 360, 10, 5, Nearest, Nearest, "-3.00#5i", Equal, Equal,
    );
    test(
        "3.0",
        "120.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-1.5000#10+2.62#5i",
        Equal,
        Greater,
    );
    test(
        "3.0",
        "150.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-2.5977#10+1.50#5i",
        Greater,
        Equal,
    );
    test(
        "3.0",
        "180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-180.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "210.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "-2.5977#10-1.50#5i",
        Greater,
        Equal,
    );
    test(
        "3.0", "270.0", 360, 10, 5, Nearest, Nearest, "-3.00#5i", Equal, Equal,
    );
    test(
        "3.0",
        "45.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "2.1211#10+2.12#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10+0.0527#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "360.0",
        360,
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "2.88#5+5.24e-32#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "3.00#5+4.93e-32#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Down,
        Up,
        "2.88#5+5.24e-32#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Up,
        Down,
        "3.00#5+4.93e-32#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "3.00#5+5.24e-32#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "-34.0#5-5.67e-31#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "-32.0#5-5.92e-31#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Down,
        Up,
        "-32.0#5-5.92e-31#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Up,
        Down,
        "-34.0#5-5.67e-31#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "-32.0#5-5.67e-31#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "2.88#5-5.20e-1002#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "3.00#5-5.39e-1002#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Down,
        Up,
        "2.88#5-5.39e-1002#5i",
        Less,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Up,
        Down,
        "3.00#5-5.20e-1002#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "3.00#5-5.20e-1002#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Floor,
        Ceiling,
        "-34.0#5+5.95e-1001#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Ceiling,
        Floor,
        "-32.0#5+5.65e-1001#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Down,
        Up,
        "-32.0#5+5.95e-1001#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Up,
        Down,
        "-34.0#5+5.65e-1001#5i",
        Less,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        360,
        5,
        5,
        Nearest,
        Nearest,
        "-32.0#5+5.65e-1001#5i",
        Greater,
        Less,
    );
    test("3.0", "0.0", 360, 2, 1, Exact, Exact, "3.0#2", Equal, Equal);
    test(
        "3.0", "180.0", 360, 2, 1, Exact, Exact, "-3.0#2", Equal, Equal,
    );
    test(
        "3.0", "90.0", 360, 1, 2, Exact, Exact, "3.0#2i", Equal, Equal,
    );
    test(
        "3.0",
        "30.0",
        360,
        5,
        2,
        Floor,
        Exact,
        "2.50#5+1.5#2i",
        Less,
        Equal,
    );
    test(
        "33.0",
        "30.0",
        360,
        5,
        5,
        Up,
        Nearest,
        "29.0#5+16.0#5i",
        Greater,
        Less,
    );
    test(
        "33.0",
        "60.0",
        360,
        5,
        5,
        Nearest,
        Down,
        "16.0#5+28.0#5i",
        Less,
        Less,
    );
    test(
        "0.0", "1.0", 0, 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "1.0",
        0,
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0",
        7,
        10,
        5,
        Nearest,
        Nearest,
        "1.8711#10+2.38#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "1.0",
        18446744073709551615,
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10+1.03e-18#5i",
        Greater,
        Greater,
    );
}

#[test]
fn test_from_polar_form_with_period_prec() {
    let test = |r,
                theta,
                u: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_with_period_prec(
                r.clone(),
                theta.clone(),
                u,
                prec_re,
                prec_im,
            ),
            ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, u, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        1,
        "-0.50#1-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        1,
        100,
        "-0.50#1-2.6745033024419679369608769744996#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        100,
        1,
        "-0.48588893733287291279071623788935#100-2.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        20,
        53,
        "-0.48588896#20-2.6745033024419680#53i",
        Less,
        Less,
    );
    test("NaN", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 360, 10, 5, "NaN", Equal, Equal);
    test("NaN", "-0.0", 360, 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN", "30.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "60.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-60.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "90.0", 360, 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "-90.0", 360, 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "120.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "150.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "180.0", 360, 10, 5, "NaN", Equal, Equal);
    test("NaN", "-180.0", 360, 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN", "210.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "270.0", 360, 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "45.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1.0", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "360.0", 360, 10, 5, "NaN", Equal, Equal);
    test(
        "Infinity",
        "NaN",
        360,
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        360,
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0.0", 360, 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity",
        "-0.0",
        360,
        10,
        5,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "30.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "60.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-60.0",
        360,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "90.0", 360, 10, 5, "Infinity*i", Equal, Equal);
    test("Infinity", "-90.0", 360, 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "Infinity",
        "120.0",
        360,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "150.0",
        360,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "180.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test(
        "Infinity",
        "-180.0",
        360,
        10,
        5,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "210.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "270.0", 360, 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "Infinity",
        "45.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "360.0", 360, 10, 5, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "NaN",
        360,
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        360,
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        360,
        10,
        5,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity", "-0.0", 360, 10, 5, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "30.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "60.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-60.0",
        360,
        10,
        5,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "90.0",
        360,
        10,
        5,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-90.0",
        360,
        10,
        5,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "120.0",
        360,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "150.0",
        360,
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "180.0",
        360,
        10,
        5,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-Infinity", "-180.0", 360, 10, 5, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "210.0",
        360,
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "270.0",
        360,
        10,
        5,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "45.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        360,
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "360.0",
        360,
        10,
        5,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-Infinity", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "30.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "60.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-60.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "90.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "-90.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "120.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("0.0", "150.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("0.0", "180.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("0.0", "-180.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("0.0", "210.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("0.0", "270.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "45.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "1.0", 360, 10, 5, "0.0", Equal, Equal);
    test("0.0", "360.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "NaN", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-Infinity", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "0.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "30.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "60.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-60.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "90.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-90.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "120.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0", "150.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0", "180.0", 360, 10, 5, "-0.0i", Equal, Equal);
    test("-0.0", "-180.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "210.0", 360, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "270.0", 360, 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "45.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "1.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "360.0", 360, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "0.0", 360, 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", "-0.0", 360, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test(
        "1.0",
        "30.0",
        360,
        10,
        5,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test(
        "1.0",
        "60.0",
        360,
        10,
        5,
        "0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "-60.0",
        360,
        10,
        5,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test("1.0", "90.0", 360, 10, 5, "1.00#5i", Equal, Equal);
    test("1.0", "-90.0", 360, 10, 5, "-1.00#5i", Equal, Equal);
    test(
        "1.0",
        "120.0",
        360,
        10,
        5,
        "-0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test(
        "1.0",
        "150.0",
        360,
        10,
        5,
        "-0.86621#10+0.500#5i",
        Less,
        Equal,
    );
    test("1.0", "180.0", 360, 10, 5, "-1.0000#10", Equal, Equal);
    test("1.0", "-180.0", 360, 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test(
        "1.0",
        "210.0",
        360,
        10,
        5,
        "-0.86621#10-0.500#5i",
        Less,
        Equal,
    );
    test("1.0", "270.0", 360, 10, 5, "-1.00#5i", Equal, Equal);
    test(
        "1.0",
        "45.0",
        360,
        10,
        5,
        "0.70703#10+0.719#5i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "1.0",
        360,
        10,
        5,
        "1.0000#10+0.0176#5i",
        Greater,
        Greater,
    );
    test("1.0", "360.0", 360, 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "0.0", 360, 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-1.0", "-0.0", 360, 10, 5, "-1.0000#10", Equal, Equal);
    test(
        "-1.0",
        "30.0",
        360,
        10,
        5,
        "-0.86621#10-0.500#5i",
        Less,
        Equal,
    );
    test(
        "-1.0",
        "60.0",
        360,
        10,
        5,
        "-0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "-60.0",
        360,
        10,
        5,
        "-0.50000#10+0.875#5i",
        Equal,
        Greater,
    );
    test("-1.0", "90.0", 360, 10, 5, "-0.0-1.00#5i", Equal, Equal);
    test("-1.0", "-90.0", 360, 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test(
        "-1.0",
        "120.0",
        360,
        10,
        5,
        "0.50000#10-0.875#5i",
        Equal,
        Less,
    );
    test(
        "-1.0",
        "150.0",
        360,
        10,
        5,
        "0.86621#10-0.500#5i",
        Greater,
        Equal,
    );
    test("-1.0", "180.0", 360, 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", "-180.0", 360, 10, 5, "1.0000#10", Equal, Equal);
    test(
        "-1.0",
        "210.0",
        360,
        10,
        5,
        "0.86621#10+0.500#5i",
        Greater,
        Equal,
    );
    test("-1.0", "270.0", 360, 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test(
        "-1.0",
        "45.0",
        360,
        10,
        5,
        "-0.70703#10-0.719#5i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "1.0",
        360,
        10,
        5,
        "-1.0000#10-0.0176#5i",
        Less,
        Less,
    );
    test("-1.0", "360.0", 360, 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("3.0", "NaN", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 360, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 360, 10, 5, "3.0000#10", Equal, Equal);
    test("3.0", "-0.0", 360, 10, 5, "3.0000#10-0.0i", Equal, Equal);
    test("3.0", "30.0", 360, 10, 5, "2.5977#10+1.50#5i", Less, Equal);
    test(
        "3.0",
        "60.0",
        360,
        10,
        5,
        "1.5000#10+2.62#5i",
        Equal,
        Greater,
    );
    test("3.0", "-60.0", 360, 10, 5, "1.5000#10-2.62#5i", Equal, Less);
    test("3.0", "90.0", 360, 10, 5, "3.00#5i", Equal, Equal);
    test("3.0", "-90.0", 360, 10, 5, "-3.00#5i", Equal, Equal);
    test(
        "3.0",
        "120.0",
        360,
        10,
        5,
        "-1.5000#10+2.62#5i",
        Equal,
        Greater,
    );
    test(
        "3.0",
        "150.0",
        360,
        10,
        5,
        "-2.5977#10+1.50#5i",
        Greater,
        Equal,
    );
    test("3.0", "180.0", 360, 10, 5, "-3.0000#10", Equal, Equal);
    test("3.0", "-180.0", 360, 10, 5, "-3.0000#10-0.0i", Equal, Equal);
    test(
        "3.0",
        "210.0",
        360,
        10,
        5,
        "-2.5977#10-1.50#5i",
        Greater,
        Equal,
    );
    test("3.0", "270.0", 360, 10, 5, "-3.00#5i", Equal, Equal);
    test(
        "3.0",
        "45.0",
        360,
        10,
        5,
        "2.1211#10+2.12#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0",
        360,
        10,
        5,
        "3.0000#10+0.0527#5i",
        Greater,
        Greater,
    );
    test("3.0", "360.0", 360, 10, 5, "3.0000#10", Equal, Equal);
    test("0.0", "1.0", 0, 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.0", 0, 10, 5, "-0.0-0.0i", Equal, Equal);
    test("Infinity", "1.0", 0, 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("1.0", "1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1.0", 0, 10, 5, "NaN+NaN*i", Equal, Equal);
    test(
        "3.0",
        "1.0",
        7,
        10,
        5,
        "1.8711#10+2.38#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "1.0",
        18446744073709551615,
        10,
        5,
        "3.0000#10+1.03e-18#5i",
        Greater,
        Greater,
    );
}

#[test]
fn test_from_polar_form_with_period_round() {
    let test =
        |r, theta, u: u64, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let r = Float::from_str(r).unwrap();
            let theta = Float::from_str(theta).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::from_polar_form_with_period_round(
                    r.clone(),
                    theta.clone(),
                    u,
                    rm_re,
                    rm_im,
                ),
                ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, u, rm_re, rm_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test(
        "2.7182818",
        "-100.3",
        360,
        Floor,
        Ceiling,
        "-0.4858889394#27-2.674503297#27i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        Ceiling,
        Floor,
        "-0.4858889356#27-2.674503326#27i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        Down,
        Up,
        "-0.4858889356#27-2.674503326#27i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        Up,
        Down,
        "-0.4858889394#27-2.674503297#27i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "-100.3",
        360,
        Nearest,
        Nearest,
        "-0.4858889356#27-2.674503297#27i",
        Greater,
        Greater,
    );
    test("NaN", "NaN", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 360, Down, Up, "NaN", Equal, Equal);
    test("NaN", "-0.0", 360, Down, Up, "NaN-0.0i", Equal, Equal);
    test("NaN", "30.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "60.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-60.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "90.0", 360, Down, Up, "NaN*i", Equal, Equal);
    test("NaN", "-90.0", 360, Down, Up, "NaN*i", Equal, Equal);
    test("NaN", "120.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "150.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "180.0", 360, Down, Up, "NaN", Equal, Equal);
    test("NaN", "-180.0", 360, Down, Up, "NaN-0.0i", Equal, Equal);
    test("NaN", "210.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "270.0", 360, Down, Up, "NaN*i", Equal, Equal);
    test("NaN", "45.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1.0", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "360.0", 360, Down, Up, "NaN", Equal, Equal);
    test(
        "-Infinity",
        "NaN",
        360,
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        360,
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        360,
        Down,
        Up,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        360,
        Down,
        Up,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "30.0",
        360,
        Down,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "60.0",
        360,
        Down,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-60.0",
        360,
        Down,
        Up,
        "-Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "90.0",
        360,
        Down,
        Up,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-90.0",
        360,
        Down,
        Up,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "120.0",
        360,
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "150.0",
        360,
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "180.0",
        360,
        Down,
        Up,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-180.0",
        360,
        Down,
        Up,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "210.0",
        360,
        Down,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "270.0",
        360,
        Down,
        Up,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "45.0",
        360,
        Down,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        360,
        Down,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "360.0",
        360,
        Down,
        Up,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-0.0", "NaN", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test(
        "-0.0",
        "-Infinity",
        360,
        Down,
        Up,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("-0.0", "0.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.0", 360, Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "30.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "60.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-60.0", 360, Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "90.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-90.0", 360, Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "120.0", 360, Down, Up, "-0.0i", Equal, Equal);
    test("-0.0", "150.0", 360, Down, Up, "-0.0i", Equal, Equal);
    test("-0.0", "180.0", 360, Down, Up, "-0.0i", Equal, Equal);
    test("-0.0", "-180.0", 360, Down, Up, "0.0", Equal, Equal);
    test("-0.0", "210.0", 360, Down, Up, "0.0", Equal, Equal);
    test("-0.0", "270.0", 360, Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "45.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "1.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "360.0", 360, Down, Up, "-0.0-0.0i", Equal, Equal);
    test("3.0", "NaN", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 360, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 360, Down, Up, "3.0#2", Equal, Equal);
    test("3.0", "-0.0", 360, Down, Up, "3.0#2-0.0i", Equal, Equal);
    test("3.0", "30.0", 360, Down, Up, "2.50#4+1.50#4i", Less, Equal);
    test(
        "3.0",
        "60.0",
        360,
        Down,
        Up,
        "1.50#4+2.75#4i",
        Equal,
        Greater,
    );
    test("3.0", "-60.0", 360, Down, Up, "1.50#4-2.75#4i", Equal, Less);
    test("3.0", "90.0", 360, Down, Up, "3.00#6i", Equal, Equal);
    test("3.0", "-90.0", 360, Down, Up, "-3.00#6i", Equal, Equal);
    test(
        "3.0",
        "120.0",
        360,
        Down,
        Up,
        "-1.50#4+2.75#4i",
        Equal,
        Greater,
    );
    test(
        "3.0",
        "150.0",
        360,
        Down,
        Up,
        "-2.594#7+1.500#7i",
        Greater,
        Equal,
    );
    test("3.0", "180.0", 360, Down, Up, "-3.00#6", Equal, Equal);
    test("3.0", "-180.0", 360, Down, Up, "-3.00#6-0.0i", Equal, Equal);
    test(
        "3.0",
        "210.0",
        360,
        Down,
        Up,
        "-2.594#7-1.500#7i",
        Greater,
        Equal,
    );
    test("3.0", "270.0", 360, Down, Up, "-3.000#8i", Equal, Equal);
    test(
        "3.0",
        "45.0",
        360,
        Down,
        Up,
        "2.06#6+2.12#6i",
        Less,
        Greater,
    );
    test("3.0", "1.0", 360, Down, Up, "2.0#2+0.062#2i", Less, Greater);
    test("3.0", "360.0", 360, Down, Up, "3.00#6", Equal, Equal);
    test("0.0", "1.0", 0, Down, Up, "0.0", Equal, Equal);
    test("-0.0", "1.0", 0, Down, Up, "-0.0-0.0i", Equal, Equal);
    test(
        "Infinity",
        "1.0",
        0,
        Down,
        Up,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", "1.0", 0, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "1.0", 0, Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "1.0", 7, Down, Up, "1.5#2+3.0#2i", Less, Greater);
    test(
        "3.0",
        "1.0",
        18446744073709551615,
        Down,
        Up,
        "2.0#2+1.3e-18#2i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round(r, theta, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round_ref(&r, &theta, 360, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round(r, theta, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round_ref(&r, &theta, 360, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_3() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round(r, theta, 360, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_3() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round_ref(&r, &theta, 360, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_fail_4() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round(r, theta, 360, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_round_ref_fail_4() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_round_ref(&r, &theta, 360, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec(r, theta, 360, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec(r, theta, 360, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_prec_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, 360, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_round_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_round(r, theta, 360, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_round_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, 360, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_round_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_round(r, theta, 360, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_with_period_round_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, 360, Floor, Exact);
}

fn from_polar_form_with_period_prec_round_helper(
    (r, theta, u, prec_re, prec_im, rm_re, rm_im): (
        Float,
        Float,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, u, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round(
        r.clone(),
        theta.clone(),
        u,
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
    // - the opposite angle gives the conjugate
    if theta.is_finite() && u != 0 {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
            &r, &-&theta, u, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
            &-&r, &theta, u, prec_re, prec_im, -rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::from_polar_form_with_period_prec_round(
            BigExponentFloat::from(&r),
            BigExponentFloat::from(&theta),
            u,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if r is 1, the parts are the cosine and sine
    if rm_re != Exact && rm_im != Exact {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
            &Float::ONE,
            &theta,
            u,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let (c, o_c) = theta.cos_with_period_prec_round_ref(u, prec_re, rm_re);
        let (s, o_s) = theta.sin_with_period_prec_round_ref(u, prec_im, rm_im);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&c));
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&s));
        assert_eq!(o_re, o_c);
        assert_eq!(o_im, o_s);
    }
}

#[test]
fn from_polar_form_with_period_prec_round_properties() {
    float_pair_period_part_precs_and_rms_gen()
        .test_properties(from_polar_form_with_period_prec_round_helper);
}

fn from_polar_form_with_period_prec_helper(
    (r, theta, u, prec_re, prec_im): (Float, Float, u64, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, u, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec(
        r.clone(),
        theta.clone(),
        u,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, u, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() && u != 0 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_with_period_prec_ref(&r, &-&theta, u, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_with_period_prec_ref(&-&r, &theta, u, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_with_period_prec(
        BigExponentFloat::from(&r),
        BigExponentFloat::from(&theta),
        u,
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if r is 1, the parts are the cosine and sine
    {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_with_period_prec_ref(
            &Float::ONE,
            &theta,
            u,
            prec_re,
            prec_im,
        );
        let (c, o_c) = theta.cos_with_period_prec_ref(u, prec_re);
        let (s, o_s) = theta.sin_with_period_prec_ref(u, prec_im);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&c));
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&s));
        assert_eq!(o_re, o_c);
        assert_eq!(o_im, o_s);
    }
}

#[test]
fn from_polar_form_with_period_prec_properties() {
    float_pair_period_part_precs_gen().test_properties(from_polar_form_with_period_prec_helper);
}

fn from_polar_form_with_period_round_helper(
    (r, theta, u, rm_re, rm_im): (Float, Float, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) =
        ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, u, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_with_period_round(r.clone(), theta.clone(), u, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(r.significant_bits(), theta.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, u, prec, prec, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() && u != 0 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_with_period_round_ref(&r, &-&theta, u, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_with_period_round_ref(&-&r, &theta, u, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn from_polar_form_with_period_round_properties() {
    float_pair_period_rms_gen().test_properties(from_polar_form_with_period_round_helper);
}

#[test]
fn test_from_polar_form_pi_prec_round() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_pi_prec_round(
                r.clone(),
                theta.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            ),
            ComplexFloat::from_polar_form_pi_prec_round_ref(
                &r, &theta, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Floor,
        Ceiling,
        "-2.0#1+4.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Ceiling,
        Floor,
        "-1.0#1+2.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Down,
        Up,
        "-1.0#1+4.0#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Up,
        Down,
        "-2.0#1+2.0#1i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        1,
        Nearest,
        Nearest,
        "-2.0#1+2.0#1i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Floor,
        Ceiling,
        "-2.0#1+2.2601687189608602731568096159543#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Ceiling,
        Floor,
        "-1.0#1+2.2601687189608602731568096159512#100i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Down,
        Up,
        "-1.0#1+2.2601687189608602731568096159543#100i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Up,
        Down,
        "-2.0#1+2.2601687189608602731568096159512#100i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        Nearest,
        Nearest,
        "-2.0#1+2.2601687189608602731568096159543#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Floor,
        Ceiling,
        "-1.5101964561030743360187991010631#100+4.0#1i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Ceiling,
        Floor,
        "-1.5101964561030743360187991010615#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Down,
        Up,
        "-1.5101964561030743360187991010615#100+4.0#1i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Up,
        Down,
        "-1.5101964561030743360187991010631#100+2.0#1i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        Nearest,
        Nearest,
        "-1.5101964561030743360187991010615#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Floor,
        Ceiling,
        "-1.5101967#20+2.2601687189608604#53i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Ceiling,
        Floor,
        "-1.5101948#20+2.2601687189608599#53i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Down,
        Up,
        "-1.5101948#20+2.2601687189608604#53i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Up,
        Down,
        "-1.5101967#20+2.2601687189608599#53i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        Nearest,
        Nearest,
        "-1.5101967#20+2.2601687189608604#53i",
        Less,
        Greater,
    );
    test(
        "NaN",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "0.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "NaN", "-0.0", 10, 5, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test("NaN", "0.5", 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal);
    test(
        "NaN", "-0.5", 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal,
    );
    test("NaN", "1.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "NaN", "-1.0", 10, 5, Nearest, Nearest, "NaN-0.0i", Equal, Equal,
    );
    test("NaN", "1.5", 10, 5, Nearest, Nearest, "NaN*i", Equal, Equal);
    test(
        "NaN",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "NaN",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN", "4.0", 10, 5, Nearest, Nearest, "NaN", Equal, Equal);
    test(
        "Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "0.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "Infinity",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "0.5",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "1.5",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity", "4.0", 10, 5, Nearest, Nearest, "Infinity", Equal, Equal,
    );
    test(
        "-Infinity",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "1.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "4.0",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test("0.0", "NaN", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", "0.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "-0.0", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test("0.0", "0.5", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0", "-0.5", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test("0.0", "1.0", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal);
    test(
        "0.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("0.0", "1.5", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal);
    test("0.0", "0.25", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "0.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test("0.0", "4.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-0.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-0.0", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-0.5", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal,
    );
    test(
        "-0.0", "1.0", 10, 5, Nearest, Nearest, "-0.0i", Equal, Equal,
    );
    test("-0.0", "-1.0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0", "1.5", 10, 5, Nearest, Nearest, "-0.0", Equal, Equal);
    test(
        "-0.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0", "-0.75", 10, 5, Nearest, Nearest, "0.0", Equal, Equal,
    );
    test(
        "-0.0",
        "4.0",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "0.5", 10, 5, Nearest, Nearest, "1.00#5i", Equal, Equal,
    );
    test(
        "1.0", "-0.5", 10, 5, Nearest, Nearest, "-1.00#5i", Equal, Equal,
    );
    test(
        "1.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "1.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "1.0", "1.5", 10, 5, Nearest, Nearest, "-1.00#5i", Equal, Equal,
    );
    test(
        "1.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "0.70703#10+0.719#5i",
        Less,
        Greater,
    );
    test(
        "1.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-0.70703#10-0.719#5i",
        Greater,
        Less,
    );
    test(
        "1.0",
        "4.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0-1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-0.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "1.0000#10",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "1.5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.0+1.00#5i",
        Equal,
        Equal,
    );
    test(
        "-1.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "-0.70703#10-0.719#5i",
        Greater,
        Less,
    );
    test(
        "-1.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "0.70703#10+0.719#5i",
        Less,
        Greater,
    );
    test(
        "-1.0",
        "4.0",
        10,
        5,
        Nearest,
        Nearest,
        "-1.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "NaN",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-Infinity",
        10,
        5,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "0.0",
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-0.0",
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0", "0.5", 10, 5, Nearest, Nearest, "3.00#5i", Equal, Equal,
    );
    test(
        "3.0", "-0.5", 10, 5, Nearest, Nearest, "-3.00#5i", Equal, Equal,
    );
    test(
        "3.0",
        "1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "-1.0",
        10,
        5,
        Nearest,
        Nearest,
        "-3.0000#10-0.0i",
        Equal,
        Equal,
    );
    test(
        "3.0", "1.5", 10, 5, Nearest, Nearest, "-3.00#5i", Equal, Equal,
    );
    test(
        "3.0",
        "0.25",
        10,
        5,
        Nearest,
        Nearest,
        "2.1211#10+2.12#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-0.75",
        10,
        5,
        Nearest,
        Nearest,
        "-2.1211#10-2.12#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "4.0",
        10,
        5,
        Nearest,
        Nearest,
        "3.0000#10",
        Equal,
        Equal,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "2.88#5+9.47e-30#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "3.00#5+9.07e-30#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "2.88#5+9.47e-30#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "3.00#5+9.07e-30#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "3.00#5+9.47e-30#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0#5-1.01e-28#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0#5-1.07e-28#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Down,
        Up,
        "-32.0#5-1.07e-28#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Up,
        Down,
        "-34.0#5-1.01e-28#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "1.0e-30",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0#5-1.01e-28#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "2.88#5-9.04e-1000#5i",
        Less,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "3.00#5-9.51e-1000#5i",
        Greater,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "2.88#5-9.51e-1000#5i",
        Less,
        Less,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "3.00#5-9.04e-1000#5i",
        Greater,
        Greater,
    );
    test(
        "3.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "3.00#5-9.51e-1000#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Floor,
        Ceiling,
        "-34.0#5+1.07e-998#5i",
        Less,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Ceiling,
        Floor,
        "-32.0#5+1.03e-998#5i",
        Greater,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Down,
        Up,
        "-32.0#5+1.07e-998#5i",
        Greater,
        Greater,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Up,
        Down,
        "-34.0#5+1.03e-998#5i",
        Less,
        Less,
    );
    test(
        "-33.0",
        "-1.0e-1000",
        5,
        5,
        Nearest,
        Nearest,
        "-32.0#5+1.03e-998#5i",
        Greater,
        Less,
    );
    test("3.0", "0.0", 2, 1, Exact, Exact, "3.0#2", Equal, Equal);
    test("3.0", "1.0", 2, 1, Exact, Exact, "-3.0#2", Equal, Equal);
    test("3.0", "0.5", 1, 2, Exact, Exact, "3.0#2i", Equal, Equal);
}

#[test]
fn test_from_polar_form_pi_prec() {
    let test = |r,
                theta,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_pi_prec(r.clone(), theta.clone(), prec_re, prec_im),
            ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("2.7182818", "0.7", 1, 1, "-2.0#1+2.0#1i", Less, Less);
    test(
        "2.7182818",
        "0.7",
        1,
        100,
        "-2.0#1+2.2601687189608602731568096159543#100i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        100,
        1,
        "-1.5101964561030743360187991010615#100+2.0#1i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        20,
        53,
        "-1.5101967#20+2.2601687189608604#53i",
        Less,
        Greater,
    );
    test("NaN", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "-0.0", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN", "0.5", 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "-0.5", 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "1.0", 10, 5, "NaN", Equal, Equal);
    test("NaN", "-1.0", 10, 5, "NaN-0.0i", Equal, Equal);
    test("NaN", "1.5", 10, 5, "NaN*i", Equal, Equal);
    test("NaN", "0.25", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-0.75", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN", "4.0", 10, 5, "NaN", Equal, Equal);
    test("Infinity", "NaN", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test(
        "Infinity",
        "-Infinity",
        10,
        5,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity", "0.0", 10, 5, "Infinity", Equal, Equal);
    test("Infinity", "-0.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity", "0.5", 10, 5, "Infinity*i", Equal, Equal);
    test("Infinity", "-0.5", 10, 5, "-Infinity*i", Equal, Equal);
    test("Infinity", "1.0", 10, 5, "-Infinity", Equal, Equal);
    test("Infinity", "-1.0", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("Infinity", "1.5", 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "Infinity",
        "0.25",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        "-0.75",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity", "4.0", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", "NaN", 10, 5, "-Infinity+NaN*i", Equal, Equal);
    test(
        "-Infinity",
        "-Infinity",
        10,
        5,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-Infinity", "-0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-Infinity", "0.5", 10, 5, "-0.0-Infinity*i", Equal, Equal);
    test("-Infinity", "-0.5", 10, 5, "-0.0+Infinity*i", Equal, Equal);
    test("-Infinity", "1.0", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-Infinity", "-1.0", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity", "1.5", 10, 5, "-0.0+Infinity*i", Equal, Equal);
    test(
        "-Infinity",
        "0.25",
        10,
        5,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.75",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "4.0", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("0.0", "NaN", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-Infinity", 10, 5, "0.0", Equal, Equal);
    test("0.0", "0.0", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.0", 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "0.5", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.5", 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "1.0", 10, 5, "-0.0", Equal, Equal);
    test("0.0", "-1.0", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("0.0", "1.5", 10, 5, "-0.0i", Equal, Equal);
    test("0.0", "0.25", 10, 5, "0.0", Equal, Equal);
    test("0.0", "-0.75", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("0.0", "4.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "NaN", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-Infinity", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "0.0", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.0", 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "0.5", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.5", 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "1.0", 10, 5, "-0.0i", Equal, Equal);
    test("-0.0", "-1.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "1.5", 10, 5, "-0.0", Equal, Equal);
    test("-0.0", "0.25", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.75", 10, 5, "0.0", Equal, Equal);
    test("-0.0", "4.0", 10, 5, "-0.0-0.0i", Equal, Equal);
    test("1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", "0.0", 10, 5, "1.0000#10", Equal, Equal);
    test("1.0", "-0.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("1.0", "0.5", 10, 5, "1.00#5i", Equal, Equal);
    test("1.0", "-0.5", 10, 5, "-1.00#5i", Equal, Equal);
    test("1.0", "1.0", 10, 5, "-1.0000#10", Equal, Equal);
    test("1.0", "-1.0", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("1.0", "1.5", 10, 5, "-1.00#5i", Equal, Equal);
    test("1.0", "0.25", 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("1.0", "-0.75", 10, 5, "-0.70703#10-0.719#5i", Greater, Less);
    test("1.0", "4.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0", "0.0", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("-1.0", "-0.0", 10, 5, "-1.0000#10", Equal, Equal);
    test("-1.0", "0.5", 10, 5, "-0.0-1.00#5i", Equal, Equal);
    test("-1.0", "-0.5", 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test("-1.0", "1.0", 10, 5, "1.0000#10-0.0i", Equal, Equal);
    test("-1.0", "-1.0", 10, 5, "1.0000#10", Equal, Equal);
    test("-1.0", "1.5", 10, 5, "-0.0+1.00#5i", Equal, Equal);
    test("-1.0", "0.25", 10, 5, "-0.70703#10-0.719#5i", Greater, Less);
    test("-1.0", "-0.75", 10, 5, "0.70703#10+0.719#5i", Less, Greater);
    test("-1.0", "4.0", 10, 5, "-1.0000#10-0.0i", Equal, Equal);
    test("3.0", "NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", 10, 5, "3.0000#10", Equal, Equal);
    test("3.0", "-0.0", 10, 5, "3.0000#10-0.0i", Equal, Equal);
    test("3.0", "0.5", 10, 5, "3.00#5i", Equal, Equal);
    test("3.0", "-0.5", 10, 5, "-3.00#5i", Equal, Equal);
    test("3.0", "1.0", 10, 5, "-3.0000#10", Equal, Equal);
    test("3.0", "-1.0", 10, 5, "-3.0000#10-0.0i", Equal, Equal);
    test("3.0", "1.5", 10, 5, "-3.00#5i", Equal, Equal);
    test("3.0", "0.25", 10, 5, "2.1211#10+2.12#5i", Less, Greater);
    test("3.0", "-0.75", 10, 5, "-2.1211#10-2.12#5i", Greater, Less);
    test("3.0", "4.0", 10, 5, "3.0000#10", Equal, Equal);
}

#[test]
fn test_from_polar_form_pi_round() {
    let test = |r, theta, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::from_polar_form_pi_round(r.clone(), theta.clone(), rm_re, rm_im),
            ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "2.7182818",
        "0.7",
        Floor,
        Ceiling,
        "-1.510196462#27+2.260168731#27i",
        Less,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        Ceiling,
        Floor,
        "-1.510196447#27+2.260168701#27i",
        Greater,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        Down,
        Up,
        "-1.510196447#27+2.260168731#27i",
        Greater,
        Greater,
    );
    test(
        "2.7182818",
        "0.7",
        Up,
        Down,
        "-1.510196462#27+2.260168701#27i",
        Less,
        Less,
    );
    test(
        "2.7182818",
        "0.7",
        Nearest,
        Nearest,
        "-1.510196462#27+2.260168731#27i",
        Less,
        Greater,
    );
    test("NaN", "NaN", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-Infinity", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "0.0", Down, Up, "NaN", Equal, Equal);
    test("NaN", "-0.0", Down, Up, "NaN-0.0i", Equal, Equal);
    test("NaN", "0.5", Down, Up, "NaN*i", Equal, Equal);
    test("NaN", "-0.5", Down, Up, "NaN*i", Equal, Equal);
    test("NaN", "1.0", Down, Up, "NaN", Equal, Equal);
    test("NaN", "-1.0", Down, Up, "NaN-0.0i", Equal, Equal);
    test("NaN", "1.5", Down, Up, "NaN*i", Equal, Equal);
    test("NaN", "0.25", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "-0.75", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("NaN", "4.0", Down, Up, "NaN", Equal, Equal);
    test(
        "-Infinity",
        "NaN",
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-Infinity",
        Down,
        Up,
        "-Infinity+NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", "0.0", Down, Up, "-Infinity-0.0i", Equal, Equal);
    test("-Infinity", "-0.0", Down, Up, "-Infinity", Equal, Equal);
    test(
        "-Infinity",
        "0.5",
        Down,
        Up,
        "-0.0-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.5",
        Down,
        Up,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "1.0", Down, Up, "Infinity-0.0i", Equal, Equal);
    test("-Infinity", "-1.0", Down, Up, "Infinity", Equal, Equal);
    test(
        "-Infinity",
        "1.5",
        Down,
        Up,
        "-0.0+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "0.25",
        Down,
        Up,
        "-Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        "-0.75",
        Down,
        Up,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-Infinity", "4.0", Down, Up, "-Infinity-0.0i", Equal, Equal);
    test("-0.0", "NaN", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-Infinity", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "0.0", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.0", Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "0.5", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.5", Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "1.0", Down, Up, "-0.0i", Equal, Equal);
    test("-0.0", "-1.0", Down, Up, "0.0", Equal, Equal);
    test("-0.0", "1.5", Down, Up, "-0.0", Equal, Equal);
    test("-0.0", "0.25", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("-0.0", "-0.75", Down, Up, "0.0", Equal, Equal);
    test("-0.0", "4.0", Down, Up, "-0.0-0.0i", Equal, Equal);
    test("3.0", "NaN", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "-Infinity", Down, Up, "NaN+NaN*i", Equal, Equal);
    test("3.0", "0.0", Down, Up, "3.0#2", Equal, Equal);
    test("3.0", "-0.0", Down, Up, "3.0#2-0.0i", Equal, Equal);
    test("3.0", "0.5", Down, Up, "3.0#2i", Equal, Equal);
    test("3.0", "-0.5", Down, Up, "-3.0#2i", Equal, Equal);
    test("3.0", "1.0", Down, Up, "-3.0#2", Equal, Equal);
    test("3.0", "-1.0", Down, Up, "-3.0#2-0.0i", Equal, Equal);
    test("3.0", "1.5", Down, Up, "-3.0#2i", Equal, Equal);
    test("3.0", "0.25", Down, Up, "2.0#2+3.0#2i", Less, Greater);
    test("3.0", "-0.75", Down, Up, "-2.0#2-3.0#2i", Greater, Less);
    test("3.0", "4.0", Down, Up, "3.0#2", Equal, Equal);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round(r, theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round(r, theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_3() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round(r, theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_3() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 10, 10, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_fail_4() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round(r, theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_round_ref_fail_4() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 10, 10, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec(r, theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, 0, 10);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec(r, theta, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_pi_prec_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("1.0").unwrap();
    ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, 10, 0);
}

#[test]
#[should_panic]
fn from_polar_form_pi_round_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_round(r, theta, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_round_ref_fail_1() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, Exact, Floor);
}

#[test]
#[should_panic]
fn from_polar_form_pi_round_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_round(r, theta, Floor, Exact);
}

#[test]
#[should_panic]
fn from_polar_form_pi_round_ref_fail_2() {
    let r = Float::from_str("3.0").unwrap();
    let theta = Float::from_str("0.25").unwrap();
    ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, Floor, Exact);
}

fn from_polar_form_pi_prec_round_helper(
    (r, theta, prec_re, prec_im, rm_re, rm_im): (
        Float,
        Float,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) =
        ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_prec_round(
        r.clone(),
        theta.clone(),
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
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_with_period_prec_round_ref(
        &r, &theta, 2, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_prec_round_ref(
            &r, &-&theta, prec_re, prec_im, rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_prec_round_ref(
            &-&r, &theta, prec_re, prec_im, -rm_re, -rm_im,
        );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_prec_round(
        BigExponentFloat::from(&r),
        BigExponentFloat::from(&theta),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if r is 1, the parts are the cosine and sine
    if rm_re != Exact && rm_im != Exact {
        let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_round_ref(
            &Float::ONE,
            &theta,
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
        let (c, o_c) = theta.cos_pi_prec_round_ref(prec_re, rm_re);
        let (s, o_s) = theta.sin_pi_prec_round_ref(prec_im, rm_im);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&c));
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&s));
        assert_eq!(o_re, o_c);
        assert_eq!(o_im, o_s);
    }
}

#[test]
fn from_polar_form_pi_prec_round_properties() {
    float_pair_part_precs_and_rms_gen_var_2().test_properties(from_polar_form_pi_prec_round_helper);
}

fn from_polar_form_pi_prec_helper((r, theta, prec_re, prec_im): (Float, Float, u64, u64)) {
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_prec_ref(&r, &theta, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_pi_prec(r.clone(), theta.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) = ComplexFloat::from_polar_form_pi_prec_round_ref(
        &r, &theta, prec_re, prec_im, Nearest, Nearest,
    );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_with_period_prec_ref(&r, &theta, 2, prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_pi_prec_ref(&r, &-&theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_pi_prec_ref(&-&r, &theta, prec_re, prec_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `ComplexBigExponentFloat`, except for the signs of zeros
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::from_polar_form_pi_prec(
        BigExponentFloat::from(&r),
        BigExponentFloat::from(&theta),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - if r is 1, the parts are the cosine and sine
    {
        let (z, o_re, o_im) =
            ComplexFloat::from_polar_form_pi_prec_ref(&Float::ONE, &theta, prec_re, prec_im);
        let (c, o_c) = theta.cos_pi_prec_ref(prec_re);
        let (s, o_s) = theta.sin_pi_prec_ref(prec_im);
        assert_eq!(ComparableFloatRef(&z.real), ComparableFloatRef(&c));
        assert_eq!(ComparableFloatRef(&z.imaginary), ComparableFloatRef(&s));
        assert_eq!(o_re, o_c);
        assert_eq!(o_im, o_s);
    }
}

#[test]
fn from_polar_form_pi_prec_properties() {
    float_pair_part_precs_gen().test_properties(from_polar_form_pi_prec_helper);
}

fn from_polar_form_pi_round_helper(
    (r, theta, rm_re, rm_im): (Float, Float, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::from_polar_form_pi_round_ref(&r, &theta, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_pi_round(r.clone(), theta.clone(), rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let prec = max(r.significant_bits(), theta.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::from_polar_form_with_period_round_ref(&r, &theta, 2, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the opposite angle gives the conjugate
    if theta.is_finite() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_pi_round_ref(&r, &-&theta, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the opposite of r gives the opposite result (NaN has no sign)
    if !r.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::from_polar_form_pi_round_ref(&-&r, &theta, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn from_polar_form_pi_round_properties() {
    float_pair_rms_gen_var_2().test_properties(from_polar_form_pi_round_helper);
}

#[test]
fn from_polar_form_extreme() {
    let test = |r, theta, pi, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let r = Float::from_string_base(16, r).unwrap();
        let theta = Float::from_string_base(16, theta).unwrap();
        let (z, o_re, o_im) = if pi {
            ComplexFloat::from_polar_form_pi_prec_round_ref(&r, &theta, 5, 10, rm_re, rm_im)
        } else {
            ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 5, 10, rm_re, rm_im)
        };
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "7.0E+268435455",
        "1.0",
        false,
        Floor,
        Ceiling,
        "3.cE+268435455+5.e4E+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455",
        "1.0",
        false,
        Ceiling,
        Floor,
        "3.eE+268435455+5.e2E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        "1.0",
        false,
        Down,
        Up,
        "3.cE+268435455+5.e4E+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455",
        "1.0",
        false,
        Up,
        Down,
        "3.eE+268435455+5.e2E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        "1.0",
        false,
        Nearest,
        Nearest,
        "3.cE+268435455+5.e4E+268435455i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0",
        false,
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0",
        false,
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0",
        false,
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0",
        false,
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0",
        false,
        Nearest,
        Nearest,
        "1.0E-268435456+1.000E-268435456i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456",
        "-3.0",
        false,
        Floor,
        Ceiling,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "-3.0",
        false,
        Ceiling,
        Floor,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "-3.0",
        false,
        Down,
        Up,
        "-0.0-1.000E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "-3.0",
        false,
        Up,
        Down,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "-3.0",
        false,
        Nearest,
        Nearest,
        "-1.0E-268435456-0.0i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        false,
        Floor,
        Ceiling,
        "f.8E+199999999+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        false,
        Ceiling,
        Floor,
        "1.0E+200000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        false,
        Down,
        Up,
        "f.8E+199999999+1.000i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        false,
        Up,
        Down,
        "1.0E+200000000+0.ffci",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000",
        "1.0E-200000000",
        false,
        Nearest,
        Nearest,
        "1.0E+200000000+1.000i",
        Greater,
        Greater,
    );
    test(
        "5.0",
        "-3.0E-268435456",
        false,
        Floor,
        Ceiling,
        "4.c-e.fcE-268435456i",
        Less,
        Greater,
    );
    test(
        "5.0",
        "-3.0E-268435456",
        false,
        Ceiling,
        Floor,
        "5.0-f.00E-268435456i",
        Greater,
        Less,
    );
    test(
        "5.0",
        "-3.0E-268435456",
        false,
        Down,
        Up,
        "4.c-f.00E-268435456i",
        Less,
        Less,
    );
    test(
        "5.0",
        "-3.0E-268435456",
        false,
        Up,
        Down,
        "5.0-e.fcE-268435456i",
        Greater,
        Greater,
    );
    test(
        "5.0",
        "-3.0E-268435456",
        false,
        Nearest,
        Nearest,
        "5.0-f.00E-268435456i",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        false,
        Floor,
        Ceiling,
        "f.8E-200000001+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        false,
        Ceiling,
        Floor,
        "1.0E-200000000",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        false,
        Down,
        Up,
        "f.8E-200000001+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        false,
        Up,
        Down,
        "1.0E-200000000",
        Greater,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        false,
        Nearest,
        Nearest,
        "1.0E-200000000",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455",
        "1.0E-268435456",
        false,
        Floor,
        Ceiling,
        "-7.0E+268435455-0.6fei",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455",
        "1.0E-268435456",
        false,
        Ceiling,
        Floor,
        "-6.cE+268435455-0.700i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455",
        "1.0E-268435456",
        false,
        Down,
        Up,
        "-6.cE+268435455-0.700i",
        Greater,
        Less,
    );
    test(
        "-7.0E+268435455",
        "1.0E-268435456",
        false,
        Up,
        Down,
        "-7.0E+268435455-0.6fei",
        Less,
        Greater,
    );
    test(
        "-7.0E+268435455",
        "1.0E-268435456",
        false,
        Nearest,
        Nearest,
        "-7.0E+268435455-0.700i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        true,
        Floor,
        Ceiling,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        true,
        Ceiling,
        Floor,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        true,
        Down,
        Up,
        "1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        true,
        Up,
        Down,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456",
        "1.0E-268435456",
        true,
        Nearest,
        Nearest,
        "1.0E-268435456",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        "0.4",
        true,
        Floor,
        Ceiling,
        "4.cE+268435455+4.f4E+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455",
        "0.4",
        true,
        Ceiling,
        Floor,
        "5.0E+268435455+4.f2E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        "0.4",
        true,
        Down,
        Up,
        "4.cE+268435455+4.f4E+268435455i",
        Less,
        Greater,
    );
    test(
        "7.0E+268435455",
        "0.4",
        true,
        Up,
        Down,
        "5.0E+268435455+4.f2E+268435455i",
        Greater,
        Less,
    );
    test(
        "7.0E+268435455",
        "0.4",
        true,
        Nearest,
        Nearest,
        "5.0E+268435455+4.f4E+268435455i",
        Greater,
        Greater,
    );
    test(
        "-5.0",
        "1.0E-20000000",
        true,
        Floor,
        Ceiling,
        "-5.0-f.b4E-20000000i",
        Less,
        Greater,
    );
    test(
        "-5.0",
        "1.0E-20000000",
        true,
        Ceiling,
        Floor,
        "-4.c-f.b8E-20000000i",
        Greater,
        Less,
    );
    test(
        "-5.0",
        "1.0E-20000000",
        true,
        Down,
        Up,
        "-4.c-f.b8E-20000000i",
        Greater,
        Less,
    );
    test(
        "-5.0",
        "1.0E-20000000",
        true,
        Up,
        Down,
        "-5.0-f.b4E-20000000i",
        Less,
        Greater,
    );
    test(
        "-5.0",
        "1.0E-20000000",
        true,
        Nearest,
        Nearest,
        "-5.0-f.b4E-20000000i",
        Less,
        Greater,
    );
}

// One part is within about 2^-200 of 1, so that the first approximation doesn't determine how it
// rounds.
#[test]
fn from_polar_form_close_to_one() {
    let one = Float::ONE;
    for theta in ["1.0", "0.3", "1.5"] {
        let theta = Float::from_str(theta).unwrap();
        for (r_rm, o_nearest) in [(Floor, Greater), (Ceiling, Less)] {
            for (is_real, r) in [
                (true, theta.sec_prec_round_ref(200, r_rm).0),
                (false, theta.csc_prec_round_ref(200, r_rm).0),
            ] {
                for rm in [Floor, Ceiling, Down, Up, Nearest] {
                    let (z, o_re, o_im) =
                        ComplexFloat::from_polar_form_prec_round_ref(&r, &theta, 10, 10, rm, rm);
                    let (part, o) = if is_real {
                        (z.real, o_re)
                    } else {
                        (z.imaginary, o_im)
                    };
                    // The exact part is less than 1 if r was rounded down, and greater otherwise.
                    let below = o_nearest == Greater;
                    let rounds_up = matches!(rm, Ceiling | Up);
                    let to_one = rm == Nearest || rounds_up == below;
                    assert_eq!(part == one, to_one);
                    assert_eq!(
                        o,
                        if to_one {
                            o_nearest
                        } else {
                            o_nearest.reverse()
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn test_from_polar_form() {
    let test = |r, theta, out: &str| {
        let r = Float::from_str(r).unwrap();
        let theta = Float::from_str(theta).unwrap();
        for z in [
            ComplexFloat::from_polar_form(r.clone(), theta.clone()),
            ComplexFloat::from_polar_form(&r, &theta),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("NaN", "NaN", "NaN+NaN*i");
    test("NaN", "Infinity", "NaN+NaN*i");
    test("NaN", "-Infinity", "NaN+NaN*i");
    test("NaN", "0.0", "NaN");
    test("NaN", "-0.0", "NaN-0.0i");
    test("NaN", "1.0", "NaN+NaN*i");
    test("NaN", "-1.0", "NaN+NaN*i");
    test("NaN", "2.0", "NaN+NaN*i");
    test("NaN", "-2.0", "NaN+NaN*i");
    test("-Infinity", "NaN", "-Infinity+NaN*i");
    test("-Infinity", "Infinity", "-Infinity+NaN*i");
    test("-Infinity", "-Infinity", "-Infinity+NaN*i");
    test("-Infinity", "0.0", "-Infinity-0.0i");
    test("-Infinity", "-0.0", "-Infinity");
    test("-Infinity", "1.0", "-Infinity-Infinity*i");
    test("-Infinity", "-1.0", "-Infinity+Infinity*i");
    test("-Infinity", "2.0", "Infinity-Infinity*i");
    test("-Infinity", "-2.0", "Infinity+Infinity*i");
    test("0.0", "NaN", "0.0");
    test("0.0", "Infinity", "0.0");
    test("0.0", "-Infinity", "0.0");
    test("0.0", "0.0", "0.0");
    test("0.0", "-0.0", "-0.0i");
    test("0.0", "1.0", "0.0");
    test("0.0", "-1.0", "-0.0i");
    test("0.0", "2.0", "-0.0");
    test("0.0", "-2.0", "-0.0-0.0i");
    test("2.7182818", "NaN", "NaN+NaN*i");
    test("2.7182818", "Infinity", "NaN+NaN*i");
    test("2.7182818", "-Infinity", "NaN+NaN*i");
    test("2.7182818", "0.0", "2.718281806#27");
    test("2.7182818", "-0.0", "2.718281806#27-0.0i");
    test("2.7182818", "1.0", "1.468693927#27+2.287355274#27i");
    test("2.7182818", "-1.0", "1.468693927#27-2.287355274#27i");
    test("2.7182818", "2.0", "-1.131204382#27+2.471726656#27i");
    test("2.7182818", "-2.0", "-1.131204382#27-2.471726656#27i");
}

#[test]
fn from_polar_form_properties() {
    float_pair_gen().test_properties(|(r, theta)| {
        let z = ComplexFloat::from_polar_form(&r, &theta);
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexFloatRef(&ComplexFloat::from_polar_form(r.clone(), theta.clone())),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(
            ComparableComplexFloatRef(
                &ComplexFloat::from_polar_form_round_ref(&r, &theta, Nearest, Nearest).0
            ),
            ComparableComplexFloatRef(&z)
        );
    });
}

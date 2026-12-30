// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{
    ExactFrom, FromStringBase, IsInteger, RoundingFrom, ToStringBase,
};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{LnAbsBeta, LnAbsBetaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::primitive_float_pair_gen;
use malachite_float::float::gamma::ln_abs_beta::{
    primitive_float_ln_abs_beta, primitive_float_ln_abs_beta_rational,
};
use malachite_float::test_util::generators::*;
use malachite_float::{BigExponentFloat, ComparableFloatRef, Float};
use malachite_q::Rational;
use malachite_q::test_util::generators::{
    rational_pair_gen, rational_rational_unsigned_triple_gen_var_2,
};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_prec_round_all(
    x: Float,
    y: Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, sign_alt, o_alt) in [
        x.clone().ln_abs_beta_prec_round(y.clone(), prec, rm),
        x.clone().ln_abs_beta_prec_round_val_ref(&y, prec, rm),
        x.ln_abs_beta_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_prec_all(x: Float, y: Float, prec: u64) -> (Float, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_prec_assign_ref(&y, prec);
    for (z_alt, sign_alt, o_alt) in [
        x.clone().ln_abs_beta_prec(y.clone(), prec),
        x.clone().ln_abs_beta_prec_val_ref(&y, prec),
        x.ln_abs_beta_prec_ref_val(y.clone(), prec),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_round_all(x: Float, y: Float, rm: RoundingMode) -> (Float, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_round_ref_ref(&y, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_round_assign(y.clone(), rm);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_round_assign_ref(&y, rm);
    for (z_alt, sign_alt, o_alt) in [
        x.clone().ln_abs_beta_round(y.clone(), rm),
        x.clone().ln_abs_beta_round_val_ref(&y, rm),
        x.ln_abs_beta_round_ref_val(y.clone(), rm),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_all(x: Float, y: Float) -> (Float, bool) {
    let (z, sign) = (&x).ln_abs_beta(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let sign_1 = z_1.ln_abs_beta_assign(y.clone());
    let mut z_2 = x.clone();
    let sign_2 = z_2.ln_abs_beta_assign(&y);
    for (z_alt, sign_alt) in [
        x.clone().ln_abs_beta(y.clone()),
        x.clone().ln_abs_beta(&y),
        (&x).ln_abs_beta(y.clone()),
        (z_1, sign_1),
        (z_2, sign_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
    }
    (z, sign)
}

#[test]
fn test_ln_abs_beta_prec_round() {
    let test = |s, t, prec, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_prec_round_all(
            Float::from_str(s).unwrap(),
            Float::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1.0", "1.0", 10, Exact, "0.0", true, Equal);
    test("0.5", "0.5", 1, Floor, "1.0#1", true, Less);
    test("0.5", "0.5", 1, Ceiling, "2.0#1", true, Greater);
    test("0.5", "0.5", 1, Down, "1.0#1", true, Less);
    test("0.5", "0.5", 1, Up, "2.0#1", true, Greater);
    test("0.5", "0.5", 1, Nearest, "1.0#1", true, Less);
    test("0.5", "0.5", 10, Floor, "1.1445#10", true, Less);
    test("0.5", "0.5", 10, Ceiling, "1.1465#10", true, Greater);
    test("0.5", "0.5", 10, Down, "1.1445#10", true, Less);
    test("0.5", "0.5", 10, Up, "1.1465#10", true, Greater);
    test("0.5", "0.5", 10, Nearest, "1.1445#10", true, Less);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "1.1447298858494001741434273513544#100",
        true,
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Down,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Up,
        "1.1447298858494001741434273513544#100",
        true,
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Nearest,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test("1.0", "3.0", 1, Floor, "-2.0#1", true, Less);
    test("1.0", "3.0", 1, Ceiling, "-1.0#1", true, Greater);
    test("1.0", "3.0", 1, Down, "-1.0#1", true, Greater);
    test("1.0", "3.0", 1, Up, "-2.0#1", true, Less);
    test("1.0", "3.0", 1, Nearest, "-1.0#1", true, Greater);
    test("1.0", "3.0", 10, Floor, "-1.0996#10", true, Less);
    test("1.0", "3.0", 10, Ceiling, "-1.0977#10", true, Greater);
    test("1.0", "3.0", 10, Down, "-1.0977#10", true, Greater);
    test("1.0", "3.0", 10, Up, "-1.0996#10", true, Less);
    test("1.0", "3.0", 10, Nearest, "-1.0977#10", true, Greater);
    test(
        "1.0",
        "3.0",
        100,
        Floor,
        "-1.0986122886681096913952452369238#100",
        true,
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Ceiling,
        "-1.0986122886681096913952452369223#100",
        true,
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Down,
        "-1.0986122886681096913952452369223#100",
        true,
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Up,
        "-1.0986122886681096913952452369238#100",
        true,
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Nearest,
        "-1.0986122886681096913952452369223#100",
        true,
        Greater,
    );
    test("-0.5", "2.0", 1, Floor, "1.0#1", false, Less);
    test("-0.5", "2.0", 1, Ceiling, "2.0#1", false, Greater);
    test("-0.5", "2.0", 1, Down, "1.0#1", false, Less);
    test("-0.5", "2.0", 1, Up, "2.0#1", false, Greater);
    test("-0.5", "2.0", 1, Nearest, "1.0#1", false, Less);
    test("-0.5", "2.0", 10, Floor, "1.3848#10", false, Less);
    test("-0.5", "2.0", 10, Ceiling, "1.3867#10", false, Greater);
    test("-0.5", "2.0", 10, Down, "1.3848#10", false, Less);
    test("-0.5", "2.0", 10, Up, "1.3867#10", false, Greater);
    test("-0.5", "2.0", 10, Nearest, "1.3867#10", false, Greater);
    test(
        "-0.5",
        "2.0",
        100,
        Floor,
        "1.3862943611198906188344642429160#100",
        false,
        Less,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Ceiling,
        "1.3862943611198906188344642429175#100",
        false,
        Greater,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Down,
        "1.3862943611198906188344642429160#100",
        false,
        Less,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Up,
        "1.3862943611198906188344642429175#100",
        false,
        Greater,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Nearest,
        "1.3862943611198906188344642429160#100",
        false,
        Less,
    );
    test("2.0", "3.0", 1, Floor, "-4.0#1", true, Less);
    test("2.0", "3.0", 1, Ceiling, "-2.0#1", true, Greater);
    test("2.0", "3.0", 1, Down, "-2.0#1", true, Greater);
    test("2.0", "3.0", 1, Up, "-4.0#1", true, Less);
    test("2.0", "3.0", 1, Nearest, "-2.0#1", true, Greater);
    test("2.0", "3.0", 10, Floor, "-2.4883#10", true, Less);
    test("2.0", "3.0", 10, Ceiling, "-2.4844#10", true, Greater);
    test("2.0", "3.0", 10, Down, "-2.4844#10", true, Greater);
    test("2.0", "3.0", 10, Up, "-2.4883#10", true, Less);
    test("2.0", "3.0", 10, Nearest, "-2.4844#10", true, Greater);
    test(
        "2.0",
        "3.0",
        100,
        Floor,
        "-2.4849066497880003102297094798414#100",
        true,
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Ceiling,
        "-2.4849066497880003102297094798382#100",
        true,
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Down,
        "-2.4849066497880003102297094798382#100",
        true,
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Up,
        "-2.4849066497880003102297094798414#100",
        true,
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Nearest,
        "-2.4849066497880003102297094798382#100",
        true,
        Greater,
    );
    test("10.0", "0.25", 1, Floor, "0.50#1", true, Less);
    test("10.0", "0.25", 1, Ceiling, "1.0#1", true, Greater);
    test("10.0", "0.25", 1, Down, "0.50#1", true, Less);
    test("10.0", "0.25", 1, Up, "1.0#1", true, Greater);
    test("10.0", "0.25", 1, Nearest, "0.50#1", true, Less);
    test("10.0", "0.25", 10, Floor, "0.72168#10", true, Less);
    test("10.0", "0.25", 10, Ceiling, "0.72266#10", true, Greater);
    test("10.0", "0.25", 10, Down, "0.72168#10", true, Less);
    test("10.0", "0.25", 10, Up, "0.72266#10", true, Greater);
    test("10.0", "0.25", 10, Nearest, "0.72168#10", true, Less);
    test(
        "10.0",
        "0.25",
        100,
        Floor,
        "0.72182633330350077314741527212141#100",
        true,
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Ceiling,
        "0.72182633330350077314741527212220#100",
        true,
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Down,
        "0.72182633330350077314741527212141#100",
        true,
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Up,
        "0.72182633330350077314741527212220#100",
        true,
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Nearest,
        "0.72182633330350077314741527212141#100",
        true,
        Less,
    );
    test("0.75", "-2.25", 1, Floor, "-0.12#1", false, Less);
    test("0.75", "-2.25", 1, Ceiling, "-0.062#1", false, Greater);
    test("0.75", "-2.25", 1, Down, "-0.062#1", false, Greater);
    test("0.75", "-2.25", 1, Up, "-0.12#1", false, Less);
    test("0.75", "-2.25", 1, Nearest, "-0.12#1", false, Less);
    test("0.75", "-2.25", 10, Floor, "-0.10132#10", false, Less);
    test("0.75", "-2.25", 10, Ceiling, "-0.10120#10", false, Greater);
    test("0.75", "-2.25", 10, Down, "-0.10120#10", false, Greater);
    test("0.75", "-2.25", 10, Up, "-0.10132#10", false, Less);
    test("0.75", "-2.25", 10, Nearest, "-0.10132#10", false, Less);
    test(
        "0.75",
        "-2.25",
        100,
        Floor,
        "-0.10126451892453817243592381626768#100",
        false,
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Ceiling,
        "-0.10126451892453817243592381626758#100",
        false,
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Down,
        "-0.10126451892453817243592381626758#100",
        false,
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Up,
        "-0.10126451892453817243592381626768#100",
        false,
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Nearest,
        "-0.10126451892453817243592381626768#100",
        false,
        Less,
    );
    test("-0.75", "-2.5", 1, Floor, "2.0#1", true, Less);
    test("-0.75", "-2.5", 1, Ceiling, "4.0#1", true, Greater);
    test("-0.75", "-2.5", 1, Down, "2.0#1", true, Less);
    test("-0.75", "-2.5", 1, Up, "4.0#1", true, Greater);
    test("-0.75", "-2.5", 1, Nearest, "2.0#1", true, Less);
    test("-0.75", "-2.5", 10, Floor, "2.1406#10", true, Less);
    test("-0.75", "-2.5", 10, Ceiling, "2.1445#10", true, Greater);
    test("-0.75", "-2.5", 10, Down, "2.1406#10", true, Less);
    test("-0.75", "-2.5", 10, Up, "2.1445#10", true, Greater);
    test("-0.75", "-2.5", 10, Nearest, "2.1445#10", true, Greater);
    test(
        "-0.75",
        "-2.5",
        100,
        Floor,
        "2.1426143319731829807626822212221#100",
        true,
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Ceiling,
        "2.1426143319731829807626822212252#100",
        true,
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Down,
        "2.1426143319731829807626822212221#100",
        true,
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Up,
        "2.1426143319731829807626822212252#100",
        true,
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Nearest,
        "2.1426143319731829807626822212252#100",
        true,
        Greater,
    );
    test("-1.5", "0.5", 1, Floor, "-Infinity", true, Equal);
    test("-1.5", "0.5", 1, Ceiling, "-Infinity", true, Equal);
    test("-1.5", "0.5", 1, Down, "-Infinity", true, Equal);
    test("-1.5", "0.5", 1, Up, "-Infinity", true, Equal);
    test("-1.5", "0.5", 1, Nearest, "-Infinity", true, Equal);
    test("-1.5", "0.5", 10, Floor, "-Infinity", true, Equal);
    test("-1.5", "0.5", 10, Ceiling, "-Infinity", true, Equal);
    test("-1.5", "0.5", 10, Down, "-Infinity", true, Equal);
    test("-1.5", "0.5", 10, Up, "-Infinity", true, Equal);
    test("-1.5", "0.5", 10, Nearest, "-Infinity", true, Equal);
    test("-1.5", "0.5", 100, Floor, "-Infinity", true, Equal);
    test("-1.5", "0.5", 100, Ceiling, "-Infinity", true, Equal);
    test("-1.5", "0.5", 100, Down, "-Infinity", true, Equal);
    test("-1.5", "0.5", 100, Up, "-Infinity", true, Equal);
    test("-1.5", "0.5", 100, Nearest, "-Infinity", true, Equal);
    test("100.0", "200.0", 1, Floor, "-2.6e2#1", true, Less);
    test("100.0", "200.0", 1, Ceiling, "-1.3e2#1", true, Greater);
    test("100.0", "200.0", 1, Down, "-1.3e2#1", true, Greater);
    test("100.0", "200.0", 1, Up, "-2.6e2#1", true, Less);
    test("100.0", "200.0", 1, Nearest, "-2.6e2#1", true, Less);
    test("100.0", "200.0", 10, Floor, "-192.25#10", true, Less);
    test("100.0", "200.0", 10, Ceiling, "-192.00#10", true, Greater);
    test("100.0", "200.0", 10, Down, "-192.00#10", true, Greater);
    test("100.0", "200.0", 10, Up, "-192.25#10", true, Less);
    test("100.0", "200.0", 10, Nearest, "-192.25#10", true, Less);
    test(
        "100.0",
        "200.0",
        100,
        Floor,
        "-192.13419227497895189307985442816#100",
        true,
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Ceiling,
        "-192.13419227497895189307985442796#100",
        true,
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Down,
        "-192.13419227497895189307985442796#100",
        true,
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Up,
        "-192.13419227497895189307985442816#100",
        true,
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Nearest,
        "-192.13419227497895189307985442816#100",
        true,
        Less,
    );
    test("0.125", "65.0", 1, Floor, "1.0#1", true, Less);
    test("0.125", "65.0", 1, Ceiling, "2.0#1", true, Greater);
    test("0.125", "65.0", 1, Down, "1.0#1", true, Less);
    test("0.125", "65.0", 1, Up, "2.0#1", true, Greater);
    test("0.125", "65.0", 1, Nearest, "1.0#1", true, Less);
    test("0.125", "65.0", 10, Floor, "1.4980#10", true, Less);
    test("0.125", "65.0", 10, Ceiling, "1.5000#10", true, Greater);
    test("0.125", "65.0", 10, Down, "1.4980#10", true, Less);
    test("0.125", "65.0", 10, Up, "1.5000#10", true, Greater);
    test("0.125", "65.0", 10, Nearest, "1.4980#10", true, Less);
    test(
        "0.125",
        "65.0",
        100,
        Floor,
        "1.4984629092633466044191515992071#100",
        true,
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Ceiling,
        "1.4984629092633466044191515992087#100",
        true,
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Down,
        "1.4984629092633466044191515992071#100",
        true,
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Up,
        "1.4984629092633466044191515992087#100",
        true,
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Nearest,
        "1.4984629092633466044191515992071#100",
        true,
        Less,
    );
    test("1.0e-30", "0.5", 1, Floor, "64.0#1", true, Less);
    test("1.0e-30", "0.5", 1, Ceiling, "1.3e2#1", true, Greater);
    test("1.0e-30", "0.5", 1, Down, "64.0#1", true, Less);
    test("1.0e-30", "0.5", 1, Up, "1.3e2#1", true, Greater);
    test("1.0e-30", "0.5", 1, Nearest, "64.0#1", true, Less);
    test("1.0e-30", "0.5", 10, Floor, "69.000#10", true, Less);
    test("1.0e-30", "0.5", 10, Ceiling, "69.125#10", true, Greater);
    test("1.0e-30", "0.5", 10, Down, "69.000#10", true, Less);
    test("1.0e-30", "0.5", 10, Up, "69.125#10", true, Greater);
    test("1.0e-30", "0.5", 10, Nearest, "69.125#10", true, Greater);
    test(
        "1.0e-30",
        "0.5",
        100,
        Floor,
        "69.079151984681764032645623926807#100",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Ceiling,
        "69.079151984681764032645623926907#100",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Down,
        "69.079151984681764032645623926807#100",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Up,
        "69.079151984681764032645623926907#100",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Nearest,
        "69.079151984681764032645623926907#100",
        true,
        Greater,
    );
    test("1.0e30", "2.5", 1, Floor, "-2.6e2#1", true, Less);
    test("1.0e30", "2.5", 1, Ceiling, "-1.3e2#1", true, Greater);
    test("1.0e30", "2.5", 1, Down, "-1.3e2#1", true, Greater);
    test("1.0e30", "2.5", 1, Up, "-2.6e2#1", true, Less);
    test("1.0e30", "2.5", 1, Nearest, "-1.3e2#1", true, Greater);
    test("1.0e30", "2.5", 10, Floor, "-172.50#10", true, Less);
    test("1.0e30", "2.5", 10, Ceiling, "-172.25#10", true, Greater);
    test("1.0e30", "2.5", 10, Down, "-172.25#10", true, Greater);
    test("1.0e30", "2.5", 10, Up, "-172.50#10", true, Less);
    test("1.0e30", "2.5", 10, Nearest, "-172.50#10", true, Less);
    test(
        "1.0e30",
        "2.5",
        100,
        Floor,
        "-172.40983790181751390708446923677#100",
        true,
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Ceiling,
        "-172.40983790181751390708446923657#100",
        true,
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Down,
        "-172.40983790181751390708446923657#100",
        true,
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Up,
        "-172.40983790181751390708446923677#100",
        true,
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Nearest,
        "-172.40983790181751390708446923657#100",
        true,
        Greater,
    );
    test("-1000.5", "3.25", 1, Floor, "-32.0#1", false, Less);
    test("-1000.5", "3.25", 1, Ceiling, "-16.0#1", false, Greater);
    test("-1000.5", "3.25", 1, Down, "-16.0#1", false, Greater);
    test("-1000.5", "3.25", 1, Up, "-32.0#1", false, Less);
    test("-1000.5", "3.25", 1, Nearest, "-16.0#1", false, Greater);
    test("-1000.5", "3.25", 10, Floor, "-21.875#10", false, Less);
    test("-1000.5", "3.25", 10, Ceiling, "-21.844#10", false, Greater);
    test("-1000.5", "3.25", 10, Down, "-21.844#10", false, Greater);
    test("-1000.5", "3.25", 10, Up, "-21.875#10", false, Less);
    test("-1000.5", "3.25", 10, Nearest, "-21.844#10", false, Greater);
    test(
        "-1000.5",
        "3.25",
        100,
        Floor,
        "-21.858943134290110691553140044764#100",
        false,
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Ceiling,
        "-21.858943134290110691553140044739#100",
        false,
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Down,
        "-21.858943134290110691553140044739#100",
        false,
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Up,
        "-21.858943134290110691553140044764#100",
        false,
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Nearest,
        "-21.858943134290110691553140044739#100",
        false,
        Greater,
    );
    test("-0.5", "100.0", 1, Floor, "2.0#1", false, Less);
    test("-0.5", "100.0", 1, Ceiling, "4.0#1", false, Greater);
    test("-0.5", "100.0", 1, Down, "2.0#1", false, Less);
    test("-0.5", "100.0", 1, Up, "4.0#1", false, Greater);
    test("-0.5", "100.0", 1, Nearest, "4.0#1", false, Greater);
    test("-0.5", "100.0", 10, Floor, "3.5625#10", false, Less);
    test("-0.5", "100.0", 10, Ceiling, "3.5664#10", false, Greater);
    test("-0.5", "100.0", 10, Down, "3.5625#10", false, Less);
    test("-0.5", "100.0", 10, Up, "3.5664#10", false, Greater);
    test("-0.5", "100.0", 10, Nearest, "3.5625#10", false, Less);
    test(
        "-0.5",
        "100.0",
        100,
        Floor,
        "3.5643346694469697032739327253090#100",
        false,
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Ceiling,
        "3.5643346694469697032739327253121#100",
        false,
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Down,
        "3.5643346694469697032739327253090#100",
        false,
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Up,
        "3.5643346694469697032739327253121#100",
        false,
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Nearest,
        "3.5643346694469697032739327253121#100",
        false,
        Greater,
    );
    test("-13.625", "2.4375", 1, Floor, "-8.0#1", true, Less);
    test("-13.625", "2.4375", 1, Ceiling, "-4.0#1", true, Greater);
    test("-13.625", "2.4375", 1, Down, "-4.0#1", true, Greater);
    test("-13.625", "2.4375", 1, Up, "-8.0#1", true, Less);
    test("-13.625", "2.4375", 1, Nearest, "-8.0#1", true, Less);
    test("-13.625", "2.4375", 10, Floor, "-6.5000#10", true, Less);
    test(
        "-13.625",
        "2.4375",
        10,
        Ceiling,
        "-6.4922#10",
        true,
        Greater,
    );
    test("-13.625", "2.4375", 10, Down, "-6.4922#10", true, Greater);
    test("-13.625", "2.4375", 10, Up, "-6.5000#10", true, Less);
    test("-13.625", "2.4375", 10, Nearest, "-6.5000#10", true, Less);
    test(
        "-13.625",
        "2.4375",
        100,
        Floor,
        "-6.4982880342345804592459049601579#100",
        true,
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Ceiling,
        "-6.4982880342345804592459049601516#100",
        true,
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Down,
        "-6.4982880342345804592459049601516#100",
        true,
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Up,
        "-6.4982880342345804592459049601579#100",
        true,
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Nearest,
        "-6.4982880342345804592459049601579#100",
        true,
        Less,
    );
    test("-13.625", "-2.5625", 1, Floor, "4.0#1", true, Less);
    test("-13.625", "-2.5625", 1, Ceiling, "8.0#1", true, Greater);
    test("-13.625", "-2.5625", 1, Down, "4.0#1", true, Less);
    test("-13.625", "-2.5625", 1, Up, "8.0#1", true, Greater);
    test("-13.625", "-2.5625", 1, Nearest, "8.0#1", true, Greater);
    test("-13.625", "-2.5625", 10, Floor, "6.3828#10", true, Less);
    test(
        "-13.625",
        "-2.5625",
        10,
        Ceiling,
        "6.3906#10",
        true,
        Greater,
    );
    test("-13.625", "-2.5625", 10, Down, "6.3828#10", true, Less);
    test("-13.625", "-2.5625", 10, Up, "6.3906#10", true, Greater);
    test(
        "-13.625",
        "-2.5625",
        10,
        Nearest,
        "6.3906#10",
        true,
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Floor,
        "6.3903323464335307882377214043444#100",
        true,
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Ceiling,
        "6.3903323464335307882377214043507#100",
        true,
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Down,
        "6.3903323464335307882377214043444#100",
        true,
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Up,
        "6.3903323464335307882377214043507#100",
        true,
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Nearest,
        "6.3903323464335307882377214043444#100",
        true,
        Less,
    );
    test("-1.5", "0.5", 10, Exact, "-Infinity", true, Equal);
}

#[test]
fn test_ln_abs_beta_prec() {
    let test = |s, t, prec, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_prec_all(
            Float::from_str(s).unwrap(),
            Float::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "1.0#1", true, Less);
    test("0.5", "0.5", 20, "1.1447296#20", true, Less);
    test("0.5", "0.5", 53, "1.1447298858494002#53", true, Less);
    test(
        "0.5",
        "0.5",
        200,
        "1.1447298858494001741434273513530587116472948129153115715136234#200",
        true,
        Greater,
    );
    test("1.0", "3.0", 1, "-1.0#1", true, Greater);
    test("1.0", "3.0", 20, "-1.0986118#20", true, Greater);
    test("1.0", "3.0", 53, "-1.0986122886681098#53", true, Less);
    test(
        "1.0",
        "3.0",
        200,
        "-1.0986122886681096913952452369225257046474905578227494517346946#200",
        true,
        Less,
    );
    test("-0.5", "2.0", 1, "1.0#1", false, Less);
    test("-0.5", "2.0", 20, "1.3862934#20", false, Less);
    test("-0.5", "2.0", 53, "1.3862943611198906#53", false, Less);
    test(
        "-0.5",
        "2.0",
        200,
        "1.3862943611198906188344642429163531361510002687205105082413600#200",
        false,
        Less,
    );
    test("2.0", "3.0", 1, "-2.0#1", true, Greater);
    test("2.0", "3.0", 20, "-2.4849052#20", true, Greater);
    test("2.0", "3.0", 53, "-2.4849066497880004#53", true, Less);
    test(
        "2.0",
        "3.0",
        200,
        "-2.4849066497880003102297094798388788407984908265432599599760533#200",
        true,
        Greater,
    );
    test("10.0", "0.25", 1, "0.50#1", true, Less);
    test("10.0", "0.25", 20, "0.72182655#20", true, Greater);
    test("10.0", "0.25", 53, "0.72182633330350077#53", true, Less);
    test(
        "10.0",
        "0.25",
        200,
        "0.72182633330350077314741527212145884937753260681610709593163034#200",
        true,
        Less,
    );
    test("0.75", "-2.25", 1, "-0.12#1", false, Less);
    test("0.75", "-2.25", 20, "-0.10126448#20", false, Greater);
    test(
        "0.75",
        "-2.25",
        53,
        "-0.10126451892453817#53",
        false,
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        200,
        "-0.10126451892453817243592381626767702817540415114274464677348159#200",
        false,
        Greater,
    );
    test("-0.75", "-2.5", 1, "2.0#1", true, Less);
    test("-0.75", "-2.5", 20, "2.1426125#20", true, Less);
    test("-0.75", "-2.5", 53, "2.1426143319731832#53", true, Greater);
    test(
        "-0.75",
        "-2.5",
        200,
        "2.1426143319731829807626822212246058525681251982673790422398273#200",
        true,
        Less,
    );
    test("-1.5", "0.5", 1, "-Infinity", true, Equal);
    test("-1.5", "0.5", 20, "-Infinity", true, Equal);
    test("-1.5", "0.5", 53, "-Infinity", true, Equal);
    test("-1.5", "0.5", 200, "-Infinity", true, Equal);
    test("100.0", "200.0", 1, "-2.6e2#1", true, Less);
    test("100.0", "200.0", 20, "-192.13428#20", true, Less);
    test(
        "100.0",
        "200.0",
        53,
        "-192.13419227497894#53",
        true,
        Greater,
    );
    test(
        "100.0",
        "200.0",
        200,
        "-192.13419227497895189307985442814273261618268423459956789037738#200",
        true,
        Greater,
    );
    test("0.125", "65.0", 1, "1.0#1", true, Less);
    test("0.125", "65.0", 20, "1.4984627#20", true, Less);
    test("0.125", "65.0", 53, "1.4984629092633466#53", true, Less);
    test(
        "0.125",
        "65.0",
        200,
        "1.4984629092633466044191515992072111530097341640043240908144984#200",
        true,
        Greater,
    );
    test("1.0e-30", "0.5", 1, "64.0#1", true, Less);
    test("1.0e-30", "0.5", 20, "69.079102#20", true, Less);
    test("1.0e-30", "0.5", 53, "69.079151984681758#53", true, Less);
    test(
        "1.0e-30",
        "0.5",
        200,
        "69.079151984681764032645623926877997476591081409534798124834618#200",
        true,
        Less,
    );
    test("1.0e30", "2.5", 1, "-1.3e2#1", true, Greater);
    test("1.0e30", "2.5", 20, "-172.40991#20", true, Less);
    test("1.0e30", "2.5", 53, "-172.40983790181753#53", true, Less);
    test(
        "1.0e30",
        "2.5",
        200,
        "-172.40983790181751390708446923662769756642375142538454110344468#200",
        true,
        Greater,
    );
    test("-1000.5", "3.25", 1, "-16.0#1", false, Greater);
    test("-1000.5", "3.25", 20, "-21.858948#20", false, Less);
    test("-1000.5", "3.25", 53, "-21.858943134290111#53", false, Less);
    test(
        "-1000.5",
        "3.25",
        200,
        "-21.858943134290110691553140044746369080113959902454521629384336#200",
        false,
        Less,
    );
    test("-0.5", "100.0", 1, "4.0#1", false, Greater);
    test("-0.5", "100.0", 20, "3.5643349#20", false, Greater);
    test("-0.5", "100.0", 53, "3.5643346694469695#53", false, Less);
    test(
        "-0.5",
        "100.0",
        200,
        "3.5643346694469697032739327253112133115576355254350095232963499#200",
        false,
        Greater,
    );
    test("-13.625", "2.4375", 1, "-8.0#1", true, Less);
    test("-13.625", "2.4375", 20, "-6.4982910#20", true, Less);
    test(
        "-13.625",
        "2.4375",
        53,
        "-6.4982880342345801#53",
        true,
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        200,
        "-6.4982880342345804592459049601562800538419760205524375183189921#200",
        true,
        Greater,
    );
    test("-13.625", "-2.5625", 1, "8.0#1", true, Greater);
    test("-13.625", "-2.5625", 20, "6.3903351#20", true, Greater);
    test(
        "-13.625",
        "-2.5625",
        53,
        "6.3903323464335307#53",
        true,
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        200,
        "6.3903323464335307882377214043445743503049976966587903499810283#200",
        true,
        Less,
    );
}

#[test]
fn test_ln_abs_beta_round() {
    let test = |s, t, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) =
            ln_abs_beta_round_all(Float::from_str(s).unwrap(), Float::from_str(t).unwrap(), rm);
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", Floor, "1.0#1", true, Less);
    test("0.5", "0.5", Ceiling, "2.0#1", true, Greater);
    test("0.5", "0.5", Down, "1.0#1", true, Less);
    test("0.5", "0.5", Up, "2.0#1", true, Greater);
    test("0.5", "0.5", Nearest, "1.0#1", true, Less);
    test("1.0", "3.0", Floor, "-1.5#2", true, Less);
    test("1.0", "3.0", Ceiling, "-1.0#2", true, Greater);
    test("1.0", "3.0", Down, "-1.0#2", true, Greater);
    test("1.0", "3.0", Up, "-1.5#2", true, Less);
    test("1.0", "3.0", Nearest, "-1.0#2", true, Greater);
    test("-0.5", "2.0", Floor, "1.0#1", false, Less);
    test("-0.5", "2.0", Ceiling, "2.0#1", false, Greater);
    test("-0.5", "2.0", Down, "1.0#1", false, Less);
    test("-0.5", "2.0", Up, "2.0#1", false, Greater);
    test("-0.5", "2.0", Nearest, "1.0#1", false, Less);
    test("2.0", "3.0", Floor, "-3.0#2", true, Less);
    test("2.0", "3.0", Ceiling, "-2.0#2", true, Greater);
    test("2.0", "3.0", Down, "-2.0#2", true, Greater);
    test("2.0", "3.0", Up, "-3.0#2", true, Less);
    test("2.0", "3.0", Nearest, "-2.0#2", true, Greater);
    test("10.0", "0.25", Floor, "0.62#3", true, Less);
    test("10.0", "0.25", Ceiling, "0.75#3", true, Greater);
    test("10.0", "0.25", Down, "0.62#3", true, Less);
    test("10.0", "0.25", Up, "0.75#3", true, Greater);
    test("10.0", "0.25", Nearest, "0.75#3", true, Greater);
    test("0.75", "-2.25", Floor, "-0.102#4", false, Less);
    test("0.75", "-2.25", Ceiling, "-0.0938#4", false, Greater);
    test("0.75", "-2.25", Down, "-0.0938#4", false, Greater);
    test("0.75", "-2.25", Up, "-0.102#4", false, Less);
    test("0.75", "-2.25", Nearest, "-0.102#4", false, Less);
    test("-0.75", "-2.5", Floor, "2.0#3", true, Less);
    test("-0.75", "-2.5", Ceiling, "2.5#3", true, Greater);
    test("-0.75", "-2.5", Down, "2.0#3", true, Less);
    test("-0.75", "-2.5", Up, "2.5#3", true, Greater);
    test("-0.75", "-2.5", Nearest, "2.0#3", true, Less);
    test("-1.5", "0.5", Floor, "-Infinity", true, Equal);
    test("-1.5", "0.5", Ceiling, "-Infinity", true, Equal);
    test("-1.5", "0.5", Down, "-Infinity", true, Equal);
    test("-1.5", "0.5", Up, "-Infinity", true, Equal);
    test("-1.5", "0.5", Nearest, "-Infinity", true, Equal);
    test("100.0", "200.0", Floor, "-200.0#5", true, Less);
    test("100.0", "200.0", Ceiling, "-192.0#5", true, Greater);
    test("100.0", "200.0", Down, "-192.0#5", true, Greater);
    test("100.0", "200.0", Up, "-200.0#5", true, Less);
    test("100.0", "200.0", Nearest, "-192.0#5", true, Greater);
    test("0.125", "65.0", Floor, "1.484#7", true, Less);
    test("0.125", "65.0", Ceiling, "1.500#7", true, Greater);
    test("0.125", "65.0", Down, "1.484#7", true, Less);
    test("0.125", "65.0", Up, "1.500#7", true, Greater);
    test("0.125", "65.0", Nearest, "1.500#7", true, Greater);
    test("1.0e-30", "0.5", Floor, "69.00#7", true, Less);
    test("1.0e-30", "0.5", Ceiling, "70.00#7", true, Greater);
    test("1.0e-30", "0.5", Down, "69.00#7", true, Less);
    test("1.0e-30", "0.5", Up, "70.00#7", true, Greater);
    test("1.0e-30", "0.5", Nearest, "69.00#7", true, Less);
    test("1.0e30", "2.5", Floor, "-174.0#7", true, Less);
    test("1.0e30", "2.5", Ceiling, "-172.0#7", true, Greater);
    test("1.0e30", "2.5", Down, "-172.0#7", true, Greater);
    test("1.0e30", "2.5", Up, "-174.0#7", true, Less);
    test("1.0e30", "2.5", Nearest, "-172.0#7", true, Greater);
    test("-1000.5", "3.25", Floor, "-21.859#11", false, Less);
    test("-1000.5", "3.25", Ceiling, "-21.844#11", false, Greater);
    test("-1000.5", "3.25", Down, "-21.844#11", false, Greater);
    test("-1000.5", "3.25", Up, "-21.859#11", false, Less);
    test("-1000.5", "3.25", Nearest, "-21.859#11", false, Less);
    test("-0.5", "100.0", Floor, "3.50#5", false, Less);
    test("-0.5", "100.0", Ceiling, "3.62#5", false, Greater);
    test("-0.5", "100.0", Down, "3.50#5", false, Less);
    test("-0.5", "100.0", Up, "3.62#5", false, Greater);
    test("-0.5", "100.0", Nearest, "3.62#5", false, Greater);
    test("-13.625", "2.4375", Floor, "-6.500#7", true, Less);
    test("-13.625", "2.4375", Ceiling, "-6.438#7", true, Greater);
    test("-13.625", "2.4375", Down, "-6.438#7", true, Greater);
    test("-13.625", "2.4375", Up, "-6.500#7", true, Less);
    test("-13.625", "2.4375", Nearest, "-6.500#7", true, Less);
    test("-13.625", "-2.5625", Floor, "6.375#7", true, Less);
    test("-13.625", "-2.5625", Ceiling, "6.438#7", true, Greater);
    test("-13.625", "-2.5625", Down, "6.375#7", true, Less);
    test("-13.625", "-2.5625", Up, "6.438#7", true, Greater);
    test("-13.625", "-2.5625", Nearest, "6.375#7", true, Less);
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_float_rational_prec_round_all(
    x: Float,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_float_rational_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_float_rational_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_float_rational_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, sign_alt, o_alt) in [
        x.clone()
            .ln_abs_beta_float_rational_prec_round(y.clone(), prec, rm),
        x.clone()
            .ln_abs_beta_float_rational_prec_round_val_ref(&y, prec, rm),
        x.ln_abs_beta_float_rational_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_float_rational_prec_all(
    x: Float,
    y: Rational,
    prec: u64,
) -> (Float, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_float_rational_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_float_rational_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_float_rational_prec_assign_ref(&y, prec);
    for (z_alt, sign_alt, o_alt) in [
        x.clone().ln_abs_beta_float_rational_prec(y.clone(), prec),
        x.clone().ln_abs_beta_float_rational_prec_val_ref(&y, prec),
        x.ln_abs_beta_float_rational_prec_ref_val(y.clone(), prec),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_float_rational_round_all(
    x: Float,
    y: Rational,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_float_rational_round_ref_ref(&y, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_float_rational_round_assign(y.clone(), rm);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_float_rational_round_assign_ref(&y, rm);
    for (z_alt, sign_alt, o_alt) in [
        x.clone().ln_abs_beta_float_rational_round(y.clone(), rm),
        x.clone().ln_abs_beta_float_rational_round_val_ref(&y, rm),
        x.ln_abs_beta_float_rational_round_ref_val(y.clone(), rm),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_float_rational_all(x: Float, y: Rational) -> (Float, bool) {
    let (z, sign) = (&x).ln_abs_beta(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let sign_1 = z_1.ln_abs_beta_assign(y.clone());
    let mut z_2 = x.clone();
    let sign_2 = z_2.ln_abs_beta_assign(&y);
    for (z_alt, sign_alt) in [
        x.clone().ln_abs_beta(y.clone()),
        x.clone().ln_abs_beta(&y),
        (&x).ln_abs_beta(y.clone()),
        (z_1, sign_1),
        (z_2, sign_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
    }
    (z, sign)
}

#[test]
fn test_ln_abs_beta_float_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_float_rational_prec_round_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1.0", "1", 10, Exact, "0.0", true, Equal);
    test("0.5", "1/2", 1, Floor, "1.0#1", true, Less);
    test("0.5", "1/2", 1, Ceiling, "2.0#1", true, Greater);
    test("0.5", "1/2", 1, Down, "1.0#1", true, Less);
    test("0.5", "1/2", 1, Up, "2.0#1", true, Greater);
    test("0.5", "1/2", 1, Nearest, "1.0#1", true, Less);
    test("0.5", "1/2", 10, Floor, "1.1445#10", true, Less);
    test("0.5", "1/2", 10, Ceiling, "1.1465#10", true, Greater);
    test("0.5", "1/2", 10, Down, "1.1445#10", true, Less);
    test("0.5", "1/2", 10, Up, "1.1465#10", true, Greater);
    test("0.5", "1/2", 10, Nearest, "1.1445#10", true, Less);
    test(
        "0.5",
        "1/2",
        100,
        Floor,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Ceiling,
        "1.1447298858494001741434273513544#100",
        true,
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Down,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Up,
        "1.1447298858494001741434273513544#100",
        true,
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Nearest,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test("0.75", "1/3", 1, Floor, "1.0#1", true, Less);
    test("0.75", "1/3", 1, Ceiling, "2.0#1", true, Greater);
    test("0.75", "1/3", 1, Down, "1.0#1", true, Less);
    test("0.75", "1/3", 1, Up, "2.0#1", true, Greater);
    test("0.75", "1/3", 1, Nearest, "1.0#1", true, Less);
    test("0.75", "1/3", 10, Floor, "1.2305#10", true, Less);
    test("0.75", "1/3", 10, Ceiling, "1.2324#10", true, Greater);
    test("0.75", "1/3", 10, Down, "1.2305#10", true, Less);
    test("0.75", "1/3", 10, Up, "1.2324#10", true, Greater);
    test("0.75", "1/3", 10, Nearest, "1.2305#10", true, Less);
    test(
        "0.75",
        "1/3",
        100,
        Floor,
        "1.2313109369641729999827671364846#100",
        true,
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Ceiling,
        "1.2313109369641729999827671364861#100",
        true,
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Down,
        "1.2313109369641729999827671364846#100",
        true,
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Up,
        "1.2313109369641729999827671364861#100",
        true,
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Nearest,
        "1.2313109369641729999827671364846#100",
        true,
        Less,
    );
    test("-2.5", "1/3", 1, Floor, "-0.062#1", true, Less);
    test("-2.5", "1/3", 1, Ceiling, "-0.031#1", true, Greater);
    test("-2.5", "1/3", 1, Down, "-0.031#1", true, Greater);
    test("-2.5", "1/3", 1, Up, "-0.062#1", true, Less);
    test("-2.5", "1/3", 1, Nearest, "-0.062#1", true, Less);
    test("-2.5", "1/3", 10, Floor, "-0.056396#10", true, Less);
    test("-2.5", "1/3", 10, Ceiling, "-0.056335#10", true, Greater);
    test("-2.5", "1/3", 10, Down, "-0.056335#10", true, Greater);
    test("-2.5", "1/3", 10, Up, "-0.056396#10", true, Less);
    test("-2.5", "1/3", 10, Nearest, "-0.056396#10", true, Less);
    test(
        "-2.5",
        "1/3",
        100,
        Floor,
        "-0.056385602068326965796825546476608#100",
        true,
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Ceiling,
        "-0.056385602068326965796825546476558#100",
        true,
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Down,
        "-0.056385602068326965796825546476558#100",
        true,
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Up,
        "-0.056385602068326965796825546476608#100",
        true,
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Nearest,
        "-0.056385602068326965796825546476608#100",
        true,
        Less,
    );
    test("-2.5", "-1/3", 1, Floor, "1.0#1", false, Less);
    test("-2.5", "-1/3", 1, Ceiling, "2.0#1", false, Greater);
    test("-2.5", "-1/3", 1, Down, "1.0#1", false, Less);
    test("-2.5", "-1/3", 1, Up, "2.0#1", false, Greater);
    test("-2.5", "-1/3", 1, Nearest, "1.0#1", false, Less);
    test("-2.5", "-1/3", 10, Floor, "1.0938#10", false, Less);
    test("-2.5", "-1/3", 10, Ceiling, "1.0957#10", false, Greater);
    test("-2.5", "-1/3", 10, Down, "1.0938#10", false, Less);
    test("-2.5", "-1/3", 10, Up, "1.0957#10", false, Greater);
    test("-2.5", "-1/3", 10, Nearest, "1.0938#10", false, Less);
    test(
        "-2.5",
        "-1/3",
        100,
        Floor,
        "1.0940535338442407453454726685308#100",
        false,
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Ceiling,
        "1.0940535338442407453454726685324#100",
        false,
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Down,
        "1.0940535338442407453454726685308#100",
        false,
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Up,
        "1.0940535338442407453454726685324#100",
        false,
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Nearest,
        "1.0940535338442407453454726685308#100",
        false,
        Less,
    );
    test("1.0e-30", "1/3", 1, Floor, "64.0#1", true, Less);
    test("1.0e-30", "1/3", 1, Ceiling, "1.3e2#1", true, Greater);
    test("1.0e-30", "1/3", 1, Down, "64.0#1", true, Less);
    test("1.0e-30", "1/3", 1, Up, "1.3e2#1", true, Greater);
    test("1.0e-30", "1/3", 1, Nearest, "64.0#1", true, Less);
    test("1.0e-30", "1/3", 10, Floor, "69.000#10", true, Less);
    test("1.0e-30", "1/3", 10, Ceiling, "69.125#10", true, Greater);
    test("1.0e-30", "1/3", 10, Down, "69.000#10", true, Less);
    test("1.0e-30", "1/3", 10, Up, "69.125#10", true, Greater);
    test("1.0e-30", "1/3", 10, Nearest, "69.125#10", true, Greater);
    test(
        "1.0e-30",
        "1/3",
        100,
        Floor,
        "69.079151984681764032645623926807#100",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Ceiling,
        "69.079151984681764032645623926907#100",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Down,
        "69.079151984681764032645623926807#100",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Up,
        "69.079151984681764032645623926907#100",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Nearest,
        "69.079151984681764032645623926907#100",
        true,
        Greater,
    );
    test("3.0", "-1/3", 1, Floor, "1.0#1", false, Less);
    test("3.0", "-1/3", 1, Ceiling, "2.0#1", false, Greater);
    test("3.0", "-1/3", 1, Down, "1.0#1", false, Less);
    test("3.0", "-1/3", 1, Up, "2.0#1", false, Greater);
    test("3.0", "-1/3", 1, Nearest, "2.0#1", false, Greater);
    test("3.0", "-1/3", 10, Floor, "1.6855#10", false, Less);
    test("3.0", "-1/3", 10, Ceiling, "1.6875#10", false, Greater);
    test("3.0", "-1/3", 10, Down, "1.6855#10", false, Less);
    test("3.0", "-1/3", 10, Up, "1.6875#10", false, Greater);
    test("3.0", "-1/3", 10, Nearest, "1.6855#10", false, Less);
    test(
        "3.0",
        "-1/3",
        100,
        Floor,
        "1.6863989535702286995849763775410#100",
        false,
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Ceiling,
        "1.6863989535702286995849763775426#100",
        false,
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Down,
        "1.6863989535702286995849763775410#100",
        false,
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Up,
        "1.6863989535702286995849763775426#100",
        false,
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Nearest,
        "1.6863989535702286995849763775410#100",
        false,
        Less,
    );
    test("1.0e30", "-7/3", 1, Floor, "1.3e2#1", false, Less);
    test("1.0e30", "-7/3", 1, Ceiling, "2.6e2#1", false, Greater);
    test("1.0e30", "-7/3", 1, Down, "1.3e2#1", false, Less);
    test("1.0e30", "-7/3", 1, Up, "2.6e2#1", false, Greater);
    test("1.0e30", "-7/3", 1, Nearest, "1.3e2#1", false, Less);
    test("1.0e30", "-7/3", 10, Floor, "161.25#10", false, Less);
    test("1.0e30", "-7/3", 10, Ceiling, "161.50#10", false, Greater);
    test("1.0e30", "-7/3", 10, Down, "161.25#10", false, Less);
    test("1.0e30", "-7/3", 10, Up, "161.50#10", false, Greater);
    test("1.0e30", "-7/3", 10, Nearest, "161.50#10", false, Greater);
    test(
        "1.0e30",
        "-7/3",
        100,
        Floor,
        "161.44833535178105291452428118753#100",
        false,
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Ceiling,
        "161.44833535178105291452428118773#100",
        false,
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Down,
        "161.44833535178105291452428118753#100",
        false,
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Up,
        "161.44833535178105291452428118773#100",
        false,
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Nearest,
        "161.44833535178105291452428118773#100",
        false,
        Greater,
    );
    test("0.5", "-1/2", 1, Floor, "-Infinity", true, Equal);
    test("0.5", "-1/2", 1, Ceiling, "-Infinity", true, Equal);
    test("0.5", "-1/2", 1, Down, "-Infinity", true, Equal);
    test("0.5", "-1/2", 1, Up, "-Infinity", true, Equal);
    test("0.5", "-1/2", 1, Nearest, "-Infinity", true, Equal);
    test("0.5", "-1/2", 10, Floor, "-Infinity", true, Equal);
    test("0.5", "-1/2", 10, Ceiling, "-Infinity", true, Equal);
    test("0.5", "-1/2", 10, Down, "-Infinity", true, Equal);
    test("0.5", "-1/2", 10, Up, "-Infinity", true, Equal);
    test("0.5", "-1/2", 10, Nearest, "-Infinity", true, Equal);
    test("0.5", "-1/2", 100, Floor, "-Infinity", true, Equal);
    test("0.5", "-1/2", 100, Ceiling, "-Infinity", true, Equal);
    test("0.5", "-1/2", 100, Down, "-Infinity", true, Equal);
    test("0.5", "-1/2", 100, Up, "-Infinity", true, Equal);
    test("0.5", "-1/2", 100, Nearest, "-Infinity", true, Equal);
    test("1.0", "2/3", 1, Floor, "0.25#1", true, Less);
    test("1.0", "2/3", 1, Ceiling, "0.50#1", true, Greater);
    test("1.0", "2/3", 1, Down, "0.25#1", true, Less);
    test("1.0", "2/3", 1, Up, "0.50#1", true, Greater);
    test("1.0", "2/3", 1, Nearest, "0.50#1", true, Greater);
    test("1.0", "2/3", 10, Floor, "0.40527#10", true, Less);
    test("1.0", "2/3", 10, Ceiling, "0.40576#10", true, Greater);
    test("1.0", "2/3", 10, Down, "0.40527#10", true, Less);
    test("1.0", "2/3", 10, Up, "0.40576#10", true, Greater);
    test("1.0", "2/3", 10, Nearest, "0.40527#10", true, Less);
    test(
        "1.0",
        "2/3",
        100,
        Floor,
        "0.40546510810816438197801311546429#100",
        true,
        Less,
    );
    test(
        "1.0",
        "2/3",
        100,
        Ceiling,
        "0.40546510810816438197801311546468#100",
        true,
        Greater,
    );
    test(
        "1.0",
        "2/3",
        100,
        Down,
        "0.40546510810816438197801311546429#100",
        true,
        Less,
    );
    test(
        "1.0",
        "2/3",
        100,
        Up,
        "0.40546510810816438197801311546468#100",
        true,
        Greater,
    );
    test(
        "1.0",
        "2/3",
        100,
        Nearest,
        "0.40546510810816438197801311546429#100",
        true,
        Less,
    );
    test("-0.75", "22/7", 1, Floor, "2.0#1", false, Less);
    test("-0.75", "22/7", 1, Ceiling, "4.0#1", false, Greater);
    test("-0.75", "22/7", 1, Down, "2.0#1", false, Less);
    test("-0.75", "22/7", 1, Up, "4.0#1", false, Greater);
    test("-0.75", "22/7", 1, Nearest, "2.0#1", false, Less);
    test("-0.75", "22/7", 10, Floor, "2.1914#10", false, Less);
    test("-0.75", "22/7", 10, Ceiling, "2.1953#10", false, Greater);
    test("-0.75", "22/7", 10, Down, "2.1914#10", false, Less);
    test("-0.75", "22/7", 10, Up, "2.1953#10", false, Greater);
    test("-0.75", "22/7", 10, Nearest, "2.1914#10", false, Less);
    test(
        "-0.75",
        "22/7",
        100,
        Floor,
        "2.1924262642146465362869847252000#100",
        false,
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Ceiling,
        "2.1924262642146465362869847252031#100",
        false,
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Down,
        "2.1924262642146465362869847252000#100",
        false,
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Up,
        "2.1924262642146465362869847252031#100",
        false,
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Nearest,
        "2.1924262642146465362869847252000#100",
        false,
        Less,
    );
    test("0.5", "-1/2", 10, Exact, "-Infinity", true, Equal);
}

#[test]
fn test_ln_abs_beta_float_rational_prec() {
    let test = |s, t, prec, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_float_rational_prec_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, "1.0#1", true, Less);
    test("0.5", "1/2", 20, "1.1447296#20", true, Less);
    test("0.5", "1/2", 53, "1.1447298858494002#53", true, Less);
    test(
        "0.5",
        "1/2",
        200,
        "1.1447298858494001741434273513530587116472948129153115715136234#200",
        true,
        Greater,
    );
    test("0.75", "1/3", 1, "1.0#1", true, Less);
    test("0.75", "1/3", 20, "1.2313118#20", true, Greater);
    test("0.75", "1/3", 53, "1.2313109369641730#53", true, Greater);
    test(
        "0.75",
        "1/3",
        200,
        "1.2313109369641729999827671364851813502068735308202236789642259#200",
        true,
        Less,
    );
    test("-2.5", "1/3", 1, "-0.062#1", true, Less);
    test("-2.5", "1/3", 20, "-0.056385577#20", true, Greater);
    test("-2.5", "1/3", 53, "-0.056385602068326969#53", true, Less);
    test(
        "-2.5",
        "1/3",
        200,
        "-0.056385602068326965796825546476605898557424468544066845742567769#200",
        true,
        Greater,
    );
    test("-2.5", "-1/3", 1, "1.0#1", false, Less);
    test("-2.5", "-1/3", 20, "1.0940533#20", false, Less);
    test("-2.5", "-1/3", 53, "1.0940535338442408#53", false, Greater);
    test(
        "-2.5",
        "-1/3",
        200,
        "1.0940535338442407453454726685312883556752012843854700747275768#200",
        false,
        Greater,
    );
    test("1.0e-30", "1/3", 1, "64.0#1", true, Less);
    test("1.0e-30", "1/3", 20, "69.079102#20", true, Less);
    test("1.0e-30", "1/3", 53, "69.079151984681758#53", true, Less);
    test(
        "1.0e-30",
        "1/3",
        200,
        "69.079151984681764032645623926879164133141308422865730431816462#200",
        true,
        Greater,
    );
    test("3.0", "-1/3", 1, "2.0#1", false, Greater);
    test("3.0", "-1/3", 20, "1.6863995#20", false, Greater);
    test("3.0", "-1/3", 53, "1.6863989535702286#53", false, Less);
    test(
        "3.0",
        "-1/3",
        200,
        "1.6863989535702286995849763775413894744168703191997306332914353#200",
        false,
        Greater,
    );
    test("1.0e30", "-7/3", 1, "1.3e2#1", false, Less);
    test("1.0e30", "-7/3", 20, "161.44824#20", false, Less);
    test(
        "1.0e30",
        "-7/3",
        53,
        "161.44833535178105#53",
        false,
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        200,
        "161.44833535178105291452428118766412402694967284771767550216336#200",
        false,
        Less,
    );
    test("0.5", "-1/2", 1, "-Infinity", true, Equal);
    test("0.5", "-1/2", 20, "-Infinity", true, Equal);
    test("0.5", "-1/2", 53, "-Infinity", true, Equal);
    test("0.5", "-1/2", 200, "-Infinity", true, Equal);
    test("1.0", "2/3", 1, "0.50#1", true, Greater);
    test("1.0", "2/3", 20, "0.40546513#20", true, Greater);
    test("1.0", "2/3", 53, "0.40546510810816438#53", true, Greater);
    test(
        "1.0",
        "2/3",
        200,
        "0.40546510810816438197801311546434913657199042346249419761401430#200",
        true,
        Less,
    );
    test("-0.75", "22/7", 1, "2.0#1", false, Less);
    test("-0.75", "22/7", 20, "2.1924248#20", false, Less);
    test("-0.75", "22/7", 53, "2.1924262642146464#53", false, Less);
    test(
        "-0.75",
        "22/7",
        200,
        "2.1924262642146465362869847252013388312345085742026386861436696#200",
        false,
        Greater,
    );
}

#[test]
fn test_ln_abs_beta_float_rational_round() {
    let test = |s, t, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_float_rational_round_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", Floor, "1.0#1", true, Less);
    test("0.5", "1/2", Ceiling, "2.0#1", true, Greater);
    test("0.5", "1/2", Down, "1.0#1", true, Less);
    test("0.5", "1/2", Up, "2.0#1", true, Greater);
    test("0.5", "1/2", Nearest, "1.0#1", true, Less);
    test("0.75", "1/3", Floor, "1.0#2", true, Less);
    test("0.75", "1/3", Ceiling, "1.5#2", true, Greater);
    test("0.75", "1/3", Down, "1.0#2", true, Less);
    test("0.75", "1/3", Up, "1.5#2", true, Greater);
    test("0.75", "1/3", Nearest, "1.0#2", true, Less);
    test("-2.5", "1/3", Floor, "-0.062#3", true, Less);
    test("-2.5", "1/3", Ceiling, "-0.055#3", true, Greater);
    test("-2.5", "1/3", Down, "-0.055#3", true, Greater);
    test("-2.5", "1/3", Up, "-0.062#3", true, Less);
    test("-2.5", "1/3", Nearest, "-0.055#3", true, Greater);
    test("-2.5", "-1/3", Floor, "1.0#3", false, Less);
    test("-2.5", "-1/3", Ceiling, "1.2#3", false, Greater);
    test("-2.5", "-1/3", Down, "1.0#3", false, Less);
    test("-2.5", "-1/3", Up, "1.2#3", false, Greater);
    test("-2.5", "-1/3", Nearest, "1.0#3", false, Less);
    test("1.0e-30", "1/3", Floor, "69.00#7", true, Less);
    test("1.0e-30", "1/3", Ceiling, "70.00#7", true, Greater);
    test("1.0e-30", "1/3", Down, "69.00#7", true, Less);
    test("1.0e-30", "1/3", Up, "70.00#7", true, Greater);
    test("1.0e-30", "1/3", Nearest, "69.00#7", true, Less);
    test("3.0", "-1/3", Floor, "1.5#2", false, Less);
    test("3.0", "-1/3", Ceiling, "2.0#2", false, Greater);
    test("3.0", "-1/3", Down, "1.5#2", false, Less);
    test("3.0", "-1/3", Up, "2.0#2", false, Greater);
    test("3.0", "-1/3", Nearest, "1.5#2", false, Less);
    test("1.0e30", "-7/3", Floor, "160.0#7", false, Less);
    test("1.0e30", "-7/3", Ceiling, "162.0#7", false, Greater);
    test("1.0e30", "-7/3", Down, "160.0#7", false, Less);
    test("1.0e30", "-7/3", Up, "162.0#7", false, Greater);
    test("1.0e30", "-7/3", Nearest, "162.0#7", false, Greater);
    test("0.5", "-1/2", Floor, "-Infinity", true, Equal);
    test("0.5", "-1/2", Ceiling, "-Infinity", true, Equal);
    test("0.5", "-1/2", Down, "-Infinity", true, Equal);
    test("0.5", "-1/2", Up, "-Infinity", true, Equal);
    test("0.5", "-1/2", Nearest, "-Infinity", true, Equal);
    test("1.0", "2/3", Floor, "0.25#1", true, Less);
    test("1.0", "2/3", Ceiling, "0.50#1", true, Greater);
    test("1.0", "2/3", Down, "0.25#1", true, Less);
    test("1.0", "2/3", Up, "0.50#1", true, Greater);
    test("1.0", "2/3", Nearest, "0.50#1", true, Greater);
    test("-0.75", "22/7", Floor, "2.0#2", false, Less);
    test("-0.75", "22/7", Ceiling, "3.0#2", false, Greater);
    test("-0.75", "22/7", Down, "2.0#2", false, Less);
    test("-0.75", "22/7", Up, "3.0#2", false, Greater);
    test("-0.75", "22/7", Nearest, "2.0#2", false, Less);
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, bool, Ordering) {
    let (z, sign, o) = Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, sign_alt, o_alt) in [
        Float::ln_abs_beta_rational_prec_round(x.clone(), y.clone(), prec, rm),
        Float::ln_abs_beta_rational_prec_round_val_ref(x.clone(), &y, prec, rm),
        Float::ln_abs_beta_rational_prec_round_ref_val(&x, y.clone(), prec, rm),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_rational_prec_all(x: Rational, y: Rational, prec: u64) -> (Float, bool, Ordering) {
    let (z, sign, o) = Float::ln_abs_beta_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, sign_alt, o_alt) in [
        Float::ln_abs_beta_rational_prec(x.clone(), y.clone(), prec),
        Float::ln_abs_beta_rational_prec_val_ref(x.clone(), &y, prec),
        Float::ln_abs_beta_rational_prec_ref_val(&x, y.clone(), prec),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

#[test]
fn test_ln_abs_beta_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_rational_prec_round_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1", "1", 10, Exact, "0.0", true, Equal);
    test("1/2", "1/2", 1, Floor, "1.0#1", true, Less);
    test("1/2", "1/2", 1, Ceiling, "2.0#1", true, Greater);
    test("1/2", "1/2", 1, Down, "1.0#1", true, Less);
    test("1/2", "1/2", 1, Up, "2.0#1", true, Greater);
    test("1/2", "1/2", 1, Nearest, "1.0#1", true, Less);
    test("1/2", "1/2", 10, Floor, "1.1445#10", true, Less);
    test("1/2", "1/2", 10, Ceiling, "1.1465#10", true, Greater);
    test("1/2", "1/2", 10, Down, "1.1445#10", true, Less);
    test("1/2", "1/2", 10, Up, "1.1465#10", true, Greater);
    test("1/2", "1/2", 10, Nearest, "1.1445#10", true, Less);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "1.1447298858494001741434273513544#100",
        true,
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Down,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Up,
        "1.1447298858494001741434273513544#100",
        true,
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Nearest,
        "1.1447298858494001741434273513528#100",
        true,
        Less,
    );
    test("1/3", "2/7", 1, Floor, "1.0#1", true, Less);
    test("1/3", "2/7", 1, Ceiling, "2.0#1", true, Greater);
    test("1/3", "2/7", 1, Down, "1.0#1", true, Less);
    test("1/3", "2/7", 1, Up, "2.0#1", true, Greater);
    test("1/3", "2/7", 1, Nearest, "2.0#1", true, Greater);
    test("1/3", "2/7", 10, Floor, "1.7617#10", true, Less);
    test("1/3", "2/7", 10, Ceiling, "1.7637#10", true, Greater);
    test("1/3", "2/7", 10, Down, "1.7617#10", true, Less);
    test("1/3", "2/7", 10, Up, "1.7637#10", true, Greater);
    test("1/3", "2/7", 10, Nearest, "1.7637#10", true, Greater);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "1.7630050065941380300086029527194#100",
        true,
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "1.7630050065941380300086029527210#100",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Down,
        "1.7630050065941380300086029527194#100",
        true,
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Up,
        "1.7630050065941380300086029527210#100",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Nearest,
        "1.7630050065941380300086029527210#100",
        true,
        Greater,
    );
    test("1/3", "2", 1, Floor, "0.50#1", true, Less);
    test("1/3", "2", 1, Ceiling, "1.0#1", true, Greater);
    test("1/3", "2", 1, Down, "0.50#1", true, Less);
    test("1/3", "2", 1, Up, "1.0#1", true, Greater);
    test("1/3", "2", 1, Nearest, "1.0#1", true, Greater);
    test("1/3", "2", 10, Floor, "0.81055#10", true, Less);
    test("1/3", "2", 10, Ceiling, "0.81152#10", true, Greater);
    test("1/3", "2", 10, Down, "0.81055#10", true, Less);
    test("1/3", "2", 10, Up, "0.81152#10", true, Greater);
    test("1/3", "2", 10, Nearest, "0.81055#10", true, Less);
    test(
        "1/3",
        "2",
        100,
        Floor,
        "0.81093021621632876395602623092857#100",
        true,
        Less,
    );
    test(
        "1/3",
        "2",
        100,
        Ceiling,
        "0.81093021621632876395602623092936#100",
        true,
        Greater,
    );
    test(
        "1/3",
        "2",
        100,
        Down,
        "0.81093021621632876395602623092857#100",
        true,
        Less,
    );
    test(
        "1/3",
        "2",
        100,
        Up,
        "0.81093021621632876395602623092936#100",
        true,
        Greater,
    );
    test(
        "1/3",
        "2",
        100,
        Nearest,
        "0.81093021621632876395602623092857#100",
        true,
        Less,
    );
    test("-10/3", "2/7", 1, Floor, "-1.0#1", true, Less);
    test("-10/3", "2/7", 1, Ceiling, "-0.50#1", true, Greater);
    test("-10/3", "2/7", 1, Down, "-0.50#1", true, Greater);
    test("-10/3", "2/7", 1, Up, "-1.0#1", true, Less);
    test("-10/3", "2/7", 1, Nearest, "-1.0#1", true, Less);
    test("-10/3", "2/7", 10, Floor, "-0.98730#10", true, Less);
    test("-10/3", "2/7", 10, Ceiling, "-0.98633#10", true, Greater);
    test("-10/3", "2/7", 10, Down, "-0.98633#10", true, Greater);
    test("-10/3", "2/7", 10, Up, "-0.98730#10", true, Less);
    test("-10/3", "2/7", 10, Nearest, "-0.98633#10", true, Greater);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "-0.98642894834965570758242811518275#100",
        true,
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "-0.98642894834965570758242811518196#100",
        true,
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Down,
        "-0.98642894834965570758242811518196#100",
        true,
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Up,
        "-0.98642894834965570758242811518275#100",
        true,
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Nearest,
        "-0.98642894834965570758242811518275#100",
        true,
        Less,
    );
    test("-10/3", "-2/7", 1, Floor, "1.0#1", false, Less);
    test("-10/3", "-2/7", 1, Ceiling, "2.0#1", false, Greater);
    test("-10/3", "-2/7", 1, Down, "1.0#1", false, Less);
    test("-10/3", "-2/7", 1, Up, "2.0#1", false, Greater);
    test("-10/3", "-2/7", 1, Nearest, "2.0#1", false, Greater);
    test("-10/3", "-2/7", 10, Floor, "1.9629#10", false, Less);
    test("-10/3", "-2/7", 10, Ceiling, "1.9648#10", false, Greater);
    test("-10/3", "-2/7", 10, Down, "1.9629#10", false, Less);
    test("-10/3", "-2/7", 10, Up, "1.9648#10", false, Greater);
    test("-10/3", "-2/7", 10, Nearest, "1.9629#10", false, Less);
    test(
        "-10/3",
        "-2/7",
        100,
        Floor,
        "1.9637595301757100727141040083323#100",
        false,
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Ceiling,
        "1.9637595301757100727141040083339#100",
        false,
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Down,
        "1.9637595301757100727141040083323#100",
        false,
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Up,
        "1.9637595301757100727141040083339#100",
        false,
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Nearest,
        "1.9637595301757100727141040083339#100",
        false,
        Greater,
    );
    test("1/3", "-4/3", 1, Floor, "-Infinity", true, Equal);
    test("1/3", "-4/3", 1, Ceiling, "-Infinity", true, Equal);
    test("1/3", "-4/3", 1, Down, "-Infinity", true, Equal);
    test("1/3", "-4/3", 1, Up, "-Infinity", true, Equal);
    test("1/3", "-4/3", 1, Nearest, "-Infinity", true, Equal);
    test("1/3", "-4/3", 10, Floor, "-Infinity", true, Equal);
    test("1/3", "-4/3", 10, Ceiling, "-Infinity", true, Equal);
    test("1/3", "-4/3", 10, Down, "-Infinity", true, Equal);
    test("1/3", "-4/3", 10, Up, "-Infinity", true, Equal);
    test("1/3", "-4/3", 10, Nearest, "-Infinity", true, Equal);
    test("1/3", "-4/3", 100, Floor, "-Infinity", true, Equal);
    test("1/3", "-4/3", 100, Ceiling, "-Infinity", true, Equal);
    test("1/3", "-4/3", 100, Down, "-Infinity", true, Equal);
    test("1/3", "-4/3", 100, Up, "-Infinity", true, Equal);
    test("1/3", "-4/3", 100, Nearest, "-Infinity", true, Equal);
    test("22/7", "100", 1, Floor, "-16.0#1", true, Less);
    test("22/7", "100", 1, Ceiling, "-8.0#1", true, Greater);
    test("22/7", "100", 1, Down, "-8.0#1", true, Greater);
    test("22/7", "100", 1, Up, "-16.0#1", true, Less);
    test("22/7", "100", 1, Nearest, "-16.0#1", true, Less);
    test("22/7", "100", 10, Floor, "-13.688#10", true, Less);
    test("22/7", "100", 10, Ceiling, "-13.672#10", true, Greater);
    test("22/7", "100", 10, Down, "-13.672#10", true, Greater);
    test("22/7", "100", 10, Up, "-13.688#10", true, Less);
    test("22/7", "100", 10, Nearest, "-13.672#10", true, Greater);
    test(
        "22/7",
        "100",
        100,
        Floor,
        "-13.677841991684072512260916493259#100",
        true,
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Ceiling,
        "-13.677841991684072512260916493247#100",
        true,
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Down,
        "-13.677841991684072512260916493247#100",
        true,
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Up,
        "-13.677841991684072512260916493259#100",
        true,
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Nearest,
        "-13.677841991684072512260916493247#100",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 1, Floor, "16.0#1", true, Less);
    test(
        "1/1000000000000",
        "1/3",
        1,
        Ceiling,
        "32.0#1",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 1, Down, "16.0#1", true, Less);
    test("1/1000000000000", "1/3", 1, Up, "32.0#1", true, Greater);
    test(
        "1/1000000000000",
        "1/3",
        1,
        Nearest,
        "32.0#1",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 10, Floor, "27.625#10", true, Less);
    test(
        "1/1000000000000",
        "1/3",
        10,
        Ceiling,
        "27.656#10",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 10, Down, "27.625#10", true, Less);
    test("1/1000000000000", "1/3", 10, Up, "27.656#10", true, Greater);
    test(
        "1/1000000000000",
        "1/3",
        10,
        Nearest,
        "27.625#10",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Floor,
        "27.631021115931103026331012504342#100",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Ceiling,
        "27.631021115931103026331012504367#100",
        true,
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Down,
        "27.631021115931103026331012504342#100",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Up,
        "27.631021115931103026331012504367#100",
        true,
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Nearest,
        "27.631021115931103026331012504342#100",
        true,
        Less,
    );
    test("-1/3", "65", 1, Floor, "2.0#1", false, Less);
    test("-1/3", "65", 1, Ceiling, "4.0#1", false, Greater);
    test("-1/3", "65", 1, Down, "2.0#1", false, Less);
    test("-1/3", "65", 1, Up, "4.0#1", false, Greater);
    test("-1/3", "65", 1, Nearest, "2.0#1", false, Less);
    test("-1/3", "65", 10, Floor, "2.7891#10", false, Less);
    test("-1/3", "65", 10, Ceiling, "2.7930#10", false, Greater);
    test("-1/3", "65", 10, Down, "2.7891#10", false, Less);
    test("-1/3", "65", 10, Up, "2.7930#10", false, Greater);
    test("-1/3", "65", 10, Nearest, "2.7891#10", false, Less);
    test(
        "-1/3",
        "65",
        100,
        Floor,
        "2.7897915133698181551953733057005#100",
        false,
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Ceiling,
        "2.7897915133698181551953733057037#100",
        false,
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Down,
        "2.7897915133698181551953733057005#100",
        false,
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Up,
        "2.7897915133698181551953733057037#100",
        false,
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Nearest,
        "2.7897915133698181551953733057005#100",
        false,
        Less,
    );
    test("3", "1/3", 1, Floor, "0.50#1", true, Less);
    test("3", "1/3", 1, Ceiling, "1.0#1", true, Greater);
    test("3", "1/3", 1, Down, "0.50#1", true, Less);
    test("3", "1/3", 1, Up, "1.0#1", true, Greater);
    test("3", "1/3", 1, Nearest, "0.50#1", true, Less);
    test("3", "1/3", 10, Floor, "0.65625#10", true, Less);
    test("3", "1/3", 10, Ceiling, "0.65723#10", true, Greater);
    test("3", "1/3", 10, Down, "0.65625#10", true, Less);
    test("3", "1/3", 10, Up, "0.65723#10", true, Greater);
    test("3", "1/3", 10, Nearest, "0.65723#10", true, Greater);
    test(
        "3",
        "1/3",
        100,
        Floor,
        "0.65677953638907045966315084586594#100",
        true,
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Ceiling,
        "0.65677953638907045966315084586673#100",
        true,
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Down,
        "0.65677953638907045966315084586594#100",
        true,
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Up,
        "0.65677953638907045966315084586673#100",
        true,
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Nearest,
        "0.65677953638907045966315084586594#100",
        true,
        Less,
    );
    test("1/3", "2/3", 1, Floor, "1.0#1", true, Less);
    test("1/3", "2/3", 1, Ceiling, "2.0#1", true, Greater);
    test("1/3", "2/3", 1, Down, "1.0#1", true, Less);
    test("1/3", "2/3", 1, Up, "2.0#1", true, Greater);
    test("1/3", "2/3", 1, Nearest, "1.0#1", true, Less);
    test("1/3", "2/3", 10, Floor, "1.2871#10", true, Less);
    test("1/3", "2/3", 10, Ceiling, "1.2891#10", true, Greater);
    test("1/3", "2/3", 10, Down, "1.2871#10", true, Less);
    test("1/3", "2/3", 10, Up, "1.2891#10", true, Greater);
    test("1/3", "2/3", 10, Nearest, "1.2891#10", true, Greater);
    test(
        "1/3",
        "2/3",
        100,
        Floor,
        "1.2885709220752906378630368543497#100",
        true,
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Ceiling,
        "1.2885709220752906378630368543513#100",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Down,
        "1.2885709220752906378630368543497#100",
        true,
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Up,
        "1.2885709220752906378630368543513#100",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Nearest,
        "1.2885709220752906378630368543497#100",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Floor,
        "8.3e-25#1",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Ceiling,
        "1.7e-24#1",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Down,
        "8.3e-25#1",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Up,
        "1.7e-24#1",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Nearest,
        "1.7e-24#1",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Floor,
        "1.6447e-24#10",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Ceiling,
        "1.6463e-24#10",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Down,
        "1.6447e-24#10",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Up,
        "1.6463e-24#10",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Nearest,
        "1.6447e-24#10",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Floor,
        "1.6449340668465815024055703283609e-24#100",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Ceiling,
        "1.6449340668465815024055703283622e-24#100",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Down,
        "1.6449340668465815024055703283609e-24#100",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Up,
        "1.6449340668465815024055703283622e-24#100",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Nearest,
        "1.6449340668465815024055703283622e-24#100",
        true,
        Greater,
    );
    test("-13/5", "-8/5", 1, Floor, "2.0#1", true, Less);
    test("-13/5", "-8/5", 1, Ceiling, "4.0#1", true, Greater);
    test("-13/5", "-8/5", 1, Down, "2.0#1", true, Less);
    test("-13/5", "-8/5", 1, Up, "4.0#1", true, Greater);
    test("-13/5", "-8/5", 1, Nearest, "2.0#1", true, Less);
    test("-13/5", "-8/5", 10, Floor, "2.5234#10", true, Less);
    test("-13/5", "-8/5", 10, Ceiling, "2.5273#10", true, Greater);
    test("-13/5", "-8/5", 10, Down, "2.5234#10", true, Less);
    test("-13/5", "-8/5", 10, Up, "2.5273#10", true, Greater);
    test("-13/5", "-8/5", 10, Nearest, "2.5273#10", true, Greater);
    test(
        "-13/5",
        "-8/5",
        100,
        Floor,
        "2.5270048408359317480077560808755#100",
        true,
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Ceiling,
        "2.5270048408359317480077560808786#100",
        true,
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Down,
        "2.5270048408359317480077560808755#100",
        true,
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Up,
        "2.5270048408359317480077560808786#100",
        true,
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Nearest,
        "2.5270048408359317480077560808786#100",
        true,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Floor,
        "2.0#1",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Ceiling,
        "4.0#1",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Down,
        "2.0#1",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Up,
        "4.0#1",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Nearest,
        "2.0#1",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Floor,
        "2.0469#10",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Ceiling,
        "2.0508#10",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Down,
        "2.0469#10",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Up,
        "2.0508#10",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Nearest,
        "2.0508#10",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Floor,
        "2.0491535408901478874274527787636#100",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Ceiling,
        "2.0491535408901478874274527787667#100",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Down,
        "2.0491535408901478874274527787636#100",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Up,
        "2.0491535408901478874274527787667#100",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Nearest,
        "2.0491535408901478874274527787636#100",
        false,
        Less,
    );
    test("1/3", "-4/3", 10, Exact, "-Infinity", true, Equal);
}

#[test]
fn test_ln_abs_beta_rational_prec() {
    let test = |s, t, prec, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "1.0#1", true, Less);
    test("1/2", "1/2", 20, "1.1447296#20", true, Less);
    test("1/2", "1/2", 53, "1.1447298858494002#53", true, Less);
    test(
        "1/2",
        "1/2",
        200,
        "1.1447298858494001741434273513530587116472948129153115715136234#200",
        true,
        Greater,
    );
    test("1/3", "2/7", 1, "2.0#1", true, Greater);
    test("1/3", "2/7", 20, "1.7630043#20", true, Less);
    test("1/3", "2/7", 53, "1.7630050065941381#53", true, Greater);
    test(
        "1/3",
        "2/7",
        200,
        "1.7630050065941380300086029527203382253247787072146579111142437#200",
        true,
        Greater,
    );
    test("1/3", "2", 1, "1.0#1", true, Greater);
    test("1/3", "2", 20, "0.81093025#20", true, Greater);
    test("1/3", "2", 53, "0.81093021621632877#53", true, Greater);
    test(
        "1/3",
        "2",
        200,
        "0.81093021621632876395602623092869827314398084692498839522802860#200",
        true,
        Less,
    );
    test("-10/3", "2/7", 1, "-1.0#1", true, Less);
    test("-10/3", "2/7", 20, "-0.98642921#20", true, Less);
    test("-10/3", "2/7", 53, "-0.98642894834965567#53", true, Greater);
    test(
        "-10/3",
        "2/7",
        200,
        "-0.98642894834965570758242811518250012178999432765717051508707850#200",
        true,
        Less,
    );
    test("-10/3", "-2/7", 1, "2.0#1", false, Greater);
    test("-10/3", "-2/7", 20, "1.9637604#20", false, Greater);
    test("-10/3", "-2/7", 53, "1.9637595301757100#53", false, Less);
    test(
        "-10/3",
        "-2/7",
        200,
        "1.9637595301757100727141040083334023819683495970062093526365966#200",
        false,
        Greater,
    );
    test("1/3", "-4/3", 1, "-Infinity", true, Equal);
    test("1/3", "-4/3", 20, "-Infinity", true, Equal);
    test("1/3", "-4/3", 53, "-Infinity", true, Equal);
    test("1/3", "-4/3", 200, "-Infinity", true, Equal);
    test("22/7", "100", 1, "-16.0#1", true, Less);
    test("22/7", "100", 20, "-13.677841#20", true, Greater);
    test("22/7", "100", 53, "-13.677841991684073#53", true, Less);
    test(
        "22/7",
        "100",
        200,
        "-13.677841991684072512260916493249366874868850938722742383023282#200",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 1, "32.0#1", true, Greater);
    test("1/1000000000000", "1/3", 20, "27.631012#20", true, Less);
    test(
        "1/1000000000000",
        "1/3",
        53,
        "27.631021115931102#53",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        200,
        "27.631021115931103026331012504343231117549934835667588443510330#200",
        true,
        Greater,
    );
    test("-1/3", "65", 1, "2.0#1", false, Less);
    test("-1/3", "65", 20, "2.7897911#20", false, Less);
    test("-1/3", "65", 53, "2.7897915133698183#53", false, Greater);
    test(
        "-1/3",
        "65",
        200,
        "2.7897915133698181551953733057013213025109869156461960925777468#200",
        false,
        Greater,
    );
    test("3", "1/3", 1, "0.50#1", true, Less);
    test("3", "1/3", 20, "0.65677929#20", true, Less);
    test("3", "1/3", 53, "0.65677953638907050#53", true, Greater);
    test(
        "3",
        "1/3",
        200,
        "0.65677953638907045966315084586622081622988680952613191262401263#200",
        true,
        Less,
    );
    test("1/3", "2/3", 1, "1.0#1", true, Less);
    test("1/3", "2/3", 20, "1.2885704#20", true, Less);
    test("1/3", "2/3", 53, "1.2885709220752906#53", true, Less);
    test(
        "1/3",
        "2/3",
        200,
        "1.2885709220752906378630368543499724273990496683641920997669554#200",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        "1.7e-24#1",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        20,
        "1.6449343e-24#20",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        53,
        "1.6449340668465814e-24#53",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        200,
        "1.6449340668465815024055703283621396323107503993035356720753150e-24#200",
        true,
        Greater,
    );
    test("-13/5", "-8/5", 1, "2.0#1", true, Less);
    test("-13/5", "-8/5", 20, "2.5270042#20", true, Less);
    test("-13/5", "-8/5", 53, "2.5270048408359318#53", true, Greater);
    test(
        "-13/5",
        "-8/5",
        200,
        "2.5270048408359317480077560808774964158138672908205466856753276#200",
        true,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        "2.0#1",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        20,
        "2.0491524#20",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        53,
        "2.0491535408901478#53",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        200,
        "2.0491535408901478874274527787638376115777622019721022117451986#200",
        false,
        Less,
    );
}

#[test]
fn test_ln_abs_beta_special() {
    let test = |s, t, out: &str, sign_out: bool| {
        let (z, sign) = ln_abs_beta_all(Float::from_str(s).unwrap(), Float::from_str(t).unwrap());
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
    };
    test("NaN", "NaN", "NaN", true);
    test("NaN", "Infinity", "NaN", true);
    test("NaN", "-Infinity", "NaN", true);
    test("NaN", "0.0", "NaN", true);
    test("NaN", "-0.0", "NaN", true);
    test("NaN", "1.0", "NaN", true);
    test("NaN", "2.0", "NaN", true);
    test("NaN", "-1.0", "NaN", true);
    test("NaN", "-2.0", "NaN", true);
    test("NaN", "0.5", "NaN", true);
    test("NaN", "-0.5", "NaN", true);
    test("Infinity", "NaN", "NaN", true);
    test("Infinity", "Infinity", "-Infinity", true);
    test("Infinity", "-Infinity", "NaN", true);
    test("Infinity", "0.0", "NaN", true);
    test("Infinity", "-0.0", "NaN", true);
    test("Infinity", "1.0", "-Infinity", true);
    test("Infinity", "2.0", "-Infinity", true);
    test("Infinity", "-1.0", "NaN", true);
    test("Infinity", "-2.0", "NaN", true);
    test("Infinity", "0.5", "-Infinity", true);
    test("Infinity", "-0.5", "NaN", true);
    test("-Infinity", "NaN", "NaN", true);
    test("-Infinity", "Infinity", "NaN", true);
    test("-Infinity", "-Infinity", "NaN", true);
    test("-Infinity", "0.0", "NaN", true);
    test("-Infinity", "-0.0", "NaN", true);
    test("-Infinity", "1.0", "NaN", true);
    test("-Infinity", "2.0", "NaN", true);
    test("-Infinity", "-1.0", "NaN", true);
    test("-Infinity", "-2.0", "NaN", true);
    test("-Infinity", "0.5", "NaN", true);
    test("-Infinity", "-0.5", "NaN", true);
    test("0.0", "NaN", "NaN", true);
    test("0.0", "Infinity", "NaN", true);
    test("0.0", "-Infinity", "NaN", true);
    test("0.0", "0.0", "Infinity", true);
    test("0.0", "-0.0", "NaN", true);
    test("0.0", "1.0", "Infinity", true);
    test("0.0", "2.0", "Infinity", true);
    test("0.0", "-1.0", "NaN", true);
    test("0.0", "-2.0", "NaN", true);
    test("0.0", "0.5", "Infinity", true);
    test("0.0", "-0.5", "Infinity", true);
    test("-0.0", "NaN", "NaN", true);
    test("-0.0", "Infinity", "NaN", true);
    test("-0.0", "-Infinity", "NaN", true);
    test("-0.0", "0.0", "NaN", true);
    test("-0.0", "-0.0", "Infinity", false);
    test("-0.0", "1.0", "Infinity", false);
    test("-0.0", "2.0", "Infinity", false);
    test("-0.0", "-1.0", "NaN", true);
    test("-0.0", "-2.0", "NaN", true);
    test("-0.0", "0.5", "Infinity", false);
    test("-0.0", "-0.5", "Infinity", false);
    test("1.0", "NaN", "NaN", true);
    test("1.0", "Infinity", "-Infinity", true);
    test("1.0", "-Infinity", "NaN", true);
    test("1.0", "0.0", "Infinity", true);
    test("1.0", "-0.0", "Infinity", false);
    test("1.0", "1.0", "0.0", true);
    test("1.0", "2.0", "-0.50#1", true);
    test("1.0", "-1.0", "NaN", true);
    test("1.0", "-2.0", "NaN", true);
    test("1.0", "0.5", "0.50#1", true);
    test("1.0", "-0.5", "0.50#1", false);
    test("2.0", "NaN", "NaN", true);
    test("2.0", "Infinity", "-Infinity", true);
    test("2.0", "-Infinity", "NaN", true);
    test("2.0", "0.0", "Infinity", true);
    test("2.0", "-0.0", "Infinity", false);
    test("2.0", "1.0", "-0.50#1", true);
    test("2.0", "2.0", "-2.0#1", true);
    test("2.0", "-1.0", "NaN", true);
    test("2.0", "-2.0", "NaN", true);
    test("2.0", "0.5", "0.25#1", true);
    test("2.0", "-0.5", "1.0#1", false);
    test("-1.0", "NaN", "NaN", true);
    test("-1.0", "Infinity", "NaN", true);
    test("-1.0", "-Infinity", "NaN", true);
    test("-1.0", "0.0", "NaN", true);
    test("-1.0", "-0.0", "NaN", true);
    test("-1.0", "1.0", "NaN", true);
    test("-1.0", "2.0", "NaN", true);
    test("-1.0", "-1.0", "NaN", true);
    test("-1.0", "-2.0", "NaN", true);
    test("-1.0", "0.5", "NaN", true);
    test("-1.0", "-0.5", "NaN", true);
    test("-2.0", "NaN", "NaN", true);
    test("-2.0", "Infinity", "NaN", true);
    test("-2.0", "-Infinity", "NaN", true);
    test("-2.0", "0.0", "NaN", true);
    test("-2.0", "-0.0", "NaN", true);
    test("-2.0", "1.0", "NaN", true);
    test("-2.0", "2.0", "NaN", true);
    test("-2.0", "-1.0", "NaN", true);
    test("-2.0", "-2.0", "NaN", true);
    test("-2.0", "0.5", "NaN", true);
    test("-2.0", "-0.5", "NaN", true);
    test("0.5", "NaN", "NaN", true);
    test("0.5", "Infinity", "-Infinity", true);
    test("0.5", "-Infinity", "NaN", true);
    test("0.5", "0.0", "Infinity", true);
    test("0.5", "-0.0", "Infinity", false);
    test("0.5", "1.0", "0.50#1", true);
    test("0.5", "2.0", "0.25#1", true);
    test("0.5", "-1.0", "NaN", true);
    test("0.5", "-2.0", "NaN", true);
    test("0.5", "0.5", "1.0#1", true);
    test("0.5", "-0.5", "-Infinity", true);
    test("-0.5", "NaN", "NaN", true);
    test("-0.5", "Infinity", "NaN", true);
    test("-0.5", "-Infinity", "NaN", true);
    test("-0.5", "0.0", "Infinity", true);
    test("-0.5", "-0.0", "Infinity", false);
    test("-0.5", "1.0", "0.50#1", false);
    test("-0.5", "2.0", "1.0#1", false);
    test("-0.5", "-1.0", "NaN", true);
    test("-0.5", "-2.0", "NaN", true);
    test("-0.5", "0.5", "-Infinity", true);
    test("-0.5", "-0.5", "-Infinity", true);
}

#[test]
fn test_ln_abs_beta_float_rational_special() {
    let test = |s, t, out: &str, sign_out: bool| {
        let (z, sign) = ln_abs_beta_float_rational_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
    };
    test("NaN", "0", "NaN", true);
    test("NaN", "1", "NaN", true);
    test("NaN", "2", "NaN", true);
    test("NaN", "-1", "NaN", true);
    test("NaN", "-2", "NaN", true);
    test("NaN", "1/2", "NaN", true);
    test("NaN", "-1/2", "NaN", true);
    test("NaN", "1/3", "NaN", true);
    test("NaN", "-1/3", "NaN", true);
    test("Infinity", "0", "NaN", true);
    test("Infinity", "1", "-Infinity", true);
    test("Infinity", "2", "-Infinity", true);
    test("Infinity", "-1", "NaN", true);
    test("Infinity", "-2", "NaN", true);
    test("Infinity", "1/2", "-Infinity", true);
    test("Infinity", "-1/2", "NaN", true);
    test("Infinity", "1/3", "-Infinity", true);
    test("Infinity", "-1/3", "NaN", true);
    test("-Infinity", "0", "NaN", true);
    test("-Infinity", "1", "NaN", true);
    test("-Infinity", "2", "NaN", true);
    test("-Infinity", "-1", "NaN", true);
    test("-Infinity", "-2", "NaN", true);
    test("-Infinity", "1/2", "NaN", true);
    test("-Infinity", "-1/2", "NaN", true);
    test("-Infinity", "1/3", "NaN", true);
    test("-Infinity", "-1/3", "NaN", true);
    test("0.0", "0", "Infinity", true);
    test("0.0", "1", "Infinity", true);
    test("0.0", "2", "Infinity", true);
    test("0.0", "-1", "NaN", true);
    test("0.0", "-2", "NaN", true);
    test("0.0", "1/2", "Infinity", true);
    test("0.0", "-1/2", "Infinity", true);
    test("0.0", "1/3", "Infinity", true);
    test("0.0", "-1/3", "Infinity", true);
    test("-0.0", "0", "NaN", true);
    test("-0.0", "1", "Infinity", false);
    test("-0.0", "2", "Infinity", false);
    test("-0.0", "-1", "NaN", true);
    test("-0.0", "-2", "NaN", true);
    test("-0.0", "1/2", "Infinity", false);
    test("-0.0", "-1/2", "Infinity", false);
    test("-0.0", "1/3", "Infinity", false);
    test("-0.0", "-1/3", "Infinity", false);
    test("1.0", "0", "Infinity", true);
    test("1.0", "1", "0.0", true);
    test("1.0", "2", "-0.50#1", true);
    test("1.0", "-1", "NaN", true);
    test("1.0", "-2", "NaN", true);
    test("1.0", "1/2", "0.50#1", true);
    test("1.0", "-1/2", "0.50#1", false);
    test("1.0", "1/3", "1.0#1", true);
    test("1.0", "-1/3", "1.0#1", false);
    test("2.0", "0", "Infinity", true);
    test("2.0", "1", "-0.50#1", true);
    test("2.0", "2", "-2.0#1", true);
    test("2.0", "-1", "NaN", true);
    test("2.0", "-2", "NaN", true);
    test("2.0", "1/2", "0.25#1", true);
    test("2.0", "-1/2", "1.0#1", false);
    test("2.0", "1/3", "1.0#1", true);
    test("2.0", "-1/3", "2.0#1", false);
    test("-1.0", "0", "NaN", true);
    test("-1.0", "1", "NaN", true);
    test("-1.0", "2", "NaN", true);
    test("-1.0", "-1", "NaN", true);
    test("-1.0", "-2", "NaN", true);
    test("-1.0", "1/2", "NaN", true);
    test("-1.0", "-1/2", "NaN", true);
    test("-1.0", "1/3", "NaN", true);
    test("-1.0", "-1/3", "NaN", true);
    test("-2.0", "0", "NaN", true);
    test("-2.0", "1", "NaN", true);
    test("-2.0", "2", "NaN", true);
    test("-2.0", "-1", "NaN", true);
    test("-2.0", "-2", "NaN", true);
    test("-2.0", "1/2", "NaN", true);
    test("-2.0", "-1/2", "NaN", true);
    test("-2.0", "1/3", "NaN", true);
    test("-2.0", "-1/3", "NaN", true);
    test("0.5", "0", "Infinity", true);
    test("0.5", "1", "0.50#1", true);
    test("0.5", "2", "0.25#1", true);
    test("0.5", "-1", "NaN", true);
    test("0.5", "-2", "NaN", true);
    test("0.5", "1/2", "1.0#1", true);
    test("0.5", "-1/2", "-Infinity", true);
    test("0.5", "1/3", "1.0#1", true);
    test("0.5", "-1/3", "0.25#1", false);
    test("-0.5", "0", "Infinity", true);
    test("-0.5", "1", "0.50#1", false);
    test("-0.5", "2", "1.0#1", false);
    test("-0.5", "-1", "NaN", true);
    test("-0.5", "-2", "NaN", true);
    test("-0.5", "1/2", "-Infinity", true);
    test("-0.5", "-1/2", "-Infinity", true);
    test("-0.5", "1/3", "0.25#1", true);
    test("-0.5", "-1/3", "1.0#1", false);
}

#[test]
fn test_ln_abs_beta_rational_special() {
    let test = |s, t, out: &str, sign_out: bool| {
        let (z, sign, _) = ln_abs_beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(sign, sign_out);
    };
    test("0", "0", "Infinity", true);
    test("0", "1", "Infinity", true);
    test("0", "2", "Infinity", true);
    test("0", "-1", "NaN", true);
    test("0", "-2", "NaN", true);
    test("0", "1/2", "Infinity", true);
    test("0", "-1/2", "Infinity", true);
    test("0", "1/3", "Infinity", true);
    test("0", "-1/3", "Infinity", true);
    test("1", "0", "Infinity", true);
    test("1", "1", "0.0", true);
    test("1", "2", "-0.75#2", true);
    test("1", "-1", "NaN", true);
    test("1", "-2", "NaN", true);
    test("1", "1/2", "0.75#2", true);
    test("1", "-1/2", "0.75#2", false);
    test("1", "1/3", "1.0#2", true);
    test("1", "-1/3", "1.0#2", false);
    test("2", "0", "Infinity", true);
    test("2", "1", "-0.75#2", true);
    test("2", "2", "-2.0#2", true);
    test("2", "-1", "NaN", true);
    test("2", "-2", "NaN", true);
    test("2", "1/2", "0.25#2", true);
    test("2", "-1/2", "1.5#2", false);
    test("2", "1/3", "0.75#2", true);
    test("2", "-1/3", "1.5#2", false);
    test("-1", "0", "NaN", true);
    test("-1", "1", "NaN", true);
    test("-1", "2", "NaN", true);
    test("-1", "-1", "NaN", true);
    test("-1", "-2", "NaN", true);
    test("-1", "1/2", "NaN", true);
    test("-1", "-1/2", "NaN", true);
    test("-1", "1/3", "NaN", true);
    test("-1", "-1/3", "NaN", true);
    test("-2", "0", "NaN", true);
    test("-2", "1", "NaN", true);
    test("-2", "2", "NaN", true);
    test("-2", "-1", "NaN", true);
    test("-2", "-2", "NaN", true);
    test("-2", "1/2", "NaN", true);
    test("-2", "-1/2", "NaN", true);
    test("-2", "1/3", "NaN", true);
    test("-2", "-1/3", "NaN", true);
    test("1/2", "0", "Infinity", true);
    test("1/2", "1", "0.75#2", true);
    test("1/2", "2", "0.25#2", true);
    test("1/2", "-1", "NaN", true);
    test("1/2", "-2", "NaN", true);
    test("1/2", "1/2", "1.0#2", true);
    test("1/2", "-1/2", "-Infinity", true);
    test("1/2", "1/3", "1.5#2", true);
    test("1/2", "-1/3", "0.25#2", false);
    test("-1/2", "0", "Infinity", true);
    test("-1/2", "1", "0.75#2", false);
    test("-1/2", "2", "1.5#2", false);
    test("-1/2", "-1", "NaN", true);
    test("-1/2", "-2", "NaN", true);
    test("-1/2", "1/2", "-Infinity", true);
    test("-1/2", "-1/2", "-Infinity", true);
    test("-1/2", "1/3", "0.38#2", true);
    test("-1/2", "-1/3", "0.75#2", false);
    test("1/3", "0", "Infinity", true);
    test("1/3", "1", "1.0#2", true);
    test("1/3", "2", "0.75#2", true);
    test("1/3", "-1", "NaN", true);
    test("1/3", "-2", "NaN", true);
    test("1/3", "1/2", "1.5#2", true);
    test("1/3", "-1/2", "0.38#2", true);
    test("1/3", "1/3", "1.5#2", true);
    test("1/3", "-1/3", "-Infinity", true);
    test("-1/3", "0", "Infinity", true);
    test("-1/3", "1", "1.0#2", false);
    test("-1/3", "2", "1.5#2", false);
    test("-1/3", "-1", "NaN", true);
    test("-1/3", "-2", "NaN", true);
    test("-1/3", "1/2", "0.25#2", false);
    test("-1/3", "-1/2", "0.75#2", false);
    test("-1/3", "1/3", "-Infinity", true);
    test("-1/3", "-1/3", "1.5#2", false);
}

// Arguments with very large or very small exponents, or whose beta function is extremely close to a
// number with few bits
#[test]
fn test_ln_abs_beta_extreme() {
    let test = |s, t, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let y = Float::from_string_base(16, t).unwrap();
        let (z, sign, o) = ln_abs_beta_prec_round_all(x, y, 20, rm);
        assert_eq!(ComparableFloatRef(&z).to_string_base(16), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("1.0E-200000000", "0.8", Floor, "2.10d44E+7", true, Less);
    test(
        "1.0E-200000000",
        "0.8",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test("1.0E-200000000", "0.8", Nearest, "2.10d44E+7", true, Less);
    test("1.0E-200000000", "3.0", Floor, "2.10d44E+7", true, Less);
    test(
        "1.0E-200000000",
        "3.0",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test("1.0E-200000000", "3.0", Nearest, "2.10d44E+7", true, Less);
    test("3.0E-200000000", "-0.8", Floor, "2.10d44E+7", true, Less);
    test(
        "3.0E-200000000",
        "-0.8",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test("3.0E-200000000", "-0.8", Nearest, "2.10d44E+7", true, Less);
    test(
        "-1.0E-200000000",
        "1.0E-200000000",
        Floor,
        "-Infinity",
        true,
        Equal,
    );
    test(
        "-1.0E-200000000",
        "1.0E-200000000",
        Ceiling,
        "-Infinity",
        true,
        Equal,
    );
    test(
        "-1.0E-200000000",
        "1.0E-200000000",
        Nearest,
        "-Infinity",
        true,
        Equal,
    );
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Floor,
        "2.10d44E+7",
        true,
        Less,
    );
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Nearest,
        "2.10d44E+7",
        true,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Floor,
        "2.10d44E+7",
        true,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Nearest,
        "2.10d44E+7",
        true,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E+200000000",
        Floor,
        "2.10d44E+7",
        true,
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E+200000000",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E+200000000",
        Nearest,
        "2.10d44E+7",
        true,
        Less,
    );
    test("1.0E-100", "1.0E+200000000", Floor, "115.424", true, Less);
    test(
        "1.0E-100",
        "1.0E+200000000",
        Ceiling,
        "115.426",
        true,
        Greater,
    );
    test("1.0E-100", "1.0E+200000000", Nearest, "115.424", true, Less);
    test("1.0E+200000000", "2.0", Floor, "-4.21a90E+7", true, Less);
    test(
        "1.0E+200000000",
        "2.0",
        Ceiling,
        "-4.21a88E+7",
        true,
        Greater,
    );
    test(
        "1.0E+200000000",
        "2.0",
        Nearest,
        "-4.21a88E+7",
        true,
        Greater,
    );
    test("1.0E+200000000", "3.0", Floor, "-6.327d0E+7", true, Less);
    test(
        "1.0E+200000000",
        "3.0",
        Ceiling,
        "-6.327c8E+7",
        true,
        Greater,
    );
    test("1.0E+200000000", "3.0", Nearest, "-6.327d0E+7", true, Less);
    test("1.0E+200000000", "0.8", Floor, "-1.086a4E+7", true, Less);
    test(
        "1.0E+200000000",
        "0.8",
        Ceiling,
        "-1.086a2E+7",
        true,
        Greater,
    );
    test(
        "1.0E+200000000",
        "0.8",
        Nearest,
        "-1.086a2E+7",
        true,
        Greater,
    );
    test("1.0E+200000000", "46.0", Floor, "-9.09a1E+8", true, Less);
    test(
        "1.0E+200000000",
        "46.0",
        Ceiling,
        "-9.09a0E+8",
        true,
        Greater,
    );
    test("1.0E+200000000", "46.0", Nearest, "-9.09a1E+8", true, Less);
    test("1.0E+200000000", "-0.8", Floor, "1.086a2E+7", false, Less);
    test(
        "1.0E+200000000",
        "-0.8",
        Ceiling,
        "1.086a4E+7",
        false,
        Greater,
    );
    test("1.0E+200000000", "-0.8", Nearest, "1.086a2E+7", false, Less);
    test("1.0E+200000000", "-3.4", Floor, "6.b6b20E+7", true, Less);
    test(
        "1.0E+200000000",
        "-3.4",
        Ceiling,
        "6.b6b28E+7",
        true,
        Greater,
    );
    test("1.0E+200000000", "-3.4", Nearest, "6.b6b20E+7", true, Less);
    test("-0.8", "1.0E-200000000", Floor, "2.10d44E+7", true, Less);
    test(
        "-0.8",
        "1.0E-200000000",
        Ceiling,
        "2.10d48E+7",
        true,
        Greater,
    );
    test("-0.8", "1.0E-200000000", Nearest, "2.10d44E+7", true, Less);
    test(
        "1.0E+200000000",
        "5.0E+30",
        Floor,
        "-a.5426E+37",
        true,
        Less,
    );
    test(
        "1.0E+200000000",
        "5.0E+30",
        Ceiling,
        "-a.5425E+37",
        true,
        Greater,
    );
    test(
        "1.0E+200000000",
        "5.0E+30",
        Nearest,
        "-a.5425E+37",
        true,
        Greater,
    );
    test("1.0E+200000000", "-40.4", Floor, "8.4b94E+8", false, Less);
    test(
        "1.0E+200000000",
        "-40.4",
        Ceiling,
        "8.4b95E+8",
        false,
        Greater,
    );
    test(
        "1.0E+200000000",
        "-40.4",
        Nearest,
        "8.4b95E+8",
        false,
        Greater,
    );
    test("1.0E+5", "1.0E+5", Floor, "-162e4a.0", true, Less);
    test("1.0E+5", "1.0E+5", Ceiling, "-162e48.0", true, Greater);
    test("1.0E+5", "1.0E+5", Nearest, "-162e48.0", true, Greater);
    test("1.0E+30", "1.0E+30", Floor, "-1.62e44E+30", true, Less);
    test("1.0E+30", "1.0E+30", Ceiling, "-1.62e42E+30", true, Greater);
    test("1.0E+30", "1.0E+30", Nearest, "-1.62e42E+30", true, Greater);
    test("1.0E+17", "1.0E+16", Floor, "-3.cd9f0E+16", true, Less);
    test("1.0E+17", "1.0E+16", Ceiling, "-3.cd9ecE+16", true, Greater);
    test("1.0E+17", "1.0E+16", Nearest, "-3.cd9f0E+16", true, Less);
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Floor,
        "-e0.af1",
        false,
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Ceiling,
        "-e0.af0",
        false,
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Nearest,
        "-e0.af0",
        false,
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Floor,
        "e0.4d9",
        false,
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Ceiling,
        "e0.4da",
        false,
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Nearest,
        "e0.4da",
        false,
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Floor,
        "-22.15c4",
        false,
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Ceiling,
        "-22.15c0",
        false,
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Nearest,
        "-22.15c4",
        false,
        Less,
    );
    test("1.0E+20", "1.8", Floor, "-53.4c68", true, Less);
    test("1.0E+20", "1.8", Ceiling, "-53.4c60", true, Greater);
    test("1.0E+20", "1.8", Nearest, "-53.4c68", true, Less);
    test("1.0E+20", "-1.8", Floor, "54.09a0", true, Less);
    test("1.0E+20", "-1.8", Ceiling, "54.09a8", true, Greater);
    test("1.0E+20", "-1.8", Nearest, "54.09a8", true, Greater);
    test("1.0E+20", "1000.0", Floor, "-30228.4", true, Less);
    test("1.0E+20", "1000.0", Ceiling, "-30228.0", true, Greater);
    test("1.0E+20", "1000.0", Nearest, "-30228.4", true, Less);
    test("1.0E+10", "3.0E+10", Floor, "-2.3fd50E+10", true, Less);
    test("1.0E+10", "3.0E+10", Ceiling, "-2.3fd4cE+10", true, Greater);
    test("1.0E+10", "3.0E+10", Nearest, "-2.3fd4cE+10", true, Greater);
    test("1.0E+18", "1.0E+18", Floor, "-1.62e44E+18", true, Less);
    test("1.0E+18", "1.0E+18", Ceiling, "-1.62e42E+18", true, Greater);
    test("1.0E+18", "1.0E+18", Nearest, "-1.62e42E+18", true, Greater);
    test("-1.0E-20", "0.8", Floor, "37.73a4", false, Less);
    test("-1.0E-20", "0.8", Ceiling, "37.73a8", false, Greater);
    test("-1.0E-20", "0.8", Nearest, "37.73a8", false, Greater);
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "a6.5af",
        false,
        Less,
    );
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "a6.5b0",
        false,
        Greater,
    );
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "a6.5af",
        false,
        Less,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "22a.848",
        true,
        Less,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "22a.84c",
        true,
        Greater,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "22a.848",
        true,
        Less,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "37.73a4",
        true,
        Less,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "37.73a8",
        true,
        Greater,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "37.73a8",
        true,
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Floor,
        "53.2d78",
        true,
        Less,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Ceiling,
        "53.2d80",
        true,
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Nearest,
        "53.2d78",
        true,
        Less,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Floor,
        "-c23a.2",
        true,
        Less,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Ceiling,
        "-c23a.1",
        true,
        Greater,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Nearest,
        "-c23a.1",
        true,
        Greater,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Floor,
        "19.a57c",
        true,
        Less,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Ceiling,
        "19.a57e",
        true,
        Greater,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Nearest,
        "19.a57e",
        true,
        Greater,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Floor,
        "19.a57c",
        false,
        Less,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Ceiling,
        "19.a57e",
        false,
        Greater,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Nearest,
        "19.a57e",
        false,
        Greater,
    );
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_val_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_val_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_ref_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_round(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_round_ref_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_round_assign(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.ln_abs_beta_round_assign_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_val_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_ref_val_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_ref_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_assign_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_round_assign_ref_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_prec_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_round(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_round_ref_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_round_assign(y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_float_rational_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_float_rational_round_assign_ref(&y, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::ln_abs_beta_rational_prec_ref_ref(&x, &y, 0);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_ln_abs_beta() {
    fn test<T: PrimitiveFloat>(x: T, y: T, out: T, sign_out: bool)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let (z, sign) = primitive_float_ln_abs_beta(x, y);
        assert_eq!(NiceFloat(z), NiceFloat(out));
        assert_eq!(sign, sign_out);
    }
    test::<f32>(0.5, 0.5, 1.1447299, true);
    test::<f32>(0.1, 0.2, 2.6809785, true);
    test::<f32>(-0.3, 5.5, 1.9390138, false);
    test::<f32>(100.0, 100.0, -139.66525, true);
    test::<f32>(1.0e-40, 2.0, 92.10341, true);
    test::<f32>(30.0, 35.5, -45.641502, true);
    test::<f64>(0.5, 0.5, 1.1447298858494002, true);
    test::<f64>(0.1, 0.2, 2.6809784793469147, true);
    test::<f64>(-0.3, 5.5, 1.9390138562264063, false);
    test::<f64>(100.0, 100.0, -139.66525908670664, true);
    test::<f64>(1.0e-310, 2.0, 713.8013788281542, true);
    test::<f64>(500.0, 600.0, -759.7952301405988, true);
    test::<f64>(-0.5, -0.5, f64::NEG_INFINITY, true);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_ln_abs_beta_rational() {
    fn test<T: PrimitiveFloat>(s: &str, t: &str, out: T, sign_out: bool)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let x = Rational::from_str(s).unwrap();
        let y = Rational::from_str(t).unwrap();
        let (z, sign) = primitive_float_ln_abs_beta_rational::<T>(&x, &y);
        assert_eq!(NiceFloat(z), NiceFloat(out));
        assert_eq!(sign, sign_out);
    }
    test::<f32>("1/3", "2/7", 1.763005, true);
    test::<f64>("1/3", "2/7", 1.763005006594138, true);
    test::<f64>("-10/3", "-2/7", 1.96375953017571, false);
    test::<f64>("1000/3", "1000/3", -463.73680474510985, true);
    test::<f64>("2000", "2000/3", -1501.748615749505, true);
    test::<f64>("1/3", "2", 0.8109302162163288, true);
    test::<f64>("1/3", "-1/3", f64::NEG_INFINITY, true);
}

// ln|B(x, y)| and the sign of B(x, y), from the logarithms of the gamma functions, computed by
// MPFR, or `None` if the precision is not sufficient. x, y, and x + y are not nonpositive integers.
fn ln_abs_beta_mpfr(
    x: &rug::Rational,
    y: &rug::Rational,
    prec: u64,
    rm: RoundingMode,
) -> Option<(Float, bool, Ordering)> {
    const PREC: u32 = 1000;
    let ln_abs_gamma = |x: &rug::Rational| {
        let (z, sign) = rug::Float::with_val(PREC, x).ln_abs_gamma();
        (z, sign == Greater)
    };
    let ((a, a_sign), (b, b_sign), (c, c_sign)) = (
        ln_abs_gamma(x),
        ln_abs_gamma(y),
        ln_abs_gamma(&rug::Rational::from(x + y)),
    );
    let exponent = [&a, &b, &c].iter().filter_map(|x| x.get_exp()).max()?;
    let z = Float::exact_from(&(a + b - c));
    let error = Float::power_of_2(i64::from(exponent) - i64::from(PREC) + 500);
    let rounded = |z: Float| Float::from_float_prec_round(z, prec, rm);
    let (lo, hi) = (rounded(&z - &error), rounded(&z + &error));
    (lo == hi).then_some((lo.0, a_sign == (b_sign == c_sign), lo.1))
}

fn is_moderate(x: &Float) -> bool {
    x.get_exponent().is_some_and(|e| (-200..=100).contains(&e)) && !(*x < 0u32 && x.is_integer())
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_prec_round_helper(x: Float, y: Float, prec: u64, rm: RoundingMode) {
    let (z, sign, o) = ln_abs_beta_prec_round_all(x.clone(), y.clone(), prec, rm);
    if z.is_normal() {
        assert_eq!(z.get_prec(), Some(prec));
    }

    // - the function is symmetric
    let (z_alt, sign_alt, o_alt) = y.ln_abs_beta_prec_round_ref_ref(&x, prec, rm);
    assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
    assert_eq!(sign_alt, sign);
    assert_eq!(o_alt, o);

    // - the result agrees with that of MPFR
    if is_moderate(&x) && is_moderate(&y) && rm != Exact {
        let s = Rational::exact_from(&x) + Rational::exact_from(&y);
        if !(s <= 0u32 && s.is_integer())
            && let Some((z_alt, sign_alt, o_alt)) = ln_abs_beta_mpfr(
                &rug::Rational::exact_from(&Rational::exact_from(&x)),
                &rug::Rational::exact_from(&Rational::exact_from(&y)),
                prec,
                rm,
            )
        {
            assert_eq!(z_alt, z);
            assert_eq!(sign_alt, sign);
            assert_eq!(o_alt, o);
        }
    }

    // - the result agrees with that of `BigExponentFloat`
    if z.is_normal() && z.get_exponent().unwrap().unsigned_abs() < 1000000000 {
        let (z_alt, sign_alt, o_alt) =
            BigExponentFloat::from(&x).ln_abs_beta_prec_round(BigExponentFloat::from(&y), prec, rm);
        assert_eq!(z_alt, BigExponentFloat::from(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
}

#[test]
fn ln_abs_beta_prec_round_properties() {
    float_float_ln_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| ln_abs_beta_prec_round_helper(x, y, prec, rm));
    float_float_ln_beta_prec_and_rm_gen_var_1()
        .test_properties(|(x, y, prec, rm)| ln_abs_beta_prec_round_helper(x, y, prec, rm));
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_float_rational_prec_round_helper(
    x: Float,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) {
    let (z, sign, o) = ln_abs_beta_float_rational_prec_round_all(x.clone(), y.clone(), prec, rm);
    if z.is_normal() {
        assert_eq!(z.get_prec(), Some(prec));
    }

    // - the result agrees with that of MPFR
    if is_moderate(&x) && !(y <= 0u32 && y.is_integer()) && rm != Exact {
        let s = Rational::exact_from(&x) + &y;
        if !(s <= 0u32 && s.is_integer())
            && let Some((z_alt, sign_alt, o_alt)) = ln_abs_beta_mpfr(
                &rug::Rational::exact_from(&Rational::exact_from(&x)),
                &rug::Rational::exact_from(&y),
                prec,
                rm,
            )
        {
            assert_eq!(z_alt, z);
            assert_eq!(sign_alt, sign);
            assert_eq!(o_alt, o);
        }
    }
}

#[test]
fn ln_abs_beta_float_rational_prec_round_properties() {
    float_rational_ln_beta_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        ln_abs_beta_float_rational_prec_round_helper(x, y, prec, rm);
    });
    float_rational_ln_beta_prec_and_rm_gen_var_1().test_properties(|(x, y, prec, rm)| {
        ln_abs_beta_float_rational_prec_round_helper(x, y, prec, rm);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_rational_prec_round_helper(x: Rational, y: Rational, prec: u64, rm: RoundingMode) {
    let (z, sign, o) = ln_abs_beta_rational_prec_round_all(x.clone(), y.clone(), prec, rm);
    if z.is_normal() {
        assert_eq!(z.get_prec(), Some(prec));
    }

    // - the function is symmetric
    let (z_alt, sign_alt, o_alt) = Float::ln_abs_beta_rational_prec_round_ref_ref(&y, &x, prec, rm);
    assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
    assert_eq!(sign_alt, sign);
    assert_eq!(o_alt, o);

    // - the result agrees with that of MPFR
    if !(x <= 0u32 && x.is_integer()) && !(y <= 0u32 && y.is_integer()) && rm != Exact {
        let s = &x + &y;
        if !(s <= 0u32 && s.is_integer())
            && let Some((z_alt, sign_alt, o_alt)) = ln_abs_beta_mpfr(
                &rug::Rational::exact_from(&x),
                &rug::Rational::exact_from(&y),
                prec,
                rm,
            )
        {
            assert_eq!(z_alt, z);
            assert_eq!(sign_alt, sign);
            assert_eq!(o_alt, o);
        }
    }
}

#[test]
fn ln_abs_beta_rational_prec_round_properties() {
    rational_rational_ln_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| ln_abs_beta_rational_prec_round_helper(x, y, prec, rm));
}

#[test]
fn ln_abs_beta_prec_properties() {
    float_float_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, sign, o) = ln_abs_beta_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, sign_alt, o_alt) = x.ln_abs_beta_prec_round(y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_abs_beta_float_rational_prec_properties() {
    float_rational_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, sign, o) = ln_abs_beta_float_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, sign_alt, o_alt) = x.ln_abs_beta_float_rational_prec_round(y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_abs_beta_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, sign, o) = ln_abs_beta_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, sign_alt, o_alt) = Float::ln_abs_beta_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_abs_beta_round_properties() {
    for g in [float_float_ln_beta_rm_gen(), float_float_ln_beta_rm_gen_var_1()] {
        g.test_properties(|(x, y, rm)| {
            let (z, sign, o) = ln_abs_beta_round_all(x.clone(), y.clone(), rm);
            let prec = max(x.significant_bits(), y.significant_bits());
            let (z_alt, sign_alt, o_alt) = x.ln_abs_beta_prec_round(y, prec, rm);
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(sign_alt, sign);
            assert_eq!(o_alt, o);
        });
    }
}

#[test]
fn ln_abs_beta_float_rational_round_properties() {
    float_rational_ln_beta_rm_gen().test_properties(|(x, y, rm)| {
        let (z, sign, o) = ln_abs_beta_float_rational_round_all(x.clone(), y.clone(), rm);
        let prec = x.significant_bits();
        let (z_alt, sign_alt, o_alt) = x.ln_abs_beta_float_rational_prec_round(y, prec, rm);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_abs_beta_properties() {
    float_pair_gen().test_properties(|(x, y)| {
        let (z, sign) = ln_abs_beta_all(x.clone(), y.clone());
        let (z_alt, sign_alt, _) = x.ln_abs_beta_round(y, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
    });
}

#[test]
fn ln_abs_beta_float_rational_properties() {
    float_rational_pair_gen().test_properties(|(x, y)| {
        let (z, sign) = ln_abs_beta_float_rational_all(x.clone(), y.clone());
        let (z_alt, sign_alt, _) = x.ln_abs_beta_float_rational_round(y, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(sign_alt, sign);
    });
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_ln_abs_beta_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_pair_gen::<T>().test_properties(|(x, y)| {
        let (z, sign) = primitive_float_ln_abs_beta(x, y);
        let (z_alt, sign_alt) = primitive_float_ln_abs_beta(y, x);
        assert_eq!(NiceFloat(z_alt), NiceFloat(z));
        assert_eq!(sign_alt, sign);
        if z.is_normal() {
            let z_alt = Float::from(x)
                .ln_abs_beta_prec(Float::from(y), T::MANTISSA_WIDTH + 1)
                .0;
            assert_eq!(NiceFloat(T::exact_from(&z_alt)), NiceFloat(z));
        }
    });
    rational_pair_gen().test_properties(|(x, y)| {
        let z = primitive_float_ln_abs_beta_rational::<T>(&x, &y).0;
        if z.is_normal() {
            let z_alt = Float::ln_abs_beta_rational_prec(x, y, T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&z_alt)), NiceFloat(z));
        }
    });
}

#[test]
fn primitive_float_ln_abs_beta_properties() {
    primitive_float_ln_abs_beta_properties_helper::<f32>();
    primitive_float_ln_abs_beta_properties_helper::<f64>();
}

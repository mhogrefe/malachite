// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use gmp_mpfr_sys::mpfr;
use malachite_base::num::arithmetic::traits::Sign;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{
    ExactFrom, FromStringBase, IsInteger, RoundingFrom, ToStringBase,
};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{Beta, BetaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::primitive_float_pair_gen;
use malachite_float::float::gamma::beta::{primitive_float_beta, primitive_float_beta_rational};
use malachite_float::test_util::common::rug_round_try_from_rounding_mode;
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
fn beta_prec_round_all(x: Float, y: Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    let (z, o) = x.beta_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone().beta_prec_round(y.clone(), prec, rm),
        x.clone().beta_prec_round_val_ref(&y, prec, rm),
        x.beta_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_prec_all(x: Float, y: Float, prec: u64) -> (Float, Ordering) {
    let (z, o) = x.beta_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone().beta_prec(y.clone(), prec),
        x.clone().beta_prec_val_ref(&y, prec),
        x.beta_prec_ref_val(y.clone(), prec),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_round_all(x: Float, y: Float, rm: RoundingMode) -> (Float, Ordering) {
    let (z, o) = x.beta_round_ref_ref(&y, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_round_assign(y.clone(), rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_round_assign_ref(&y, rm);
    for (z_alt, o_alt) in [
        x.clone().beta_round(y.clone(), rm),
        x.clone().beta_round_val_ref(&y, rm),
        x.beta_round_ref_val(y.clone(), rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_all(x: Float, y: Float) -> Float {
    let z = (&x).beta(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.beta_assign(y.clone());
    let mut z_2 = x.clone();
    z_2.beta_assign(&y);
    for z_alt in [x.clone().beta(y.clone()), x.clone().beta(&y), (&x).beta(y.clone()), z_1, z_2] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
    }
    z
}

#[test]
fn test_beta_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_prec_round_all(
            Float::from_str(s).unwrap(),
            Float::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, Floor, "2.0#1", Less);
    test("0.5", "0.5", 1, Ceiling, "4.0#1", Greater);
    test("0.5", "0.5", 1, Down, "2.0#1", Less);
    test("0.5", "0.5", 1, Up, "4.0#1", Greater);
    test("0.5", "0.5", 1, Nearest, "4.0#1", Greater);
    test("0.5", "0.5", 10, Floor, "3.1406#10", Less);
    test("0.5", "0.5", 10, Ceiling, "3.1445#10", Greater);
    test("0.5", "0.5", 10, Down, "3.1406#10", Less);
    test("0.5", "0.5", 10, Up, "3.1445#10", Greater);
    test("0.5", "0.5", 10, Nearest, "3.1406#10", Less);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "3.1415926535897932384626433832825#100",
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Down,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Up,
        "3.1415926535897932384626433832825#100",
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Nearest,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test("1.0", "3.0", 1, Floor, "0.25#1", Less);
    test("1.0", "3.0", 1, Ceiling, "0.50#1", Greater);
    test("1.0", "3.0", 1, Down, "0.25#1", Less);
    test("1.0", "3.0", 1, Up, "0.50#1", Greater);
    test("1.0", "3.0", 1, Nearest, "0.25#1", Less);
    test("1.0", "3.0", 10, Floor, "0.33301#10", Less);
    test("1.0", "3.0", 10, Ceiling, "0.33350#10", Greater);
    test("1.0", "3.0", 10, Down, "0.33301#10", Less);
    test("1.0", "3.0", 10, Up, "0.33350#10", Greater);
    test("1.0", "3.0", 10, Nearest, "0.33350#10", Greater);
    test(
        "1.0",
        "3.0",
        100,
        Floor,
        "0.33333333333333333333333333333307#100",
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Ceiling,
        "0.33333333333333333333333333333346#100",
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Down,
        "0.33333333333333333333333333333307#100",
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Up,
        "0.33333333333333333333333333333346#100",
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Nearest,
        "0.33333333333333333333333333333346#100",
        Greater,
    );
    test("-0.5", "2.0", 1, Floor, "-4.0#1", Equal);
    test("-0.5", "2.0", 1, Ceiling, "-4.0#1", Equal);
    test("-0.5", "2.0", 1, Down, "-4.0#1", Equal);
    test("-0.5", "2.0", 1, Up, "-4.0#1", Equal);
    test("-0.5", "2.0", 1, Nearest, "-4.0#1", Equal);
    test("-0.5", "2.0", 10, Floor, "-4.0000#10", Equal);
    test("-0.5", "2.0", 10, Ceiling, "-4.0000#10", Equal);
    test("-0.5", "2.0", 10, Down, "-4.0000#10", Equal);
    test("-0.5", "2.0", 10, Up, "-4.0000#10", Equal);
    test("-0.5", "2.0", 10, Nearest, "-4.0000#10", Equal);
    test(
        "-0.5",
        "2.0",
        100,
        Floor,
        "-4.0000000000000000000000000000000#100",
        Equal,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Ceiling,
        "-4.0000000000000000000000000000000#100",
        Equal,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Down,
        "-4.0000000000000000000000000000000#100",
        Equal,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Up,
        "-4.0000000000000000000000000000000#100",
        Equal,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Nearest,
        "-4.0000000000000000000000000000000#100",
        Equal,
    );
    test("2.0", "3.0", 1, Floor, "0.062#1", Less);
    test("2.0", "3.0", 1, Ceiling, "0.12#1", Greater);
    test("2.0", "3.0", 1, Down, "0.062#1", Less);
    test("2.0", "3.0", 1, Up, "0.12#1", Greater);
    test("2.0", "3.0", 1, Nearest, "0.062#1", Less);
    test("2.0", "3.0", 10, Floor, "0.083252#10", Less);
    test("2.0", "3.0", 10, Ceiling, "0.083374#10", Greater);
    test("2.0", "3.0", 10, Down, "0.083252#10", Less);
    test("2.0", "3.0", 10, Up, "0.083374#10", Greater);
    test("2.0", "3.0", 10, Nearest, "0.083374#10", Greater);
    test(
        "2.0",
        "3.0",
        100,
        Floor,
        "0.083333333333333333333333333333268#100",
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Ceiling,
        "0.083333333333333333333333333333366#100",
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Down,
        "0.083333333333333333333333333333268#100",
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Up,
        "0.083333333333333333333333333333366#100",
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Nearest,
        "0.083333333333333333333333333333366#100",
        Greater,
    );
    test("10.0", "0.25", 1, Floor, "2.0#1", Less);
    test("10.0", "0.25", 1, Ceiling, "4.0#1", Greater);
    test("10.0", "0.25", 1, Down, "2.0#1", Less);
    test("10.0", "0.25", 1, Up, "4.0#1", Greater);
    test("10.0", "0.25", 1, Nearest, "2.0#1", Less);
    test("10.0", "0.25", 10, Floor, "2.0547#10", Less);
    test("10.0", "0.25", 10, Ceiling, "2.0586#10", Greater);
    test("10.0", "0.25", 10, Down, "2.0547#10", Less);
    test("10.0", "0.25", 10, Up, "2.0586#10", Greater);
    test("10.0", "0.25", 10, Nearest, "2.0586#10", Greater);
    test(
        "10.0",
        "0.25",
        100,
        Floor,
        "2.0581887187972380670149432826896#100",
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Ceiling,
        "2.0581887187972380670149432826928#100",
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Down,
        "2.0581887187972380670149432826896#100",
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Up,
        "2.0581887187972380670149432826928#100",
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Nearest,
        "2.0581887187972380670149432826928#100",
        Greater,
    );
    test("0.75", "-2.25", 1, Floor, "-1.0#1", Less);
    test("0.75", "-2.25", 1, Ceiling, "-0.50#1", Greater);
    test("0.75", "-2.25", 1, Down, "-0.50#1", Greater);
    test("0.75", "-2.25", 1, Up, "-1.0#1", Less);
    test("0.75", "-2.25", 1, Nearest, "-1.0#1", Less);
    test("0.75", "-2.25", 10, Floor, "-0.90430#10", Less);
    test("0.75", "-2.25", 10, Ceiling, "-0.90332#10", Greater);
    test("0.75", "-2.25", 10, Down, "-0.90332#10", Greater);
    test("0.75", "-2.25", 10, Up, "-0.90430#10", Less);
    test("0.75", "-2.25", 10, Nearest, "-0.90332#10", Greater);
    test(
        "0.75",
        "-2.25",
        100,
        Floor,
        "-0.90369395711357769238026573171492#100",
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Ceiling,
        "-0.90369395711357769238026573171413#100",
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Down,
        "-0.90369395711357769238026573171413#100",
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Up,
        "-0.90369395711357769238026573171492#100",
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Nearest,
        "-0.90369395711357769238026573171413#100",
        Greater,
    );
    test("-0.75", "-2.5", 1, Floor, "8.0#1", Less);
    test("-0.75", "-2.5", 1, Ceiling, "16.0#1", Greater);
    test("-0.75", "-2.5", 1, Down, "8.0#1", Less);
    test("-0.75", "-2.5", 1, Up, "16.0#1", Greater);
    test("-0.75", "-2.5", 1, Nearest, "8.0#1", Less);
    test("-0.75", "-2.5", 10, Floor, "8.5156#10", Less);
    test("-0.75", "-2.5", 10, Ceiling, "8.5312#10", Greater);
    test("-0.75", "-2.5", 10, Down, "8.5156#10", Less);
    test("-0.75", "-2.5", 10, Up, "8.5312#10", Greater);
    test("-0.75", "-2.5", 10, Nearest, "8.5156#10", Less);
    test(
        "-0.75",
        "-2.5",
        100,
        Floor,
        "8.5216870514493893840107286671433#100",
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Ceiling,
        "8.5216870514493893840107286671559#100",
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Down,
        "8.5216870514493893840107286671433#100",
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Up,
        "8.5216870514493893840107286671559#100",
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Nearest,
        "8.5216870514493893840107286671433#100",
        Less,
    );
    test("-1.5", "0.5", 1, Floor, "0.0", Equal);
    test("-1.5", "0.5", 1, Ceiling, "0.0", Equal);
    test("-1.5", "0.5", 1, Down, "0.0", Equal);
    test("-1.5", "0.5", 1, Up, "0.0", Equal);
    test("-1.5", "0.5", 1, Nearest, "0.0", Equal);
    test("-1.5", "0.5", 10, Floor, "0.0", Equal);
    test("-1.5", "0.5", 10, Ceiling, "0.0", Equal);
    test("-1.5", "0.5", 10, Down, "0.0", Equal);
    test("-1.5", "0.5", 10, Up, "0.0", Equal);
    test("-1.5", "0.5", 10, Nearest, "0.0", Equal);
    test("-1.5", "0.5", 100, Floor, "0.0", Equal);
    test("-1.5", "0.5", 100, Ceiling, "0.0", Equal);
    test("-1.5", "0.5", 100, Down, "0.0", Equal);
    test("-1.5", "0.5", 100, Up, "0.0", Equal);
    test("-1.5", "0.5", 100, Nearest, "0.0", Equal);
    test("100.0", "200.0", 1, Floor, "2.1e-84#1", Less);
    test("100.0", "200.0", 1, Ceiling, "4.1e-84#1", Greater);
    test("100.0", "200.0", 1, Down, "2.1e-84#1", Less);
    test("100.0", "200.0", 1, Up, "4.1e-84#1", Greater);
    test("100.0", "200.0", 1, Nearest, "4.1e-84#1", Greater);
    test("100.0", "200.0", 10, Floor, "3.6033e-84#10", Less);
    test("100.0", "200.0", 10, Ceiling, "3.6073e-84#10", Greater);
    test("100.0", "200.0", 10, Down, "3.6033e-84#10", Less);
    test("100.0", "200.0", 10, Up, "3.6073e-84#10", Greater);
    test("100.0", "200.0", 10, Nearest, "3.6073e-84#10", Greater);
    test(
        "100.0",
        "200.0",
        100,
        Floor,
        "3.6072854497946660515160454411647e-84#100",
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Ceiling,
        "3.6072854497946660515160454411680e-84#100",
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Down,
        "3.6072854497946660515160454411647e-84#100",
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Up,
        "3.6072854497946660515160454411680e-84#100",
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Nearest,
        "3.6072854497946660515160454411647e-84#100",
        Less,
    );
    test("0.125", "65.0", 1, Floor, "4.0#1", Less);
    test("0.125", "65.0", 1, Ceiling, "8.0#1", Greater);
    test("0.125", "65.0", 1, Down, "4.0#1", Less);
    test("0.125", "65.0", 1, Up, "8.0#1", Greater);
    test("0.125", "65.0", 1, Nearest, "4.0#1", Less);
    test("0.125", "65.0", 10, Floor, "4.4688#10", Less);
    test("0.125", "65.0", 10, Ceiling, "4.4766#10", Greater);
    test("0.125", "65.0", 10, Down, "4.4688#10", Less);
    test("0.125", "65.0", 10, Up, "4.4766#10", Greater);
    test("0.125", "65.0", 10, Nearest, "4.4766#10", Greater);
    test(
        "0.125",
        "65.0",
        100,
        Floor,
        "4.4748055991986178321772657293057#100",
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Ceiling,
        "4.4748055991986178321772657293120#100",
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Down,
        "4.4748055991986178321772657293057#100",
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Up,
        "4.4748055991986178321772657293120#100",
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Nearest,
        "4.4748055991986178321772657293120#100",
        Greater,
    );
    test("1.0e-30", "0.5", 1, Floor, "6.3e29#1", Less);
    test("1.0e-30", "0.5", 1, Ceiling, "1.3e30#1", Greater);
    test("1.0e-30", "0.5", 1, Down, "6.3e29#1", Less);
    test("1.0e-30", "0.5", 1, Up, "1.3e30#1", Greater);
    test("1.0e-30", "0.5", 1, Nearest, "1.3e30#1", Greater);
    test("1.0e-30", "0.5", 10, Floor, "1.0015e30#10", Less);
    test("1.0e-30", "0.5", 10, Ceiling, "1.0027e30#10", Greater);
    test("1.0e-30", "0.5", 10, Down, "1.0015e30#10", Less);
    test("1.0e-30", "0.5", 10, Up, "1.0027e30#10", Greater);
    test("1.0e-30", "0.5", 10, Nearest, "1.0015e30#10", Less);
    test(
        "1.0e-30",
        "0.5",
        100,
        Floor,
        "1001600474254403477725790186965.0#100",
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Ceiling,
        "1001600474254403477725790186966.0#100",
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Down,
        "1001600474254403477725790186965.0#100",
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Up,
        "1001600474254403477725790186966.0#100",
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Nearest,
        "1001600474254403477725790186965.0#100",
        Less,
    );
    test("1.0e30", "2.5", 1, Floor, "1.1e-75#1", Less);
    test("1.0e30", "2.5", 1, Ceiling, "2.2e-75#1", Greater);
    test("1.0e30", "2.5", 1, Down, "1.1e-75#1", Less);
    test("1.0e30", "2.5", 1, Up, "2.2e-75#1", Greater);
    test("1.0e30", "2.5", 1, Nearest, "1.1e-75#1", Less);
    test("1.0e30", "2.5", 10, Floor, "1.3278e-75#10", Less);
    test("1.0e30", "2.5", 10, Ceiling, "1.3300e-75#10", Greater);
    test("1.0e30", "2.5", 10, Down, "1.3278e-75#10", Less);
    test("1.0e30", "2.5", 10, Up, "1.3300e-75#10", Greater);
    test("1.0e30", "2.5", 10, Nearest, "1.3278e-75#10", Less);
    test(
        "1.0e30",
        "2.5",
        100,
        Floor,
        "1.3284914797167261620689437109468e-75#100",
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Ceiling,
        "1.3284914797167261620689437109485e-75#100",
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Down,
        "1.3284914797167261620689437109468e-75#100",
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Up,
        "1.3284914797167261620689437109485e-75#100",
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Nearest,
        "1.3284914797167261620689437109485e-75#100",
        Greater,
    );
    test("-1000.5", "3.25", 1, Floor, "-4.7e-10#1", Less);
    test("-1000.5", "3.25", 1, Ceiling, "-2.3e-10#1", Greater);
    test("-1000.5", "3.25", 1, Down, "-2.3e-10#1", Greater);
    test("-1000.5", "3.25", 1, Up, "-4.7e-10#1", Less);
    test("-1000.5", "3.25", 1, Nearest, "-2.3e-10#1", Greater);
    test("-1000.5", "3.25", 10, Floor, "-3.2151e-10#10", Less);
    test("-1000.5", "3.25", 10, Ceiling, "-3.2105e-10#10", Greater);
    test("-1000.5", "3.25", 10, Down, "-3.2105e-10#10", Greater);
    test("-1000.5", "3.25", 10, Up, "-3.2151e-10#10", Less);
    test("-1000.5", "3.25", 10, Nearest, "-3.2105e-10#10", Greater);
    test(
        "-1000.5",
        "3.25",
        100,
        Floor,
        "-3.2120449669202068241296329691798e-10#100",
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Ceiling,
        "-3.2120449669202068241296329691761e-10#100",
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Down,
        "-3.2120449669202068241296329691761e-10#100",
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Up,
        "-3.2120449669202068241296329691798e-10#100",
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Nearest,
        "-3.2120449669202068241296329691798e-10#100",
        Less,
    );
    test("-0.5", "100.0", 1, Floor, "-64.0#1", Less);
    test("-0.5", "100.0", 1, Ceiling, "-32.0#1", Greater);
    test("-0.5", "100.0", 1, Down, "-32.0#1", Greater);
    test("-0.5", "100.0", 1, Up, "-64.0#1", Less);
    test("-0.5", "100.0", 1, Nearest, "-32.0#1", Greater);
    test("-0.5", "100.0", 10, Floor, "-35.375#10", Less);
    test("-0.5", "100.0", 10, Ceiling, "-35.312#10", Greater);
    test("-0.5", "100.0", 10, Down, "-35.312#10", Greater);
    test("-0.5", "100.0", 10, Up, "-35.375#10", Less);
    test("-0.5", "100.0", 10, Nearest, "-35.312#10", Greater);
    test(
        "-0.5",
        "100.0",
        100,
        Floor,
        "-35.315948806233095764437743637879#100",
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Ceiling,
        "-35.315948806233095764437743637829#100",
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Down,
        "-35.315948806233095764437743637829#100",
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Up,
        "-35.315948806233095764437743637879#100",
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Nearest,
        "-35.315948806233095764437743637829#100",
        Greater,
    );
    test("-13.625", "2.4375", 1, Floor, "0.00098#1", Less);
    test("-13.625", "2.4375", 1, Ceiling, "0.0020#1", Greater);
    test("-13.625", "2.4375", 1, Down, "0.00098#1", Less);
    test("-13.625", "2.4375", 1, Up, "0.0020#1", Greater);
    test("-13.625", "2.4375", 1, Nearest, "0.0020#1", Greater);
    test("-13.625", "2.4375", 10, Floor, "0.0015049#10", Less);
    test("-13.625", "2.4375", 10, Ceiling, "0.0015068#10", Greater);
    test("-13.625", "2.4375", 10, Down, "0.0015049#10", Less);
    test("-13.625", "2.4375", 10, Up, "0.0015068#10", Greater);
    test("-13.625", "2.4375", 10, Nearest, "0.0015068#10", Greater);
    test(
        "-13.625",
        "2.4375",
        100,
        Floor,
        "0.0015060152338240490176778791638100#100",
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Ceiling,
        "0.0015060152338240490176778791638116#100",
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Down,
        "0.0015060152338240490176778791638100#100",
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Up,
        "0.0015060152338240490176778791638116#100",
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Nearest,
        "0.0015060152338240490176778791638116#100",
        Greater,
    );
    test("-13.625", "-2.5625", 1, Floor, "5.1e2#1", Less);
    test("-13.625", "-2.5625", 1, Ceiling, "1.0e3#1", Greater);
    test("-13.625", "-2.5625", 1, Down, "5.1e2#1", Less);
    test("-13.625", "-2.5625", 1, Up, "1.0e3#1", Greater);
    test("-13.625", "-2.5625", 1, Nearest, "5.1e2#1", Less);
    test("-13.625", "-2.5625", 10, Floor, "596.00#10", Less);
    test("-13.625", "-2.5625", 10, Ceiling, "597.00#10", Greater);
    test("-13.625", "-2.5625", 10, Down, "596.00#10", Less);
    test("-13.625", "-2.5625", 10, Up, "597.00#10", Greater);
    test("-13.625", "-2.5625", 10, Nearest, "596.00#10", Less);
    test(
        "-13.625",
        "-2.5625",
        100,
        Floor,
        "596.05464340823419037811002678596#100",
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Ceiling,
        "596.05464340823419037811002678677#100",
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Down,
        "596.05464340823419037811002678596#100",
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Up,
        "596.05464340823419037811002678677#100",
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Nearest,
        "596.05464340823419037811002678677#100",
        Greater,
    );
    test("-0.5", "2.0", 10, Exact, "-4.0000#10", Equal);
    test("-1.5", "0.5", 10, Exact, "0.0", Equal);
}

#[test]
fn test_beta_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = beta_prec_all(
            Float::from_str(s).unwrap(),
            Float::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "4.0#1", Greater);
    test("0.5", "0.5", 20, "3.1415939#20", Greater);
    test("0.5", "0.5", 53, "3.1415926535897931#53", Less);
    test(
        "0.5",
        "0.5",
        200,
        "3.1415926535897932384626433832795028841971693993751058209749445#200",
        Less,
    );
    test("1.0", "3.0", 1, "0.25#1", Less);
    test("1.0", "3.0", 20, "0.33333349#20", Greater);
    test("1.0", "3.0", 53, "0.33333333333333331#53", Less);
    test(
        "1.0",
        "3.0",
        200,
        "0.33333333333333333333333333333333333333333333333333333333333344#200",
        Greater,
    );
    test("-0.5", "2.0", 1, "-4.0#1", Equal);
    test("-0.5", "2.0", 20, "-4.0000000#20", Equal);
    test("-0.5", "2.0", 53, "-4.0000000000000000#53", Equal);
    test(
        "-0.5",
        "2.0",
        200,
        "-4.0000000000000000000000000000000000000000000000000000000000000#200",
        Equal,
    );
    test("2.0", "3.0", 1, "0.062#1", Less);
    test("2.0", "3.0", 20, "0.083333373#20", Greater);
    test("2.0", "3.0", 53, "0.083333333333333329#53", Less);
    test(
        "2.0",
        "3.0",
        200,
        "0.083333333333333333333333333333333333333333333333333333333333359#200",
        Greater,
    );
    test("10.0", "0.25", 1, "2.0#1", Less);
    test("10.0", "0.25", 20, "2.0581894#20", Greater);
    test("10.0", "0.25", 53, "2.0581887187972381#53", Greater);
    test(
        "10.0",
        "0.25",
        200,
        "2.0581887187972380670149432826917613935869513962820250852705205#200",
        Less,
    );
    test("0.75", "-2.25", 1, "-1.0#1", Less);
    test("0.75", "-2.25", 20, "-0.90369415#20", Less);
    test("0.75", "-2.25", 53, "-0.90369395711357769#53", Less);
    test(
        "0.75",
        "-2.25",
        200,
        "-0.90369395711357769238026573171433774558020897101540499739795158#200",
        Less,
    );
    test("-0.75", "-2.5", 1, "8.0#1", Less);
    test("-0.75", "-2.5", 20, "8.5216827#20", Less);
    test("-0.75", "-2.5", 53, "8.5216870514493888#53", Less);
    test(
        "-0.75",
        "-2.5",
        200,
        "8.5216870514493893840107286671461380944689535921527752791546726#200",
        Greater,
    );
    test("-1.5", "0.5", 1, "0.0", Equal);
    test("-1.5", "0.5", 20, "0.0", Equal);
    test("-1.5", "0.5", 53, "0.0", Equal);
    test("-1.5", "0.5", 200, "0.0", Equal);
    test("100.0", "200.0", 1, "4.1e-84#1", Greater);
    test("100.0", "200.0", 20, "3.6072844e-84#20", Less);
    test("100.0", "200.0", 53, "3.6072854497946658e-84#53", Less);
    test(
        "100.0",
        "200.0",
        200,
        "3.6072854497946660515160454411648416777593516429867694156436644e-84#200",
        Greater,
    );
    test("0.125", "65.0", 1, "4.0#1", Less);
    test("0.125", "65.0", 20, "4.4748077#20", Greater);
    test("0.125", "65.0", 53, "4.4748055991986178#53", Less);
    test(
        "0.125",
        "65.0",
        200,
        "4.4748055991986178321772657293104448916328206303452882264110377#200",
        Greater,
    );
    test("1.0e-30", "0.5", 1, "1.3e30#1", Greater);
    test("1.0e-30", "0.5", 20, "1.0015999e30#20", Less);
    test("1.0e-30", "0.5", 53, "1.0016004742544034e30#53", Less);
    test(
        "1.0e-30",
        "0.5",
        200,
        "1001600474254403477725790186965.1393807808729770385875506626684#200",
        Less,
    );
    test("1.0e30", "2.5", 1, "1.1e-75#1", Less);
    test("1.0e30", "2.5", 20, "1.3284919e-75#20", Greater);
    test("1.0e30", "2.5", 53, "1.3284914797167262e-75#53", Greater);
    test(
        "1.0e30",
        "2.5",
        200,
        "1.3284914797167261620689437109482906149537622925276489563992569e-75#200",
        Less,
    );
    test("-1000.5", "3.25", 1, "-2.3e-10#1", Greater);
    test("-1000.5", "3.25", 20, "-3.2120440e-10#20", Greater);
    test("-1000.5", "3.25", 53, "-3.2120449669202069e-10#53", Less);
    test(
        "-1000.5",
        "3.25",
        200,
        "-3.2120449669202068241296329691785359460475845164095320975904503e-10#200",
        Less,
    );
    test("-0.5", "100.0", 1, "-32.0#1", Greater);
    test("-0.5", "100.0", 20, "-35.315979#20", Less);
    test("-0.5", "100.0", 53, "-35.315948806233095#53", Greater);
    test(
        "-0.5",
        "100.0",
        200,
        "-35.315948806233095764437743637831123526074843217219891604815377#200",
        Greater,
    );
    test("-13.625", "2.4375", 1, "0.0020#1", Greater);
    test("-13.625", "2.4375", 20, "0.0015060157#20", Greater);
    test("-13.625", "2.4375", 53, "0.0015060152338240490#53", Less);
    test(
        "-13.625",
        "2.4375",
        200,
        "0.0015060152338240490176778791638111471697110708260824848892702544#200",
        Greater,
    );
    test("-13.625", "-2.5625", 1, "5.1e2#1", Less);
    test("-13.625", "-2.5625", 20, "596.05469#20", Greater);
    test("-13.625", "-2.5625", 53, "596.05464340823414#53", Less);
    test(
        "-13.625",
        "-2.5625",
        200,
        "596.05464340823419037811002678671997569350515794339773754884502#200",
        Greater,
    );
}

#[test]
fn test_beta_round() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_round_all(Float::from_str(s).unwrap(), Float::from_str(t).unwrap(), rm);
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", Floor, "2.0#1", Less);
    test("0.5", "0.5", Ceiling, "4.0#1", Greater);
    test("0.5", "0.5", Down, "2.0#1", Less);
    test("0.5", "0.5", Up, "4.0#1", Greater);
    test("0.5", "0.5", Nearest, "4.0#1", Greater);
    test("1.0", "3.0", Floor, "0.25#2", Less);
    test("1.0", "3.0", Ceiling, "0.38#2", Greater);
    test("1.0", "3.0", Down, "0.25#2", Less);
    test("1.0", "3.0", Up, "0.38#2", Greater);
    test("1.0", "3.0", Nearest, "0.38#2", Greater);
    test("-0.5", "2.0", Floor, "-4.0#1", Equal);
    test("-0.5", "2.0", Ceiling, "-4.0#1", Equal);
    test("-0.5", "2.0", Down, "-4.0#1", Equal);
    test("-0.5", "2.0", Up, "-4.0#1", Equal);
    test("-0.5", "2.0", Nearest, "-4.0#1", Equal);
    test("2.0", "3.0", Floor, "0.062#2", Less);
    test("2.0", "3.0", Ceiling, "0.094#2", Greater);
    test("2.0", "3.0", Down, "0.062#2", Less);
    test("2.0", "3.0", Up, "0.094#2", Greater);
    test("2.0", "3.0", Nearest, "0.094#2", Greater);
    test("10.0", "0.25", Floor, "2.0#3", Less);
    test("10.0", "0.25", Ceiling, "2.5#3", Greater);
    test("10.0", "0.25", Down, "2.0#3", Less);
    test("10.0", "0.25", Up, "2.5#3", Greater);
    test("10.0", "0.25", Nearest, "2.0#3", Less);
    test("0.75", "-2.25", Floor, "-0.938#4", Less);
    test("0.75", "-2.25", Ceiling, "-0.875#4", Greater);
    test("0.75", "-2.25", Down, "-0.875#4", Greater);
    test("0.75", "-2.25", Up, "-0.938#4", Less);
    test("0.75", "-2.25", Nearest, "-0.875#4", Greater);
    test("-0.75", "-2.5", Floor, "8.0#3", Less);
    test("-0.75", "-2.5", Ceiling, "10.0#3", Greater);
    test("-0.75", "-2.5", Down, "8.0#3", Less);
    test("-0.75", "-2.5", Up, "10.0#3", Greater);
    test("-0.75", "-2.5", Nearest, "8.0#3", Less);
    test("-1.5", "0.5", Floor, "0.0", Equal);
    test("-1.5", "0.5", Ceiling, "0.0", Equal);
    test("-1.5", "0.5", Down, "0.0", Equal);
    test("-1.5", "0.5", Up, "0.0", Equal);
    test("-1.5", "0.5", Nearest, "0.0", Equal);
    test("100.0", "200.0", Floor, "3.60e-84#5", Less);
    test("100.0", "200.0", Ceiling, "3.73e-84#5", Greater);
    test("100.0", "200.0", Down, "3.60e-84#5", Less);
    test("100.0", "200.0", Up, "3.73e-84#5", Greater);
    test("100.0", "200.0", Nearest, "3.60e-84#5", Less);
    test("0.125", "65.0", Floor, "4.438#7", Less);
    test("0.125", "65.0", Ceiling, "4.500#7", Greater);
    test("0.125", "65.0", Down, "4.438#7", Less);
    test("0.125", "65.0", Up, "4.500#7", Greater);
    test("0.125", "65.0", Nearest, "4.500#7", Greater);
    test("1.0e-30", "0.5", Floor, "1.000e30#7", Less);
    test("1.0e-30", "0.5", Ceiling, "1.010e30#7", Greater);
    test("1.0e-30", "0.5", Down, "1.000e30#7", Less);
    test("1.0e-30", "0.5", Up, "1.010e30#7", Greater);
    test("1.0e-30", "0.5", Nearest, "1.000e30#7", Less);
    test("1.0e30", "2.5", Floor, "1.313e-75#7", Less);
    test("1.0e30", "2.5", Ceiling, "1.330e-75#7", Greater);
    test("1.0e30", "2.5", Down, "1.313e-75#7", Less);
    test("1.0e30", "2.5", Up, "1.330e-75#7", Greater);
    test("1.0e30", "2.5", Nearest, "1.330e-75#7", Greater);
    test("-1000.5", "3.25", Floor, "-3.2128e-10#11", Less);
    test("-1000.5", "3.25", Ceiling, "-3.2105e-10#11", Greater);
    test("-1000.5", "3.25", Down, "-3.2105e-10#11", Greater);
    test("-1000.5", "3.25", Up, "-3.2128e-10#11", Less);
    test("-1000.5", "3.25", Nearest, "-3.2128e-10#11", Less);
    test("-0.5", "100.0", Floor, "-36.0#5", Less);
    test("-0.5", "100.0", Ceiling, "-34.0#5", Greater);
    test("-0.5", "100.0", Down, "-34.0#5", Greater);
    test("-0.5", "100.0", Up, "-36.0#5", Less);
    test("-0.5", "100.0", Nearest, "-36.0#5", Less);
    test("-13.625", "2.4375", Floor, "0.001495#7", Less);
    test("-13.625", "2.4375", Ceiling, "0.001511#7", Greater);
    test("-13.625", "2.4375", Down, "0.001495#7", Less);
    test("-13.625", "2.4375", Up, "0.001511#7", Greater);
    test("-13.625", "2.4375", Nearest, "0.001511#7", Greater);
    test("-13.625", "-2.5625", Floor, "592.0#7", Less);
    test("-13.625", "-2.5625", Ceiling, "600.0#7", Greater);
    test("-13.625", "-2.5625", Down, "592.0#7", Less);
    test("-13.625", "-2.5625", Up, "600.0#7", Greater);
    test("-13.625", "-2.5625", Nearest, "600.0#7", Greater);
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_float_rational_prec_round_all(
    x: Float,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, o) = x.beta_float_rational_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_float_rational_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_float_rational_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone()
            .beta_float_rational_prec_round(y.clone(), prec, rm),
        x.clone()
            .beta_float_rational_prec_round_val_ref(&y, prec, rm),
        x.beta_float_rational_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_float_rational_prec_all(x: Float, y: Rational, prec: u64) -> (Float, Ordering) {
    let (z, o) = x.beta_float_rational_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_float_rational_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_float_rational_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone().beta_float_rational_prec(y.clone(), prec),
        x.clone().beta_float_rational_prec_val_ref(&y, prec),
        x.beta_float_rational_prec_ref_val(y.clone(), prec),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_float_rational_round_all(x: Float, y: Rational, rm: RoundingMode) -> (Float, Ordering) {
    let (z, o) = x.beta_float_rational_round_ref_ref(&y, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_float_rational_round_assign(y.clone(), rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_float_rational_round_assign_ref(&y, rm);
    for (z_alt, o_alt) in [
        x.clone().beta_float_rational_round(y.clone(), rm),
        x.clone().beta_float_rational_round_val_ref(&y, rm),
        x.beta_float_rational_round_ref_val(y.clone(), rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_float_rational_all(x: Float, y: Rational) -> Float {
    let z = (&x).beta(&y);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.beta_assign(y.clone());
    let mut z_2 = x.clone();
    z_2.beta_assign(&y);
    for z_alt in [x.clone().beta(y.clone()), x.clone().beta(&y), (&x).beta(y.clone()), z_1, z_2] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
    }
    z
}

#[test]
fn test_beta_float_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_float_rational_prec_round_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, Floor, "2.0#1", Less);
    test("0.5", "1/2", 1, Ceiling, "4.0#1", Greater);
    test("0.5", "1/2", 1, Down, "2.0#1", Less);
    test("0.5", "1/2", 1, Up, "4.0#1", Greater);
    test("0.5", "1/2", 1, Nearest, "4.0#1", Greater);
    test("0.5", "1/2", 10, Floor, "3.1406#10", Less);
    test("0.5", "1/2", 10, Ceiling, "3.1445#10", Greater);
    test("0.5", "1/2", 10, Down, "3.1406#10", Less);
    test("0.5", "1/2", 10, Up, "3.1445#10", Greater);
    test("0.5", "1/2", 10, Nearest, "3.1406#10", Less);
    test(
        "0.5",
        "1/2",
        100,
        Floor,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Ceiling,
        "3.1415926535897932384626433832825#100",
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Down,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Up,
        "3.1415926535897932384626433832825#100",
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Nearest,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test("0.75", "1/3", 1, Floor, "2.0#1", Less);
    test("0.75", "1/3", 1, Ceiling, "4.0#1", Greater);
    test("0.75", "1/3", 1, Down, "2.0#1", Less);
    test("0.75", "1/3", 1, Up, "4.0#1", Greater);
    test("0.75", "1/3", 1, Nearest, "4.0#1", Greater);
    test("0.75", "1/3", 10, Floor, "3.4219#10", Less);
    test("0.75", "1/3", 10, Ceiling, "3.4258#10", Greater);
    test("0.75", "1/3", 10, Down, "3.4219#10", Less);
    test("0.75", "1/3", 10, Up, "3.4258#10", Greater);
    test("0.75", "1/3", 10, Nearest, "3.4258#10", Greater);
    test(
        "0.75",
        "1/3",
        100,
        Floor,
        "3.4257174936235637608777335403226#100",
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Ceiling,
        "3.4257174936235637608777335403258#100",
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Down,
        "3.4257174936235637608777335403226#100",
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Up,
        "3.4257174936235637608777335403258#100",
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Nearest,
        "3.4257174936235637608777335403226#100",
        Less,
    );
    test("-2.5", "1/3", 1, Floor, "0.50#1", Less);
    test("-2.5", "1/3", 1, Ceiling, "1.0#1", Greater);
    test("-2.5", "1/3", 1, Down, "0.50#1", Less);
    test("-2.5", "1/3", 1, Up, "1.0#1", Greater);
    test("-2.5", "1/3", 1, Nearest, "1.0#1", Greater);
    test("-2.5", "1/3", 10, Floor, "0.94434#10", Less);
    test("-2.5", "1/3", 10, Ceiling, "0.94531#10", Greater);
    test("-2.5", "1/3", 10, Down, "0.94434#10", Less);
    test("-2.5", "1/3", 10, Up, "0.94531#10", Greater);
    test("-2.5", "1/3", 10, Nearest, "0.94531#10", Greater);
    test(
        "-2.5",
        "1/3",
        100,
        Floor,
        "0.94517460433049139086612397180423#100",
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Ceiling,
        "0.94517460433049139086612397180502#100",
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Down,
        "0.94517460433049139086612397180423#100",
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Up,
        "0.94517460433049139086612397180502#100",
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Nearest,
        "0.94517460433049139086612397180423#100",
        Less,
    );
    test("-2.5", "-1/3", 1, Floor, "-4.0#1", Less);
    test("-2.5", "-1/3", 1, Ceiling, "-2.0#1", Greater);
    test("-2.5", "-1/3", 1, Down, "-2.0#1", Greater);
    test("-2.5", "-1/3", 1, Up, "-4.0#1", Less);
    test("-2.5", "-1/3", 1, Nearest, "-2.0#1", Greater);
    test("-2.5", "-1/3", 10, Floor, "-2.9883#10", Less);
    test("-2.5", "-1/3", 10, Ceiling, "-2.9844#10", Greater);
    test("-2.5", "-1/3", 10, Down, "-2.9844#10", Greater);
    test("-2.5", "-1/3", 10, Up, "-2.9883#10", Less);
    test("-2.5", "-1/3", 10, Nearest, "-2.9883#10", Less);
    test(
        "-2.5",
        "-1/3",
        100,
        Floor,
        "-2.9863548615800668520759710475282#100",
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Ceiling,
        "-2.9863548615800668520759710475250#100",
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Down,
        "-2.9863548615800668520759710475250#100",
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Up,
        "-2.9863548615800668520759710475282#100",
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Nearest,
        "-2.9863548615800668520759710475282#100",
        Less,
    );
    test("1.0e-30", "1/3", 1, Floor, "6.3e29#1", Less);
    test("1.0e-30", "1/3", 1, Ceiling, "1.3e30#1", Greater);
    test("1.0e-30", "1/3", 1, Down, "6.3e29#1", Less);
    test("1.0e-30", "1/3", 1, Up, "1.3e30#1", Greater);
    test("1.0e-30", "1/3", 1, Nearest, "1.3e30#1", Greater);
    test("1.0e-30", "1/3", 10, Floor, "1.0015e30#10", Less);
    test("1.0e-30", "1/3", 10, Ceiling, "1.0027e30#10", Greater);
    test("1.0e-30", "1/3", 10, Down, "1.0015e30#10", Less);
    test("1.0e-30", "1/3", 10, Up, "1.0027e30#10", Greater);
    test("1.0e-30", "1/3", 10, Nearest, "1.0015e30#10", Less);
    test(
        "1.0e-30",
        "1/3",
        100,
        Floor,
        "1001600474254403477725790186966.0#100",
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Ceiling,
        "1001600474254403477725790186967.0#100",
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Down,
        "1001600474254403477725790186966.0#100",
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Up,
        "1001600474254403477725790186967.0#100",
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Nearest,
        "1001600474254403477725790186966.0#100",
        Less,
    );
    test("3.0", "-1/3", 1, Floor, "-8.0#1", Less);
    test("3.0", "-1/3", 1, Ceiling, "-4.0#1", Greater);
    test("3.0", "-1/3", 1, Down, "-4.0#1", Greater);
    test("3.0", "-1/3", 1, Up, "-8.0#1", Less);
    test("3.0", "-1/3", 1, Nearest, "-4.0#1", Greater);
    test("3.0", "-1/3", 10, Floor, "-5.4062#10", Less);
    test("3.0", "-1/3", 10, Ceiling, "-5.3984#10", Greater);
    test("3.0", "-1/3", 10, Down, "-5.3984#10", Greater);
    test("3.0", "-1/3", 10, Up, "-5.4062#10", Less);
    test("3.0", "-1/3", 10, Nearest, "-5.3984#10", Greater);
    test(
        "3.0",
        "-1/3",
        100,
        Floor,
        "-5.4000000000000000000000000000013#100",
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Ceiling,
        "-5.3999999999999999999999999999950#100",
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Down,
        "-5.3999999999999999999999999999950#100",
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Up,
        "-5.4000000000000000000000000000013#100",
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Nearest,
        "-5.4000000000000000000000000000013#100",
        Less,
    );
    test("1.0e30", "-7/3", 1, Floor, "-1.4e70#1", Less);
    test("1.0e30", "-7/3", 1, Ceiling, "-6.9e69#1", Greater);
    test("1.0e30", "-7/3", 1, Down, "-6.9e69#1", Greater);
    test("1.0e30", "-7/3", 1, Up, "-1.4e70#1", Less);
    test("1.0e30", "-7/3", 1, Nearest, "-1.4e70#1", Less);
    test("1.0e30", "-7/3", 10, Floor, "-1.3076e70#10", Less);
    test("1.0e30", "-7/3", 10, Ceiling, "-1.3062e70#10", Greater);
    test("1.0e30", "-7/3", 10, Down, "-1.3062e70#10", Greater);
    test("1.0e30", "-7/3", 10, Up, "-1.3076e70#10", Less);
    test("1.0e30", "-7/3", 10, Nearest, "-1.3062e70#10", Greater);
    test(
        "1.0e30",
        "-7/3",
        100,
        Floor,
        "-1.3065353232980500568307317740079e70#100",
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Ceiling,
        "-1.3065353232980500568307317740068e70#100",
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Down,
        "-1.3065353232980500568307317740068e70#100",
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Up,
        "-1.3065353232980500568307317740079e70#100",
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Nearest,
        "-1.3065353232980500568307317740079e70#100",
        Less,
    );
    test("0.5", "-1/2", 1, Floor, "0.0", Equal);
    test("0.5", "-1/2", 1, Ceiling, "0.0", Equal);
    test("0.5", "-1/2", 1, Down, "0.0", Equal);
    test("0.5", "-1/2", 1, Up, "0.0", Equal);
    test("0.5", "-1/2", 1, Nearest, "0.0", Equal);
    test("0.5", "-1/2", 10, Floor, "0.0", Equal);
    test("0.5", "-1/2", 10, Ceiling, "0.0", Equal);
    test("0.5", "-1/2", 10, Down, "0.0", Equal);
    test("0.5", "-1/2", 10, Up, "0.0", Equal);
    test("0.5", "-1/2", 10, Nearest, "0.0", Equal);
    test("0.5", "-1/2", 100, Floor, "0.0", Equal);
    test("0.5", "-1/2", 100, Ceiling, "0.0", Equal);
    test("0.5", "-1/2", 100, Down, "0.0", Equal);
    test("0.5", "-1/2", 100, Up, "0.0", Equal);
    test("0.5", "-1/2", 100, Nearest, "0.0", Equal);
    test("1.0", "2/3", 1, Floor, "1.0#1", Less);
    test("1.0", "2/3", 1, Ceiling, "2.0#1", Greater);
    test("1.0", "2/3", 1, Down, "1.0#1", Less);
    test("1.0", "2/3", 1, Up, "2.0#1", Greater);
    test("1.0", "2/3", 1, Nearest, "2.0#1", Greater);
    test("1.0", "2/3", 10, Floor, "1.5000#10", Equal);
    test("1.0", "2/3", 10, Ceiling, "1.5000#10", Equal);
    test("1.0", "2/3", 10, Down, "1.5000#10", Equal);
    test("1.0", "2/3", 10, Up, "1.5000#10", Equal);
    test("1.0", "2/3", 10, Nearest, "1.5000#10", Equal);
    test(
        "1.0",
        "2/3",
        100,
        Floor,
        "1.5000000000000000000000000000000#100",
        Equal,
    );
    test(
        "1.0",
        "2/3",
        100,
        Ceiling,
        "1.5000000000000000000000000000000#100",
        Equal,
    );
    test(
        "1.0",
        "2/3",
        100,
        Down,
        "1.5000000000000000000000000000000#100",
        Equal,
    );
    test(
        "1.0",
        "2/3",
        100,
        Up,
        "1.5000000000000000000000000000000#100",
        Equal,
    );
    test(
        "1.0",
        "2/3",
        100,
        Nearest,
        "1.5000000000000000000000000000000#100",
        Equal,
    );
    test("-0.75", "22/7", 1, Floor, "-16.0#1", Less);
    test("-0.75", "22/7", 1, Ceiling, "-8.0#1", Greater);
    test("-0.75", "22/7", 1, Down, "-8.0#1", Greater);
    test("-0.75", "22/7", 1, Up, "-16.0#1", Less);
    test("-0.75", "22/7", 1, Nearest, "-8.0#1", Greater);
    test("-0.75", "22/7", 10, Floor, "-8.9688#10", Less);
    test("-0.75", "22/7", 10, Ceiling, "-8.9531#10", Greater);
    test("-0.75", "22/7", 10, Down, "-8.9531#10", Greater);
    test("-0.75", "22/7", 10, Up, "-8.9688#10", Less);
    test("-0.75", "22/7", 10, Nearest, "-8.9531#10", Greater);
    test(
        "-0.75",
        "22/7",
        100,
        Floor,
        "-8.9569186235309307412541370105290#100",
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Ceiling,
        "-8.9569186235309307412541370105164#100",
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Down,
        "-8.9569186235309307412541370105164#100",
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Up,
        "-8.9569186235309307412541370105290#100",
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Nearest,
        "-8.9569186235309307412541370105164#100",
        Greater,
    );
    test("0.5", "-1/2", 10, Exact, "0.0", Equal);
    test("1.0", "2/3", 10, Exact, "1.5000#10", Equal);
}

#[test]
fn test_beta_float_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = beta_float_rational_prec_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, "4.0#1", Greater);
    test("0.5", "1/2", 20, "3.1415939#20", Greater);
    test("0.5", "1/2", 53, "3.1415926535897931#53", Less);
    test(
        "0.5",
        "1/2",
        200,
        "3.1415926535897932384626433832795028841971693993751058209749445#200",
        Less,
    );
    test("0.75", "1/3", 1, "4.0#1", Greater);
    test("0.75", "1/3", 20, "3.4257164#20", Less);
    test("0.75", "1/3", 53, "3.4257174936235639#53", Greater);
    test(
        "0.75",
        "1/3",
        200,
        "3.4257174936235637608777335403240689167749039081568204334154482#200",
        Greater,
    );
    test("-2.5", "1/3", 1, "1.0#1", Greater);
    test("-2.5", "1/3", 20, "0.94517422#20", Less);
    test("-2.5", "1/3", 53, "0.94517460433049139#53", Less);
    test(
        "-2.5",
        "1/3",
        200,
        "0.94517460433049139086612397180427234316396311624876099816712194#200",
        Greater,
    );
    test("-2.5", "-1/3", 1, "-2.0#1", Greater);
    test("-2.5", "-1/3", 20, "-2.9863548#20", Greater);
    test("-2.5", "-1/3", 53, "-2.9863548615800668#53", Greater);
    test(
        "-2.5",
        "-1/3",
        200,
        "-2.9863548615800668520759710475280035570495033473775005850520531#200",
        Less,
    );
    test("1.0e-30", "1/3", 1, "1.3e30#1", Greater);
    test("1.0e-30", "1/3", 20, "1.0015999e30#20", Less);
    test("1.0e-30", "1/3", 53, "1.0016004742544034e30#53", Less);
    test(
        "1.0e-30",
        "1/3",
        200,
        "1001600474254403477725790186966.3079045348723598821429934039570#200",
        Greater,
    );
    test("3.0", "-1/3", 1, "-4.0#1", Greater);
    test("3.0", "-1/3", 20, "-5.4000015#20", Less);
    test("3.0", "-1/3", 53, "-5.4000000000000004#53", Less);
    test(
        "3.0",
        "-1/3",
        200,
        "-5.4000000000000000000000000000000000000000000000000000000000010#200",
        Less,
    );
    test("1.0e30", "-7/3", 1, "-1.4e70#1", Less);
    test("1.0e30", "-7/3", 20, "-1.3065359e70#20", Less);
    test("1.0e30", "-7/3", 53, "-1.3065353232980501e70#53", Less);
    test(
        "1.0e30",
        "-7/3",
        200,
        "-1.3065353232980500568307317740074523006925973333217654731058921e70#200",
        Greater,
    );
    test("0.5", "-1/2", 1, "0.0", Equal);
    test("0.5", "-1/2", 20, "0.0", Equal);
    test("0.5", "-1/2", 53, "0.0", Equal);
    test("0.5", "-1/2", 200, "0.0", Equal);
    test("1.0", "2/3", 1, "2.0#1", Greater);
    test("1.0", "2/3", 20, "1.5000000#20", Equal);
    test("1.0", "2/3", 53, "1.5000000000000000#53", Equal);
    test(
        "1.0",
        "2/3",
        200,
        "1.5000000000000000000000000000000000000000000000000000000000000#200",
        Equal,
    );
    test("-0.75", "22/7", 1, "-8.0#1", Greater);
    test("-0.75", "22/7", 20, "-8.9569244#20", Less);
    test("-0.75", "22/7", 53, "-8.9569186235309299#53", Greater);
    test(
        "-0.75",
        "22/7",
        200,
        "-8.9569186235309307412541370105179354244909711250401096251725916#200",
        Greater,
    );
}

#[test]
fn test_beta_float_rational_round() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_float_rational_round_all(
            Float::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", Floor, "2.0#1", Less);
    test("0.5", "1/2", Ceiling, "4.0#1", Greater);
    test("0.5", "1/2", Down, "2.0#1", Less);
    test("0.5", "1/2", Up, "4.0#1", Greater);
    test("0.5", "1/2", Nearest, "4.0#1", Greater);
    test("0.75", "1/3", Floor, "3.0#2", Less);
    test("0.75", "1/3", Ceiling, "4.0#2", Greater);
    test("0.75", "1/3", Down, "3.0#2", Less);
    test("0.75", "1/3", Up, "4.0#2", Greater);
    test("0.75", "1/3", Nearest, "3.0#2", Less);
    test("-2.5", "1/3", Floor, "0.88#3", Less);
    test("-2.5", "1/3", Ceiling, "1.0#3", Greater);
    test("-2.5", "1/3", Down, "0.88#3", Less);
    test("-2.5", "1/3", Up, "1.0#3", Greater);
    test("-2.5", "1/3", Nearest, "1.0#3", Greater);
    test("-2.5", "-1/3", Floor, "-3.0#3", Less);
    test("-2.5", "-1/3", Ceiling, "-2.5#3", Greater);
    test("-2.5", "-1/3", Down, "-2.5#3", Greater);
    test("-2.5", "-1/3", Up, "-3.0#3", Less);
    test("-2.5", "-1/3", Nearest, "-3.0#3", Less);
    test("1.0e-30", "1/3", Floor, "1.000e30#7", Less);
    test("1.0e-30", "1/3", Ceiling, "1.010e30#7", Greater);
    test("1.0e-30", "1/3", Down, "1.000e30#7", Less);
    test("1.0e-30", "1/3", Up, "1.010e30#7", Greater);
    test("1.0e-30", "1/3", Nearest, "1.000e30#7", Less);
    test("3.0", "-1/3", Floor, "-6.0#2", Less);
    test("3.0", "-1/3", Ceiling, "-4.0#2", Greater);
    test("3.0", "-1/3", Down, "-4.0#2", Greater);
    test("3.0", "-1/3", Up, "-6.0#2", Less);
    test("3.0", "-1/3", Nearest, "-6.0#2", Less);
    test("1.0e30", "-7/3", Floor, "-1.316e70#7", Less);
    test("1.0e30", "-7/3", Ceiling, "-1.305e70#7", Greater);
    test("1.0e30", "-7/3", Down, "-1.305e70#7", Greater);
    test("1.0e30", "-7/3", Up, "-1.316e70#7", Less);
    test("1.0e30", "-7/3", Nearest, "-1.305e70#7", Greater);
    test("0.5", "-1/2", Floor, "0.0", Equal);
    test("0.5", "-1/2", Ceiling, "0.0", Equal);
    test("0.5", "-1/2", Down, "0.0", Equal);
    test("0.5", "-1/2", Up, "0.0", Equal);
    test("0.5", "-1/2", Nearest, "0.0", Equal);
    test("1.0", "2/3", Floor, "1.0#1", Less);
    test("1.0", "2/3", Ceiling, "2.0#1", Greater);
    test("1.0", "2/3", Down, "1.0#1", Less);
    test("1.0", "2/3", Up, "2.0#1", Greater);
    test("1.0", "2/3", Nearest, "2.0#1", Greater);
    test("-0.75", "22/7", Floor, "-12.0#2", Less);
    test("-0.75", "22/7", Ceiling, "-8.0#2", Greater);
    test("-0.75", "22/7", Down, "-8.0#2", Greater);
    test("-0.75", "22/7", Up, "-12.0#2", Less);
    test("-0.75", "22/7", Nearest, "-8.0#2", Greater);
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (z, o) = Float::beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        Float::beta_rational_prec_round(x.clone(), y.clone(), prec, rm),
        Float::beta_rational_prec_round_val_ref(x.clone(), &y, prec, rm),
        Float::beta_rational_prec_round_ref_val(&x, y.clone(), prec, rm),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_rational_prec_all(x: Rational, y: Rational, prec: u64) -> (Float, Ordering) {
    let (z, o) = Float::beta_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        Float::beta_rational_prec(x.clone(), y.clone(), prec),
        Float::beta_rational_prec_val_ref(x.clone(), &y, prec),
        Float::beta_rational_prec_ref_val(&x, y.clone(), prec),
    ] {
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
    (z, o)
}

#[test]
fn test_beta_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_rational_prec_round_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, Floor, "2.0#1", Less);
    test("1/2", "1/2", 1, Ceiling, "4.0#1", Greater);
    test("1/2", "1/2", 1, Down, "2.0#1", Less);
    test("1/2", "1/2", 1, Up, "4.0#1", Greater);
    test("1/2", "1/2", 1, Nearest, "4.0#1", Greater);
    test("1/2", "1/2", 10, Floor, "3.1406#10", Less);
    test("1/2", "1/2", 10, Ceiling, "3.1445#10", Greater);
    test("1/2", "1/2", 10, Down, "3.1406#10", Less);
    test("1/2", "1/2", 10, Up, "3.1445#10", Greater);
    test("1/2", "1/2", 10, Nearest, "3.1406#10", Less);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "3.1415926535897932384626433832825#100",
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Down,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Up,
        "3.1415926535897932384626433832825#100",
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Nearest,
        "3.1415926535897932384626433832793#100",
        Less,
    );
    test("1/3", "2/7", 1, Floor, "4.0#1", Less);
    test("1/3", "2/7", 1, Ceiling, "8.0#1", Greater);
    test("1/3", "2/7", 1, Down, "4.0#1", Less);
    test("1/3", "2/7", 1, Up, "8.0#1", Greater);
    test("1/3", "2/7", 1, Nearest, "4.0#1", Less);
    test("1/3", "2/7", 10, Floor, "5.8281#10", Less);
    test("1/3", "2/7", 10, Ceiling, "5.8359#10", Greater);
    test("1/3", "2/7", 10, Down, "5.8281#10", Less);
    test("1/3", "2/7", 10, Up, "5.8359#10", Greater);
    test("1/3", "2/7", 10, Nearest, "5.8281#10", Less);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "5.8299300767503492901168463633181#100",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "5.8299300767503492901168463633244#100",
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Down,
        "5.8299300767503492901168463633181#100",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Up,
        "5.8299300767503492901168463633244#100",
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Nearest,
        "5.8299300767503492901168463633181#100",
        Less,
    );
    test("1/3", "2", 1, Floor, "2.0#1", Less);
    test("1/3", "2", 1, Ceiling, "4.0#1", Greater);
    test("1/3", "2", 1, Down, "2.0#1", Less);
    test("1/3", "2", 1, Up, "4.0#1", Greater);
    test("1/3", "2", 1, Nearest, "2.0#1", Less);
    test("1/3", "2", 10, Floor, "2.2500#10", Equal);
    test("1/3", "2", 10, Ceiling, "2.2500#10", Equal);
    test("1/3", "2", 10, Down, "2.2500#10", Equal);
    test("1/3", "2", 10, Up, "2.2500#10", Equal);
    test("1/3", "2", 10, Nearest, "2.2500#10", Equal);
    test(
        "1/3",
        "2",
        100,
        Floor,
        "2.2500000000000000000000000000000#100",
        Equal,
    );
    test(
        "1/3",
        "2",
        100,
        Ceiling,
        "2.2500000000000000000000000000000#100",
        Equal,
    );
    test(
        "1/3",
        "2",
        100,
        Down,
        "2.2500000000000000000000000000000#100",
        Equal,
    );
    test(
        "1/3",
        "2",
        100,
        Up,
        "2.2500000000000000000000000000000#100",
        Equal,
    );
    test(
        "1/3",
        "2",
        100,
        Nearest,
        "2.2500000000000000000000000000000#100",
        Equal,
    );
    test("-10/3", "2/7", 1, Floor, "0.25#1", Less);
    test("-10/3", "2/7", 1, Ceiling, "0.50#1", Greater);
    test("-10/3", "2/7", 1, Down, "0.25#1", Less);
    test("-10/3", "2/7", 1, Up, "0.50#1", Greater);
    test("-10/3", "2/7", 1, Nearest, "0.25#1", Less);
    test("-10/3", "2/7", 10, Floor, "0.37256#10", Less);
    test("-10/3", "2/7", 10, Ceiling, "0.37305#10", Greater);
    test("-10/3", "2/7", 10, Down, "0.37256#10", Less);
    test("-10/3", "2/7", 10, Up, "0.37305#10", Greater);
    test("-10/3", "2/7", 10, Nearest, "0.37305#10", Greater);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "0.37290598264964068610103784570170#100",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "0.37290598264964068610103784570209#100",
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Down,
        "0.37290598264964068610103784570170#100",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Up,
        "0.37290598264964068610103784570209#100",
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Nearest,
        "0.37290598264964068610103784570170#100",
        Less,
    );
    test("-10/3", "-2/7", 1, Floor, "-8.0#1", Less);
    test("-10/3", "-2/7", 1, Ceiling, "-4.0#1", Greater);
    test("-10/3", "-2/7", 1, Down, "-4.0#1", Greater);
    test("-10/3", "-2/7", 1, Up, "-8.0#1", Less);
    test("-10/3", "-2/7", 1, Nearest, "-8.0#1", Less);
    test("-10/3", "-2/7", 10, Floor, "-7.1328#10", Less);
    test("-10/3", "-2/7", 10, Ceiling, "-7.1250#10", Greater);
    test("-10/3", "-2/7", 10, Down, "-7.1250#10", Greater);
    test("-10/3", "-2/7", 10, Up, "-7.1328#10", Less);
    test("-10/3", "-2/7", 10, Nearest, "-7.1250#10", Greater);
    test(
        "-10/3",
        "-2/7",
        100,
        Floor,
        "-7.1260674336005219687076716894132#100",
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Ceiling,
        "-7.1260674336005219687076716894068#100",
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Down,
        "-7.1260674336005219687076716894068#100",
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Up,
        "-7.1260674336005219687076716894132#100",
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Nearest,
        "-7.1260674336005219687076716894068#100",
        Greater,
    );
    test("1/3", "-4/3", 1, Floor, "0.0", Equal);
    test("1/3", "-4/3", 1, Ceiling, "0.0", Equal);
    test("1/3", "-4/3", 1, Down, "0.0", Equal);
    test("1/3", "-4/3", 1, Up, "0.0", Equal);
    test("1/3", "-4/3", 1, Nearest, "0.0", Equal);
    test("1/3", "-4/3", 10, Floor, "0.0", Equal);
    test("1/3", "-4/3", 10, Ceiling, "0.0", Equal);
    test("1/3", "-4/3", 10, Down, "0.0", Equal);
    test("1/3", "-4/3", 10, Up, "0.0", Equal);
    test("1/3", "-4/3", 10, Nearest, "0.0", Equal);
    test("1/3", "-4/3", 100, Floor, "0.0", Equal);
    test("1/3", "-4/3", 100, Ceiling, "0.0", Equal);
    test("1/3", "-4/3", 100, Down, "0.0", Equal);
    test("1/3", "-4/3", 100, Up, "0.0", Equal);
    test("1/3", "-4/3", 100, Nearest, "0.0", Equal);
    test("22/7", "100", 1, Floor, "9.5e-7#1", Less);
    test("22/7", "100", 1, Ceiling, "1.9e-6#1", Greater);
    test("22/7", "100", 1, Down, "9.5e-7#1", Less);
    test("22/7", "100", 1, Up, "1.9e-6#1", Greater);
    test("22/7", "100", 1, Nearest, "9.5e-7#1", Less);
    test("22/7", "100", 10, Floor, "1.1474e-6#10", Less);
    test("22/7", "100", 10, Ceiling, "1.1493e-6#10", Greater);
    test("22/7", "100", 10, Down, "1.1474e-6#10", Less);
    test("22/7", "100", 10, Up, "1.1493e-6#10", Greater);
    test("22/7", "100", 10, Nearest, "1.1474e-6#10", Less);
    test(
        "22/7",
        "100",
        100,
        Floor,
        "1.1475951355119358613367231102665e-6#100",
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Ceiling,
        "1.1475951355119358613367231102680e-6#100",
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Down,
        "1.1475951355119358613367231102665e-6#100",
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Up,
        "1.1475951355119358613367231102680e-6#100",
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Nearest,
        "1.1475951355119358613367231102680e-6#100",
        Greater,
    );
    test("1/1000000000000", "1/3", 1, Floor, "5.5e11#1", Less);
    test("1/1000000000000", "1/3", 1, Ceiling, "1.1e12#1", Greater);
    test("1/1000000000000", "1/3", 1, Down, "5.5e11#1", Less);
    test("1/1000000000000", "1/3", 1, Up, "1.1e12#1", Greater);
    test("1/1000000000000", "1/3", 1, Nearest, "1.1e12#1", Greater);
    test("1/1000000000000", "1/3", 10, Floor, "9.9965e11#10", Less);
    test(
        "1/1000000000000",
        "1/3",
        10,
        Ceiling,
        "1.0007e12#10",
        Greater,
    );
    test("1/1000000000000", "1/3", 10, Down, "9.9965e11#10", Less);
    test("1/1000000000000", "1/3", 10, Up, "1.0007e12#10", Greater);
    test("1/1000000000000", "1/3", 10, Nearest, "9.9965e11#10", Less);
    test(
        "1/1000000000000",
        "1/3",
        100,
        Floor,
        "1000000000002.5548181151183116779#100",
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Ceiling,
        "1000000000002.5548181151183116788#100",
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Down,
        "1000000000002.5548181151183116779#100",
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Up,
        "1000000000002.5548181151183116788#100",
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Nearest,
        "1000000000002.5548181151183116788#100",
        Greater,
    );
    test("-1/3", "65", 1, Floor, "-32.0#1", Less);
    test("-1/3", "65", 1, Ceiling, "-16.0#1", Greater);
    test("-1/3", "65", 1, Down, "-16.0#1", Greater);
    test("-1/3", "65", 1, Up, "-32.0#1", Less);
    test("-1/3", "65", 1, Nearest, "-16.0#1", Greater);
    test("-1/3", "65", 10, Floor, "-16.281#10", Less);
    test("-1/3", "65", 10, Ceiling, "-16.250#10", Greater);
    test("-1/3", "65", 10, Down, "-16.250#10", Greater);
    test("-1/3", "65", 10, Up, "-16.281#10", Less);
    test("-1/3", "65", 10, Nearest, "-16.281#10", Less);
    test(
        "-1/3",
        "65",
        100,
        Floor,
        "-16.277625780650337533489191239040#100",
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Ceiling,
        "-16.277625780650337533489191239015#100",
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Down,
        "-16.277625780650337533489191239015#100",
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Up,
        "-16.277625780650337533489191239040#100",
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Nearest,
        "-16.277625780650337533489191239015#100",
        Greater,
    );
    test("3", "1/3", 1, Floor, "1.0#1", Less);
    test("3", "1/3", 1, Ceiling, "2.0#1", Greater);
    test("3", "1/3", 1, Down, "1.0#1", Less);
    test("3", "1/3", 1, Up, "2.0#1", Greater);
    test("3", "1/3", 1, Nearest, "2.0#1", Greater);
    test("3", "1/3", 10, Floor, "1.9277#10", Less);
    test("3", "1/3", 10, Ceiling, "1.9297#10", Greater);
    test("3", "1/3", 10, Down, "1.9277#10", Less);
    test("3", "1/3", 10, Up, "1.9297#10", Greater);
    test("3", "1/3", 10, Nearest, "1.9277#10", Less);
    test(
        "3",
        "1/3",
        100,
        Floor,
        "1.9285714285714285714285714285708#100",
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Ceiling,
        "1.9285714285714285714285714285723#100",
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Down,
        "1.9285714285714285714285714285708#100",
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Up,
        "1.9285714285714285714285714285723#100",
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Nearest,
        "1.9285714285714285714285714285708#100",
        Less,
    );
    test("1/3", "2/3", 1, Floor, "2.0#1", Less);
    test("1/3", "2/3", 1, Ceiling, "4.0#1", Greater);
    test("1/3", "2/3", 1, Down, "2.0#1", Less);
    test("1/3", "2/3", 1, Up, "4.0#1", Greater);
    test("1/3", "2/3", 1, Nearest, "4.0#1", Greater);
    test("1/3", "2/3", 10, Floor, "3.6250#10", Less);
    test("1/3", "2/3", 10, Ceiling, "3.6289#10", Greater);
    test("1/3", "2/3", 10, Down, "3.6250#10", Less);
    test("1/3", "2/3", 10, Up, "3.6289#10", Greater);
    test("1/3", "2/3", 10, Nearest, "3.6289#10", Greater);
    test(
        "1/3",
        "2/3",
        100,
        Floor,
        "3.6275987284684357011881565152816#100",
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Ceiling,
        "3.6275987284684357011881565152848#100",
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Down,
        "3.6275987284684357011881565152816#100",
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Up,
        "3.6275987284684357011881565152848#100",
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Nearest,
        "3.6275987284684357011881565152848#100",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Floor,
        "1.0#1",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Ceiling,
        "2.0#1",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Down,
        "1.0#1",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Up,
        "2.0#1",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Nearest,
        "1.0#1",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Floor,
        "1.0000#10",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Ceiling,
        "1.0020#10",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Down,
        "1.0000#10",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Up,
        "1.0020#10",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Nearest,
        "1.0000#10",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Floor,
        "1.0000000000000000000000016449328#100",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Ceiling,
        "1.0000000000000000000000016449343#100",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Down,
        "1.0000000000000000000000016449328#100",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Up,
        "1.0000000000000000000000016449343#100",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Nearest,
        "1.0000000000000000000000016449343#100",
        Greater,
    );
    test("-13/5", "-8/5", 1, Floor, "8.0#1", Less);
    test("-13/5", "-8/5", 1, Ceiling, "16.0#1", Greater);
    test("-13/5", "-8/5", 1, Down, "8.0#1", Less);
    test("-13/5", "-8/5", 1, Up, "16.0#1", Greater);
    test("-13/5", "-8/5", 1, Nearest, "16.0#1", Greater);
    test("-13/5", "-8/5", 10, Floor, "12.516#10", Less);
    test("-13/5", "-8/5", 10, Ceiling, "12.531#10", Greater);
    test("-13/5", "-8/5", 10, Down, "12.516#10", Less);
    test("-13/5", "-8/5", 10, Up, "12.531#10", Greater);
    test("-13/5", "-8/5", 10, Nearest, "12.516#10", Less);
    test(
        "-13/5",
        "-8/5",
        100,
        Floor,
        "12.515962640162428321445595096513#100",
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Ceiling,
        "12.515962640162428321445595096526#100",
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Down,
        "12.515962640162428321445595096513#100",
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Up,
        "12.515962640162428321445595096526#100",
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Nearest,
        "12.515962640162428321445595096513#100",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Floor,
        "-8.0#1",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Ceiling,
        "-4.0#1",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Down,
        "-4.0#1",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Up,
        "-8.0#1",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Nearest,
        "-8.0#1",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Floor,
        "-7.7656#10",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Ceiling,
        "-7.7578#10",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Down,
        "-7.7578#10",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Up,
        "-7.7656#10",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Nearest,
        "-7.7578#10",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Floor,
        "-7.7613286776893716048605450753980#100",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Ceiling,
        "-7.7613286776893716048605450753917#100",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Down,
        "-7.7613286776893716048605450753917#100",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Up,
        "-7.7613286776893716048605450753980#100",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Nearest,
        "-7.7613286776893716048605450753917#100",
        Greater,
    );
    test("1/3", "2", 10, Exact, "2.2500#10", Equal);
    test("1/3", "-4/3", 10, Exact, "0.0", Equal);
}

#[test]
fn test_beta_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "4.0#1", Greater);
    test("1/2", "1/2", 20, "3.1415939#20", Greater);
    test("1/2", "1/2", 53, "3.1415926535897931#53", Less);
    test(
        "1/2",
        "1/2",
        200,
        "3.1415926535897932384626433832795028841971693993751058209749445#200",
        Less,
    );
    test("1/3", "2/7", 1, "4.0#1", Less);
    test("1/3", "2/7", 20, "5.8299332#20", Greater);
    test("1/3", "2/7", 53, "5.8299300767503492#53", Less);
    test(
        "1/3",
        "2/7",
        200,
        "5.8299300767503492901168463633211587917218614182794373935402909#200",
        Less,
    );
    test("1/3", "2", 1, "2.0#1", Less);
    test("1/3", "2", 20, "2.2500000#20", Equal);
    test("1/3", "2", 53, "2.2500000000000000#53", Equal);
    test(
        "1/3",
        "2",
        200,
        "2.2500000000000000000000000000000000000000000000000000000000000#200",
        Equal,
    );
    test("-10/3", "2/7", 1, "0.25#1", Less);
    test("-10/3", "2/7", 20, "0.37290621#20", Greater);
    test("-10/3", "2/7", 53, "0.37290598264964070#53", Greater);
    test(
        "-10/3",
        "2/7",
        200,
        "0.37290598264964068610103784570174274724027198517978691485795020#200",
        Less,
    );
    test("-10/3", "-2/7", 1, "-8.0#1", Less);
    test("-10/3", "-2/7", 20, "-7.1260681#20", Less);
    test("-10/3", "-2/7", 53, "-7.1260674336005216#53", Greater);
    test(
        "-10/3",
        "-2/7",
        200,
        "-7.1260674336005219687076716894098824128668780966307980997532134#200",
        Less,
    );
    test("1/3", "-4/3", 1, "0.0", Equal);
    test("1/3", "-4/3", 20, "0.0", Equal);
    test("1/3", "-4/3", 53, "0.0", Equal);
    test("1/3", "-4/3", 200, "0.0", Equal);
    test("22/7", "100", 1, "9.5e-7#1", Less);
    test("22/7", "100", 20, "1.1475950e-6#20", Less);
    test("22/7", "100", 53, "1.1475951355119358e-6#53", Less);
    test(
        "22/7",
        "100",
        200,
        "1.1475951355119358613367231102679385092940879963229065371937680e-6#200",
        Greater,
    );
    test("1/1000000000000", "1/3", 1, "1.1e12#1", Greater);
    test("1/1000000000000", "1/3", 20, "9.9999967e11#20", Less);
    test("1/1000000000000", "1/3", 53, "1000000000002.5548#53", Less);
    test(
        "1/1000000000000",
        "1/3",
        200,
        "1000000000002.5548181151183116786612891196353119175131478111107#200",
        Less,
    );
    test("-1/3", "65", 1, "-16.0#1", Greater);
    test("-1/3", "65", 20, "-16.277618#20", Greater);
    test("-1/3", "65", 53, "-16.277625780650336#53", Greater);
    test(
        "-1/3",
        "65",
        200,
        "-16.277625780650337533489191239026466452798446791723083631175331#200",
        Greater,
    );
    test("3", "1/3", 1, "2.0#1", Greater);
    test("3", "1/3", 20, "1.9285717#20", Greater);
    test("3", "1/3", 53, "1.9285714285714286#53", Greater);
    test(
        "3",
        "1/3",
        200,
        "1.9285714285714285714285714285714285714285714285714285714285716#200",
        Greater,
    );
    test("1/3", "2/3", 1, "4.0#1", Greater);
    test("1/3", "2/3", 20, "3.6275978#20", Less);
    test("1/3", "2/3", 53, "3.6275987284684357#53", Less);
    test(
        "1/3",
        "2/3",
        200,
        "3.6275987284684357011881565152843114645681324961854811511397699#200",
        Greater,
    );
    test("-1/1000000000000", "1/1000000000001", 1, "1.0#1", Less);
    test(
        "-1/1000000000000",
        "1/1000000000001",
        20,
        "1.0000000#20",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        53,
        "1.0000000000000000#53",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        200,
        "1.0000000000000000000000016449340668465815024055716812661817691#200",
        Greater,
    );
    test("-13/5", "-8/5", 1, "16.0#1", Greater);
    test("-13/5", "-8/5", 20, "12.515961#20", Less);
    test("-13/5", "-8/5", 53, "12.515962640162428#53", Less);
    test(
        "-13/5",
        "-8/5",
        200,
        "12.515962640162428321445595096515921903766719947448065049357723#200",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        "-8.0#1",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        20,
        "-7.7613297#20",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        53,
        "-7.7613286776893720#53",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        200,
        "-7.7613286776893716048605450753936349129698335024471310506333648#200",
        Greater,
    );
}

#[test]
fn test_beta_special() {
    let test = |s, t, out: &str| {
        let z = beta_all(Float::from_str(s).unwrap(), Float::from_str(t).unwrap());
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
    };
    test("NaN", "NaN", "NaN");
    test("NaN", "Infinity", "NaN");
    test("NaN", "-Infinity", "NaN");
    test("NaN", "0.0", "NaN");
    test("NaN", "-0.0", "NaN");
    test("NaN", "1.0", "NaN");
    test("NaN", "2.0", "NaN");
    test("NaN", "-1.0", "NaN");
    test("NaN", "-2.0", "NaN");
    test("NaN", "0.5", "NaN");
    test("NaN", "-0.5", "NaN");
    test("Infinity", "NaN", "NaN");
    test("Infinity", "Infinity", "0.0");
    test("Infinity", "-Infinity", "NaN");
    test("Infinity", "0.0", "NaN");
    test("Infinity", "-0.0", "NaN");
    test("Infinity", "1.0", "0.0");
    test("Infinity", "2.0", "0.0");
    test("Infinity", "-1.0", "NaN");
    test("Infinity", "-2.0", "NaN");
    test("Infinity", "0.5", "0.0");
    test("Infinity", "-0.5", "NaN");
    test("-Infinity", "NaN", "NaN");
    test("-Infinity", "Infinity", "NaN");
    test("-Infinity", "-Infinity", "NaN");
    test("-Infinity", "0.0", "NaN");
    test("-Infinity", "-0.0", "NaN");
    test("-Infinity", "1.0", "NaN");
    test("-Infinity", "2.0", "NaN");
    test("-Infinity", "-1.0", "NaN");
    test("-Infinity", "-2.0", "NaN");
    test("-Infinity", "0.5", "NaN");
    test("-Infinity", "-0.5", "NaN");
    test("0.0", "NaN", "NaN");
    test("0.0", "Infinity", "NaN");
    test("0.0", "-Infinity", "NaN");
    test("0.0", "0.0", "Infinity");
    test("0.0", "-0.0", "NaN");
    test("0.0", "1.0", "Infinity");
    test("0.0", "2.0", "Infinity");
    test("0.0", "-1.0", "NaN");
    test("0.0", "-2.0", "NaN");
    test("0.0", "0.5", "Infinity");
    test("0.0", "-0.5", "Infinity");
    test("-0.0", "NaN", "NaN");
    test("-0.0", "Infinity", "NaN");
    test("-0.0", "-Infinity", "NaN");
    test("-0.0", "0.0", "NaN");
    test("-0.0", "-0.0", "-Infinity");
    test("-0.0", "1.0", "-Infinity");
    test("-0.0", "2.0", "-Infinity");
    test("-0.0", "-1.0", "NaN");
    test("-0.0", "-2.0", "NaN");
    test("-0.0", "0.5", "-Infinity");
    test("-0.0", "-0.5", "-Infinity");
    test("1.0", "NaN", "NaN");
    test("1.0", "Infinity", "0.0");
    test("1.0", "-Infinity", "NaN");
    test("1.0", "0.0", "Infinity");
    test("1.0", "-0.0", "-Infinity");
    test("1.0", "1.0", "1.0#1");
    test("1.0", "2.0", "0.50#1");
    test("1.0", "-1.0", "NaN");
    test("1.0", "-2.0", "NaN");
    test("1.0", "0.5", "2.0#1");
    test("1.0", "-0.5", "-2.0#1");
    test("2.0", "NaN", "NaN");
    test("2.0", "Infinity", "0.0");
    test("2.0", "-Infinity", "NaN");
    test("2.0", "0.0", "Infinity");
    test("2.0", "-0.0", "-Infinity");
    test("2.0", "1.0", "0.50#1");
    test("2.0", "2.0", "0.12#1");
    test("2.0", "-1.0", "NaN");
    test("2.0", "-2.0", "NaN");
    test("2.0", "0.5", "1.0#1");
    test("2.0", "-0.5", "-4.0#1");
    test("-1.0", "NaN", "NaN");
    test("-1.0", "Infinity", "NaN");
    test("-1.0", "-Infinity", "NaN");
    test("-1.0", "0.0", "NaN");
    test("-1.0", "-0.0", "NaN");
    test("-1.0", "1.0", "NaN");
    test("-1.0", "2.0", "NaN");
    test("-1.0", "-1.0", "NaN");
    test("-1.0", "-2.0", "NaN");
    test("-1.0", "0.5", "NaN");
    test("-1.0", "-0.5", "NaN");
    test("-2.0", "NaN", "NaN");
    test("-2.0", "Infinity", "NaN");
    test("-2.0", "-Infinity", "NaN");
    test("-2.0", "0.0", "NaN");
    test("-2.0", "-0.0", "NaN");
    test("-2.0", "1.0", "NaN");
    test("-2.0", "2.0", "NaN");
    test("-2.0", "-1.0", "NaN");
    test("-2.0", "-2.0", "NaN");
    test("-2.0", "0.5", "NaN");
    test("-2.0", "-0.5", "NaN");
    test("0.5", "NaN", "NaN");
    test("0.5", "Infinity", "0.0");
    test("0.5", "-Infinity", "NaN");
    test("0.5", "0.0", "Infinity");
    test("0.5", "-0.0", "-Infinity");
    test("0.5", "1.0", "2.0#1");
    test("0.5", "2.0", "1.0#1");
    test("0.5", "-1.0", "NaN");
    test("0.5", "-2.0", "NaN");
    test("0.5", "0.5", "4.0#1");
    test("0.5", "-0.5", "0.0");
    test("-0.5", "NaN", "NaN");
    test("-0.5", "Infinity", "NaN");
    test("-0.5", "-Infinity", "NaN");
    test("-0.5", "0.0", "Infinity");
    test("-0.5", "-0.0", "-Infinity");
    test("-0.5", "1.0", "-2.0#1");
    test("-0.5", "2.0", "-4.0#1");
    test("-0.5", "-1.0", "NaN");
    test("-0.5", "-2.0", "NaN");
    test("-0.5", "0.5", "0.0");
    test("-0.5", "-0.5", "0.0");
}

#[test]
fn test_beta_float_rational_special() {
    let test = |s, t, out: &str| {
        let z =
            beta_float_rational_all(Float::from_str(s).unwrap(), Rational::from_str(t).unwrap());
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
    };
    test("NaN", "0", "NaN");
    test("NaN", "1", "NaN");
    test("NaN", "2", "NaN");
    test("NaN", "-1", "NaN");
    test("NaN", "-2", "NaN");
    test("NaN", "1/2", "NaN");
    test("NaN", "-1/2", "NaN");
    test("NaN", "1/3", "NaN");
    test("NaN", "-1/3", "NaN");
    test("Infinity", "0", "NaN");
    test("Infinity", "1", "0.0");
    test("Infinity", "2", "0.0");
    test("Infinity", "-1", "NaN");
    test("Infinity", "-2", "NaN");
    test("Infinity", "1/2", "0.0");
    test("Infinity", "-1/2", "NaN");
    test("Infinity", "1/3", "0.0");
    test("Infinity", "-1/3", "NaN");
    test("-Infinity", "0", "NaN");
    test("-Infinity", "1", "NaN");
    test("-Infinity", "2", "NaN");
    test("-Infinity", "-1", "NaN");
    test("-Infinity", "-2", "NaN");
    test("-Infinity", "1/2", "NaN");
    test("-Infinity", "-1/2", "NaN");
    test("-Infinity", "1/3", "NaN");
    test("-Infinity", "-1/3", "NaN");
    test("0.0", "0", "Infinity");
    test("0.0", "1", "Infinity");
    test("0.0", "2", "Infinity");
    test("0.0", "-1", "NaN");
    test("0.0", "-2", "NaN");
    test("0.0", "1/2", "Infinity");
    test("0.0", "-1/2", "Infinity");
    test("0.0", "1/3", "Infinity");
    test("0.0", "-1/3", "Infinity");
    test("-0.0", "0", "NaN");
    test("-0.0", "1", "-Infinity");
    test("-0.0", "2", "-Infinity");
    test("-0.0", "-1", "NaN");
    test("-0.0", "-2", "NaN");
    test("-0.0", "1/2", "-Infinity");
    test("-0.0", "-1/2", "-Infinity");
    test("-0.0", "1/3", "-Infinity");
    test("-0.0", "-1/3", "-Infinity");
    test("1.0", "0", "Infinity");
    test("1.0", "1", "1.0#1");
    test("1.0", "2", "0.50#1");
    test("1.0", "-1", "NaN");
    test("1.0", "-2", "NaN");
    test("1.0", "1/2", "2.0#1");
    test("1.0", "-1/2", "-2.0#1");
    test("1.0", "1/3", "4.0#1");
    test("1.0", "-1/3", "-4.0#1");
    test("2.0", "0", "Infinity");
    test("2.0", "1", "0.50#1");
    test("2.0", "2", "0.12#1");
    test("2.0", "-1", "NaN");
    test("2.0", "-2", "NaN");
    test("2.0", "1/2", "1.0#1");
    test("2.0", "-1/2", "-4.0#1");
    test("2.0", "1/3", "2.0#1");
    test("2.0", "-1/3", "-4.0#1");
    test("-1.0", "0", "NaN");
    test("-1.0", "1", "NaN");
    test("-1.0", "2", "NaN");
    test("-1.0", "-1", "NaN");
    test("-1.0", "-2", "NaN");
    test("-1.0", "1/2", "NaN");
    test("-1.0", "-1/2", "NaN");
    test("-1.0", "1/3", "NaN");
    test("-1.0", "-1/3", "NaN");
    test("-2.0", "0", "NaN");
    test("-2.0", "1", "NaN");
    test("-2.0", "2", "NaN");
    test("-2.0", "-1", "NaN");
    test("-2.0", "-2", "NaN");
    test("-2.0", "1/2", "NaN");
    test("-2.0", "-1/2", "NaN");
    test("-2.0", "1/3", "NaN");
    test("-2.0", "-1/3", "NaN");
    test("0.5", "0", "Infinity");
    test("0.5", "1", "2.0#1");
    test("0.5", "2", "1.0#1");
    test("0.5", "-1", "NaN");
    test("0.5", "-2", "NaN");
    test("0.5", "1/2", "4.0#1");
    test("0.5", "-1/2", "0.0");
    test("0.5", "1/3", "4.0#1");
    test("0.5", "-1/3", "-1.0#1");
    test("-0.5", "0", "Infinity");
    test("-0.5", "1", "-2.0#1");
    test("-0.5", "2", "-4.0#1");
    test("-0.5", "-1", "NaN");
    test("-0.5", "-2", "NaN");
    test("-0.5", "1/2", "0.0");
    test("-0.5", "-1/2", "0.0");
    test("-0.5", "1/3", "1.0#1");
    test("-0.5", "-1/3", "-2.0#1");
}

#[test]
fn test_beta_rational_special() {
    let test = |s, t, out: &str| {
        let z = beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        )
        .0;
        assert_eq!(ComparableFloatRef(&z).to_string(), out);
    };
    test("0", "0", "Infinity");
    test("0", "1", "Infinity");
    test("0", "2", "Infinity");
    test("0", "-1", "NaN");
    test("0", "-2", "NaN");
    test("0", "1/2", "Infinity");
    test("0", "-1/2", "Infinity");
    test("0", "1/3", "Infinity");
    test("0", "-1/3", "Infinity");
    test("1", "0", "Infinity");
    test("1", "1", "1.0#2");
    test("1", "2", "0.50#2");
    test("1", "-1", "NaN");
    test("1", "-2", "NaN");
    test("1", "1/2", "2.0#2");
    test("1", "-1/2", "-2.0#2");
    test("1", "1/3", "3.0#2");
    test("1", "-1/3", "-3.0#2");
    test("2", "0", "Infinity");
    test("2", "1", "0.50#2");
    test("2", "2", "0.19#2");
    test("2", "-1", "NaN");
    test("2", "-2", "NaN");
    test("2", "1/2", "1.5#2");
    test("2", "-1/2", "-4.0#2");
    test("2", "1/3", "2.0#2");
    test("2", "-1/3", "-4.0#2");
    test("-1", "0", "NaN");
    test("-1", "1", "NaN");
    test("-1", "2", "NaN");
    test("-1", "-1", "NaN");
    test("-1", "-2", "NaN");
    test("-1", "1/2", "NaN");
    test("-1", "-1/2", "NaN");
    test("-1", "1/3", "NaN");
    test("-1", "-1/3", "NaN");
    test("-2", "0", "NaN");
    test("-2", "1", "NaN");
    test("-2", "2", "NaN");
    test("-2", "-1", "NaN");
    test("-2", "-2", "NaN");
    test("-2", "1/2", "NaN");
    test("-2", "-1/2", "NaN");
    test("-2", "1/3", "NaN");
    test("-2", "-1/3", "NaN");
    test("1/2", "0", "Infinity");
    test("1/2", "1", "2.0#2");
    test("1/2", "2", "1.5#2");
    test("1/2", "-1", "NaN");
    test("1/2", "-2", "NaN");
    test("1/2", "1/2", "3.0#2");
    test("1/2", "-1/2", "0.0");
    test("1/2", "1/3", "4.0#2");
    test("1/2", "-1/3", "-1.5#2");
    test("-1/2", "0", "Infinity");
    test("-1/2", "1", "-2.0#2");
    test("-1/2", "2", "-4.0#2");
    test("-1/2", "-1", "NaN");
    test("-1/2", "-2", "NaN");
    test("-1/2", "1/2", "0.0");
    test("-1/2", "-1/2", "0.0");
    test("-1/2", "1/3", "1.5#2");
    test("-1/2", "-1/3", "-2.0#2");
    test("1/3", "0", "Infinity");
    test("1/3", "1", "3.0#2");
    test("1/3", "2", "2.0#2");
    test("1/3", "-1", "NaN");
    test("1/3", "-2", "NaN");
    test("1/3", "1/2", "4.0#2");
    test("1/3", "-1/2", "1.5#2");
    test("1/3", "1/3", "6.0#2");
    test("1/3", "-1/3", "0.0");
    test("-1/3", "0", "Infinity");
    test("-1/3", "1", "-3.0#2");
    test("-1/3", "2", "-4.0#2");
    test("-1/3", "-1", "NaN");
    test("-1/3", "-2", "NaN");
    test("-1/3", "1/2", "-1.5#2");
    test("-1/3", "-1/2", "-2.0#2");
    test("-1/3", "1/3", "0.0");
    test("-1/3", "-1/3", "-4.0#2");
}

// Arguments with very large or very small exponents, or whose beta function is extremely close to a
// number with few bits
#[test]
fn test_beta_extreme() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let y = Float::from_string_base(16, t).unwrap();
        let (z, o) = beta_prec_round_all(x, y, 20, rm);
        assert_eq!(ComparableFloatRef(&z).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-200000000", "0.8", Floor, "1.00000E+200000000", Less);
    test(
        "1.0E-200000000",
        "0.8",
        Ceiling,
        "1.00002E+200000000",
        Greater,
    );
    test("1.0E-200000000", "0.8", Nearest, "1.00000E+200000000", Less);
    test("1.0E-200000000", "3.0", Floor, "f.ffffE+199999999", Less);
    test(
        "1.0E-200000000",
        "3.0",
        Ceiling,
        "1.00000E+200000000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "3.0",
        Nearest,
        "1.00000E+200000000",
        Greater,
    );
    test("3.0E-200000000", "-0.8", Floor, "5.55550E+199999999", Less);
    test(
        "3.0E-200000000",
        "-0.8",
        Ceiling,
        "5.55558E+199999999",
        Greater,
    );
    test(
        "3.0E-200000000",
        "-0.8",
        Nearest,
        "5.55558E+199999999",
        Greater,
    );
    test("-1.0E-200000000", "1.0E-200000000", Floor, "0.0", Equal);
    test("-1.0E-200000000", "1.0E-200000000", Ceiling, "0.0", Equal);
    test("-1.0E-200000000", "1.0E-200000000", Nearest, "0.0", Equal);
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Floor,
        "a.aaaaE+199999999",
        Less,
    );
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Ceiling,
        "a.aaabE+199999999",
        Greater,
    );
    test(
        "1.0E-200000000",
        "-3.0E-200000000",
        Nearest,
        "a.aaabE+199999999",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Floor,
        "1.ffffeE+200000000",
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Ceiling,
        "2.00000E+200000000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E-200000000",
        Nearest,
        "2.00000E+200000000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E+200000000",
        Floor,
        "f.ffffE+199999999",
        Less,
    );
    test(
        "1.0E-200000000",
        "1.0E+200000000",
        Ceiling,
        "1.00000E+200000000",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1.0E+200000000",
        Nearest,
        "1.00000E+200000000",
        Greater,
    );
    test("1.0E-100", "1.0E+200000000", Floor, "f.ffffE+99", Less);
    test(
        "1.0E-100",
        "1.0E+200000000",
        Ceiling,
        "1.00000E+100",
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+200000000",
        Nearest,
        "1.00000E+100",
        Greater,
    );
    test("1.0E+200000000", "2.0", Floor, "0.0", Less);
    test(
        "1.0E+200000000",
        "2.0",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("1.0E+200000000", "2.0", Nearest, "0.0", Less);
    test("1.0E+200000000", "3.0", Floor, "0.0", Less);
    test(
        "1.0E+200000000",
        "3.0",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("1.0E+200000000", "3.0", Nearest, "0.0", Less);
    test("1.0E+200000000", "0.8", Floor, "1.c5bf8E-100000000", Less);
    test(
        "1.0E+200000000",
        "0.8",
        Ceiling,
        "1.c5bfaE-100000000",
        Greater,
    );
    test("1.0E+200000000", "0.8", Nearest, "1.c5bf8E-100000000", Less);
    test("1.0E+200000000", "46.0", Floor, "0.0", Less);
    test(
        "1.0E+200000000",
        "46.0",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("1.0E+200000000", "46.0", Nearest, "0.0", Less);
    test("1.0E+200000000", "-0.8", Floor, "-3.8b7f4E+100000000", Less);
    test(
        "1.0E+200000000",
        "-0.8",
        Ceiling,
        "-3.8b7f0E+100000000",
        Greater,
    );
    test(
        "1.0E+200000000",
        "-0.8",
        Nearest,
        "-3.8b7f0E+100000000",
        Greater,
    );
    test("1.0E+200000000", "-3.4", Floor, "7.ffff8E+268435455", Less);
    test("1.0E+200000000", "-3.4", Ceiling, "Infinity", Greater);
    test("1.0E+200000000", "-3.4", Nearest, "Infinity", Greater);
    test("-0.8", "1.0E-200000000", Floor, "f.ffffE+199999999", Less);
    test(
        "-0.8",
        "1.0E-200000000",
        Ceiling,
        "1.00000E+200000000",
        Greater,
    );
    test(
        "-0.8",
        "1.0E-200000000",
        Nearest,
        "1.00000E+200000000",
        Greater,
    );
    test("1.0E+200000000", "5.0E+30", Floor, "0.0", Less);
    test(
        "1.0E+200000000",
        "5.0E+30",
        Ceiling,
        "1.00000E-268435456",
        Greater,
    );
    test("1.0E+200000000", "5.0E+30", Nearest, "0.0", Less);
    test("1.0E+200000000", "-40.4", Floor, "-Infinity", Less);
    test(
        "1.0E+200000000",
        "-40.4",
        Ceiling,
        "-7.ffff8E+268435455",
        Greater,
    );
    test("1.0E+200000000", "-40.4", Nearest, "-Infinity", Less);
    test("1.0E+5", "1.0E+5", Floor, "e.2dfcE-524291", Less);
    test("1.0E+5", "1.0E+5", Ceiling, "e.2dfdE-524291", Greater);
    test("1.0E+5", "1.0E+5", Nearest, "e.2dfcE-524291", Less);
    test("1.0E+30", "1.0E+30", Floor, "0.0", Less);
    test("1.0E+30", "1.0E+30", Ceiling, "1.00000E-268435456", Greater);
    test("1.0E+30", "1.0E+30", Nearest, "0.0", Less);
    test("1.0E+17", "1.0E+16", Floor, "0.0", Less);
    test("1.0E+17", "1.0E+16", Ceiling, "1.00000E-268435456", Greater);
    test("1.0E+17", "1.0E+16", Nearest, "0.0", Less);
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Floor,
        "-e.6bb8E-82",
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Ceiling,
        "-e.6bb7E-82",
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Nearest,
        "-e.6bb8E-82",
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Floor,
        "-c.224cE+80",
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Ceiling,
        "-c.224bE+80",
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Nearest,
        "-c.224cE+80",
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Floor,
        "-7.16fe8E-13",
        Less,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Ceiling,
        "-7.16fe0E-13",
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Nearest,
        "-7.16fe0E-13",
        Greater,
    );
    test("1.0E+20", "1.8", Floor, "e.2dfcE-31", Less);
    test("1.0E+20", "1.8", Ceiling, "e.2dfdE-31", Greater);
    test("1.0E+20", "1.8", Nearest, "e.2dfcE-31", Less);
    test("1.0E+20", "-1.8", Floor, "2.5cff4E+30", Less);
    test("1.0E+20", "-1.8", Ceiling, "2.5cff8E+30", Greater);
    test("1.0E+20", "-1.8", Nearest, "2.5cff8E+30", Greater);
    test("1.0E+20", "1000.0", Floor, "4.21d40E-71111", Less);
    test("1.0E+20", "1000.0", Ceiling, "4.21d48E-71111", Greater);
    test("1.0E+20", "1000.0", Nearest, "4.21d40E-71111", Less);
    test("1.0E+10", "3.0E+10", Floor, "0.0", Less);
    test("1.0E+10", "3.0E+10", Ceiling, "1.00000E-268435456", Greater);
    test("1.0E+10", "3.0E+10", Nearest, "0.0", Less);
    test("1.0E+18", "1.0E+18", Floor, "0.0", Less);
    test("1.0E+18", "1.0E+18", Ceiling, "1.00000E-268435456", Greater);
    test("1.0E+18", "1.0E+18", Nearest, "0.0", Less);
    test("-1.0E-20", "0.8", Floor, "-1.00000E+20", Less);
    test("-1.0E-20", "0.8", Ceiling, "-f.ffffE+19", Greater);
    test("-1.0E-20", "0.8", Nearest, "-1.00000E+20", Less);
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "-1.00000E+60",
        Less,
    );
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "-f.ffffE+59",
        Greater,
    );
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "-1.00000E+60",
        Less,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "f.ffffE+199",
        Less,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "1.00000E+200",
        Greater,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "1.00000E+200",
        Greater,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "f.ffffE+19",
        Less,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "1.00000E+20",
        Greater,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "1.00000E+20",
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Floor,
        "1.00000E+30",
        Less,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Ceiling,
        "1.00002E+30",
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Nearest,
        "1.00000E+30",
        Less,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Floor,
        "4.adb08E-17934",
        Less,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Ceiling,
        "4.adb10E-17934",
        Greater,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Nearest,
        "4.adb10E-17934",
        Greater,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Floor,
        "2.00000E+9",
        Less,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Ceiling,
        "2.00004E+9",
        Greater,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Nearest,
        "2.00004E+9",
        Greater,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Floor,
        "-2.00004E+9",
        Less,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Ceiling,
        "-2.00000E+9",
        Greater,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Nearest,
        "-2.00004E+9",
        Less,
    );
}

#[test]
#[should_panic]
fn beta_prec_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec(y, 0);
}

#[test]
#[should_panic]
fn beta_prec_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_round(y, Exact);
}

#[test]
#[should_panic]
fn beta_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn beta_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn beta_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_round_ref_ref(&y, Exact);
}

#[test]
#[should_panic]
fn beta_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_round_assign(y, Exact);
}

#[test]
#[should_panic]
fn beta_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Float::from_str("0.75").unwrap();
    x.beta_round_assign_ref(&y, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_val_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_ref_val_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_ref_ref_fail_2() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_assign_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_round_assign_ref_fail_2() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec(y, 0);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn beta_float_rational_prec_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_float_rational_round_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_round(y, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_round_val_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_round_val_ref(&y, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_round_ref_val_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_round_ref_val(y, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_round_ref_ref_fail_1() {
    let x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_round_ref_ref(&y, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_round_assign_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_round_assign(y, Exact);
}

#[test]
#[should_panic]
fn beta_float_rational_round_assign_ref_fail_1() {
    let mut x = Float::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_float_rational_round_assign_ref(&y, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    Float::beta_rational_prec_ref_ref(&x, &y, 0);
}

// rug does not bind `mpfr_beta`. This crate may use unsafe code, unlike the library.
fn mpfr_beta(x: &Float, y: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    let x = rug::Float::exact_from(x);
    let y = rug::Float::exact_from(y);
    let mut z = rug::Float::new(u32::exact_from(prec));
    let rm = match rug_round_try_from_rounding_mode(rm).unwrap() {
        rug::float::Round::Zero => mpfr::rnd_t::RNDZ,
        rug::float::Round::Up => mpfr::rnd_t::RNDU,
        rug::float::Round::Down => mpfr::rnd_t::RNDD,
        rug::float::Round::AwayZero => mpfr::rnd_t::RNDA,
        _ => mpfr::rnd_t::RNDN,
    };
    let o = unsafe { mpfr::beta(z.as_raw_mut(), x.as_raw(), y.as_raw(), rm) };
    (Float::exact_from(&z), o.sign())
}

fn is_moderate(x: &Float) -> bool {
    x.get_exponent().is_some_and(|e| (-100..=12).contains(&e)) && !(*x < 0u32 && x.is_integer())
}

#[allow(clippy::needless_pass_by_value)]
fn beta_prec_round_helper(x: Float, y: Float, prec: u64, rm: RoundingMode) {
    let (z, o) = beta_prec_round_all(x.clone(), y.clone(), prec, rm);
    if z.is_normal() {
        assert_eq!(z.get_prec(), Some(prec));
    }

    // - B(x, y) = B(y, x)
    let (z_alt, o_alt) = y.beta_prec_round_ref_ref(&x, prec, rm);
    assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
    assert_eq!(o_alt, o);

    if x > 0u32 && y > 0u32 {
        assert!(z >= 0u32);
    }

    // - the result agrees with that of MPFR
    if is_moderate(&x) && is_moderate(&y) && rm != Exact {
        let (z_alt, o_alt) = mpfr_beta(&x, &y, prec, rm);
        assert_eq!(z_alt, z);
        assert_eq!(o_alt, o);
    }

    // - the result agrees with that of `BigExponentFloat`
    if z.is_normal() && z.get_exponent().unwrap().unsigned_abs() < 1000000000 {
        let (z_alt, o_alt) =
            BigExponentFloat::from(&x).beta_prec_round(BigExponentFloat::from(&y), prec, rm);
        assert_eq!(z_alt, BigExponentFloat::from(&z));
        assert_eq!(o_alt, o);
    }
}

#[test]
fn beta_prec_round_properties() {
    float_float_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| beta_prec_round_helper(x, y, prec, rm));
    float_float_beta_prec_and_rm_gen_var_1()
        .test_properties(|(x, y, prec, rm)| beta_prec_round_helper(x, y, prec, rm));
}

#[test]
fn beta_prec_properties() {
    float_float_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, o) = beta_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.beta_prec_round(y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    });
}

#[test]
fn beta_round_properties() {
    for g in [float_float_beta_rm_gen(), float_float_beta_rm_gen_var_1()] {
        g.test_properties(|(x, y, rm)| {
            let (z, o) = beta_round_all(x.clone(), y.clone(), rm);
            let prec = max(x.significant_bits(), y.significant_bits());
            let (z_alt, o_alt) = x.beta_prec_round(y, prec, rm);
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
        });
    }
}

#[test]
fn beta_properties() {
    float_pair_gen().test_properties(|(x, y)| {
        let z = beta_all(x.clone(), y.clone());
        assert_eq!(
            ComparableFloatRef(&x.beta_round(y, Nearest).0),
            ComparableFloatRef(&z)
        );
    });
}

#[test]
fn beta_rational_prec_round_properties() {
    rational_rational_beta_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        let (z, o) = beta_rational_prec_round_all(x.clone(), y.clone(), prec, rm);
        let (z_alt, o_alt) = Float::beta_rational_prec_round_ref_ref(&y, &x, prec, rm);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);

        // - the result agrees with that of the functions of `Float`s, if there are equal `Float`s
        if let Ok(x) = Float::try_from(&x) {
            let (z_alt, o_alt) = x.beta_float_rational_prec_round_ref_ref(&y, prec, rm);
            assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
            assert_eq!(o_alt, o);
            if let Ok(y) = Float::try_from(&y) {
                let (z_alt, o_alt) = x.beta_prec_round(y, prec, rm);
                assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
                assert_eq!(o_alt, o);
            }
        }
    });
}

#[test]
fn beta_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, o) = beta_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = Float::beta_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn beta_float_rational_prec_round_helper(x: Float, y: Rational, prec: u64, rm: RoundingMode) {
    let (z, o) = beta_float_rational_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the result agrees with that of the function of two `Rational`s
    if x != 0u32 && x.get_exponent().is_some_and(|e| e.unsigned_abs() < 1000) {
        let x = Rational::exact_from(&x);
        let (z_alt, o_alt) = Float::beta_rational_prec_round(x, y, prec, rm);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    }
}

#[test]
fn beta_float_rational_prec_round_properties() {
    float_rational_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| beta_float_rational_prec_round_helper(x, y, prec, rm));
    float_rational_beta_prec_and_rm_gen_var_1()
        .test_properties(|(x, y, prec, rm)| beta_float_rational_prec_round_helper(x, y, prec, rm));
}

#[test]
fn beta_float_rational_prec_properties() {
    float_rational_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, o) = beta_float_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.beta_float_rational_prec_round(y, prec, Nearest);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    });
}

#[test]
fn beta_float_rational_round_properties() {
    float_rational_beta_rm_gen().test_properties(|(x, y, rm)| {
        let (z, o) = beta_float_rational_round_all(x.clone(), y.clone(), rm);
        let prec = x.significant_bits();
        let (z_alt, o_alt) = x.beta_float_rational_prec_round(y, prec, rm);
        assert_eq!(ComparableFloatRef(&z_alt), ComparableFloatRef(&z));
        assert_eq!(o_alt, o);
    });
}

#[test]
fn beta_float_rational_properties() {
    float_rational_pair_gen().test_properties(|(x, y)| {
        let z = beta_float_rational_all(x.clone(), y.clone());
        assert_eq!(
            ComparableFloatRef(&x.beta_float_rational_round(y, Nearest).0),
            ComparableFloatRef(&z)
        );
    });
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_beta() {
    fn test<T: PrimitiveFloat>(x: T, y: T, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(NiceFloat(primitive_float_beta(x, y)), NiceFloat(out));
    }
    test::<f32>(0.5, 0.5, std::f32::consts::PI);
    test::<f32>(0.1, 0.2, 14.599371);
    test::<f32>(-0.3, 5.5, -6.951892);
    test::<f32>(100.0, 100.0, 0.0);
    test::<f32>(1.0e-40, 2.0, f32::INFINITY);
    test::<f32>(30.0, 35.5, 1.5071208e-20);
    test::<f64>(0.5, 0.5, std::f64::consts::PI);
    test::<f64>(0.1, 0.2, 14.59937149276483);
    test::<f64>(-0.3, 5.5, -6.951892024205097);
    test::<f64>(100.0, 100.0, 2.2087606931995024e-61);
    test::<f64>(1.0e-310, 2.0, f64::INFINITY);
    test::<f64>(500.0, 600.0, 0.0);
    test::<f64>(-0.5, -0.5, 0.0);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_beta_rational() {
    fn test<T: PrimitiveFloat>(s: &str, t: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let x = Rational::from_str(s).unwrap();
        let y = Rational::from_str(t).unwrap();
        assert_eq!(
            NiceFloat(primitive_float_beta_rational::<T>(&x, &y)),
            NiceFloat(out)
        );
    }
    test::<f32>("1/3", "2/7", 5.8299303);
    test::<f64>("1/3", "2/7", 5.829930076750349);
    test::<f64>("-10/3", "-2/7", -7.126067433600522);
    test::<f64>("1000/3", "1000/3", 3.996360371137309e-202);
    test::<f64>("2000", "2000/3", 0.0);
    test::<f64>("1/3", "2", 2.25);
    test::<f64>("1/3", "-1/3", 0.0);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_beta_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_pair_gen::<T>().test_properties(|(x, y)| {
        let z = primitive_float_beta(x, y);
        assert_eq!(NiceFloat(primitive_float_beta(y, x)), NiceFloat(z));
        if z.is_normal() {
            let z_alt = Float::from(x)
                .beta_prec(Float::from(y), T::MANTISSA_WIDTH + 1)
                .0;
            assert_eq!(NiceFloat(T::exact_from(&z_alt)), NiceFloat(z));
        }
    });
    rational_pair_gen().test_properties(|(x, y)| {
        let z = primitive_float_beta_rational::<T>(&x, &y);
        if z.is_normal() {
            let z_alt = Float::beta_rational_prec(x, y, T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&z_alt)), NiceFloat(z));
        }
    });
}

#[test]
fn primitive_float_beta_properties() {
    primitive_float_beta_properties_helper::<f32>();
    primitive_float_beta_properties_helper::<f64>();
}

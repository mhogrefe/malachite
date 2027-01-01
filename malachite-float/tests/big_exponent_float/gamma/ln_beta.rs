// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::*;
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_beta_prec_round_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.ln_beta_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.ln_beta_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.ln_beta_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone().ln_beta_prec_round(y.clone(), prec, rm),
        x.clone().ln_beta_prec_round_val_ref(&y, prec, rm),
        x.ln_beta_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_beta_prec_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.ln_beta_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.ln_beta_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.ln_beta_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone().ln_beta_prec(y.clone(), prec),
        x.clone().ln_beta_prec_val_ref(&y, prec),
        x.ln_beta_prec_ref_val(y.clone(), prec),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

#[test]
fn test_ln_beta_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = ln_beta_prec_round_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1.0", "1.0", 10, Exact, "0.0", Equal);
    test("0.5", "0.5", 1, Floor, "1.0", Less);
    test("0.5", "0.5", 1, Ceiling, "2.0", Greater);
    test("0.5", "0.5", 1, Down, "1.0", Less);
    test("0.5", "0.5", 1, Up, "2.0", Greater);
    test("0.5", "0.5", 1, Nearest, "1.0", Less);
    test("0.5", "0.5", 10, Floor, "1.145", Less);
    test("0.5", "0.5", 10, Ceiling, "1.1465", Greater);
    test("0.5", "0.5", 10, Down, "1.145", Less);
    test("0.5", "0.5", 10, Up, "1.1465", Greater);
    test("0.5", "0.5", 10, Nearest, "1.145", Less);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "1.144729885849400174143427351353",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "1.1447298858494001741434273513544",
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Down,
        "1.144729885849400174143427351353",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Up,
        "1.1447298858494001741434273513544",
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Nearest,
        "1.144729885849400174143427351353",
        Less,
    );
    test("1.0", "3.0", 1, Floor, "-2.0", Less);
    test("1.0", "3.0", 1, Ceiling, "-1.0", Greater);
    test("1.0", "3.0", 1, Down, "-1.0", Greater);
    test("1.0", "3.0", 1, Up, "-2.0", Less);
    test("1.0", "3.0", 1, Nearest, "-1.0", Greater);
    test("1.0", "3.0", 10, Floor, "-1.0996", Less);
    test("1.0", "3.0", 10, Ceiling, "-1.098", Greater);
    test("1.0", "3.0", 10, Down, "-1.098", Greater);
    test("1.0", "3.0", 10, Up, "-1.0996", Less);
    test("1.0", "3.0", 10, Nearest, "-1.098", Greater);
    test(
        "1.0",
        "3.0",
        100,
        Floor,
        "-1.0986122886681096913952452369238",
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Ceiling,
        "-1.098612288668109691395245236922",
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Down,
        "-1.098612288668109691395245236922",
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Up,
        "-1.0986122886681096913952452369238",
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Nearest,
        "-1.098612288668109691395245236922",
        Greater,
    );
    test("-0.5", "2.0", 1, Floor, "NaN", Equal);
    test("-0.5", "2.0", 1, Ceiling, "NaN", Equal);
    test("-0.5", "2.0", 1, Down, "NaN", Equal);
    test("-0.5", "2.0", 1, Up, "NaN", Equal);
    test("-0.5", "2.0", 1, Nearest, "NaN", Equal);
    test("-0.5", "2.0", 10, Floor, "NaN", Equal);
    test("-0.5", "2.0", 10, Ceiling, "NaN", Equal);
    test("-0.5", "2.0", 10, Down, "NaN", Equal);
    test("-0.5", "2.0", 10, Up, "NaN", Equal);
    test("-0.5", "2.0", 10, Nearest, "NaN", Equal);
    test("-0.5", "2.0", 100, Floor, "NaN", Equal);
    test("-0.5", "2.0", 100, Ceiling, "NaN", Equal);
    test("-0.5", "2.0", 100, Down, "NaN", Equal);
    test("-0.5", "2.0", 100, Up, "NaN", Equal);
    test("-0.5", "2.0", 100, Nearest, "NaN", Equal);
    test("2.0", "3.0", 1, Floor, "-4.0", Less);
    test("2.0", "3.0", 1, Ceiling, "-2.0", Greater);
    test("2.0", "3.0", 1, Down, "-2.0", Greater);
    test("2.0", "3.0", 1, Up, "-4.0", Less);
    test("2.0", "3.0", 1, Nearest, "-2.0", Greater);
    test("2.0", "3.0", 10, Floor, "-2.4883", Less);
    test("2.0", "3.0", 10, Ceiling, "-2.484", Greater);
    test("2.0", "3.0", 10, Down, "-2.484", Greater);
    test("2.0", "3.0", 10, Up, "-2.4883", Less);
    test("2.0", "3.0", 10, Nearest, "-2.484", Greater);
    test(
        "2.0",
        "3.0",
        100,
        Floor,
        "-2.4849066497880003102297094798414",
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Ceiling,
        "-2.484906649788000310229709479838",
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Down,
        "-2.484906649788000310229709479838",
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Up,
        "-2.4849066497880003102297094798414",
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Nearest,
        "-2.484906649788000310229709479838",
        Greater,
    );
    test("10.0", "0.25", 1, Floor, "0.50", Less);
    test("10.0", "0.25", 1, Ceiling, "1.0", Greater);
    test("10.0", "0.25", 1, Down, "0.50", Less);
    test("10.0", "0.25", 1, Up, "1.0", Greater);
    test("10.0", "0.25", 1, Nearest, "0.50", Less);
    test("10.0", "0.25", 10, Floor, "0.72168", Less);
    test("10.0", "0.25", 10, Ceiling, "0.7227", Greater);
    test("10.0", "0.25", 10, Down, "0.72168", Less);
    test("10.0", "0.25", 10, Up, "0.7227", Greater);
    test("10.0", "0.25", 10, Nearest, "0.72168", Less);
    test(
        "10.0",
        "0.25",
        100,
        Floor,
        "0.72182633330350077314741527212141",
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Ceiling,
        "0.7218263333035007731474152721222",
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Down,
        "0.72182633330350077314741527212141",
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Up,
        "0.7218263333035007731474152721222",
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Nearest,
        "0.72182633330350077314741527212141",
        Less,
    );
    test("0.75", "-2.25", 1, Floor, "NaN", Equal);
    test("0.75", "-2.25", 1, Ceiling, "NaN", Equal);
    test("0.75", "-2.25", 1, Down, "NaN", Equal);
    test("0.75", "-2.25", 1, Up, "NaN", Equal);
    test("0.75", "-2.25", 1, Nearest, "NaN", Equal);
    test("0.75", "-2.25", 10, Floor, "NaN", Equal);
    test("0.75", "-2.25", 10, Ceiling, "NaN", Equal);
    test("0.75", "-2.25", 10, Down, "NaN", Equal);
    test("0.75", "-2.25", 10, Up, "NaN", Equal);
    test("0.75", "-2.25", 10, Nearest, "NaN", Equal);
    test("0.75", "-2.25", 100, Floor, "NaN", Equal);
    test("0.75", "-2.25", 100, Ceiling, "NaN", Equal);
    test("0.75", "-2.25", 100, Down, "NaN", Equal);
    test("0.75", "-2.25", 100, Up, "NaN", Equal);
    test("0.75", "-2.25", 100, Nearest, "NaN", Equal);
    test("-0.75", "-2.5", 1, Floor, "2.0", Less);
    test("-0.75", "-2.5", 1, Ceiling, "4.0", Greater);
    test("-0.75", "-2.5", 1, Down, "2.0", Less);
    test("-0.75", "-2.5", 1, Up, "4.0", Greater);
    test("-0.75", "-2.5", 1, Nearest, "2.0", Less);
    test("-0.75", "-2.5", 10, Floor, "2.141", Less);
    test("-0.75", "-2.5", 10, Ceiling, "2.1445", Greater);
    test("-0.75", "-2.5", 10, Down, "2.141", Less);
    test("-0.75", "-2.5", 10, Up, "2.1445", Greater);
    test("-0.75", "-2.5", 10, Nearest, "2.1445", Greater);
    test(
        "-0.75",
        "-2.5",
        100,
        Floor,
        "2.142614331973182980762682221222",
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Ceiling,
        "2.1426143319731829807626822212252",
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Down,
        "2.142614331973182980762682221222",
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Up,
        "2.1426143319731829807626822212252",
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Nearest,
        "2.1426143319731829807626822212252",
        Greater,
    );
    test("-1.5", "0.5", 1, Floor, "-Infinity", Equal);
    test("-1.5", "0.5", 1, Ceiling, "-Infinity", Equal);
    test("-1.5", "0.5", 1, Down, "-Infinity", Equal);
    test("-1.5", "0.5", 1, Up, "-Infinity", Equal);
    test("-1.5", "0.5", 1, Nearest, "-Infinity", Equal);
    test("-1.5", "0.5", 10, Floor, "-Infinity", Equal);
    test("-1.5", "0.5", 10, Ceiling, "-Infinity", Equal);
    test("-1.5", "0.5", 10, Down, "-Infinity", Equal);
    test("-1.5", "0.5", 10, Up, "-Infinity", Equal);
    test("-1.5", "0.5", 10, Nearest, "-Infinity", Equal);
    test("-1.5", "0.5", 100, Floor, "-Infinity", Equal);
    test("-1.5", "0.5", 100, Ceiling, "-Infinity", Equal);
    test("-1.5", "0.5", 100, Down, "-Infinity", Equal);
    test("-1.5", "0.5", 100, Up, "-Infinity", Equal);
    test("-1.5", "0.5", 100, Nearest, "-Infinity", Equal);
    test("100.0", "200.0", 1, Floor, "-2.6e2", Less);
    test("100.0", "200.0", 1, Ceiling, "-1.3e2", Greater);
    test("100.0", "200.0", 1, Down, "-1.3e2", Greater);
    test("100.0", "200.0", 1, Up, "-2.6e2", Less);
    test("100.0", "200.0", 1, Nearest, "-2.6e2", Less);
    test("100.0", "200.0", 10, Floor, "-192.25", Less);
    test("100.0", "200.0", 10, Ceiling, "-1.9e2", Greater);
    test("100.0", "200.0", 10, Down, "-1.9e2", Greater);
    test("100.0", "200.0", 10, Up, "-192.25", Less);
    test("100.0", "200.0", 10, Nearest, "-192.25", Less);
    test(
        "100.0",
        "200.0",
        100,
        Floor,
        "-192.1341922749789518930798544282",
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Ceiling,
        "-192.13419227497895189307985442796",
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Down,
        "-192.13419227497895189307985442796",
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Up,
        "-192.1341922749789518930798544282",
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Nearest,
        "-192.1341922749789518930798544282",
        Less,
    );
    test("0.125", "65.0", 1, Floor, "1.0", Less);
    test("0.125", "65.0", 1, Ceiling, "2.0", Greater);
    test("0.125", "65.0", 1, Down, "1.0", Less);
    test("0.125", "65.0", 1, Up, "2.0", Greater);
    test("0.125", "65.0", 1, Nearest, "1.0", Less);
    test("0.125", "65.0", 10, Floor, "1.4980", Less);
    test("0.125", "65.0", 10, Ceiling, "1.5", Greater);
    test("0.125", "65.0", 10, Down, "1.4980", Less);
    test("0.125", "65.0", 10, Up, "1.5", Greater);
    test("0.125", "65.0", 10, Nearest, "1.4980", Less);
    test(
        "0.125",
        "65.0",
        100,
        Floor,
        "1.498462909263346604419151599207",
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Ceiling,
        "1.4984629092633466044191515992087",
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Down,
        "1.498462909263346604419151599207",
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Up,
        "1.4984629092633466044191515992087",
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Nearest,
        "1.498462909263346604419151599207",
        Less,
    );
    test("1.0e-30", "0.5", 1, Floor, "64.0", Less);
    test("1.0e-30", "0.5", 1, Ceiling, "1.3e2", Greater);
    test("1.0e-30", "0.5", 1, Down, "64.0", Less);
    test("1.0e-30", "0.5", 1, Up, "1.3e2", Greater);
    test("1.0e-30", "0.5", 1, Nearest, "64.0", Less);
    test("1.0e-30", "0.5", 10, Floor, "69.00", Less);
    test("1.0e-30", "0.5", 10, Ceiling, "69.125", Greater);
    test("1.0e-30", "0.5", 10, Down, "69.00", Less);
    test("1.0e-30", "0.5", 10, Up, "69.125", Greater);
    test("1.0e-30", "0.5", 10, Nearest, "69.125", Greater);
    test(
        "1.0e-30",
        "0.5",
        100,
        Floor,
        "69.079151984681764032645623926807",
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Ceiling,
        "69.07915198468176403264562392691",
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Down,
        "69.079151984681764032645623926807",
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Up,
        "69.07915198468176403264562392691",
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Nearest,
        "69.07915198468176403264562392691",
        Greater,
    );
    test("1.0e30", "2.5", 1, Floor, "-2.6e2", Less);
    test("1.0e30", "2.5", 1, Ceiling, "-1.3e2", Greater);
    test("1.0e30", "2.5", 1, Down, "-1.3e2", Greater);
    test("1.0e30", "2.5", 1, Up, "-2.6e2", Less);
    test("1.0e30", "2.5", 1, Nearest, "-1.3e2", Greater);
    test("1.0e30", "2.5", 10, Floor, "-172.5", Less);
    test("1.0e30", "2.5", 10, Ceiling, "-172.25", Greater);
    test("1.0e30", "2.5", 10, Down, "-172.25", Greater);
    test("1.0e30", "2.5", 10, Up, "-172.5", Less);
    test("1.0e30", "2.5", 10, Nearest, "-172.5", Less);
    test(
        "1.0e30",
        "2.5",
        100,
        Floor,
        "-172.4098379018175139070844692368",
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Ceiling,
        "-172.40983790181751390708446923657",
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Down,
        "-172.40983790181751390708446923657",
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Up,
        "-172.4098379018175139070844692368",
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Nearest,
        "-172.40983790181751390708446923657",
        Greater,
    );
    test("-1000.5", "3.25", 1, Floor, "NaN", Equal);
    test("-1000.5", "3.25", 1, Ceiling, "NaN", Equal);
    test("-1000.5", "3.25", 1, Down, "NaN", Equal);
    test("-1000.5", "3.25", 1, Up, "NaN", Equal);
    test("-1000.5", "3.25", 1, Nearest, "NaN", Equal);
    test("-1000.5", "3.25", 10, Floor, "NaN", Equal);
    test("-1000.5", "3.25", 10, Ceiling, "NaN", Equal);
    test("-1000.5", "3.25", 10, Down, "NaN", Equal);
    test("-1000.5", "3.25", 10, Up, "NaN", Equal);
    test("-1000.5", "3.25", 10, Nearest, "NaN", Equal);
    test("-1000.5", "3.25", 100, Floor, "NaN", Equal);
    test("-1000.5", "3.25", 100, Ceiling, "NaN", Equal);
    test("-1000.5", "3.25", 100, Down, "NaN", Equal);
    test("-1000.5", "3.25", 100, Up, "NaN", Equal);
    test("-1000.5", "3.25", 100, Nearest, "NaN", Equal);
    test("-0.5", "100.0", 1, Floor, "NaN", Equal);
    test("-0.5", "100.0", 1, Ceiling, "NaN", Equal);
    test("-0.5", "100.0", 1, Down, "NaN", Equal);
    test("-0.5", "100.0", 1, Up, "NaN", Equal);
    test("-0.5", "100.0", 1, Nearest, "NaN", Equal);
    test("-0.5", "100.0", 10, Floor, "NaN", Equal);
    test("-0.5", "100.0", 10, Ceiling, "NaN", Equal);
    test("-0.5", "100.0", 10, Down, "NaN", Equal);
    test("-0.5", "100.0", 10, Up, "NaN", Equal);
    test("-0.5", "100.0", 10, Nearest, "NaN", Equal);
    test("-0.5", "100.0", 100, Floor, "NaN", Equal);
    test("-0.5", "100.0", 100, Ceiling, "NaN", Equal);
    test("-0.5", "100.0", 100, Down, "NaN", Equal);
    test("-0.5", "100.0", 100, Up, "NaN", Equal);
    test("-0.5", "100.0", 100, Nearest, "NaN", Equal);
    test("-13.625", "2.4375", 1, Floor, "-8.0", Less);
    test("-13.625", "2.4375", 1, Ceiling, "-4.0", Greater);
    test("-13.625", "2.4375", 1, Down, "-4.0", Greater);
    test("-13.625", "2.4375", 1, Up, "-8.0", Less);
    test("-13.625", "2.4375", 1, Nearest, "-8.0", Less);
    test("-13.625", "2.4375", 10, Floor, "-6.50", Less);
    test("-13.625", "2.4375", 10, Ceiling, "-6.4922", Greater);
    test("-13.625", "2.4375", 10, Down, "-6.4922", Greater);
    test("-13.625", "2.4375", 10, Up, "-6.50", Less);
    test("-13.625", "2.4375", 10, Nearest, "-6.50", Less);
    test(
        "-13.625",
        "2.4375",
        100,
        Floor,
        "-6.498288034234580459245904960158",
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Ceiling,
        "-6.4982880342345804592459049601516",
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Down,
        "-6.4982880342345804592459049601516",
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Up,
        "-6.498288034234580459245904960158",
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Nearest,
        "-6.498288034234580459245904960158",
        Less,
    );
    test("-13.625", "-2.5625", 1, Floor, "4.0", Less);
    test("-13.625", "-2.5625", 1, Ceiling, "8.0", Greater);
    test("-13.625", "-2.5625", 1, Down, "4.0", Less);
    test("-13.625", "-2.5625", 1, Up, "8.0", Greater);
    test("-13.625", "-2.5625", 1, Nearest, "8.0", Greater);
    test("-13.625", "-2.5625", 10, Floor, "6.3828", Less);
    test("-13.625", "-2.5625", 10, Ceiling, "6.391", Greater);
    test("-13.625", "-2.5625", 10, Down, "6.3828", Less);
    test("-13.625", "-2.5625", 10, Up, "6.391", Greater);
    test("-13.625", "-2.5625", 10, Nearest, "6.391", Greater);
    test(
        "-13.625",
        "-2.5625",
        100,
        Floor,
        "6.3903323464335307882377214043444",
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Ceiling,
        "6.390332346433530788237721404351",
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Down,
        "6.3903323464335307882377214043444",
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Up,
        "6.390332346433530788237721404351",
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Nearest,
        "6.3903323464335307882377214043444",
        Less,
    );
    test("-1.5", "0.5", 10, Exact, "-Infinity", Equal);
}

#[test]
fn test_ln_beta_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = ln_beta_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "1.0", Less);
    test("0.5", "0.5", 20, "1.144730", Less);
    test("0.5", "0.5", 53, "1.1447298858494002", Less);
    test(
        "0.5",
        "0.5",
        200,
        "1.144729885849400174143427351353058711647294812915311571513623",
        Greater,
    );
    test("1.0", "3.0", 1, "-1.0", Greater);
    test("1.0", "3.0", 20, "-1.0986118", Greater);
    test("1.0", "3.0", 53, "-1.0986122886681098", Less);
    test(
        "1.0",
        "3.0",
        200,
        "-1.0986122886681096913952452369225257046474905578227494517346946",
        Less,
    );
    test("-0.5", "2.0", 1, "NaN", Equal);
    test("-0.5", "2.0", 20, "NaN", Equal);
    test("-0.5", "2.0", 53, "NaN", Equal);
    test("-0.5", "2.0", 200, "NaN", Equal);
    test("2.0", "3.0", 1, "-2.0", Greater);
    test("2.0", "3.0", 20, "-2.4849052", Greater);
    test("2.0", "3.0", 53, "-2.4849066497880004", Less);
    test(
        "2.0",
        "3.0",
        200,
        "-2.484906649788000310229709479838878840798490826543259959976053",
        Greater,
    );
    test("10.0", "0.25", 1, "0.50", Less);
    test("10.0", "0.25", 20, "0.7218266", Greater);
    test("10.0", "0.25", 53, "0.72182633330350077", Less);
    test(
        "10.0",
        "0.25",
        200,
        "0.7218263333035007731474152721214588493775326068161070959316303",
        Less,
    );
    test("0.75", "-2.25", 1, "NaN", Equal);
    test("0.75", "-2.25", 20, "NaN", Equal);
    test("0.75", "-2.25", 53, "NaN", Equal);
    test("0.75", "-2.25", 200, "NaN", Equal);
    test("-0.75", "-2.5", 1, "2.0", Less);
    test("-0.75", "-2.5", 20, "2.1426125", Less);
    test("-0.75", "-2.5", 53, "2.1426143319731832", Greater);
    test(
        "-0.75",
        "-2.5",
        200,
        "2.142614331973182980762682221224605852568125198267379042239827",
        Less,
    );
    test("-1.5", "0.5", 1, "-Infinity", Equal);
    test("-1.5", "0.5", 20, "-Infinity", Equal);
    test("-1.5", "0.5", 53, "-Infinity", Equal);
    test("-1.5", "0.5", 200, "-Infinity", Equal);
    test("100.0", "200.0", 1, "-2.6e2", Less);
    test("100.0", "200.0", 20, "-192.1343", Less);
    test("100.0", "200.0", 53, "-192.13419227497894", Greater);
    test(
        "100.0",
        "200.0",
        200,
        "-192.13419227497895189307985442814273261618268423459956789037738",
        Greater,
    );
    test("0.125", "65.0", 1, "1.0", Less);
    test("0.125", "65.0", 20, "1.498463", Less);
    test("0.125", "65.0", 53, "1.4984629092633466", Less);
    test(
        "0.125",
        "65.0",
        200,
        "1.49846290926334660441915159920721115300973416400432409081450",
        Greater,
    );
    test("1.0e-30", "0.5", 1, "64.0", Less);
    test("1.0e-30", "0.5", 20, "69.07910", Less);
    test("1.0e-30", "0.5", 53, "69.079151984681758", Less);
    test(
        "1.0e-30",
        "0.5",
        200,
        "69.079151984681764032645623926877997476591081409534798124834618",
        Less,
    );
    test("1.0e30", "2.5", 1, "-1.3e2", Greater);
    test("1.0e30", "2.5", 20, "-172.40991", Less);
    test("1.0e30", "2.5", 53, "-172.40983790181753", Less);
    test(
        "1.0e30",
        "2.5",
        200,
        "-172.4098379018175139070844692366276975664237514253845411034447",
        Greater,
    );
    test("-1000.5", "3.25", 1, "NaN", Equal);
    test("-1000.5", "3.25", 20, "NaN", Equal);
    test("-1000.5", "3.25", 53, "NaN", Equal);
    test("-1000.5", "3.25", 200, "NaN", Equal);
    test("-0.5", "100.0", 1, "NaN", Equal);
    test("-0.5", "100.0", 20, "NaN", Equal);
    test("-0.5", "100.0", 53, "NaN", Equal);
    test("-0.5", "100.0", 200, "NaN", Equal);
    test("-13.625", "2.4375", 1, "-8.0", Less);
    test("-13.625", "2.4375", 20, "-6.49829", Less);
    test("-13.625", "2.4375", 53, "-6.4982880342345801", Greater);
    test(
        "-13.625",
        "2.4375",
        200,
        "-6.4982880342345804592459049601562800538419760205524375183189921",
        Greater,
    );
    test("-13.625", "-2.5625", 1, "8.0", Greater);
    test("-13.625", "-2.5625", 20, "6.390335", Greater);
    test("-13.625", "-2.5625", 53, "6.3903323464335307", Less);
    test(
        "-13.625",
        "-2.5625",
        200,
        "6.390332346433530788237721404344574350304997696658790349981028",
        Less,
    );
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_beta_big_exponent_float_rational_prec_round_all(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.ln_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.ln_beta_big_exponent_float_rational_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.ln_beta_big_exponent_float_rational_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone()
            .ln_beta_big_exponent_float_rational_prec_round(y.clone(), prec, rm),
        x.clone()
            .ln_beta_big_exponent_float_rational_prec_round_val_ref(&y, prec, rm),
        x.ln_beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_beta_big_exponent_float_rational_prec_all(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.ln_beta_big_exponent_float_rational_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.ln_beta_big_exponent_float_rational_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.ln_beta_big_exponent_float_rational_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone()
            .ln_beta_big_exponent_float_rational_prec(y.clone(), prec),
        x.clone()
            .ln_beta_big_exponent_float_rational_prec_val_ref(&y, prec),
        x.ln_beta_big_exponent_float_rational_prec_ref_val(y.clone(), prec),
        (z_1, o_1),
        (z_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

#[test]
fn test_ln_beta_big_exponent_float_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = ln_beta_big_exponent_float_rational_prec_round_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1.0", "1", 10, Exact, "0.0", Equal);
    test("0.5", "1/2", 1, Floor, "1.0", Less);
    test("0.5", "1/2", 1, Ceiling, "2.0", Greater);
    test("0.5", "1/2", 1, Down, "1.0", Less);
    test("0.5", "1/2", 1, Up, "2.0", Greater);
    test("0.5", "1/2", 1, Nearest, "1.0", Less);
    test("0.5", "1/2", 10, Floor, "1.145", Less);
    test("0.5", "1/2", 10, Ceiling, "1.1465", Greater);
    test("0.5", "1/2", 10, Down, "1.145", Less);
    test("0.5", "1/2", 10, Up, "1.1465", Greater);
    test("0.5", "1/2", 10, Nearest, "1.145", Less);
    test(
        "0.5",
        "1/2",
        100,
        Floor,
        "1.144729885849400174143427351353",
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Ceiling,
        "1.1447298858494001741434273513544",
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Down,
        "1.144729885849400174143427351353",
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Up,
        "1.1447298858494001741434273513544",
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Nearest,
        "1.144729885849400174143427351353",
        Less,
    );
    test("0.75", "1/3", 1, Floor, "1.0", Less);
    test("0.75", "1/3", 1, Ceiling, "2.0", Greater);
    test("0.75", "1/3", 1, Down, "1.0", Less);
    test("0.75", "1/3", 1, Up, "2.0", Greater);
    test("0.75", "1/3", 1, Nearest, "1.0", Less);
    test("0.75", "1/3", 10, Floor, "1.230", Less);
    test("0.75", "1/3", 10, Ceiling, "1.2324", Greater);
    test("0.75", "1/3", 10, Down, "1.230", Less);
    test("0.75", "1/3", 10, Up, "1.2324", Greater);
    test("0.75", "1/3", 10, Nearest, "1.230", Less);
    test(
        "0.75",
        "1/3",
        100,
        Floor,
        "1.231310936964172999982767136485",
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Ceiling,
        "1.2313109369641729999827671364861",
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Down,
        "1.231310936964172999982767136485",
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Up,
        "1.2313109369641729999827671364861",
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Nearest,
        "1.231310936964172999982767136485",
        Less,
    );
    test("-2.5", "1/3", 1, Floor, "-0.062", Less);
    test("-2.5", "1/3", 1, Ceiling, "-0.031", Greater);
    test("-2.5", "1/3", 1, Down, "-0.031", Greater);
    test("-2.5", "1/3", 1, Up, "-0.062", Less);
    test("-2.5", "1/3", 1, Nearest, "-0.062", Less);
    test("-2.5", "1/3", 10, Floor, "-0.05640", Less);
    test("-2.5", "1/3", 10, Ceiling, "-0.056335", Greater);
    test("-2.5", "1/3", 10, Down, "-0.056335", Greater);
    test("-2.5", "1/3", 10, Up, "-0.05640", Less);
    test("-2.5", "1/3", 10, Nearest, "-0.05640", Less);
    test(
        "-2.5",
        "1/3",
        100,
        Floor,
        "-0.05638560206832696579682554647661",
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Ceiling,
        "-0.056385602068326965796825546476558",
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Down,
        "-0.056385602068326965796825546476558",
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Up,
        "-0.05638560206832696579682554647661",
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Nearest,
        "-0.05638560206832696579682554647661",
        Less,
    );
    test("-2.5", "-1/3", 1, Floor, "NaN", Equal);
    test("-2.5", "-1/3", 1, Ceiling, "NaN", Equal);
    test("-2.5", "-1/3", 1, Down, "NaN", Equal);
    test("-2.5", "-1/3", 1, Up, "NaN", Equal);
    test("-2.5", "-1/3", 1, Nearest, "NaN", Equal);
    test("-2.5", "-1/3", 10, Floor, "NaN", Equal);
    test("-2.5", "-1/3", 10, Ceiling, "NaN", Equal);
    test("-2.5", "-1/3", 10, Down, "NaN", Equal);
    test("-2.5", "-1/3", 10, Up, "NaN", Equal);
    test("-2.5", "-1/3", 10, Nearest, "NaN", Equal);
    test("-2.5", "-1/3", 100, Floor, "NaN", Equal);
    test("-2.5", "-1/3", 100, Ceiling, "NaN", Equal);
    test("-2.5", "-1/3", 100, Down, "NaN", Equal);
    test("-2.5", "-1/3", 100, Up, "NaN", Equal);
    test("-2.5", "-1/3", 100, Nearest, "NaN", Equal);
    test("1.0e-30", "1/3", 1, Floor, "64.0", Less);
    test("1.0e-30", "1/3", 1, Ceiling, "1.3e2", Greater);
    test("1.0e-30", "1/3", 1, Down, "64.0", Less);
    test("1.0e-30", "1/3", 1, Up, "1.3e2", Greater);
    test("1.0e-30", "1/3", 1, Nearest, "64.0", Less);
    test("1.0e-30", "1/3", 10, Floor, "69.00", Less);
    test("1.0e-30", "1/3", 10, Ceiling, "69.125", Greater);
    test("1.0e-30", "1/3", 10, Down, "69.00", Less);
    test("1.0e-30", "1/3", 10, Up, "69.125", Greater);
    test("1.0e-30", "1/3", 10, Nearest, "69.125", Greater);
    test(
        "1.0e-30",
        "1/3",
        100,
        Floor,
        "69.079151984681764032645623926807",
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Ceiling,
        "69.07915198468176403264562392691",
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Down,
        "69.079151984681764032645623926807",
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Up,
        "69.07915198468176403264562392691",
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Nearest,
        "69.07915198468176403264562392691",
        Greater,
    );
    test("3.0", "-1/3", 1, Floor, "NaN", Equal);
    test("3.0", "-1/3", 1, Ceiling, "NaN", Equal);
    test("3.0", "-1/3", 1, Down, "NaN", Equal);
    test("3.0", "-1/3", 1, Up, "NaN", Equal);
    test("3.0", "-1/3", 1, Nearest, "NaN", Equal);
    test("3.0", "-1/3", 10, Floor, "NaN", Equal);
    test("3.0", "-1/3", 10, Ceiling, "NaN", Equal);
    test("3.0", "-1/3", 10, Down, "NaN", Equal);
    test("3.0", "-1/3", 10, Up, "NaN", Equal);
    test("3.0", "-1/3", 10, Nearest, "NaN", Equal);
    test("3.0", "-1/3", 100, Floor, "NaN", Equal);
    test("3.0", "-1/3", 100, Ceiling, "NaN", Equal);
    test("3.0", "-1/3", 100, Down, "NaN", Equal);
    test("3.0", "-1/3", 100, Up, "NaN", Equal);
    test("3.0", "-1/3", 100, Nearest, "NaN", Equal);
    test("1.0e30", "-7/3", 1, Floor, "NaN", Equal);
    test("1.0e30", "-7/3", 1, Ceiling, "NaN", Equal);
    test("1.0e30", "-7/3", 1, Down, "NaN", Equal);
    test("1.0e30", "-7/3", 1, Up, "NaN", Equal);
    test("1.0e30", "-7/3", 1, Nearest, "NaN", Equal);
    test("1.0e30", "-7/3", 10, Floor, "NaN", Equal);
    test("1.0e30", "-7/3", 10, Ceiling, "NaN", Equal);
    test("1.0e30", "-7/3", 10, Down, "NaN", Equal);
    test("1.0e30", "-7/3", 10, Up, "NaN", Equal);
    test("1.0e30", "-7/3", 10, Nearest, "NaN", Equal);
    test("1.0e30", "-7/3", 100, Floor, "NaN", Equal);
    test("1.0e30", "-7/3", 100, Ceiling, "NaN", Equal);
    test("1.0e30", "-7/3", 100, Down, "NaN", Equal);
    test("1.0e30", "-7/3", 100, Up, "NaN", Equal);
    test("1.0e30", "-7/3", 100, Nearest, "NaN", Equal);
    test("0.5", "-1/2", 1, Floor, "-Infinity", Equal);
    test("0.5", "-1/2", 1, Ceiling, "-Infinity", Equal);
    test("0.5", "-1/2", 1, Down, "-Infinity", Equal);
    test("0.5", "-1/2", 1, Up, "-Infinity", Equal);
    test("0.5", "-1/2", 1, Nearest, "-Infinity", Equal);
    test("0.5", "-1/2", 10, Floor, "-Infinity", Equal);
    test("0.5", "-1/2", 10, Ceiling, "-Infinity", Equal);
    test("0.5", "-1/2", 10, Down, "-Infinity", Equal);
    test("0.5", "-1/2", 10, Up, "-Infinity", Equal);
    test("0.5", "-1/2", 10, Nearest, "-Infinity", Equal);
    test("0.5", "-1/2", 100, Floor, "-Infinity", Equal);
    test("0.5", "-1/2", 100, Ceiling, "-Infinity", Equal);
    test("0.5", "-1/2", 100, Down, "-Infinity", Equal);
    test("0.5", "-1/2", 100, Up, "-Infinity", Equal);
    test("0.5", "-1/2", 100, Nearest, "-Infinity", Equal);
    test("1.0", "2/3", 1, Floor, "0.25", Less);
    test("1.0", "2/3", 1, Ceiling, "0.50", Greater);
    test("1.0", "2/3", 1, Down, "0.25", Less);
    test("1.0", "2/3", 1, Up, "0.50", Greater);
    test("1.0", "2/3", 1, Nearest, "0.50", Greater);
    test("1.0", "2/3", 10, Floor, "0.4053", Less);
    test("1.0", "2/3", 10, Ceiling, "0.40576", Greater);
    test("1.0", "2/3", 10, Down, "0.4053", Less);
    test("1.0", "2/3", 10, Up, "0.40576", Greater);
    test("1.0", "2/3", 10, Nearest, "0.4053", Less);
    test(
        "1.0",
        "2/3",
        100,
        Floor,
        "0.405465108108164381978013115464",
        Less,
    );
    test(
        "1.0",
        "2/3",
        100,
        Ceiling,
        "0.40546510810816438197801311546468",
        Greater,
    );
    test(
        "1.0",
        "2/3",
        100,
        Down,
        "0.405465108108164381978013115464",
        Less,
    );
    test(
        "1.0",
        "2/3",
        100,
        Up,
        "0.40546510810816438197801311546468",
        Greater,
    );
    test(
        "1.0",
        "2/3",
        100,
        Nearest,
        "0.405465108108164381978013115464",
        Less,
    );
    test("-0.75", "22/7", 1, Floor, "NaN", Equal);
    test("-0.75", "22/7", 1, Ceiling, "NaN", Equal);
    test("-0.75", "22/7", 1, Down, "NaN", Equal);
    test("-0.75", "22/7", 1, Up, "NaN", Equal);
    test("-0.75", "22/7", 1, Nearest, "NaN", Equal);
    test("-0.75", "22/7", 10, Floor, "NaN", Equal);
    test("-0.75", "22/7", 10, Ceiling, "NaN", Equal);
    test("-0.75", "22/7", 10, Down, "NaN", Equal);
    test("-0.75", "22/7", 10, Up, "NaN", Equal);
    test("-0.75", "22/7", 10, Nearest, "NaN", Equal);
    test("-0.75", "22/7", 100, Floor, "NaN", Equal);
    test("-0.75", "22/7", 100, Ceiling, "NaN", Equal);
    test("-0.75", "22/7", 100, Down, "NaN", Equal);
    test("-0.75", "22/7", 100, Up, "NaN", Equal);
    test("-0.75", "22/7", 100, Nearest, "NaN", Equal);
    test("0.5", "-1/2", 10, Exact, "-Infinity", Equal);
}

#[test]
fn test_ln_beta_big_exponent_float_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = ln_beta_big_exponent_float_rational_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, "1.0", Less);
    test("0.5", "1/2", 20, "1.144730", Less);
    test("0.5", "1/2", 53, "1.1447298858494002", Less);
    test(
        "0.5",
        "1/2",
        200,
        "1.144729885849400174143427351353058711647294812915311571513623",
        Greater,
    );
    test("0.75", "1/3", 1, "1.0", Less);
    test("0.75", "1/3", 20, "1.231312", Greater);
    test("0.75", "1/3", 53, "1.2313109369641730", Greater);
    test(
        "0.75",
        "1/3",
        200,
        "1.231310936964172999982767136485181350206873530820223678964226",
        Less,
    );
    test("-2.5", "1/3", 1, "-0.062", Less);
    test("-2.5", "1/3", 20, "-0.056385577", Greater);
    test("-2.5", "1/3", 53, "-0.056385602068326969", Less);
    test(
        "-2.5",
        "1/3",
        200,
        "-0.05638560206832696579682554647660589855742446854406684574256777",
        Greater,
    );
    test("-2.5", "-1/3", 1, "NaN", Equal);
    test("-2.5", "-1/3", 20, "NaN", Equal);
    test("-2.5", "-1/3", 53, "NaN", Equal);
    test("-2.5", "-1/3", 200, "NaN", Equal);
    test("1.0e-30", "1/3", 1, "64.0", Less);
    test("1.0e-30", "1/3", 20, "69.07910", Less);
    test("1.0e-30", "1/3", 53, "69.079151984681758", Less);
    test(
        "1.0e-30",
        "1/3",
        200,
        "69.07915198468176403264562392687916413314130842286573043181646",
        Greater,
    );
    test("3.0", "-1/3", 1, "NaN", Equal);
    test("3.0", "-1/3", 20, "NaN", Equal);
    test("3.0", "-1/3", 53, "NaN", Equal);
    test("3.0", "-1/3", 200, "NaN", Equal);
    test("1.0e30", "-7/3", 1, "NaN", Equal);
    test("1.0e30", "-7/3", 20, "NaN", Equal);
    test("1.0e30", "-7/3", 53, "NaN", Equal);
    test("1.0e30", "-7/3", 200, "NaN", Equal);
    test("0.5", "-1/2", 1, "-Infinity", Equal);
    test("0.5", "-1/2", 20, "-Infinity", Equal);
    test("0.5", "-1/2", 53, "-Infinity", Equal);
    test("0.5", "-1/2", 200, "-Infinity", Equal);
    test("1.0", "2/3", 1, "0.50", Greater);
    test("1.0", "2/3", 20, "0.4054651", Greater);
    test("1.0", "2/3", 53, "0.40546510810816438", Greater);
    test(
        "1.0",
        "2/3",
        200,
        "0.40546510810816438197801311546434913657199042346249419761401430",
        Less,
    );
    test("-0.75", "22/7", 1, "NaN", Equal);
    test("-0.75", "22/7", 20, "NaN", Equal);
    test("-0.75", "22/7", 53, "NaN", Equal);
    test("-0.75", "22/7", 200, "NaN", Equal);
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_beta_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        BigExponentFloat::ln_beta_rational_prec_round(x.clone(), y.clone(), prec, rm),
        BigExponentFloat::ln_beta_rational_prec_round_val_ref(x.clone(), &y, prec, rm),
        BigExponentFloat::ln_beta_rational_prec_round_ref_val(&x, y.clone(), prec, rm),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_beta_rational_prec_all(x: Rational, y: Rational, prec: u64) -> (BigExponentFloat, Ordering) {
    let (z, o) = BigExponentFloat::ln_beta_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        BigExponentFloat::ln_beta_rational_prec(x.clone(), y.clone(), prec),
        BigExponentFloat::ln_beta_rational_prec_val_ref(x.clone(), &y, prec),
        BigExponentFloat::ln_beta_rational_prec_ref_val(&x, y.clone(), prec),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

#[test]
fn test_ln_beta_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = ln_beta_rational_prec_round_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1", "1", 10, Exact, "0.0", Equal);
    test("1/2", "1/2", 1, Floor, "1.0", Less);
    test("1/2", "1/2", 1, Ceiling, "2.0", Greater);
    test("1/2", "1/2", 1, Down, "1.0", Less);
    test("1/2", "1/2", 1, Up, "2.0", Greater);
    test("1/2", "1/2", 1, Nearest, "1.0", Less);
    test("1/2", "1/2", 10, Floor, "1.145", Less);
    test("1/2", "1/2", 10, Ceiling, "1.1465", Greater);
    test("1/2", "1/2", 10, Down, "1.145", Less);
    test("1/2", "1/2", 10, Up, "1.1465", Greater);
    test("1/2", "1/2", 10, Nearest, "1.145", Less);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "1.144729885849400174143427351353",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "1.1447298858494001741434273513544",
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Down,
        "1.144729885849400174143427351353",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Up,
        "1.1447298858494001741434273513544",
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Nearest,
        "1.144729885849400174143427351353",
        Less,
    );
    test("1/3", "2/7", 1, Floor, "1.0", Less);
    test("1/3", "2/7", 1, Ceiling, "2.0", Greater);
    test("1/3", "2/7", 1, Down, "1.0", Less);
    test("1/3", "2/7", 1, Up, "2.0", Greater);
    test("1/3", "2/7", 1, Nearest, "2.0", Greater);
    test("1/3", "2/7", 10, Floor, "1.762", Less);
    test("1/3", "2/7", 10, Ceiling, "1.7637", Greater);
    test("1/3", "2/7", 10, Down, "1.762", Less);
    test("1/3", "2/7", 10, Up, "1.7637", Greater);
    test("1/3", "2/7", 10, Nearest, "1.7637", Greater);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "1.7630050065941380300086029527194",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "1.763005006594138030008602952721",
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Down,
        "1.7630050065941380300086029527194",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Up,
        "1.763005006594138030008602952721",
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Nearest,
        "1.763005006594138030008602952721",
        Greater,
    );
    test("1/3", "2", 1, Floor, "0.50", Less);
    test("1/3", "2", 1, Ceiling, "1.0", Greater);
    test("1/3", "2", 1, Down, "0.50", Less);
    test("1/3", "2", 1, Up, "1.0", Greater);
    test("1/3", "2", 1, Nearest, "1.0", Greater);
    test("1/3", "2", 10, Floor, "0.8105", Less);
    test("1/3", "2", 10, Ceiling, "0.81152", Greater);
    test("1/3", "2", 10, Down, "0.8105", Less);
    test("1/3", "2", 10, Up, "0.81152", Greater);
    test("1/3", "2", 10, Nearest, "0.8105", Less);
    test(
        "1/3",
        "2",
        100,
        Floor,
        "0.810930216216328763956026230929",
        Less,
    );
    test(
        "1/3",
        "2",
        100,
        Ceiling,
        "0.81093021621632876395602623092936",
        Greater,
    );
    test(
        "1/3",
        "2",
        100,
        Down,
        "0.810930216216328763956026230929",
        Less,
    );
    test(
        "1/3",
        "2",
        100,
        Up,
        "0.81093021621632876395602623092936",
        Greater,
    );
    test(
        "1/3",
        "2",
        100,
        Nearest,
        "0.810930216216328763956026230929",
        Less,
    );
    test("-10/3", "2/7", 1, Floor, "-1.0", Less);
    test("-10/3", "2/7", 1, Ceiling, "-0.50", Greater);
    test("-10/3", "2/7", 1, Down, "-0.50", Greater);
    test("-10/3", "2/7", 1, Up, "-1.0", Less);
    test("-10/3", "2/7", 1, Nearest, "-1.0", Less);
    test("-10/3", "2/7", 10, Floor, "-0.98730", Less);
    test("-10/3", "2/7", 10, Ceiling, "-0.9863", Greater);
    test("-10/3", "2/7", 10, Down, "-0.9863", Greater);
    test("-10/3", "2/7", 10, Up, "-0.98730", Less);
    test("-10/3", "2/7", 10, Nearest, "-0.9863", Greater);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "-0.98642894834965570758242811518275",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "-0.9864289483496557075824281151820",
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Down,
        "-0.9864289483496557075824281151820",
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Up,
        "-0.98642894834965570758242811518275",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Nearest,
        "-0.98642894834965570758242811518275",
        Less,
    );
    test("-10/3", "-2/7", 1, Floor, "NaN", Equal);
    test("-10/3", "-2/7", 1, Ceiling, "NaN", Equal);
    test("-10/3", "-2/7", 1, Down, "NaN", Equal);
    test("-10/3", "-2/7", 1, Up, "NaN", Equal);
    test("-10/3", "-2/7", 1, Nearest, "NaN", Equal);
    test("-10/3", "-2/7", 10, Floor, "NaN", Equal);
    test("-10/3", "-2/7", 10, Ceiling, "NaN", Equal);
    test("-10/3", "-2/7", 10, Down, "NaN", Equal);
    test("-10/3", "-2/7", 10, Up, "NaN", Equal);
    test("-10/3", "-2/7", 10, Nearest, "NaN", Equal);
    test("-10/3", "-2/7", 100, Floor, "NaN", Equal);
    test("-10/3", "-2/7", 100, Ceiling, "NaN", Equal);
    test("-10/3", "-2/7", 100, Down, "NaN", Equal);
    test("-10/3", "-2/7", 100, Up, "NaN", Equal);
    test("-10/3", "-2/7", 100, Nearest, "NaN", Equal);
    test("1/3", "-4/3", 1, Floor, "-Infinity", Equal);
    test("1/3", "-4/3", 1, Ceiling, "-Infinity", Equal);
    test("1/3", "-4/3", 1, Down, "-Infinity", Equal);
    test("1/3", "-4/3", 1, Up, "-Infinity", Equal);
    test("1/3", "-4/3", 1, Nearest, "-Infinity", Equal);
    test("1/3", "-4/3", 10, Floor, "-Infinity", Equal);
    test("1/3", "-4/3", 10, Ceiling, "-Infinity", Equal);
    test("1/3", "-4/3", 10, Down, "-Infinity", Equal);
    test("1/3", "-4/3", 10, Up, "-Infinity", Equal);
    test("1/3", "-4/3", 10, Nearest, "-Infinity", Equal);
    test("1/3", "-4/3", 100, Floor, "-Infinity", Equal);
    test("1/3", "-4/3", 100, Ceiling, "-Infinity", Equal);
    test("1/3", "-4/3", 100, Down, "-Infinity", Equal);
    test("1/3", "-4/3", 100, Up, "-Infinity", Equal);
    test("1/3", "-4/3", 100, Nearest, "-Infinity", Equal);
    test("22/7", "100", 1, Floor, "-16.0", Less);
    test("22/7", "100", 1, Ceiling, "-8.0", Greater);
    test("22/7", "100", 1, Down, "-8.0", Greater);
    test("22/7", "100", 1, Up, "-16.0", Less);
    test("22/7", "100", 1, Nearest, "-16.0", Less);
    test("22/7", "100", 10, Floor, "-13.69", Less);
    test("22/7", "100", 10, Ceiling, "-13.672", Greater);
    test("22/7", "100", 10, Down, "-13.672", Greater);
    test("22/7", "100", 10, Up, "-13.69", Less);
    test("22/7", "100", 10, Nearest, "-13.672", Greater);
    test(
        "22/7",
        "100",
        100,
        Floor,
        "-13.67784199168407251226091649326",
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Ceiling,
        "-13.677841991684072512260916493247",
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Down,
        "-13.677841991684072512260916493247",
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Up,
        "-13.67784199168407251226091649326",
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Nearest,
        "-13.677841991684072512260916493247",
        Greater,
    );
    test("1/1000000000000", "1/3", 1, Floor, "16.0", Less);
    test("1/1000000000000", "1/3", 1, Ceiling, "32.0", Greater);
    test("1/1000000000000", "1/3", 1, Down, "16.0", Less);
    test("1/1000000000000", "1/3", 1, Up, "32.0", Greater);
    test("1/1000000000000", "1/3", 1, Nearest, "32.0", Greater);
    test("1/1000000000000", "1/3", 10, Floor, "27.62", Less);
    test("1/1000000000000", "1/3", 10, Ceiling, "27.656", Greater);
    test("1/1000000000000", "1/3", 10, Down, "27.62", Less);
    test("1/1000000000000", "1/3", 10, Up, "27.656", Greater);
    test("1/1000000000000", "1/3", 10, Nearest, "27.62", Less);
    test(
        "1/1000000000000",
        "1/3",
        100,
        Floor,
        "27.6310211159311030263310125043",
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Ceiling,
        "27.631021115931103026331012504367",
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Down,
        "27.6310211159311030263310125043",
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Up,
        "27.631021115931103026331012504367",
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Nearest,
        "27.6310211159311030263310125043",
        Less,
    );
    test("-1/3", "65", 1, Floor, "NaN", Equal);
    test("-1/3", "65", 1, Ceiling, "NaN", Equal);
    test("-1/3", "65", 1, Down, "NaN", Equal);
    test("-1/3", "65", 1, Up, "NaN", Equal);
    test("-1/3", "65", 1, Nearest, "NaN", Equal);
    test("-1/3", "65", 10, Floor, "NaN", Equal);
    test("-1/3", "65", 10, Ceiling, "NaN", Equal);
    test("-1/3", "65", 10, Down, "NaN", Equal);
    test("-1/3", "65", 10, Up, "NaN", Equal);
    test("-1/3", "65", 10, Nearest, "NaN", Equal);
    test("-1/3", "65", 100, Floor, "NaN", Equal);
    test("-1/3", "65", 100, Ceiling, "NaN", Equal);
    test("-1/3", "65", 100, Down, "NaN", Equal);
    test("-1/3", "65", 100, Up, "NaN", Equal);
    test("-1/3", "65", 100, Nearest, "NaN", Equal);
    test("3", "1/3", 1, Floor, "0.50", Less);
    test("3", "1/3", 1, Ceiling, "1.0", Greater);
    test("3", "1/3", 1, Down, "0.50", Less);
    test("3", "1/3", 1, Up, "1.0", Greater);
    test("3", "1/3", 1, Nearest, "0.50", Less);
    test("3", "1/3", 10, Floor, "0.656", Less);
    test("3", "1/3", 10, Ceiling, "0.65723", Greater);
    test("3", "1/3", 10, Down, "0.656", Less);
    test("3", "1/3", 10, Up, "0.65723", Greater);
    test("3", "1/3", 10, Nearest, "0.65723", Greater);
    test(
        "3",
        "1/3",
        100,
        Floor,
        "0.6567795363890704596631508458659",
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Ceiling,
        "0.65677953638907045966315084586673",
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Down,
        "0.6567795363890704596631508458659",
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Up,
        "0.65677953638907045966315084586673",
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Nearest,
        "0.6567795363890704596631508458659",
        Less,
    );
    test("1/3", "2/3", 1, Floor, "1.0", Less);
    test("1/3", "2/3", 1, Ceiling, "2.0", Greater);
    test("1/3", "2/3", 1, Down, "1.0", Less);
    test("1/3", "2/3", 1, Up, "2.0", Greater);
    test("1/3", "2/3", 1, Nearest, "1.0", Less);
    test("1/3", "2/3", 10, Floor, "1.2871", Less);
    test("1/3", "2/3", 10, Ceiling, "1.289", Greater);
    test("1/3", "2/3", 10, Down, "1.2871", Less);
    test("1/3", "2/3", 10, Up, "1.289", Greater);
    test("1/3", "2/3", 10, Nearest, "1.289", Greater);
    test(
        "1/3",
        "2/3",
        100,
        Floor,
        "1.28857092207529063786303685435",
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Ceiling,
        "1.2885709220752906378630368543513",
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Down,
        "1.28857092207529063786303685435",
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Up,
        "1.2885709220752906378630368543513",
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Nearest,
        "1.28857092207529063786303685435",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Floor,
        "8.3e-25",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Ceiling,
        "1.7e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Down,
        "8.3e-25",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Up,
        "1.7e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Nearest,
        "1.7e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Floor,
        "1.645e-24",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Ceiling,
        "1.6463e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Down,
        "1.645e-24",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Up,
        "1.6463e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Nearest,
        "1.645e-24",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Floor,
        "1.644934066846581502405570328361e-24",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Ceiling,
        "1.6449340668465815024055703283622e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Down,
        "1.644934066846581502405570328361e-24",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Up,
        "1.6449340668465815024055703283622e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Nearest,
        "1.6449340668465815024055703283622e-24",
        Greater,
    );
    test("-13/5", "-8/5", 1, Floor, "2.0", Less);
    test("-13/5", "-8/5", 1, Ceiling, "4.0", Greater);
    test("-13/5", "-8/5", 1, Down, "2.0", Less);
    test("-13/5", "-8/5", 1, Up, "4.0", Greater);
    test("-13/5", "-8/5", 1, Nearest, "2.0", Less);
    test("-13/5", "-8/5", 10, Floor, "2.523", Less);
    test("-13/5", "-8/5", 10, Ceiling, "2.5273", Greater);
    test("-13/5", "-8/5", 10, Down, "2.523", Less);
    test("-13/5", "-8/5", 10, Up, "2.5273", Greater);
    test("-13/5", "-8/5", 10, Nearest, "2.5273", Greater);
    test(
        "-13/5",
        "-8/5",
        100,
        Floor,
        "2.527004840835931748007756080875",
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Ceiling,
        "2.5270048408359317480077560808786",
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Down,
        "2.527004840835931748007756080875",
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Up,
        "2.5270048408359317480077560808786",
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Nearest,
        "2.5270048408359317480077560808786",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Floor,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Down,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Up,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Nearest,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Floor,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Down,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Up,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Nearest,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Floor,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Down,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Up,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Nearest,
        "NaN",
        Equal,
    );
    test("1/3", "-4/3", 10, Exact, "-Infinity", Equal);
}

#[test]
fn test_ln_beta_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = ln_beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "1.0", Less);
    test("1/2", "1/2", 20, "1.144730", Less);
    test("1/2", "1/2", 53, "1.1447298858494002", Less);
    test(
        "1/2",
        "1/2",
        200,
        "1.144729885849400174143427351353058711647294812915311571513623",
        Greater,
    );
    test("1/3", "2/7", 1, "2.0", Greater);
    test("1/3", "2/7", 20, "1.763004", Less);
    test("1/3", "2/7", 53, "1.7630050065941381", Greater);
    test(
        "1/3",
        "2/7",
        200,
        "1.7630050065941380300086029527203382253247787072146579111142437",
        Greater,
    );
    test("1/3", "2", 1, "1.0", Greater);
    test("1/3", "2", 20, "0.8109303", Greater);
    test("1/3", "2", 53, "0.81093021621632877", Greater);
    test(
        "1/3",
        "2",
        200,
        "0.81093021621632876395602623092869827314398084692498839522802860",
        Less,
    );
    test("-10/3", "2/7", 1, "-1.0", Less);
    test("-10/3", "2/7", 20, "-0.9864292", Less);
    test("-10/3", "2/7", 53, "-0.98642894834965567", Greater);
    test(
        "-10/3",
        "2/7",
        200,
        "-0.98642894834965570758242811518250012178999432765717051508707850",
        Less,
    );
    test("-10/3", "-2/7", 1, "NaN", Equal);
    test("-10/3", "-2/7", 20, "NaN", Equal);
    test("-10/3", "-2/7", 53, "NaN", Equal);
    test("-10/3", "-2/7", 200, "NaN", Equal);
    test("1/3", "-4/3", 1, "-Infinity", Equal);
    test("1/3", "-4/3", 20, "-Infinity", Equal);
    test("1/3", "-4/3", 53, "-Infinity", Equal);
    test("1/3", "-4/3", 200, "-Infinity", Equal);
    test("22/7", "100", 1, "-16.0", Less);
    test("22/7", "100", 20, "-13.677841", Greater);
    test("22/7", "100", 53, "-13.677841991684073", Less);
    test(
        "22/7",
        "100",
        200,
        "-13.67784199168407251226091649324936687486885093872274238302328",
        Greater,
    );
    test("1/1000000000000", "1/3", 1, "32.0", Greater);
    test("1/1000000000000", "1/3", 20, "27.631012", Less);
    test("1/1000000000000", "1/3", 53, "27.631021115931102", Less);
    test(
        "1/1000000000000",
        "1/3",
        200,
        "27.63102111593110302633101250434323111754993483566758844351033",
        Greater,
    );
    test("-1/3", "65", 1, "NaN", Equal);
    test("-1/3", "65", 20, "NaN", Equal);
    test("-1/3", "65", 53, "NaN", Equal);
    test("-1/3", "65", 200, "NaN", Equal);
    test("3", "1/3", 1, "0.50", Less);
    test("3", "1/3", 20, "0.65677929", Less);
    test("3", "1/3", 53, "0.65677953638907050", Greater);
    test(
        "3",
        "1/3",
        200,
        "0.656779536389070459663150845866220816229886809526131912624013",
        Less,
    );
    test("1/3", "2/3", 1, "1.0", Less);
    test("1/3", "2/3", 20, "1.288570", Less);
    test("1/3", "2/3", 53, "1.2885709220752906", Less);
    test(
        "1/3",
        "2/3",
        200,
        "1.2885709220752906378630368543499724273990496683641920997669554",
        Less,
    );
    test("-1/1000000000000", "1/1000000000001", 1, "1.7e-24", Greater);
    test(
        "-1/1000000000000",
        "1/1000000000001",
        20,
        "1.6449343e-24",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        53,
        "1.6449340668465814e-24",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        200,
        "1.6449340668465815024055703283621396323107503993035356720753150e-24",
        Greater,
    );
    test("-13/5", "-8/5", 1, "2.0", Less);
    test("-13/5", "-8/5", 20, "2.5270042", Less);
    test("-13/5", "-8/5", 53, "2.5270048408359318", Greater);
    test(
        "-13/5",
        "-8/5",
        200,
        "2.5270048408359317480077560808774964158138672908205466856753276",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        20,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        53,
        "NaN",
        Equal,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        200,
        "NaN",
        Equal,
    );
}

#[test]
fn test_ln_beta_special() {
    let test = |s, t, out: &str| {
        let z = ln_beta_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            2,
        )
        .0;
        assert_eq!(z.to_string(), out);
    };
    test("NaN", "NaN", "NaN");
    test("NaN", "Infinity", "NaN");
    test("NaN", "-Infinity", "NaN");
    test("NaN", "0.0", "NaN");
    test("NaN", "1.0", "NaN");
    test("NaN", "2.0", "NaN");
    test("NaN", "-1.0", "NaN");
    test("NaN", "-2.0", "NaN");
    test("NaN", "0.5", "NaN");
    test("NaN", "-0.5", "NaN");
    test("Infinity", "NaN", "NaN");
    test("Infinity", "Infinity", "-Infinity");
    test("Infinity", "-Infinity", "NaN");
    test("Infinity", "0.0", "NaN");
    test("Infinity", "1.0", "-Infinity");
    test("Infinity", "2.0", "-Infinity");
    test("Infinity", "-1.0", "NaN");
    test("Infinity", "-2.0", "NaN");
    test("Infinity", "0.5", "-Infinity");
    test("Infinity", "-0.5", "NaN");
    test("-Infinity", "NaN", "NaN");
    test("-Infinity", "Infinity", "NaN");
    test("-Infinity", "-Infinity", "NaN");
    test("-Infinity", "0.0", "NaN");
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
    test("0.0", "1.0", "Infinity");
    test("0.0", "2.0", "Infinity");
    test("0.0", "-1.0", "NaN");
    test("0.0", "-2.0", "NaN");
    test("0.0", "0.5", "Infinity");
    test("0.0", "-0.5", "Infinity");
    test("1.0", "NaN", "NaN");
    test("1.0", "Infinity", "-Infinity");
    test("1.0", "-Infinity", "NaN");
    test("1.0", "0.0", "Infinity");
    test("1.0", "1.0", "0.0");
    test("1.0", "2.0", "-0.75");
    test("1.0", "-1.0", "NaN");
    test("1.0", "-2.0", "NaN");
    test("1.0", "0.5", "0.75");
    test("1.0", "-0.5", "NaN");
    test("2.0", "NaN", "NaN");
    test("2.0", "Infinity", "-Infinity");
    test("2.0", "-Infinity", "NaN");
    test("2.0", "0.0", "Infinity");
    test("2.0", "1.0", "-0.75");
    test("2.0", "2.0", "-2.0");
    test("2.0", "-1.0", "NaN");
    test("2.0", "-2.0", "NaN");
    test("2.0", "0.5", "0.25");
    test("2.0", "-0.5", "NaN");
    test("-1.0", "NaN", "NaN");
    test("-1.0", "Infinity", "NaN");
    test("-1.0", "-Infinity", "NaN");
    test("-1.0", "0.0", "NaN");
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
    test("-2.0", "1.0", "NaN");
    test("-2.0", "2.0", "NaN");
    test("-2.0", "-1.0", "NaN");
    test("-2.0", "-2.0", "NaN");
    test("-2.0", "0.5", "NaN");
    test("-2.0", "-0.5", "NaN");
    test("0.5", "NaN", "NaN");
    test("0.5", "Infinity", "-Infinity");
    test("0.5", "-Infinity", "NaN");
    test("0.5", "0.0", "Infinity");
    test("0.5", "1.0", "0.75");
    test("0.5", "2.0", "0.25");
    test("0.5", "-1.0", "NaN");
    test("0.5", "-2.0", "NaN");
    test("0.5", "0.5", "1.0");
    test("0.5", "-0.5", "-Infinity");
    test("-0.5", "NaN", "NaN");
    test("-0.5", "Infinity", "NaN");
    test("-0.5", "-Infinity", "NaN");
    test("-0.5", "0.0", "Infinity");
    test("-0.5", "1.0", "NaN");
    test("-0.5", "2.0", "NaN");
    test("-0.5", "-1.0", "NaN");
    test("-0.5", "-2.0", "NaN");
    test("-0.5", "0.5", "-Infinity");
    test("-0.5", "-0.5", "-Infinity");
}

#[test]
fn test_ln_beta_big_exponent_float_rational_special() {
    let test = |s, t, out: &str| {
        let z = ln_beta_big_exponent_float_rational_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        )
        .0;
        assert_eq!(z.to_string(), out);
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
    test("Infinity", "1", "-Infinity");
    test("Infinity", "2", "-Infinity");
    test("Infinity", "-1", "NaN");
    test("Infinity", "-2", "NaN");
    test("Infinity", "1/2", "-Infinity");
    test("Infinity", "-1/2", "NaN");
    test("Infinity", "1/3", "-Infinity");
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
    test("1.0", "0", "Infinity");
    test("1.0", "1", "0.0");
    test("1.0", "2", "-0.75");
    test("1.0", "-1", "NaN");
    test("1.0", "-2", "NaN");
    test("1.0", "1/2", "0.75");
    test("1.0", "-1/2", "NaN");
    test("1.0", "1/3", "1.0");
    test("1.0", "-1/3", "NaN");
    test("2.0", "0", "Infinity");
    test("2.0", "1", "-0.75");
    test("2.0", "2", "-2.0");
    test("2.0", "-1", "NaN");
    test("2.0", "-2", "NaN");
    test("2.0", "1/2", "0.25");
    test("2.0", "-1/2", "NaN");
    test("2.0", "1/3", "0.75");
    test("2.0", "-1/3", "NaN");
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
    test("0.5", "1", "0.75");
    test("0.5", "2", "0.25");
    test("0.5", "-1", "NaN");
    test("0.5", "-2", "NaN");
    test("0.5", "1/2", "1.0");
    test("0.5", "-1/2", "-Infinity");
    test("0.5", "1/3", "1.5");
    test("0.5", "-1/3", "NaN");
    test("-0.5", "0", "Infinity");
    test("-0.5", "1", "NaN");
    test("-0.5", "2", "NaN");
    test("-0.5", "-1", "NaN");
    test("-0.5", "-2", "NaN");
    test("-0.5", "1/2", "-Infinity");
    test("-0.5", "-1/2", "-Infinity");
    test("-0.5", "1/3", "0.38");
    test("-0.5", "-1/3", "NaN");
}

#[test]
fn test_ln_beta_rational_special() {
    let test = |s, t, out: &str| {
        let z = ln_beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        )
        .0;
        assert_eq!(z.to_string(), out);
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
    test("1", "1", "0.0");
    test("1", "2", "-0.75");
    test("1", "-1", "NaN");
    test("1", "-2", "NaN");
    test("1", "1/2", "0.75");
    test("1", "-1/2", "NaN");
    test("1", "1/3", "1.0");
    test("1", "-1/3", "NaN");
    test("2", "0", "Infinity");
    test("2", "1", "-0.75");
    test("2", "2", "-2.0");
    test("2", "-1", "NaN");
    test("2", "-2", "NaN");
    test("2", "1/2", "0.25");
    test("2", "-1/2", "NaN");
    test("2", "1/3", "0.75");
    test("2", "-1/3", "NaN");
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
    test("1/2", "1", "0.75");
    test("1/2", "2", "0.25");
    test("1/2", "-1", "NaN");
    test("1/2", "-2", "NaN");
    test("1/2", "1/2", "1.0");
    test("1/2", "-1/2", "-Infinity");
    test("1/2", "1/3", "1.5");
    test("1/2", "-1/3", "NaN");
    test("-1/2", "0", "Infinity");
    test("-1/2", "1", "NaN");
    test("-1/2", "2", "NaN");
    test("-1/2", "-1", "NaN");
    test("-1/2", "-2", "NaN");
    test("-1/2", "1/2", "-Infinity");
    test("-1/2", "-1/2", "-Infinity");
    test("-1/2", "1/3", "0.38");
    test("-1/2", "-1/3", "NaN");
    test("1/3", "0", "Infinity");
    test("1/3", "1", "1.0");
    test("1/3", "2", "0.75");
    test("1/3", "-1", "NaN");
    test("1/3", "-2", "NaN");
    test("1/3", "1/2", "1.5");
    test("1/3", "-1/2", "0.38");
    test("1/3", "1/3", "1.5");
    test("1/3", "-1/3", "-Infinity");
    test("-1/3", "0", "Infinity");
    test("-1/3", "1", "NaN");
    test("-1/3", "2", "NaN");
    test("-1/3", "-1", "NaN");
    test("-1/3", "-2", "NaN");
    test("-1/3", "1/2", "NaN");
    test("-1/3", "-1/2", "NaN");
    test("-1/3", "1/3", "-Infinity");
    test("-1/3", "-1/3", "NaN");
}

// Arguments with very large or very small exponents, or whose beta function is extremely close to a
// number with few bits
#[test]
fn test_ln_beta_extreme() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let y = BigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o) = ln_beta_prec_round_all(x, y, 20, rm);
        // The oracles take too much time and memory if an exponent is very large, or tiny.
        if ![s, t]
            .iter()
            .any(|x| x.contains("E-10000000") || x.contains("E+10000000"))
        {
            oracle_row!(
                "flint",
                "arf_beta",
                "({:#x}).ln_beta_prec_round({:#x}, 20, {rm}) = ({z:#x}, {o:?})",
                BigExponentFloat::from_string_base(16, s).unwrap(),
                BigExponentFloat::from_string_base(16, t).unwrap()
            );
            oracle_row!(
                "azurite",
                "az_big_exponent_float_ln_beta",
                "({:#x}).ln_beta_prec_round({:#x}, 20, {rm}) = ({z:#x}, {o:?})",
                BigExponentFloat::from_string_base(16, s).unwrap(),
                BigExponentFloat::from_string_base(16, t).unwrap()
            );
        }
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Floor,
        "-Infinity",
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Ceiling,
        "-Infinity",
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Nearest,
        "-Infinity",
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Floor,
        "115.424",
        Less,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Ceiling,
        "115.426",
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Nearest,
        "115.424",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Floor,
        "-b.be0cE+18",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Ceiling,
        "-b.be0bE+18",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Nearest,
        "-b.be0cE+18",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Floor,
        "-1.19d12E+19",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Ceiling,
        "-1.19d1E+19",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Nearest,
        "-1.19d12E+19",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Floor,
        "-2.ef83E+18",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Ceiling,
        "-2.ef82cE+18",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Nearest,
        "-2.ef83E+18",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Floor,
        "-1.9afbcE+20",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Ceiling,
        "-1.9afbaE+20",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Nearest,
        "-1.9afbaE+20",
        Greater,
    );
    test("1.0E+10000000000000000000000", "-0.8", Floor, "NaN", Equal);
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Nearest,
        "NaN",
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Floor,
        "1.314d2E+19",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Ceiling,
        "1.314d4E+19",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Nearest,
        "1.314d4E+19",
        Greater,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Floor,
        "5.df058E+18",
        Less,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        Greater,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Nearest,
        "5.df06E+18",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Floor,
        "-1.d5b1eE+49",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Ceiling,
        "-1.d5b1cE+49",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Nearest,
        "-1.d5b1eE+49",
        Less,
    );
    test("1.0E+10000000000000000000000", "-40.4", Floor, "NaN", Equal);
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Nearest,
        "NaN",
        Equal,
    );
    test("1.0E+5", "1.0E+5", Floor, "-162e4a.0", Less);
    test("1.0E+5", "1.0E+5", Ceiling, "-162e48.0", Greater);
    test("1.0E+5", "1.0E+5", Nearest, "-162e48.0", Greater);
    test("1.0E+30", "1.0E+30", Floor, "-1.62e44E+30", Less);
    test("1.0E+30", "1.0E+30", Ceiling, "-1.62e42E+30", Greater);
    test("1.0E+30", "1.0E+30", Nearest, "-1.62e42E+30", Greater);
    test("1.0E+17", "1.0E+16", Floor, "-3.cd9fE+16", Less);
    test("1.0E+17", "1.0E+16", Ceiling, "-3.cd9ecE+16", Greater);
    test("1.0E+17", "1.0E+16", Nearest, "-3.cd9fE+16", Less);
    test("-10000000000000000000000000.8", "3.4", Floor, "NaN", Equal);
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Nearest,
        "NaN",
        Equal,
    );
    test("-10000000000000000000000000.8", "-3.4", Floor, "NaN", Equal);
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-10000000000000000000000000.8",
        "-3.4",
        Nearest,
        "NaN",
        Equal,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Floor,
        "NaN",
        Equal,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Nearest,
        "NaN",
        Equal,
    );
    test("1.0E+20", "1.8", Floor, "-53.4c68", Less);
    test("1.0E+20", "1.8", Ceiling, "-53.4c6", Greater);
    test("1.0E+20", "1.8", Nearest, "-53.4c68", Less);
    test("1.0E+20", "-1.8", Floor, "54.09a", Less);
    test("1.0E+20", "-1.8", Ceiling, "54.09a8", Greater);
    test("1.0E+20", "-1.8", Nearest, "54.09a8", Greater);
    test("1.0E+20", "1000.0", Floor, "-30228.4", Less);
    test("1.0E+20", "1000.0", Ceiling, "-30228.0", Greater);
    test("1.0E+20", "1000.0", Nearest, "-30228.4", Less);
    test("1.0E+10", "3.0E+10", Floor, "-2.3fd5E+10", Less);
    test("1.0E+10", "3.0E+10", Ceiling, "-2.3fd4cE+10", Greater);
    test("1.0E+10", "3.0E+10", Nearest, "-2.3fd4cE+10", Greater);
    test("1.0E+18", "1.0E+18", Floor, "-1.62e44E+18", Less);
    test("1.0E+18", "1.0E+18", Ceiling, "-1.62e42E+18", Greater);
    test("1.0E+18", "1.0E+18", Nearest, "-1.62e42E+18", Greater);
    test("-1.0E-20", "0.8", Floor, "NaN", Equal);
    test("-1.0E-20", "0.8", Ceiling, "NaN", Equal);
    test("-1.0E-20", "0.8", Nearest, "NaN", Equal);
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "NaN",
        Equal,
    );
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "NaN",
        Equal,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "22a.848",
        Less,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "22a.84c",
        Greater,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "22a.848",
        Less,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "37.73a4",
        Less,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Ceiling,
        "37.73a8",
        Greater,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "37.73a8",
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Floor,
        "53.2d78",
        Less,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Ceiling,
        "53.2d8",
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Nearest,
        "53.2d78",
        Less,
    );
    test("1.00000000000001E+300", "3C.0", Floor, "-c23a.2", Less);
    test("1.00000000000001E+300", "3C.0", Ceiling, "-c23a.1", Greater);
    test("1.00000000000001E+300", "3C.0", Nearest, "-c23a.1", Greater);
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Floor,
        "19.a57c",
        Less,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Ceiling,
        "19.a57e",
        Greater,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Nearest,
        "19.a57e",
        Greater,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Floor,
        "NaN",
        Equal,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Ceiling,
        "NaN",
        Equal,
    );
    test(
        "-7.FFFF80AD7646E60DF684B0158E-10",
        "1.0E+250",
        Nearest,
        "NaN",
        Equal,
    );
}

#[test]
#[should_panic]
fn ln_beta_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn ln_beta_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_beta_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn ln_beta_big_exponent_float_rational_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_beta_big_exponent_float_rational_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn ln_beta_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_beta_rational_prec_ref_ref(&x, &y, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_prec_round_helper(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) {
    let (z, o) = ln_beta_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the function is symmetric
    let (z_alt, o_alt) = y.ln_beta_prec_round_ref_ref(&x, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&z_alt),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o_alt, o);

    // - the result agrees with ln|B(x, y)|, but is NaN if B(x, y) is negative
    if !(z.is_nan() && rm == Exact) {
        let (z_alt, sign, o_alt) = x.ln_abs_beta_prec_round_ref_ref(&y, prec, rm);
        if sign || z.is_infinite() {
            assert_eq!(
                ComparableBigExponentFloatRef(&z_alt),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        } else {
            assert!(z.is_nan());
            assert_eq!(o, Equal);
        }
    }
}

#[test]
fn ln_beta_prec_round_properties() {
    big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| ln_beta_prec_round_helper(x, y, prec, rm));
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_big_exponent_float_rational_prec_round_helper(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) {
    let (z, o) = ln_beta_big_exponent_float_rational_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the result agrees with ln|B(x, y)|, but is NaN if B(x, y) is negative
    if !(z.is_nan() && rm == Exact) {
        let (z_alt, sign, o_alt) =
            x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
        if sign || z.is_infinite() {
            assert_eq!(
                ComparableBigExponentFloatRef(&z_alt),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        } else {
            assert!(z.is_nan());
            assert_eq!(o, Equal);
        }
    }
}

#[test]
fn ln_beta_big_exponent_float_rational_prec_round_properties() {
    big_exponent_float_rational_ln_beta_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        ln_beta_big_exponent_float_rational_prec_round_helper(x, y, prec, rm);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn ln_beta_rational_prec_round_helper(x: Rational, y: Rational, prec: u64, rm: RoundingMode) {
    let (z, o) = ln_beta_rational_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the function is symmetric
    let (z_alt, o_alt) = BigExponentFloat::ln_beta_rational_prec_round_ref_ref(&y, &x, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&z_alt),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o_alt, o);

    // - the result agrees with ln|B(x, y)|, but is NaN if B(x, y) is negative
    if !(z.is_nan() && rm == Exact) {
        let (z_alt, sign, o_alt) =
            BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
        if sign || z.is_infinite() {
            assert_eq!(
                ComparableBigExponentFloatRef(&z_alt),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        } else {
            assert!(z.is_nan());
            assert_eq!(o, Equal);
        }
    }
}

#[test]
fn ln_beta_rational_prec_round_properties() {
    rational_rational_ln_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| ln_beta_rational_prec_round_helper(x, y, prec, rm));
}

#[test]
fn ln_beta_prec_properties() {
    big_exponent_float_pair_beta_prec_gen().test_properties(|(x, y, prec)| {
        let (z, o) = ln_beta_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.ln_beta_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_beta_big_exponent_float_rational_prec_properties() {
    big_exponent_float_rational_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, o) = ln_beta_big_exponent_float_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.ln_beta_big_exponent_float_rational_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_beta_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, o) = ln_beta_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = BigExponentFloat::ln_beta_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

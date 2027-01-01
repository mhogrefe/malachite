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
fn ln_abs_beta_prec_round_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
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
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_prec_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
) -> (BigExponentFloat, bool, Ordering) {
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
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

#[test]
fn test_ln_abs_beta_prec_round() {
    let test = |s, t, prec, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_prec_round_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1.0", "1.0", 10, Exact, "0.0", true, Equal);
    test("0.5", "0.5", 1, Floor, "1.0", true, Less);
    test("0.5", "0.5", 1, Ceiling, "2.0", true, Greater);
    test("0.5", "0.5", 1, Down, "1.0", true, Less);
    test("0.5", "0.5", 1, Up, "2.0", true, Greater);
    test("0.5", "0.5", 1, Nearest, "1.0", true, Less);
    test("0.5", "0.5", 10, Floor, "1.145", true, Less);
    test("0.5", "0.5", 10, Ceiling, "1.1465", true, Greater);
    test("0.5", "0.5", 10, Down, "1.145", true, Less);
    test("0.5", "0.5", 10, Up, "1.1465", true, Greater);
    test("0.5", "0.5", 10, Nearest, "1.145", true, Less);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "1.1447298858494001741434273513544",
        true,
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Down,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Up,
        "1.1447298858494001741434273513544",
        true,
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Nearest,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test("1.0", "3.0", 1, Floor, "-2.0", true, Less);
    test("1.0", "3.0", 1, Ceiling, "-1.0", true, Greater);
    test("1.0", "3.0", 1, Down, "-1.0", true, Greater);
    test("1.0", "3.0", 1, Up, "-2.0", true, Less);
    test("1.0", "3.0", 1, Nearest, "-1.0", true, Greater);
    test("1.0", "3.0", 10, Floor, "-1.0996", true, Less);
    test("1.0", "3.0", 10, Ceiling, "-1.098", true, Greater);
    test("1.0", "3.0", 10, Down, "-1.098", true, Greater);
    test("1.0", "3.0", 10, Up, "-1.0996", true, Less);
    test("1.0", "3.0", 10, Nearest, "-1.098", true, Greater);
    test(
        "1.0",
        "3.0",
        100,
        Floor,
        "-1.0986122886681096913952452369238",
        true,
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Ceiling,
        "-1.098612288668109691395245236922",
        true,
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Down,
        "-1.098612288668109691395245236922",
        true,
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Up,
        "-1.0986122886681096913952452369238",
        true,
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Nearest,
        "-1.098612288668109691395245236922",
        true,
        Greater,
    );
    test("-0.5", "2.0", 1, Floor, "1.0", false, Less);
    test("-0.5", "2.0", 1, Ceiling, "2.0", false, Greater);
    test("-0.5", "2.0", 1, Down, "1.0", false, Less);
    test("-0.5", "2.0", 1, Up, "2.0", false, Greater);
    test("-0.5", "2.0", 1, Nearest, "1.0", false, Less);
    test("-0.5", "2.0", 10, Floor, "1.3848", false, Less);
    test("-0.5", "2.0", 10, Ceiling, "1.387", false, Greater);
    test("-0.5", "2.0", 10, Down, "1.3848", false, Less);
    test("-0.5", "2.0", 10, Up, "1.387", false, Greater);
    test("-0.5", "2.0", 10, Nearest, "1.387", false, Greater);
    test(
        "-0.5",
        "2.0",
        100,
        Floor,
        "1.3862943611198906188344642429",
        false,
        Less,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Ceiling,
        "1.3862943611198906188344642429175",
        false,
        Greater,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Down,
        "1.3862943611198906188344642429",
        false,
        Less,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Up,
        "1.3862943611198906188344642429175",
        false,
        Greater,
    );
    test(
        "-0.5",
        "2.0",
        100,
        Nearest,
        "1.3862943611198906188344642429",
        false,
        Less,
    );
    test("2.0", "3.0", 1, Floor, "-4.0", true, Less);
    test("2.0", "3.0", 1, Ceiling, "-2.0", true, Greater);
    test("2.0", "3.0", 1, Down, "-2.0", true, Greater);
    test("2.0", "3.0", 1, Up, "-4.0", true, Less);
    test("2.0", "3.0", 1, Nearest, "-2.0", true, Greater);
    test("2.0", "3.0", 10, Floor, "-2.4883", true, Less);
    test("2.0", "3.0", 10, Ceiling, "-2.484", true, Greater);
    test("2.0", "3.0", 10, Down, "-2.484", true, Greater);
    test("2.0", "3.0", 10, Up, "-2.4883", true, Less);
    test("2.0", "3.0", 10, Nearest, "-2.484", true, Greater);
    test(
        "2.0",
        "3.0",
        100,
        Floor,
        "-2.4849066497880003102297094798414",
        true,
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Ceiling,
        "-2.484906649788000310229709479838",
        true,
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Down,
        "-2.484906649788000310229709479838",
        true,
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Up,
        "-2.4849066497880003102297094798414",
        true,
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Nearest,
        "-2.484906649788000310229709479838",
        true,
        Greater,
    );
    test("10.0", "0.25", 1, Floor, "0.50", true, Less);
    test("10.0", "0.25", 1, Ceiling, "1.0", true, Greater);
    test("10.0", "0.25", 1, Down, "0.50", true, Less);
    test("10.0", "0.25", 1, Up, "1.0", true, Greater);
    test("10.0", "0.25", 1, Nearest, "0.50", true, Less);
    test("10.0", "0.25", 10, Floor, "0.72168", true, Less);
    test("10.0", "0.25", 10, Ceiling, "0.7227", true, Greater);
    test("10.0", "0.25", 10, Down, "0.72168", true, Less);
    test("10.0", "0.25", 10, Up, "0.7227", true, Greater);
    test("10.0", "0.25", 10, Nearest, "0.72168", true, Less);
    test(
        "10.0",
        "0.25",
        100,
        Floor,
        "0.72182633330350077314741527212141",
        true,
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Ceiling,
        "0.7218263333035007731474152721222",
        true,
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Down,
        "0.72182633330350077314741527212141",
        true,
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Up,
        "0.7218263333035007731474152721222",
        true,
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Nearest,
        "0.72182633330350077314741527212141",
        true,
        Less,
    );
    test("0.75", "-2.25", 1, Floor, "-0.12", false, Less);
    test("0.75", "-2.25", 1, Ceiling, "-0.062", false, Greater);
    test("0.75", "-2.25", 1, Down, "-0.062", false, Greater);
    test("0.75", "-2.25", 1, Up, "-0.12", false, Less);
    test("0.75", "-2.25", 1, Nearest, "-0.12", false, Less);
    test("0.75", "-2.25", 10, Floor, "-0.1013", false, Less);
    test("0.75", "-2.25", 10, Ceiling, "-0.10120", false, Greater);
    test("0.75", "-2.25", 10, Down, "-0.10120", false, Greater);
    test("0.75", "-2.25", 10, Up, "-0.1013", false, Less);
    test("0.75", "-2.25", 10, Nearest, "-0.1013", false, Less);
    test(
        "0.75",
        "-2.25",
        100,
        Floor,
        "-0.10126451892453817243592381626768",
        false,
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Ceiling,
        "-0.1012645189245381724359238162676",
        false,
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Down,
        "-0.1012645189245381724359238162676",
        false,
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Up,
        "-0.10126451892453817243592381626768",
        false,
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Nearest,
        "-0.10126451892453817243592381626768",
        false,
        Less,
    );
    test("-0.75", "-2.5", 1, Floor, "2.0", true, Less);
    test("-0.75", "-2.5", 1, Ceiling, "4.0", true, Greater);
    test("-0.75", "-2.5", 1, Down, "2.0", true, Less);
    test("-0.75", "-2.5", 1, Up, "4.0", true, Greater);
    test("-0.75", "-2.5", 1, Nearest, "2.0", true, Less);
    test("-0.75", "-2.5", 10, Floor, "2.141", true, Less);
    test("-0.75", "-2.5", 10, Ceiling, "2.1445", true, Greater);
    test("-0.75", "-2.5", 10, Down, "2.141", true, Less);
    test("-0.75", "-2.5", 10, Up, "2.1445", true, Greater);
    test("-0.75", "-2.5", 10, Nearest, "2.1445", true, Greater);
    test(
        "-0.75",
        "-2.5",
        100,
        Floor,
        "2.142614331973182980762682221222",
        true,
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Ceiling,
        "2.1426143319731829807626822212252",
        true,
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Down,
        "2.142614331973182980762682221222",
        true,
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Up,
        "2.1426143319731829807626822212252",
        true,
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Nearest,
        "2.1426143319731829807626822212252",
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
    test("100.0", "200.0", 1, Floor, "-2.6e2", true, Less);
    test("100.0", "200.0", 1, Ceiling, "-1.3e2", true, Greater);
    test("100.0", "200.0", 1, Down, "-1.3e2", true, Greater);
    test("100.0", "200.0", 1, Up, "-2.6e2", true, Less);
    test("100.0", "200.0", 1, Nearest, "-2.6e2", true, Less);
    test("100.0", "200.0", 10, Floor, "-192.25", true, Less);
    test("100.0", "200.0", 10, Ceiling, "-1.9e2", true, Greater);
    test("100.0", "200.0", 10, Down, "-1.9e2", true, Greater);
    test("100.0", "200.0", 10, Up, "-192.25", true, Less);
    test("100.0", "200.0", 10, Nearest, "-192.25", true, Less);
    test(
        "100.0",
        "200.0",
        100,
        Floor,
        "-192.1341922749789518930798544282",
        true,
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Ceiling,
        "-192.13419227497895189307985442796",
        true,
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Down,
        "-192.13419227497895189307985442796",
        true,
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Up,
        "-192.1341922749789518930798544282",
        true,
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Nearest,
        "-192.1341922749789518930798544282",
        true,
        Less,
    );
    test("0.125", "65.0", 1, Floor, "1.0", true, Less);
    test("0.125", "65.0", 1, Ceiling, "2.0", true, Greater);
    test("0.125", "65.0", 1, Down, "1.0", true, Less);
    test("0.125", "65.0", 1, Up, "2.0", true, Greater);
    test("0.125", "65.0", 1, Nearest, "1.0", true, Less);
    test("0.125", "65.0", 10, Floor, "1.4980", true, Less);
    test("0.125", "65.0", 10, Ceiling, "1.5", true, Greater);
    test("0.125", "65.0", 10, Down, "1.4980", true, Less);
    test("0.125", "65.0", 10, Up, "1.5", true, Greater);
    test("0.125", "65.0", 10, Nearest, "1.4980", true, Less);
    test(
        "0.125",
        "65.0",
        100,
        Floor,
        "1.498462909263346604419151599207",
        true,
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Ceiling,
        "1.4984629092633466044191515992087",
        true,
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Down,
        "1.498462909263346604419151599207",
        true,
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Up,
        "1.4984629092633466044191515992087",
        true,
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Nearest,
        "1.498462909263346604419151599207",
        true,
        Less,
    );
    test("1.0e-30", "0.5", 1, Floor, "64.0", true, Less);
    test("1.0e-30", "0.5", 1, Ceiling, "1.3e2", true, Greater);
    test("1.0e-30", "0.5", 1, Down, "64.0", true, Less);
    test("1.0e-30", "0.5", 1, Up, "1.3e2", true, Greater);
    test("1.0e-30", "0.5", 1, Nearest, "64.0", true, Less);
    test("1.0e-30", "0.5", 10, Floor, "69.00", true, Less);
    test("1.0e-30", "0.5", 10, Ceiling, "69.125", true, Greater);
    test("1.0e-30", "0.5", 10, Down, "69.00", true, Less);
    test("1.0e-30", "0.5", 10, Up, "69.125", true, Greater);
    test("1.0e-30", "0.5", 10, Nearest, "69.125", true, Greater);
    test(
        "1.0e-30",
        "0.5",
        100,
        Floor,
        "69.079151984681764032645623926807",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Ceiling,
        "69.07915198468176403264562392691",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Down,
        "69.079151984681764032645623926807",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Up,
        "69.07915198468176403264562392691",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Nearest,
        "69.07915198468176403264562392691",
        true,
        Greater,
    );
    test("1.0e30", "2.5", 1, Floor, "-2.6e2", true, Less);
    test("1.0e30", "2.5", 1, Ceiling, "-1.3e2", true, Greater);
    test("1.0e30", "2.5", 1, Down, "-1.3e2", true, Greater);
    test("1.0e30", "2.5", 1, Up, "-2.6e2", true, Less);
    test("1.0e30", "2.5", 1, Nearest, "-1.3e2", true, Greater);
    test("1.0e30", "2.5", 10, Floor, "-172.5", true, Less);
    test("1.0e30", "2.5", 10, Ceiling, "-172.25", true, Greater);
    test("1.0e30", "2.5", 10, Down, "-172.25", true, Greater);
    test("1.0e30", "2.5", 10, Up, "-172.5", true, Less);
    test("1.0e30", "2.5", 10, Nearest, "-172.5", true, Less);
    test(
        "1.0e30",
        "2.5",
        100,
        Floor,
        "-172.4098379018175139070844692368",
        true,
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Ceiling,
        "-172.40983790181751390708446923657",
        true,
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Down,
        "-172.40983790181751390708446923657",
        true,
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Up,
        "-172.4098379018175139070844692368",
        true,
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Nearest,
        "-172.40983790181751390708446923657",
        true,
        Greater,
    );
    test("-1000.5", "3.25", 1, Floor, "-32.0", false, Less);
    test("-1000.5", "3.25", 1, Ceiling, "-16.0", false, Greater);
    test("-1000.5", "3.25", 1, Down, "-16.0", false, Greater);
    test("-1000.5", "3.25", 1, Up, "-32.0", false, Less);
    test("-1000.5", "3.25", 1, Nearest, "-16.0", false, Greater);
    test("-1000.5", "3.25", 10, Floor, "-21.88", false, Less);
    test("-1000.5", "3.25", 10, Ceiling, "-21.844", false, Greater);
    test("-1000.5", "3.25", 10, Down, "-21.844", false, Greater);
    test("-1000.5", "3.25", 10, Up, "-21.88", false, Less);
    test("-1000.5", "3.25", 10, Nearest, "-21.844", false, Greater);
    test(
        "-1000.5",
        "3.25",
        100,
        Floor,
        "-21.85894313429011069155314004476",
        false,
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Ceiling,
        "-21.858943134290110691553140044739",
        false,
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Down,
        "-21.858943134290110691553140044739",
        false,
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Up,
        "-21.85894313429011069155314004476",
        false,
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Nearest,
        "-21.858943134290110691553140044739",
        false,
        Greater,
    );
    test("-0.5", "100.0", 1, Floor, "2.0", false, Less);
    test("-0.5", "100.0", 1, Ceiling, "4.0", false, Greater);
    test("-0.5", "100.0", 1, Down, "2.0", false, Less);
    test("-0.5", "100.0", 1, Up, "4.0", false, Greater);
    test("-0.5", "100.0", 1, Nearest, "4.0", false, Greater);
    test("-0.5", "100.0", 10, Floor, "3.56", false, Less);
    test("-0.5", "100.0", 10, Ceiling, "3.5664", false, Greater);
    test("-0.5", "100.0", 10, Down, "3.56", false, Less);
    test("-0.5", "100.0", 10, Up, "3.5664", false, Greater);
    test("-0.5", "100.0", 10, Nearest, "3.56", false, Less);
    test(
        "-0.5",
        "100.0",
        100,
        Floor,
        "3.5643346694469697032739327253090",
        false,
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Ceiling,
        "3.564334669446969703273932725312",
        false,
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Down,
        "3.5643346694469697032739327253090",
        false,
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Up,
        "3.564334669446969703273932725312",
        false,
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Nearest,
        "3.564334669446969703273932725312",
        false,
        Greater,
    );
    test("-13.625", "2.4375", 1, Floor, "-8.0", true, Less);
    test("-13.625", "2.4375", 1, Ceiling, "-4.0", true, Greater);
    test("-13.625", "2.4375", 1, Down, "-4.0", true, Greater);
    test("-13.625", "2.4375", 1, Up, "-8.0", true, Less);
    test("-13.625", "2.4375", 1, Nearest, "-8.0", true, Less);
    test("-13.625", "2.4375", 10, Floor, "-6.50", true, Less);
    test("-13.625", "2.4375", 10, Ceiling, "-6.4922", true, Greater);
    test("-13.625", "2.4375", 10, Down, "-6.4922", true, Greater);
    test("-13.625", "2.4375", 10, Up, "-6.50", true, Less);
    test("-13.625", "2.4375", 10, Nearest, "-6.50", true, Less);
    test(
        "-13.625",
        "2.4375",
        100,
        Floor,
        "-6.498288034234580459245904960158",
        true,
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Ceiling,
        "-6.4982880342345804592459049601516",
        true,
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Down,
        "-6.4982880342345804592459049601516",
        true,
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Up,
        "-6.498288034234580459245904960158",
        true,
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Nearest,
        "-6.498288034234580459245904960158",
        true,
        Less,
    );
    test("-13.625", "-2.5625", 1, Floor, "4.0", true, Less);
    test("-13.625", "-2.5625", 1, Ceiling, "8.0", true, Greater);
    test("-13.625", "-2.5625", 1, Down, "4.0", true, Less);
    test("-13.625", "-2.5625", 1, Up, "8.0", true, Greater);
    test("-13.625", "-2.5625", 1, Nearest, "8.0", true, Greater);
    test("-13.625", "-2.5625", 10, Floor, "6.3828", true, Less);
    test("-13.625", "-2.5625", 10, Ceiling, "6.391", true, Greater);
    test("-13.625", "-2.5625", 10, Down, "6.3828", true, Less);
    test("-13.625", "-2.5625", 10, Up, "6.391", true, Greater);
    test("-13.625", "-2.5625", 10, Nearest, "6.391", true, Greater);
    test(
        "-13.625",
        "-2.5625",
        100,
        Floor,
        "6.3903323464335307882377214043444",
        true,
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Ceiling,
        "6.390332346433530788237721404351",
        true,
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Down,
        "6.3903323464335307882377214043444",
        true,
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Up,
        "6.390332346433530788237721404351",
        true,
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Nearest,
        "6.3903323464335307882377214043444",
        true,
        Less,
    );
    test("-1.5", "0.5", 10, Exact, "-Infinity", true, Equal);
}

#[test]
fn test_ln_abs_beta_prec() {
    let test = |s, t, prec, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "1.0", true, Less);
    test("0.5", "0.5", 20, "1.144730", true, Less);
    test("0.5", "0.5", 53, "1.1447298858494002", true, Less);
    test(
        "0.5",
        "0.5",
        200,
        "1.144729885849400174143427351353058711647294812915311571513623",
        true,
        Greater,
    );
    test("1.0", "3.0", 1, "-1.0", true, Greater);
    test("1.0", "3.0", 20, "-1.0986118", true, Greater);
    test("1.0", "3.0", 53, "-1.0986122886681098", true, Less);
    test(
        "1.0",
        "3.0",
        200,
        "-1.0986122886681096913952452369225257046474905578227494517346946",
        true,
        Less,
    );
    test("-0.5", "2.0", 1, "1.0", false, Less);
    test("-0.5", "2.0", 20, "1.3862934", false, Less);
    test("-0.5", "2.0", 53, "1.3862943611198906", false, Less);
    test(
        "-0.5",
        "2.0",
        200,
        "1.386294361119890618834464242916353136151000268720510508241360",
        false,
        Less,
    );
    test("2.0", "3.0", 1, "-2.0", true, Greater);
    test("2.0", "3.0", 20, "-2.4849052", true, Greater);
    test("2.0", "3.0", 53, "-2.4849066497880004", true, Less);
    test(
        "2.0",
        "3.0",
        200,
        "-2.484906649788000310229709479838878840798490826543259959976053",
        true,
        Greater,
    );
    test("10.0", "0.25", 1, "0.50", true, Less);
    test("10.0", "0.25", 20, "0.7218266", true, Greater);
    test("10.0", "0.25", 53, "0.72182633330350077", true, Less);
    test(
        "10.0",
        "0.25",
        200,
        "0.7218263333035007731474152721214588493775326068161070959316303",
        true,
        Less,
    );
    test("0.75", "-2.25", 1, "-0.12", false, Less);
    test("0.75", "-2.25", 20, "-0.1012645", false, Greater);
    test("0.75", "-2.25", 53, "-0.10126451892453817", false, Greater);
    test(
        "0.75",
        "-2.25",
        200,
        "-0.10126451892453817243592381626767702817540415114274464677348159",
        false,
        Greater,
    );
    test("-0.75", "-2.5", 1, "2.0", true, Less);
    test("-0.75", "-2.5", 20, "2.1426125", true, Less);
    test("-0.75", "-2.5", 53, "2.1426143319731832", true, Greater);
    test(
        "-0.75",
        "-2.5",
        200,
        "2.142614331973182980762682221224605852568125198267379042239827",
        true,
        Less,
    );
    test("-1.5", "0.5", 1, "-Infinity", true, Equal);
    test("-1.5", "0.5", 20, "-Infinity", true, Equal);
    test("-1.5", "0.5", 53, "-Infinity", true, Equal);
    test("-1.5", "0.5", 200, "-Infinity", true, Equal);
    test("100.0", "200.0", 1, "-2.6e2", true, Less);
    test("100.0", "200.0", 20, "-192.1343", true, Less);
    test("100.0", "200.0", 53, "-192.13419227497894", true, Greater);
    test(
        "100.0",
        "200.0",
        200,
        "-192.13419227497895189307985442814273261618268423459956789037738",
        true,
        Greater,
    );
    test("0.125", "65.0", 1, "1.0", true, Less);
    test("0.125", "65.0", 20, "1.498463", true, Less);
    test("0.125", "65.0", 53, "1.4984629092633466", true, Less);
    test(
        "0.125",
        "65.0",
        200,
        "1.49846290926334660441915159920721115300973416400432409081450",
        true,
        Greater,
    );
    test("1.0e-30", "0.5", 1, "64.0", true, Less);
    test("1.0e-30", "0.5", 20, "69.07910", true, Less);
    test("1.0e-30", "0.5", 53, "69.079151984681758", true, Less);
    test(
        "1.0e-30",
        "0.5",
        200,
        "69.079151984681764032645623926877997476591081409534798124834618",
        true,
        Less,
    );
    test("1.0e30", "2.5", 1, "-1.3e2", true, Greater);
    test("1.0e30", "2.5", 20, "-172.40991", true, Less);
    test("1.0e30", "2.5", 53, "-172.40983790181753", true, Less);
    test(
        "1.0e30",
        "2.5",
        200,
        "-172.4098379018175139070844692366276975664237514253845411034447",
        true,
        Greater,
    );
    test("-1000.5", "3.25", 1, "-16.0", false, Greater);
    test("-1000.5", "3.25", 20, "-21.85895", false, Less);
    test("-1000.5", "3.25", 53, "-21.858943134290111", false, Less);
    test(
        "-1000.5",
        "3.25",
        200,
        "-21.85894313429011069155314004474636908011395990245452162938434",
        false,
        Less,
    );
    test("-0.5", "100.0", 1, "4.0", false, Greater);
    test("-0.5", "100.0", 20, "3.5643349", false, Greater);
    test("-0.5", "100.0", 53, "3.5643346694469695", false, Less);
    test(
        "-0.5",
        "100.0",
        200,
        "3.564334669446969703273932725311213311557635525435009523296350",
        false,
        Greater,
    );
    test("-13.625", "2.4375", 1, "-8.0", true, Less);
    test("-13.625", "2.4375", 20, "-6.49829", true, Less);
    test(
        "-13.625",
        "2.4375",
        53,
        "-6.4982880342345801",
        true,
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        200,
        "-6.4982880342345804592459049601562800538419760205524375183189921",
        true,
        Greater,
    );
    test("-13.625", "-2.5625", 1, "8.0", true, Greater);
    test("-13.625", "-2.5625", 20, "6.390335", true, Greater);
    test("-13.625", "-2.5625", 53, "6.3903323464335307", true, Less);
    test(
        "-13.625",
        "-2.5625",
        200,
        "6.390332346433530788237721404344574350304997696658790349981028",
        true,
        Less,
    );
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_big_exponent_float_rational_prec_round_all(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) =
        z_1.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let (sign_2, o_2) =
        z_2.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, sign_alt, o_alt) in [
        x.clone()
            .ln_abs_beta_big_exponent_float_rational_prec_round(y.clone(), prec, rm),
        x.clone()
            .ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, prec, rm),
        x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), prec, rm),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_big_exponent_float_rational_prec_all(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
) -> (BigExponentFloat, bool, Ordering) {
    let (z, sign, o) = x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (sign_1, o_1) = z_1.ln_abs_beta_big_exponent_float_rational_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let (sign_2, o_2) = z_2.ln_abs_beta_big_exponent_float_rational_prec_assign_ref(&y, prec);
    for (z_alt, sign_alt, o_alt) in [
        x.clone()
            .ln_abs_beta_big_exponent_float_rational_prec(y.clone(), prec),
        x.clone()
            .ln_abs_beta_big_exponent_float_rational_prec_val_ref(&y, prec),
        x.ln_abs_beta_big_exponent_float_rational_prec_ref_val(y.clone(), prec),
        (z_1, sign_1, o_1),
        (z_2, sign_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

#[test]
fn test_ln_abs_beta_big_exponent_float_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_big_exponent_float_rational_prec_round_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1.0", "1", 10, Exact, "0.0", true, Equal);
    test("0.5", "1/2", 1, Floor, "1.0", true, Less);
    test("0.5", "1/2", 1, Ceiling, "2.0", true, Greater);
    test("0.5", "1/2", 1, Down, "1.0", true, Less);
    test("0.5", "1/2", 1, Up, "2.0", true, Greater);
    test("0.5", "1/2", 1, Nearest, "1.0", true, Less);
    test("0.5", "1/2", 10, Floor, "1.145", true, Less);
    test("0.5", "1/2", 10, Ceiling, "1.1465", true, Greater);
    test("0.5", "1/2", 10, Down, "1.145", true, Less);
    test("0.5", "1/2", 10, Up, "1.1465", true, Greater);
    test("0.5", "1/2", 10, Nearest, "1.145", true, Less);
    test(
        "0.5",
        "1/2",
        100,
        Floor,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Ceiling,
        "1.1447298858494001741434273513544",
        true,
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Down,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Up,
        "1.1447298858494001741434273513544",
        true,
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Nearest,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test("0.75", "1/3", 1, Floor, "1.0", true, Less);
    test("0.75", "1/3", 1, Ceiling, "2.0", true, Greater);
    test("0.75", "1/3", 1, Down, "1.0", true, Less);
    test("0.75", "1/3", 1, Up, "2.0", true, Greater);
    test("0.75", "1/3", 1, Nearest, "1.0", true, Less);
    test("0.75", "1/3", 10, Floor, "1.230", true, Less);
    test("0.75", "1/3", 10, Ceiling, "1.2324", true, Greater);
    test("0.75", "1/3", 10, Down, "1.230", true, Less);
    test("0.75", "1/3", 10, Up, "1.2324", true, Greater);
    test("0.75", "1/3", 10, Nearest, "1.230", true, Less);
    test(
        "0.75",
        "1/3",
        100,
        Floor,
        "1.231310936964172999982767136485",
        true,
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Ceiling,
        "1.2313109369641729999827671364861",
        true,
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Down,
        "1.231310936964172999982767136485",
        true,
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Up,
        "1.2313109369641729999827671364861",
        true,
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Nearest,
        "1.231310936964172999982767136485",
        true,
        Less,
    );
    test("-2.5", "1/3", 1, Floor, "-0.062", true, Less);
    test("-2.5", "1/3", 1, Ceiling, "-0.031", true, Greater);
    test("-2.5", "1/3", 1, Down, "-0.031", true, Greater);
    test("-2.5", "1/3", 1, Up, "-0.062", true, Less);
    test("-2.5", "1/3", 1, Nearest, "-0.062", true, Less);
    test("-2.5", "1/3", 10, Floor, "-0.05640", true, Less);
    test("-2.5", "1/3", 10, Ceiling, "-0.056335", true, Greater);
    test("-2.5", "1/3", 10, Down, "-0.056335", true, Greater);
    test("-2.5", "1/3", 10, Up, "-0.05640", true, Less);
    test("-2.5", "1/3", 10, Nearest, "-0.05640", true, Less);
    test(
        "-2.5",
        "1/3",
        100,
        Floor,
        "-0.05638560206832696579682554647661",
        true,
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Ceiling,
        "-0.056385602068326965796825546476558",
        true,
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Down,
        "-0.056385602068326965796825546476558",
        true,
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Up,
        "-0.05638560206832696579682554647661",
        true,
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Nearest,
        "-0.05638560206832696579682554647661",
        true,
        Less,
    );
    test("-2.5", "-1/3", 1, Floor, "1.0", false, Less);
    test("-2.5", "-1/3", 1, Ceiling, "2.0", false, Greater);
    test("-2.5", "-1/3", 1, Down, "1.0", false, Less);
    test("-2.5", "-1/3", 1, Up, "2.0", false, Greater);
    test("-2.5", "-1/3", 1, Nearest, "1.0", false, Less);
    test("-2.5", "-1/3", 10, Floor, "1.09", false, Less);
    test("-2.5", "-1/3", 10, Ceiling, "1.0957", false, Greater);
    test("-2.5", "-1/3", 10, Down, "1.09", false, Less);
    test("-2.5", "-1/3", 10, Up, "1.0957", false, Greater);
    test("-2.5", "-1/3", 10, Nearest, "1.09", false, Less);
    test(
        "-2.5",
        "-1/3",
        100,
        Floor,
        "1.0940535338442407453454726685308",
        false,
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Ceiling,
        "1.094053533844240745345472668532",
        false,
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Down,
        "1.0940535338442407453454726685308",
        false,
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Up,
        "1.094053533844240745345472668532",
        false,
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Nearest,
        "1.0940535338442407453454726685308",
        false,
        Less,
    );
    test("1.0e-30", "1/3", 1, Floor, "64.0", true, Less);
    test("1.0e-30", "1/3", 1, Ceiling, "1.3e2", true, Greater);
    test("1.0e-30", "1/3", 1, Down, "64.0", true, Less);
    test("1.0e-30", "1/3", 1, Up, "1.3e2", true, Greater);
    test("1.0e-30", "1/3", 1, Nearest, "64.0", true, Less);
    test("1.0e-30", "1/3", 10, Floor, "69.00", true, Less);
    test("1.0e-30", "1/3", 10, Ceiling, "69.125", true, Greater);
    test("1.0e-30", "1/3", 10, Down, "69.00", true, Less);
    test("1.0e-30", "1/3", 10, Up, "69.125", true, Greater);
    test("1.0e-30", "1/3", 10, Nearest, "69.125", true, Greater);
    test(
        "1.0e-30",
        "1/3",
        100,
        Floor,
        "69.079151984681764032645623926807",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Ceiling,
        "69.07915198468176403264562392691",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Down,
        "69.079151984681764032645623926807",
        true,
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Up,
        "69.07915198468176403264562392691",
        true,
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Nearest,
        "69.07915198468176403264562392691",
        true,
        Greater,
    );
    test("3.0", "-1/3", 1, Floor, "1.0", false, Less);
    test("3.0", "-1/3", 1, Ceiling, "2.0", false, Greater);
    test("3.0", "-1/3", 1, Down, "1.0", false, Less);
    test("3.0", "-1/3", 1, Up, "2.0", false, Greater);
    test("3.0", "-1/3", 1, Nearest, "2.0", false, Greater);
    test("3.0", "-1/3", 10, Floor, "1.6855", false, Less);
    test("3.0", "-1/3", 10, Ceiling, "1.69", false, Greater);
    test("3.0", "-1/3", 10, Down, "1.6855", false, Less);
    test("3.0", "-1/3", 10, Up, "1.69", false, Greater);
    test("3.0", "-1/3", 10, Nearest, "1.6855", false, Less);
    test(
        "3.0",
        "-1/3",
        100,
        Floor,
        "1.686398953570228699584976377541",
        false,
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Ceiling,
        "1.6863989535702286995849763775426",
        false,
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Down,
        "1.686398953570228699584976377541",
        false,
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Up,
        "1.6863989535702286995849763775426",
        false,
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Nearest,
        "1.686398953570228699584976377541",
        false,
        Less,
    );
    test("1.0e30", "-7/3", 1, Floor, "1.3e2", false, Less);
    test("1.0e30", "-7/3", 1, Ceiling, "2.6e2", false, Greater);
    test("1.0e30", "-7/3", 1, Down, "1.3e2", false, Less);
    test("1.0e30", "-7/3", 1, Up, "2.6e2", false, Greater);
    test("1.0e30", "-7/3", 1, Nearest, "1.3e2", false, Less);
    test("1.0e30", "-7/3", 10, Floor, "161.25", false, Less);
    test("1.0e30", "-7/3", 10, Ceiling, "161.5", false, Greater);
    test("1.0e30", "-7/3", 10, Down, "161.25", false, Less);
    test("1.0e30", "-7/3", 10, Up, "161.5", false, Greater);
    test("1.0e30", "-7/3", 10, Nearest, "161.5", false, Greater);
    test(
        "1.0e30",
        "-7/3",
        100,
        Floor,
        "161.44833535178105291452428118753",
        false,
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Ceiling,
        "161.448335351781052914524281188",
        false,
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Down,
        "161.44833535178105291452428118753",
        false,
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Up,
        "161.448335351781052914524281188",
        false,
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Nearest,
        "161.448335351781052914524281188",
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
    test("1.0", "2/3", 1, Floor, "0.25", true, Less);
    test("1.0", "2/3", 1, Ceiling, "0.50", true, Greater);
    test("1.0", "2/3", 1, Down, "0.25", true, Less);
    test("1.0", "2/3", 1, Up, "0.50", true, Greater);
    test("1.0", "2/3", 1, Nearest, "0.50", true, Greater);
    test("1.0", "2/3", 10, Floor, "0.4053", true, Less);
    test("1.0", "2/3", 10, Ceiling, "0.40576", true, Greater);
    test("1.0", "2/3", 10, Down, "0.4053", true, Less);
    test("1.0", "2/3", 10, Up, "0.40576", true, Greater);
    test("1.0", "2/3", 10, Nearest, "0.4053", true, Less);
    test(
        "1.0",
        "2/3",
        100,
        Floor,
        "0.405465108108164381978013115464",
        true,
        Less,
    );
    test(
        "1.0",
        "2/3",
        100,
        Ceiling,
        "0.40546510810816438197801311546468",
        true,
        Greater,
    );
    test(
        "1.0",
        "2/3",
        100,
        Down,
        "0.405465108108164381978013115464",
        true,
        Less,
    );
    test(
        "1.0",
        "2/3",
        100,
        Up,
        "0.40546510810816438197801311546468",
        true,
        Greater,
    );
    test(
        "1.0",
        "2/3",
        100,
        Nearest,
        "0.405465108108164381978013115464",
        true,
        Less,
    );
    test("-0.75", "22/7", 1, Floor, "2.0", false, Less);
    test("-0.75", "22/7", 1, Ceiling, "4.0", false, Greater);
    test("-0.75", "22/7", 1, Down, "2.0", false, Less);
    test("-0.75", "22/7", 1, Up, "4.0", false, Greater);
    test("-0.75", "22/7", 1, Nearest, "2.0", false, Less);
    test("-0.75", "22/7", 10, Floor, "2.1914", false, Less);
    test("-0.75", "22/7", 10, Ceiling, "2.195", false, Greater);
    test("-0.75", "22/7", 10, Down, "2.1914", false, Less);
    test("-0.75", "22/7", 10, Up, "2.195", false, Greater);
    test("-0.75", "22/7", 10, Nearest, "2.1914", false, Less);
    test(
        "-0.75",
        "22/7",
        100,
        Floor,
        "2.192426264214646536286984725200",
        false,
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Ceiling,
        "2.1924262642146465362869847252031",
        false,
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Down,
        "2.192426264214646536286984725200",
        false,
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Up,
        "2.1924262642146465362869847252031",
        false,
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Nearest,
        "2.192426264214646536286984725200",
        false,
        Less,
    );
    test("0.5", "-1/2", 10, Exact, "-Infinity", true, Equal);
}

#[test]
fn test_ln_abs_beta_big_exponent_float_rational_prec() {
    let test = |s, t, prec, out: &str, sign_out: bool, o_out: Ordering| {
        let (z, sign, o) = ln_abs_beta_big_exponent_float_rational_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, "1.0", true, Less);
    test("0.5", "1/2", 20, "1.144730", true, Less);
    test("0.5", "1/2", 53, "1.1447298858494002", true, Less);
    test(
        "0.5",
        "1/2",
        200,
        "1.144729885849400174143427351353058711647294812915311571513623",
        true,
        Greater,
    );
    test("0.75", "1/3", 1, "1.0", true, Less);
    test("0.75", "1/3", 20, "1.231312", true, Greater);
    test("0.75", "1/3", 53, "1.2313109369641730", true, Greater);
    test(
        "0.75",
        "1/3",
        200,
        "1.231310936964172999982767136485181350206873530820223678964226",
        true,
        Less,
    );
    test("-2.5", "1/3", 1, "-0.062", true, Less);
    test("-2.5", "1/3", 20, "-0.056385577", true, Greater);
    test("-2.5", "1/3", 53, "-0.056385602068326969", true, Less);
    test(
        "-2.5",
        "1/3",
        200,
        "-0.05638560206832696579682554647660589855742446854406684574256777",
        true,
        Greater,
    );
    test("-2.5", "-1/3", 1, "1.0", false, Less);
    test("-2.5", "-1/3", 20, "1.0940533", false, Less);
    test("-2.5", "-1/3", 53, "1.0940535338442408", false, Greater);
    test(
        "-2.5",
        "-1/3",
        200,
        "1.0940535338442407453454726685312883556752012843854700747275768",
        false,
        Greater,
    );
    test("1.0e-30", "1/3", 1, "64.0", true, Less);
    test("1.0e-30", "1/3", 20, "69.07910", true, Less);
    test("1.0e-30", "1/3", 53, "69.079151984681758", true, Less);
    test(
        "1.0e-30",
        "1/3",
        200,
        "69.07915198468176403264562392687916413314130842286573043181646",
        true,
        Greater,
    );
    test("3.0", "-1/3", 1, "2.0", false, Greater);
    test("3.0", "-1/3", 20, "1.6863995", false, Greater);
    test("3.0", "-1/3", 53, "1.6863989535702286", false, Less);
    test(
        "3.0",
        "-1/3",
        200,
        "1.686398953570228699584976377541389474416870319199730633291435",
        false,
        Greater,
    );
    test("1.0e30", "-7/3", 1, "1.3e2", false, Less);
    test("1.0e30", "-7/3", 20, "161.4482", false, Less);
    test("1.0e30", "-7/3", 53, "161.44833535178105", false, Greater);
    test(
        "1.0e30",
        "-7/3",
        200,
        "161.44833535178105291452428118766412402694967284771767550216336",
        false,
        Less,
    );
    test("0.5", "-1/2", 1, "-Infinity", true, Equal);
    test("0.5", "-1/2", 20, "-Infinity", true, Equal);
    test("0.5", "-1/2", 53, "-Infinity", true, Equal);
    test("0.5", "-1/2", 200, "-Infinity", true, Equal);
    test("1.0", "2/3", 1, "0.50", true, Greater);
    test("1.0", "2/3", 20, "0.4054651", true, Greater);
    test("1.0", "2/3", 53, "0.40546510810816438", true, Greater);
    test(
        "1.0",
        "2/3",
        200,
        "0.40546510810816438197801311546434913657199042346249419761401430",
        true,
        Less,
    );
    test("-0.75", "22/7", 1, "2.0", false, Less);
    test("-0.75", "22/7", 20, "2.1924248", false, Less);
    test("-0.75", "22/7", 53, "2.1924262642146464", false, Less);
    test(
        "-0.75",
        "22/7",
        200,
        "2.1924262642146465362869847252013388312345085742026386861436696",
        false,
        Greater,
    );
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, bool, Ordering) {
    let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, sign_alt, o_alt) in [
        BigExponentFloat::ln_abs_beta_rational_prec_round(x.clone(), y.clone(), prec, rm),
        BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(x.clone(), &y, prec, rm),
        BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&x, y.clone(), prec, rm),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    }
    (z, sign, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_rational_prec_all(
    x: Rational,
    y: Rational,
    prec: u64,
) -> (BigExponentFloat, bool, Ordering) {
    let (z, sign, o) = BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, sign_alt, o_alt) in [
        BigExponentFloat::ln_abs_beta_rational_prec(x.clone(), y.clone(), prec),
        BigExponentFloat::ln_abs_beta_rational_prec_val_ref(x.clone(), &y, prec),
        BigExponentFloat::ln_abs_beta_rational_prec_ref_val(&x, y.clone(), prec),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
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
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    // - the result is exactly 0, so any rounding mode is allowed
    test("1", "1", 10, Exact, "0.0", true, Equal);
    test("1/2", "1/2", 1, Floor, "1.0", true, Less);
    test("1/2", "1/2", 1, Ceiling, "2.0", true, Greater);
    test("1/2", "1/2", 1, Down, "1.0", true, Less);
    test("1/2", "1/2", 1, Up, "2.0", true, Greater);
    test("1/2", "1/2", 1, Nearest, "1.0", true, Less);
    test("1/2", "1/2", 10, Floor, "1.145", true, Less);
    test("1/2", "1/2", 10, Ceiling, "1.1465", true, Greater);
    test("1/2", "1/2", 10, Down, "1.145", true, Less);
    test("1/2", "1/2", 10, Up, "1.1465", true, Greater);
    test("1/2", "1/2", 10, Nearest, "1.145", true, Less);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "1.1447298858494001741434273513544",
        true,
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Down,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Up,
        "1.1447298858494001741434273513544",
        true,
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Nearest,
        "1.144729885849400174143427351353",
        true,
        Less,
    );
    test("1/3", "2/7", 1, Floor, "1.0", true, Less);
    test("1/3", "2/7", 1, Ceiling, "2.0", true, Greater);
    test("1/3", "2/7", 1, Down, "1.0", true, Less);
    test("1/3", "2/7", 1, Up, "2.0", true, Greater);
    test("1/3", "2/7", 1, Nearest, "2.0", true, Greater);
    test("1/3", "2/7", 10, Floor, "1.762", true, Less);
    test("1/3", "2/7", 10, Ceiling, "1.7637", true, Greater);
    test("1/3", "2/7", 10, Down, "1.762", true, Less);
    test("1/3", "2/7", 10, Up, "1.7637", true, Greater);
    test("1/3", "2/7", 10, Nearest, "1.7637", true, Greater);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "1.7630050065941380300086029527194",
        true,
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "1.763005006594138030008602952721",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Down,
        "1.7630050065941380300086029527194",
        true,
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Up,
        "1.763005006594138030008602952721",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Nearest,
        "1.763005006594138030008602952721",
        true,
        Greater,
    );
    test("1/3", "2", 1, Floor, "0.50", true, Less);
    test("1/3", "2", 1, Ceiling, "1.0", true, Greater);
    test("1/3", "2", 1, Down, "0.50", true, Less);
    test("1/3", "2", 1, Up, "1.0", true, Greater);
    test("1/3", "2", 1, Nearest, "1.0", true, Greater);
    test("1/3", "2", 10, Floor, "0.8105", true, Less);
    test("1/3", "2", 10, Ceiling, "0.81152", true, Greater);
    test("1/3", "2", 10, Down, "0.8105", true, Less);
    test("1/3", "2", 10, Up, "0.81152", true, Greater);
    test("1/3", "2", 10, Nearest, "0.8105", true, Less);
    test(
        "1/3",
        "2",
        100,
        Floor,
        "0.810930216216328763956026230929",
        true,
        Less,
    );
    test(
        "1/3",
        "2",
        100,
        Ceiling,
        "0.81093021621632876395602623092936",
        true,
        Greater,
    );
    test(
        "1/3",
        "2",
        100,
        Down,
        "0.810930216216328763956026230929",
        true,
        Less,
    );
    test(
        "1/3",
        "2",
        100,
        Up,
        "0.81093021621632876395602623092936",
        true,
        Greater,
    );
    test(
        "1/3",
        "2",
        100,
        Nearest,
        "0.810930216216328763956026230929",
        true,
        Less,
    );
    test("-10/3", "2/7", 1, Floor, "-1.0", true, Less);
    test("-10/3", "2/7", 1, Ceiling, "-0.50", true, Greater);
    test("-10/3", "2/7", 1, Down, "-0.50", true, Greater);
    test("-10/3", "2/7", 1, Up, "-1.0", true, Less);
    test("-10/3", "2/7", 1, Nearest, "-1.0", true, Less);
    test("-10/3", "2/7", 10, Floor, "-0.98730", true, Less);
    test("-10/3", "2/7", 10, Ceiling, "-0.9863", true, Greater);
    test("-10/3", "2/7", 10, Down, "-0.9863", true, Greater);
    test("-10/3", "2/7", 10, Up, "-0.98730", true, Less);
    test("-10/3", "2/7", 10, Nearest, "-0.9863", true, Greater);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "-0.98642894834965570758242811518275",
        true,
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "-0.9864289483496557075824281151820",
        true,
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Down,
        "-0.9864289483496557075824281151820",
        true,
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Up,
        "-0.98642894834965570758242811518275",
        true,
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Nearest,
        "-0.98642894834965570758242811518275",
        true,
        Less,
    );
    test("-10/3", "-2/7", 1, Floor, "1.0", false, Less);
    test("-10/3", "-2/7", 1, Ceiling, "2.0", false, Greater);
    test("-10/3", "-2/7", 1, Down, "1.0", false, Less);
    test("-10/3", "-2/7", 1, Up, "2.0", false, Greater);
    test("-10/3", "-2/7", 1, Nearest, "2.0", false, Greater);
    test("-10/3", "-2/7", 10, Floor, "1.9629", false, Less);
    test("-10/3", "-2/7", 10, Ceiling, "1.965", false, Greater);
    test("-10/3", "-2/7", 10, Down, "1.9629", false, Less);
    test("-10/3", "-2/7", 10, Up, "1.965", false, Greater);
    test("-10/3", "-2/7", 10, Nearest, "1.9629", false, Less);
    test(
        "-10/3",
        "-2/7",
        100,
        Floor,
        "1.96375953017571007271410400833",
        false,
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Ceiling,
        "1.9637595301757100727141040083339",
        false,
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Down,
        "1.96375953017571007271410400833",
        false,
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Up,
        "1.9637595301757100727141040083339",
        false,
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Nearest,
        "1.9637595301757100727141040083339",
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
    test("22/7", "100", 1, Floor, "-16.0", true, Less);
    test("22/7", "100", 1, Ceiling, "-8.0", true, Greater);
    test("22/7", "100", 1, Down, "-8.0", true, Greater);
    test("22/7", "100", 1, Up, "-16.0", true, Less);
    test("22/7", "100", 1, Nearest, "-16.0", true, Less);
    test("22/7", "100", 10, Floor, "-13.69", true, Less);
    test("22/7", "100", 10, Ceiling, "-13.672", true, Greater);
    test("22/7", "100", 10, Down, "-13.672", true, Greater);
    test("22/7", "100", 10, Up, "-13.69", true, Less);
    test("22/7", "100", 10, Nearest, "-13.672", true, Greater);
    test(
        "22/7",
        "100",
        100,
        Floor,
        "-13.67784199168407251226091649326",
        true,
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Ceiling,
        "-13.677841991684072512260916493247",
        true,
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Down,
        "-13.677841991684072512260916493247",
        true,
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Up,
        "-13.67784199168407251226091649326",
        true,
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Nearest,
        "-13.677841991684072512260916493247",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 1, Floor, "16.0", true, Less);
    test("1/1000000000000", "1/3", 1, Ceiling, "32.0", true, Greater);
    test("1/1000000000000", "1/3", 1, Down, "16.0", true, Less);
    test("1/1000000000000", "1/3", 1, Up, "32.0", true, Greater);
    test("1/1000000000000", "1/3", 1, Nearest, "32.0", true, Greater);
    test("1/1000000000000", "1/3", 10, Floor, "27.62", true, Less);
    test(
        "1/1000000000000",
        "1/3",
        10,
        Ceiling,
        "27.656",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 10, Down, "27.62", true, Less);
    test("1/1000000000000", "1/3", 10, Up, "27.656", true, Greater);
    test("1/1000000000000", "1/3", 10, Nearest, "27.62", true, Less);
    test(
        "1/1000000000000",
        "1/3",
        100,
        Floor,
        "27.6310211159311030263310125043",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Ceiling,
        "27.631021115931103026331012504367",
        true,
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Down,
        "27.6310211159311030263310125043",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Up,
        "27.631021115931103026331012504367",
        true,
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Nearest,
        "27.6310211159311030263310125043",
        true,
        Less,
    );
    test("-1/3", "65", 1, Floor, "2.0", false, Less);
    test("-1/3", "65", 1, Ceiling, "4.0", false, Greater);
    test("-1/3", "65", 1, Down, "2.0", false, Less);
    test("-1/3", "65", 1, Up, "4.0", false, Greater);
    test("-1/3", "65", 1, Nearest, "2.0", false, Less);
    test("-1/3", "65", 10, Floor, "2.789", false, Less);
    test("-1/3", "65", 10, Ceiling, "2.7930", false, Greater);
    test("-1/3", "65", 10, Down, "2.789", false, Less);
    test("-1/3", "65", 10, Up, "2.7930", false, Greater);
    test("-1/3", "65", 10, Nearest, "2.789", false, Less);
    test(
        "-1/3",
        "65",
        100,
        Floor,
        "2.789791513369818155195373305701",
        false,
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Ceiling,
        "2.7897915133698181551953733057037",
        false,
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Down,
        "2.789791513369818155195373305701",
        false,
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Up,
        "2.7897915133698181551953733057037",
        false,
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Nearest,
        "2.789791513369818155195373305701",
        false,
        Less,
    );
    test("3", "1/3", 1, Floor, "0.50", true, Less);
    test("3", "1/3", 1, Ceiling, "1.0", true, Greater);
    test("3", "1/3", 1, Down, "0.50", true, Less);
    test("3", "1/3", 1, Up, "1.0", true, Greater);
    test("3", "1/3", 1, Nearest, "0.50", true, Less);
    test("3", "1/3", 10, Floor, "0.656", true, Less);
    test("3", "1/3", 10, Ceiling, "0.65723", true, Greater);
    test("3", "1/3", 10, Down, "0.656", true, Less);
    test("3", "1/3", 10, Up, "0.65723", true, Greater);
    test("3", "1/3", 10, Nearest, "0.65723", true, Greater);
    test(
        "3",
        "1/3",
        100,
        Floor,
        "0.6567795363890704596631508458659",
        true,
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Ceiling,
        "0.65677953638907045966315084586673",
        true,
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Down,
        "0.6567795363890704596631508458659",
        true,
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Up,
        "0.65677953638907045966315084586673",
        true,
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Nearest,
        "0.6567795363890704596631508458659",
        true,
        Less,
    );
    test("1/3", "2/3", 1, Floor, "1.0", true, Less);
    test("1/3", "2/3", 1, Ceiling, "2.0", true, Greater);
    test("1/3", "2/3", 1, Down, "1.0", true, Less);
    test("1/3", "2/3", 1, Up, "2.0", true, Greater);
    test("1/3", "2/3", 1, Nearest, "1.0", true, Less);
    test("1/3", "2/3", 10, Floor, "1.2871", true, Less);
    test("1/3", "2/3", 10, Ceiling, "1.289", true, Greater);
    test("1/3", "2/3", 10, Down, "1.2871", true, Less);
    test("1/3", "2/3", 10, Up, "1.289", true, Greater);
    test("1/3", "2/3", 10, Nearest, "1.289", true, Greater);
    test(
        "1/3",
        "2/3",
        100,
        Floor,
        "1.28857092207529063786303685435",
        true,
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Ceiling,
        "1.2885709220752906378630368543513",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Down,
        "1.28857092207529063786303685435",
        true,
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Up,
        "1.2885709220752906378630368543513",
        true,
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Nearest,
        "1.28857092207529063786303685435",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Floor,
        "8.3e-25",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Ceiling,
        "1.7e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Down,
        "8.3e-25",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Up,
        "1.7e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Nearest,
        "1.7e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Floor,
        "1.645e-24",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Ceiling,
        "1.6463e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Down,
        "1.645e-24",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Up,
        "1.6463e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Nearest,
        "1.645e-24",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Floor,
        "1.644934066846581502405570328361e-24",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Ceiling,
        "1.6449340668465815024055703283622e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Down,
        "1.644934066846581502405570328361e-24",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Up,
        "1.6449340668465815024055703283622e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Nearest,
        "1.6449340668465815024055703283622e-24",
        true,
        Greater,
    );
    test("-13/5", "-8/5", 1, Floor, "2.0", true, Less);
    test("-13/5", "-8/5", 1, Ceiling, "4.0", true, Greater);
    test("-13/5", "-8/5", 1, Down, "2.0", true, Less);
    test("-13/5", "-8/5", 1, Up, "4.0", true, Greater);
    test("-13/5", "-8/5", 1, Nearest, "2.0", true, Less);
    test("-13/5", "-8/5", 10, Floor, "2.523", true, Less);
    test("-13/5", "-8/5", 10, Ceiling, "2.5273", true, Greater);
    test("-13/5", "-8/5", 10, Down, "2.523", true, Less);
    test("-13/5", "-8/5", 10, Up, "2.5273", true, Greater);
    test("-13/5", "-8/5", 10, Nearest, "2.5273", true, Greater);
    test(
        "-13/5",
        "-8/5",
        100,
        Floor,
        "2.527004840835931748007756080875",
        true,
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Ceiling,
        "2.5270048408359317480077560808786",
        true,
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Down,
        "2.527004840835931748007756080875",
        true,
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Up,
        "2.5270048408359317480077560808786",
        true,
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Nearest,
        "2.5270048408359317480077560808786",
        true,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Floor,
        "2.0",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Ceiling,
        "4.0",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Down,
        "2.0",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Up,
        "4.0",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Nearest,
        "2.0",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Floor,
        "2.047",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Ceiling,
        "2.0508",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Down,
        "2.047",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Up,
        "2.0508",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Nearest,
        "2.0508",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Floor,
        "2.04915354089014788742745277876",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Ceiling,
        "2.0491535408901478874274527787667",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Down,
        "2.04915354089014788742745277876",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Up,
        "2.0491535408901478874274527787667",
        false,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Nearest,
        "2.04915354089014788742745277876",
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
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "1.0", true, Less);
    test("1/2", "1/2", 20, "1.144730", true, Less);
    test("1/2", "1/2", 53, "1.1447298858494002", true, Less);
    test(
        "1/2",
        "1/2",
        200,
        "1.144729885849400174143427351353058711647294812915311571513623",
        true,
        Greater,
    );
    test("1/3", "2/7", 1, "2.0", true, Greater);
    test("1/3", "2/7", 20, "1.763004", true, Less);
    test("1/3", "2/7", 53, "1.7630050065941381", true, Greater);
    test(
        "1/3",
        "2/7",
        200,
        "1.7630050065941380300086029527203382253247787072146579111142437",
        true,
        Greater,
    );
    test("1/3", "2", 1, "1.0", true, Greater);
    test("1/3", "2", 20, "0.8109303", true, Greater);
    test("1/3", "2", 53, "0.81093021621632877", true, Greater);
    test(
        "1/3",
        "2",
        200,
        "0.81093021621632876395602623092869827314398084692498839522802860",
        true,
        Less,
    );
    test("-10/3", "2/7", 1, "-1.0", true, Less);
    test("-10/3", "2/7", 20, "-0.9864292", true, Less);
    test("-10/3", "2/7", 53, "-0.98642894834965567", true, Greater);
    test(
        "-10/3",
        "2/7",
        200,
        "-0.98642894834965570758242811518250012178999432765717051508707850",
        true,
        Less,
    );
    test("-10/3", "-2/7", 1, "2.0", false, Greater);
    test("-10/3", "-2/7", 20, "1.963760", false, Greater);
    test("-10/3", "-2/7", 53, "1.9637595301757100", false, Less);
    test(
        "-10/3",
        "-2/7",
        200,
        "1.9637595301757100727141040083334023819683495970062093526365966",
        false,
        Greater,
    );
    test("1/3", "-4/3", 1, "-Infinity", true, Equal);
    test("1/3", "-4/3", 20, "-Infinity", true, Equal);
    test("1/3", "-4/3", 53, "-Infinity", true, Equal);
    test("1/3", "-4/3", 200, "-Infinity", true, Equal);
    test("22/7", "100", 1, "-16.0", true, Less);
    test("22/7", "100", 20, "-13.677841", true, Greater);
    test("22/7", "100", 53, "-13.677841991684073", true, Less);
    test(
        "22/7",
        "100",
        200,
        "-13.67784199168407251226091649324936687486885093872274238302328",
        true,
        Greater,
    );
    test("1/1000000000000", "1/3", 1, "32.0", true, Greater);
    test("1/1000000000000", "1/3", 20, "27.631012", true, Less);
    test(
        "1/1000000000000",
        "1/3",
        53,
        "27.631021115931102",
        true,
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        200,
        "27.63102111593110302633101250434323111754993483566758844351033",
        true,
        Greater,
    );
    test("-1/3", "65", 1, "2.0", false, Less);
    test("-1/3", "65", 20, "2.7897911", false, Less);
    test("-1/3", "65", 53, "2.7897915133698183", false, Greater);
    test(
        "-1/3",
        "65",
        200,
        "2.789791513369818155195373305701321302510986915646196092577747",
        false,
        Greater,
    );
    test("3", "1/3", 1, "0.50", true, Less);
    test("3", "1/3", 20, "0.65677929", true, Less);
    test("3", "1/3", 53, "0.65677953638907050", true, Greater);
    test(
        "3",
        "1/3",
        200,
        "0.656779536389070459663150845866220816229886809526131912624013",
        true,
        Less,
    );
    test("1/3", "2/3", 1, "1.0", true, Less);
    test("1/3", "2/3", 20, "1.288570", true, Less);
    test("1/3", "2/3", 53, "1.2885709220752906", true, Less);
    test(
        "1/3",
        "2/3",
        200,
        "1.2885709220752906378630368543499724273990496683641920997669554",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        "1.7e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        20,
        "1.6449343e-24",
        true,
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        53,
        "1.6449340668465814e-24",
        true,
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        200,
        "1.6449340668465815024055703283621396323107503993035356720753150e-24",
        true,
        Greater,
    );
    test("-13/5", "-8/5", 1, "2.0", true, Less);
    test("-13/5", "-8/5", 20, "2.5270042", true, Less);
    test("-13/5", "-8/5", 53, "2.5270048408359318", true, Greater);
    test(
        "-13/5",
        "-8/5",
        200,
        "2.5270048408359317480077560808774964158138672908205466856753276",
        true,
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        "2.0",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        20,
        "2.0491524",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        53,
        "2.0491535408901478",
        false,
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        200,
        "2.049153540890147887427452778763837611577762201972102211745199",
        false,
        Less,
    );
}

#[test]
fn test_ln_abs_beta_special() {
    let test = |s, t, out: &str, sign_out: bool| {
        let (z, sign, _) = ln_abs_beta_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            2,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(sign, sign_out);
    };
    test("NaN", "NaN", "NaN", true);
    test("NaN", "Infinity", "NaN", true);
    test("NaN", "-Infinity", "NaN", true);
    test("NaN", "0.0", "NaN", true);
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
    test("0.0", "1.0", "Infinity", true);
    test("0.0", "2.0", "Infinity", true);
    test("0.0", "-1.0", "NaN", true);
    test("0.0", "-2.0", "NaN", true);
    test("0.0", "0.5", "Infinity", true);
    test("0.0", "-0.5", "Infinity", true);
    test("1.0", "NaN", "NaN", true);
    test("1.0", "Infinity", "-Infinity", true);
    test("1.0", "-Infinity", "NaN", true);
    test("1.0", "0.0", "Infinity", true);
    test("1.0", "1.0", "0.0", true);
    test("1.0", "2.0", "-0.75", true);
    test("1.0", "-1.0", "NaN", true);
    test("1.0", "-2.0", "NaN", true);
    test("1.0", "0.5", "0.75", true);
    test("1.0", "-0.5", "0.75", false);
    test("2.0", "NaN", "NaN", true);
    test("2.0", "Infinity", "-Infinity", true);
    test("2.0", "-Infinity", "NaN", true);
    test("2.0", "0.0", "Infinity", true);
    test("2.0", "1.0", "-0.75", true);
    test("2.0", "2.0", "-2.0", true);
    test("2.0", "-1.0", "NaN", true);
    test("2.0", "-2.0", "NaN", true);
    test("2.0", "0.5", "0.25", true);
    test("2.0", "-0.5", "1.5", false);
    test("-1.0", "NaN", "NaN", true);
    test("-1.0", "Infinity", "NaN", true);
    test("-1.0", "-Infinity", "NaN", true);
    test("-1.0", "0.0", "NaN", true);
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
    test("0.5", "1.0", "0.75", true);
    test("0.5", "2.0", "0.25", true);
    test("0.5", "-1.0", "NaN", true);
    test("0.5", "-2.0", "NaN", true);
    test("0.5", "0.5", "1.0", true);
    test("0.5", "-0.5", "-Infinity", true);
    test("-0.5", "NaN", "NaN", true);
    test("-0.5", "Infinity", "NaN", true);
    test("-0.5", "-Infinity", "NaN", true);
    test("-0.5", "0.0", "Infinity", true);
    test("-0.5", "1.0", "0.75", false);
    test("-0.5", "2.0", "1.5", false);
    test("-0.5", "-1.0", "NaN", true);
    test("-0.5", "-2.0", "NaN", true);
    test("-0.5", "0.5", "-Infinity", true);
    test("-0.5", "-0.5", "-Infinity", true);
}

#[test]
fn test_ln_abs_beta_big_exponent_float_rational_special() {
    let test = |s, t, out: &str, sign_out: bool| {
        let (z, sign, _) = ln_abs_beta_big_exponent_float_rational_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        );
        assert_eq!(z.to_string(), out);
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
    test("1.0", "0", "Infinity", true);
    test("1.0", "1", "0.0", true);
    test("1.0", "2", "-0.75", true);
    test("1.0", "-1", "NaN", true);
    test("1.0", "-2", "NaN", true);
    test("1.0", "1/2", "0.75", true);
    test("1.0", "-1/2", "0.75", false);
    test("1.0", "1/3", "1.0", true);
    test("1.0", "-1/3", "1.0", false);
    test("2.0", "0", "Infinity", true);
    test("2.0", "1", "-0.75", true);
    test("2.0", "2", "-2.0", true);
    test("2.0", "-1", "NaN", true);
    test("2.0", "-2", "NaN", true);
    test("2.0", "1/2", "0.25", true);
    test("2.0", "-1/2", "1.5", false);
    test("2.0", "1/3", "0.75", true);
    test("2.0", "-1/3", "1.5", false);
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
    test("0.5", "1", "0.75", true);
    test("0.5", "2", "0.25", true);
    test("0.5", "-1", "NaN", true);
    test("0.5", "-2", "NaN", true);
    test("0.5", "1/2", "1.0", true);
    test("0.5", "-1/2", "-Infinity", true);
    test("0.5", "1/3", "1.5", true);
    test("0.5", "-1/3", "0.25", false);
    test("-0.5", "0", "Infinity", true);
    test("-0.5", "1", "0.75", false);
    test("-0.5", "2", "1.5", false);
    test("-0.5", "-1", "NaN", true);
    test("-0.5", "-2", "NaN", true);
    test("-0.5", "1/2", "-Infinity", true);
    test("-0.5", "-1/2", "-Infinity", true);
    test("-0.5", "1/3", "0.38", true);
    test("-0.5", "-1/3", "0.75", false);
}

#[test]
fn test_ln_abs_beta_rational_special() {
    let test = |s, t, out: &str, sign_out: bool| {
        let (z, sign, _) = ln_abs_beta_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        );
        assert_eq!(z.to_string(), out);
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
    test("1", "2", "-0.75", true);
    test("1", "-1", "NaN", true);
    test("1", "-2", "NaN", true);
    test("1", "1/2", "0.75", true);
    test("1", "-1/2", "0.75", false);
    test("1", "1/3", "1.0", true);
    test("1", "-1/3", "1.0", false);
    test("2", "0", "Infinity", true);
    test("2", "1", "-0.75", true);
    test("2", "2", "-2.0", true);
    test("2", "-1", "NaN", true);
    test("2", "-2", "NaN", true);
    test("2", "1/2", "0.25", true);
    test("2", "-1/2", "1.5", false);
    test("2", "1/3", "0.75", true);
    test("2", "-1/3", "1.5", false);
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
    test("1/2", "1", "0.75", true);
    test("1/2", "2", "0.25", true);
    test("1/2", "-1", "NaN", true);
    test("1/2", "-2", "NaN", true);
    test("1/2", "1/2", "1.0", true);
    test("1/2", "-1/2", "-Infinity", true);
    test("1/2", "1/3", "1.5", true);
    test("1/2", "-1/3", "0.25", false);
    test("-1/2", "0", "Infinity", true);
    test("-1/2", "1", "0.75", false);
    test("-1/2", "2", "1.5", false);
    test("-1/2", "-1", "NaN", true);
    test("-1/2", "-2", "NaN", true);
    test("-1/2", "1/2", "-Infinity", true);
    test("-1/2", "-1/2", "-Infinity", true);
    test("-1/2", "1/3", "0.38", true);
    test("-1/2", "-1/3", "0.75", false);
    test("1/3", "0", "Infinity", true);
    test("1/3", "1", "1.0", true);
    test("1/3", "2", "0.75", true);
    test("1/3", "-1", "NaN", true);
    test("1/3", "-2", "NaN", true);
    test("1/3", "1/2", "1.5", true);
    test("1/3", "-1/2", "0.38", true);
    test("1/3", "1/3", "1.5", true);
    test("1/3", "-1/3", "-Infinity", true);
    test("-1/3", "0", "Infinity", true);
    test("-1/3", "1", "1.0", false);
    test("-1/3", "2", "1.5", false);
    test("-1/3", "-1", "NaN", true);
    test("-1/3", "-2", "NaN", true);
    test("-1/3", "1/2", "0.25", false);
    test("-1/3", "-1/2", "0.75", false);
    test("-1/3", "1/3", "-Infinity", true);
    test("-1/3", "-1/3", "1.5", false);
}

// Arguments with very large or very small exponents, or whose beta function is extremely close to a
// number with few bits
#[test]
fn test_ln_abs_beta_extreme() {
    let test = |s, t, rm, out: &str, sign_out: bool, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let y = BigExponentFloat::from_string_base(16, t).unwrap();
        let (z, sign, o) = ln_abs_beta_prec_round_all(x, y, 20, rm);
        // The oracles take too much time and memory if an exponent is very large, or tiny.
        if ![s, t]
            .iter()
            .any(|x| x.contains("E-10000000") || x.contains("E+10000000"))
        {
            oracle_row!(
                "flint",
                "arf_beta",
                "({:#x}).ln_abs_beta_prec_round({:#x}, 20, {rm}) = ({z:#x}, {sign}, {o:?})",
                BigExponentFloat::from_string_base(16, s).unwrap(),
                BigExponentFloat::from_string_base(16, t).unwrap()
            );
            oracle_row!(
                "azurite",
                "az_big_exponent_float_ln_abs_beta",
                "({:#x}).ln_abs_beta_prec_round({:#x}, 20, {rm}) = ({z:#x}, {sign}, {o:?})",
                BigExponentFloat::from_string_base(16, s).unwrap(),
                BigExponentFloat::from_string_base(16, t).unwrap()
            );
        }
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(sign, sign_out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Floor,
        "-Infinity",
        true,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Ceiling,
        "-Infinity",
        true,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Nearest,
        "-Infinity",
        true,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Floor,
        "115.424",
        true,
        Less,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Ceiling,
        "115.426",
        true,
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Nearest,
        "115.424",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Floor,
        "-b.be0cE+18",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Ceiling,
        "-b.be0bE+18",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Nearest,
        "-b.be0cE+18",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Floor,
        "-1.19d12E+19",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Ceiling,
        "-1.19d1E+19",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Nearest,
        "-1.19d12E+19",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Floor,
        "-2.ef83E+18",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Ceiling,
        "-2.ef82cE+18",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Nearest,
        "-2.ef83E+18",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Floor,
        "-1.9afbcE+20",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Ceiling,
        "-1.9afbaE+20",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Nearest,
        "-1.9afbaE+20",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Floor,
        "2.ef82cE+18",
        false,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Ceiling,
        "2.ef83E+18",
        false,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Nearest,
        "2.ef83E+18",
        false,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Floor,
        "1.314d2E+19",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Ceiling,
        "1.314d4E+19",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Nearest,
        "1.314d4E+19",
        true,
        Greater,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Floor,
        "5.df058E+18",
        true,
        Less,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Ceiling,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Nearest,
        "5.df06E+18",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Floor,
        "-1.d5b1eE+49",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Ceiling,
        "-1.d5b1cE+49",
        true,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Nearest,
        "-1.d5b1eE+49",
        true,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Floor,
        "1.79394E+20",
        false,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Ceiling,
        "1.79396E+20",
        false,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Nearest,
        "1.79394E+20",
        false,
        Less,
    );
    test("1.0E+5", "1.0E+5", Floor, "-162e4a.0", true, Less);
    test("1.0E+5", "1.0E+5", Ceiling, "-162e48.0", true, Greater);
    test("1.0E+5", "1.0E+5", Nearest, "-162e48.0", true, Greater);
    test("1.0E+30", "1.0E+30", Floor, "-1.62e44E+30", true, Less);
    test("1.0E+30", "1.0E+30", Ceiling, "-1.62e42E+30", true, Greater);
    test("1.0E+30", "1.0E+30", Nearest, "-1.62e42E+30", true, Greater);
    test("1.0E+17", "1.0E+16", Floor, "-3.cd9fE+16", true, Less);
    test("1.0E+17", "1.0E+16", Ceiling, "-3.cd9ecE+16", true, Greater);
    test("1.0E+17", "1.0E+16", Nearest, "-3.cd9fE+16", true, Less);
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
        "-e0.af",
        false,
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "3.4",
        Nearest,
        "-e0.af",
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
        "-22.15c",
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
    test("1.0E+20", "1.8", Ceiling, "-53.4c6", true, Greater);
    test("1.0E+20", "1.8", Nearest, "-53.4c68", true, Less);
    test("1.0E+20", "-1.8", Floor, "54.09a", true, Less);
    test("1.0E+20", "-1.8", Ceiling, "54.09a8", true, Greater);
    test("1.0E+20", "-1.8", Nearest, "54.09a8", true, Greater);
    test("1.0E+20", "1000.0", Floor, "-30228.4", true, Less);
    test("1.0E+20", "1000.0", Ceiling, "-30228.0", true, Greater);
    test("1.0E+20", "1000.0", Nearest, "-30228.4", true, Less);
    test("1.0E+10", "3.0E+10", Floor, "-2.3fd5E+10", true, Less);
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
        "a6.5b",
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
        "53.2d8",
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
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.ln_abs_beta_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_big_exponent_float_rational_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.ln_abs_beta_big_exponent_float_rational_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn ln_abs_beta_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::ln_abs_beta_rational_prec_ref_ref(&x, &y, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_prec_round_helper(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) {
    let (z, sign, o) = ln_abs_beta_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the function is symmetric
    let (z_alt, sign_alt, o_alt) = y.ln_abs_beta_prec_round_ref_ref(&x, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&z_alt),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(sign_alt, sign);
    assert_eq!(o_alt, o);

    // - the sign is that of B(x, y)
    if z.is_normal() {
        assert_eq!(x.beta_prec_ref_ref(&y, 64).0 > 0u32, sign);
    }
}

#[test]
fn ln_abs_beta_prec_round_properties() {
    big_exponent_float_pair_ln_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| ln_abs_beta_prec_round_helper(x, y, prec, rm));
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_big_exponent_float_rational_prec_round_helper(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) {
    let (z, sign, _) =
        ln_abs_beta_big_exponent_float_rational_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the sign is that of B(x, y)
    if z.is_normal() {
        assert_eq!(
            x.beta_big_exponent_float_rational_prec_ref_ref(&y, 64).0 > 0u32,
            sign
        );
    }
}

#[test]
fn ln_abs_beta_big_exponent_float_rational_prec_round_properties() {
    big_exponent_float_rational_ln_beta_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        ln_abs_beta_big_exponent_float_rational_prec_round_helper(x, y, prec, rm);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn ln_abs_beta_rational_prec_round_helper(x: Rational, y: Rational, prec: u64, rm: RoundingMode) {
    let (z, sign, o) = ln_abs_beta_rational_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - the function is symmetric
    let (z_alt, sign_alt, o_alt) =
        BigExponentFloat::ln_abs_beta_rational_prec_round_ref_ref(&y, &x, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&z_alt),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(sign_alt, sign);
    assert_eq!(o_alt, o);

    // - the sign is that of B(x, y)
    if z.is_normal() {
        assert_eq!(
            BigExponentFloat::beta_rational_prec_ref_ref(&x, &y, 64).0 > 0u32,
            sign
        );
    }
}

#[test]
fn ln_abs_beta_rational_prec_round_properties() {
    rational_rational_ln_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| ln_abs_beta_rational_prec_round_helper(x, y, prec, rm));
}

#[test]
fn ln_abs_beta_prec_properties() {
    big_exponent_float_pair_beta_prec_gen().test_properties(|(x, y, prec)| {
        let (z, sign, o) = ln_abs_beta_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, sign_alt, o_alt) = x.ln_abs_beta_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_abs_beta_big_exponent_float_rational_prec_properties() {
    big_exponent_float_rational_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, sign, o) =
            ln_abs_beta_big_exponent_float_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, sign_alt, o_alt) =
            x.ln_abs_beta_big_exponent_float_rational_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

#[test]
fn ln_abs_beta_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, sign, o) = ln_abs_beta_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, sign_alt, o_alt) =
            BigExponentFloat::ln_abs_beta_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(sign_alt, sign);
        assert_eq!(o_alt, o);
    });
}

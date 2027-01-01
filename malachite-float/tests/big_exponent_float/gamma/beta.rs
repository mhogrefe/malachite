// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, IsInteger, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::beta::beta_bracket;
use malachite_float::test_util::generators::*;
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_prec_round_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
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
fn beta_prec_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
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
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    }
    (z, o)
}

#[test]
fn test_beta_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_prec_round_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, Floor, "2.0", Less);
    test("0.5", "0.5", 1, Ceiling, "4.0", Greater);
    test("0.5", "0.5", 1, Down, "2.0", Less);
    test("0.5", "0.5", 1, Up, "4.0", Greater);
    test("0.5", "0.5", 1, Nearest, "4.0", Greater);
    test("0.5", "0.5", 10, Floor, "3.141", Less);
    test("0.5", "0.5", 10, Ceiling, "3.1445", Greater);
    test("0.5", "0.5", 10, Down, "3.141", Less);
    test("0.5", "0.5", 10, Up, "3.1445", Greater);
    test("0.5", "0.5", 10, Nearest, "3.141", Less);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "3.141592653589793238462643383279",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "3.1415926535897932384626433832825",
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Down,
        "3.141592653589793238462643383279",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Up,
        "3.1415926535897932384626433832825",
        Greater,
    );
    test(
        "0.5",
        "0.5",
        100,
        Nearest,
        "3.141592653589793238462643383279",
        Less,
    );
    test("1.0", "3.0", 1, Floor, "0.25", Less);
    test("1.0", "3.0", 1, Ceiling, "0.50", Greater);
    test("1.0", "3.0", 1, Down, "0.25", Less);
    test("1.0", "3.0", 1, Up, "0.50", Greater);
    test("1.0", "3.0", 1, Nearest, "0.25", Less);
    test("1.0", "3.0", 10, Floor, "0.3330", Less);
    test("1.0", "3.0", 10, Ceiling, "0.33350", Greater);
    test("1.0", "3.0", 10, Down, "0.3330", Less);
    test("1.0", "3.0", 10, Up, "0.33350", Greater);
    test("1.0", "3.0", 10, Nearest, "0.33350", Greater);
    test(
        "1.0",
        "3.0",
        100,
        Floor,
        "0.3333333333333333333333333333331",
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Ceiling,
        "0.33333333333333333333333333333346",
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Down,
        "0.3333333333333333333333333333331",
        Less,
    );
    test(
        "1.0",
        "3.0",
        100,
        Up,
        "0.33333333333333333333333333333346",
        Greater,
    );
    test(
        "1.0",
        "3.0",
        100,
        Nearest,
        "0.33333333333333333333333333333346",
        Greater,
    );
    test("-0.5", "2.0", 1, Floor, "-4.0", Equal);
    test("-0.5", "2.0", 1, Ceiling, "-4.0", Equal);
    test("-0.5", "2.0", 1, Down, "-4.0", Equal);
    test("-0.5", "2.0", 1, Up, "-4.0", Equal);
    test("-0.5", "2.0", 1, Nearest, "-4.0", Equal);
    test("-0.5", "2.0", 10, Floor, "-4.0", Equal);
    test("-0.5", "2.0", 10, Ceiling, "-4.0", Equal);
    test("-0.5", "2.0", 10, Down, "-4.0", Equal);
    test("-0.5", "2.0", 10, Up, "-4.0", Equal);
    test("-0.5", "2.0", 10, Nearest, "-4.0", Equal);
    test("-0.5", "2.0", 100, Floor, "-4.0", Equal);
    test("-0.5", "2.0", 100, Ceiling, "-4.0", Equal);
    test("-0.5", "2.0", 100, Down, "-4.0", Equal);
    test("-0.5", "2.0", 100, Up, "-4.0", Equal);
    test("-0.5", "2.0", 100, Nearest, "-4.0", Equal);
    test("2.0", "3.0", 1, Floor, "0.062", Less);
    test("2.0", "3.0", 1, Ceiling, "0.12", Greater);
    test("2.0", "3.0", 1, Down, "0.062", Less);
    test("2.0", "3.0", 1, Up, "0.12", Greater);
    test("2.0", "3.0", 1, Nearest, "0.062", Less);
    test("2.0", "3.0", 10, Floor, "0.08325", Less);
    test("2.0", "3.0", 10, Ceiling, "0.083374", Greater);
    test("2.0", "3.0", 10, Down, "0.08325", Less);
    test("2.0", "3.0", 10, Up, "0.083374", Greater);
    test("2.0", "3.0", 10, Nearest, "0.083374", Greater);
    test(
        "2.0",
        "3.0",
        100,
        Floor,
        "0.08333333333333333333333333333327",
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Ceiling,
        "0.083333333333333333333333333333366",
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Down,
        "0.08333333333333333333333333333327",
        Less,
    );
    test(
        "2.0",
        "3.0",
        100,
        Up,
        "0.083333333333333333333333333333366",
        Greater,
    );
    test(
        "2.0",
        "3.0",
        100,
        Nearest,
        "0.083333333333333333333333333333366",
        Greater,
    );
    test("10.0", "0.25", 1, Floor, "2.0", Less);
    test("10.0", "0.25", 1, Ceiling, "4.0", Greater);
    test("10.0", "0.25", 1, Down, "2.0", Less);
    test("10.0", "0.25", 1, Up, "4.0", Greater);
    test("10.0", "0.25", 1, Nearest, "2.0", Less);
    test("10.0", "0.25", 10, Floor, "2.055", Less);
    test("10.0", "0.25", 10, Ceiling, "2.0586", Greater);
    test("10.0", "0.25", 10, Down, "2.055", Less);
    test("10.0", "0.25", 10, Up, "2.0586", Greater);
    test("10.0", "0.25", 10, Nearest, "2.0586", Greater);
    test(
        "10.0",
        "0.25",
        100,
        Floor,
        "2.0581887187972380670149432826896",
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Ceiling,
        "2.058188718797238067014943282693",
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Down,
        "2.0581887187972380670149432826896",
        Less,
    );
    test(
        "10.0",
        "0.25",
        100,
        Up,
        "2.058188718797238067014943282693",
        Greater,
    );
    test(
        "10.0",
        "0.25",
        100,
        Nearest,
        "2.058188718797238067014943282693",
        Greater,
    );
    test("0.75", "-2.25", 1, Floor, "-1.0", Less);
    test("0.75", "-2.25", 1, Ceiling, "-0.50", Greater);
    test("0.75", "-2.25", 1, Down, "-0.50", Greater);
    test("0.75", "-2.25", 1, Up, "-1.0", Less);
    test("0.75", "-2.25", 1, Nearest, "-1.0", Less);
    test("0.75", "-2.25", 10, Floor, "-0.9043", Less);
    test("0.75", "-2.25", 10, Ceiling, "-0.90332", Greater);
    test("0.75", "-2.25", 10, Down, "-0.90332", Greater);
    test("0.75", "-2.25", 10, Up, "-0.9043", Less);
    test("0.75", "-2.25", 10, Nearest, "-0.90332", Greater);
    test(
        "0.75",
        "-2.25",
        100,
        Floor,
        "-0.9036939571135776923802657317149",
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Ceiling,
        "-0.90369395711357769238026573171413",
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Down,
        "-0.90369395711357769238026573171413",
        Greater,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Up,
        "-0.9036939571135776923802657317149",
        Less,
    );
    test(
        "0.75",
        "-2.25",
        100,
        Nearest,
        "-0.90369395711357769238026573171413",
        Greater,
    );
    test("-0.75", "-2.5", 1, Floor, "8.0", Less);
    test("-0.75", "-2.5", 1, Ceiling, "16.0", Greater);
    test("-0.75", "-2.5", 1, Down, "8.0", Less);
    test("-0.75", "-2.5", 1, Up, "16.0", Greater);
    test("-0.75", "-2.5", 1, Nearest, "8.0", Less);
    test("-0.75", "-2.5", 10, Floor, "8.5156", Less);
    test("-0.75", "-2.5", 10, Ceiling, "8.531", Greater);
    test("-0.75", "-2.5", 10, Down, "8.5156", Less);
    test("-0.75", "-2.5", 10, Up, "8.531", Greater);
    test("-0.75", "-2.5", 10, Nearest, "8.5156", Less);
    test(
        "-0.75",
        "-2.5",
        100,
        Floor,
        "8.521687051449389384010728667143",
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Ceiling,
        "8.5216870514493893840107286671559",
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Down,
        "8.521687051449389384010728667143",
        Less,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Up,
        "8.5216870514493893840107286671559",
        Greater,
    );
    test(
        "-0.75",
        "-2.5",
        100,
        Nearest,
        "8.521687051449389384010728667143",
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
    test("100.0", "200.0", 1, Floor, "2.1e-84", Less);
    test("100.0", "200.0", 1, Ceiling, "4.1e-84", Greater);
    test("100.0", "200.0", 1, Down, "2.1e-84", Less);
    test("100.0", "200.0", 1, Up, "4.1e-84", Greater);
    test("100.0", "200.0", 1, Nearest, "4.1e-84", Greater);
    test("100.0", "200.0", 10, Floor, "3.6e-84", Less);
    test("100.0", "200.0", 10, Ceiling, "3.6073e-84", Greater);
    test("100.0", "200.0", 10, Down, "3.6e-84", Less);
    test("100.0", "200.0", 10, Up, "3.6073e-84", Greater);
    test("100.0", "200.0", 10, Nearest, "3.6073e-84", Greater);
    test(
        "100.0",
        "200.0",
        100,
        Floor,
        "3.6072854497946660515160454411647e-84",
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Ceiling,
        "3.607285449794666051516045441168e-84",
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Down,
        "3.6072854497946660515160454411647e-84",
        Less,
    );
    test(
        "100.0",
        "200.0",
        100,
        Up,
        "3.607285449794666051516045441168e-84",
        Greater,
    );
    test(
        "100.0",
        "200.0",
        100,
        Nearest,
        "3.6072854497946660515160454411647e-84",
        Less,
    );
    test("0.125", "65.0", 1, Floor, "4.0", Less);
    test("0.125", "65.0", 1, Ceiling, "8.0", Greater);
    test("0.125", "65.0", 1, Down, "4.0", Less);
    test("0.125", "65.0", 1, Up, "8.0", Greater);
    test("0.125", "65.0", 1, Nearest, "4.0", Less);
    test("0.125", "65.0", 10, Floor, "4.469", Less);
    test("0.125", "65.0", 10, Ceiling, "4.4766", Greater);
    test("0.125", "65.0", 10, Down, "4.469", Less);
    test("0.125", "65.0", 10, Up, "4.4766", Greater);
    test("0.125", "65.0", 10, Nearest, "4.4766", Greater);
    test(
        "0.125",
        "65.0",
        100,
        Floor,
        "4.4748055991986178321772657293057",
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Ceiling,
        "4.474805599198617832177265729312",
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Down,
        "4.4748055991986178321772657293057",
        Less,
    );
    test(
        "0.125",
        "65.0",
        100,
        Up,
        "4.474805599198617832177265729312",
        Greater,
    );
    test(
        "0.125",
        "65.0",
        100,
        Nearest,
        "4.474805599198617832177265729312",
        Greater,
    );
    test("1.0e-30", "0.5", 1, Floor, "6.3e29", Less);
    test("1.0e-30", "0.5", 1, Ceiling, "1.3e30", Greater);
    test("1.0e-30", "0.5", 1, Down, "6.3e29", Less);
    test("1.0e-30", "0.5", 1, Up, "1.3e30", Greater);
    test("1.0e-30", "0.5", 1, Nearest, "1.3e30", Greater);
    test("1.0e-30", "0.5", 10, Floor, "1.0015e30", Less);
    test("1.0e-30", "0.5", 10, Ceiling, "1.003e30", Greater);
    test("1.0e-30", "0.5", 10, Down, "1.0015e30", Less);
    test("1.0e-30", "0.5", 10, Up, "1.003e30", Greater);
    test("1.0e-30", "0.5", 10, Nearest, "1.0015e30", Less);
    test(
        "1.0e-30",
        "0.5",
        100,
        Floor,
        "1001600474254403477725790186965.0",
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Ceiling,
        "1001600474254403477725790186966.0",
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Down,
        "1001600474254403477725790186965.0",
        Less,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Up,
        "1001600474254403477725790186966.0",
        Greater,
    );
    test(
        "1.0e-30",
        "0.5",
        100,
        Nearest,
        "1001600474254403477725790186965.0",
        Less,
    );
    test("1.0e30", "2.5", 1, Floor, "1.1e-75", Less);
    test("1.0e30", "2.5", 1, Ceiling, "2.2e-75", Greater);
    test("1.0e30", "2.5", 1, Down, "1.1e-75", Less);
    test("1.0e30", "2.5", 1, Up, "2.2e-75", Greater);
    test("1.0e30", "2.5", 1, Nearest, "1.1e-75", Less);
    test("1.0e30", "2.5", 10, Floor, "1.3278e-75", Less);
    test("1.0e30", "2.5", 10, Ceiling, "1.330e-75", Greater);
    test("1.0e30", "2.5", 10, Down, "1.3278e-75", Less);
    test("1.0e30", "2.5", 10, Up, "1.330e-75", Greater);
    test("1.0e30", "2.5", 10, Nearest, "1.3278e-75", Less);
    test(
        "1.0e30",
        "2.5",
        100,
        Floor,
        "1.328491479716726162068943710947e-75",
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Ceiling,
        "1.3284914797167261620689437109485e-75",
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Down,
        "1.328491479716726162068943710947e-75",
        Less,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Up,
        "1.3284914797167261620689437109485e-75",
        Greater,
    );
    test(
        "1.0e30",
        "2.5",
        100,
        Nearest,
        "1.3284914797167261620689437109485e-75",
        Greater,
    );
    test("-1000.5", "3.25", 1, Floor, "-4.7e-10", Less);
    test("-1000.5", "3.25", 1, Ceiling, "-2.3e-10", Greater);
    test("-1000.5", "3.25", 1, Down, "-2.3e-10", Greater);
    test("-1000.5", "3.25", 1, Up, "-4.7e-10", Less);
    test("-1000.5", "3.25", 1, Nearest, "-2.3e-10", Greater);
    test("-1000.5", "3.25", 10, Floor, "-3.2151e-10", Less);
    test("-1000.5", "3.25", 10, Ceiling, "-3.211e-10", Greater);
    test("-1000.5", "3.25", 10, Down, "-3.211e-10", Greater);
    test("-1000.5", "3.25", 10, Up, "-3.2151e-10", Less);
    test("-1000.5", "3.25", 10, Nearest, "-3.211e-10", Greater);
    test(
        "-1000.5",
        "3.25",
        100,
        Floor,
        "-3.21204496692020682412963296918e-10",
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Ceiling,
        "-3.2120449669202068241296329691761e-10",
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Down,
        "-3.2120449669202068241296329691761e-10",
        Greater,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Up,
        "-3.21204496692020682412963296918e-10",
        Less,
    );
    test(
        "-1000.5",
        "3.25",
        100,
        Nearest,
        "-3.21204496692020682412963296918e-10",
        Less,
    );
    test("-0.5", "100.0", 1, Floor, "-64.0", Less);
    test("-0.5", "100.0", 1, Ceiling, "-32.0", Greater);
    test("-0.5", "100.0", 1, Down, "-32.0", Greater);
    test("-0.5", "100.0", 1, Up, "-64.0", Less);
    test("-0.5", "100.0", 1, Nearest, "-32.0", Greater);
    test("-0.5", "100.0", 10, Floor, "-35.38", Less);
    test("-0.5", "100.0", 10, Ceiling, "-35.312", Greater);
    test("-0.5", "100.0", 10, Down, "-35.312", Greater);
    test("-0.5", "100.0", 10, Up, "-35.38", Less);
    test("-0.5", "100.0", 10, Nearest, "-35.312", Greater);
    test(
        "-0.5",
        "100.0",
        100,
        Floor,
        "-35.31594880623309576443774363788",
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Ceiling,
        "-35.315948806233095764437743637829",
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Down,
        "-35.315948806233095764437743637829",
        Greater,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Up,
        "-35.31594880623309576443774363788",
        Less,
    );
    test(
        "-0.5",
        "100.0",
        100,
        Nearest,
        "-35.315948806233095764437743637829",
        Greater,
    );
    test("-13.625", "2.4375", 1, Floor, "0.00098", Less);
    test("-13.625", "2.4375", 1, Ceiling, "0.0020", Greater);
    test("-13.625", "2.4375", 1, Down, "0.00098", Less);
    test("-13.625", "2.4375", 1, Up, "0.0020", Greater);
    test("-13.625", "2.4375", 1, Nearest, "0.0020", Greater);
    test("-13.625", "2.4375", 10, Floor, "0.0015049", Less);
    test("-13.625", "2.4375", 10, Ceiling, "0.001507", Greater);
    test("-13.625", "2.4375", 10, Down, "0.0015049", Less);
    test("-13.625", "2.4375", 10, Up, "0.001507", Greater);
    test("-13.625", "2.4375", 10, Nearest, "0.001507", Greater);
    test(
        "-13.625",
        "2.4375",
        100,
        Floor,
        "0.0015060152338240490176778791638100",
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Ceiling,
        "0.001506015233824049017677879163812",
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Down,
        "0.0015060152338240490176778791638100",
        Less,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Up,
        "0.001506015233824049017677879163812",
        Greater,
    );
    test(
        "-13.625",
        "2.4375",
        100,
        Nearest,
        "0.001506015233824049017677879163812",
        Greater,
    );
    test("-13.625", "-2.5625", 1, Floor, "5.1e2", Less);
    test("-13.625", "-2.5625", 1, Ceiling, "1.0e3", Greater);
    test("-13.625", "-2.5625", 1, Down, "5.1e2", Less);
    test("-13.625", "-2.5625", 1, Up, "1.0e3", Greater);
    test("-13.625", "-2.5625", 1, Nearest, "5.1e2", Less);
    test("-13.625", "-2.5625", 10, Floor, "596.0", Less);
    test("-13.625", "-2.5625", 10, Ceiling, "597.00", Greater);
    test("-13.625", "-2.5625", 10, Down, "596.0", Less);
    test("-13.625", "-2.5625", 10, Up, "597.00", Greater);
    test("-13.625", "-2.5625", 10, Nearest, "596.0", Less);
    test(
        "-13.625",
        "-2.5625",
        100,
        Floor,
        "596.0546434082341903781100267860",
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Ceiling,
        "596.05464340823419037811002678677",
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Down,
        "596.0546434082341903781100267860",
        Less,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Up,
        "596.05464340823419037811002678677",
        Greater,
    );
    test(
        "-13.625",
        "-2.5625",
        100,
        Nearest,
        "596.05464340823419037811002678677",
        Greater,
    );
    test("-0.5", "2.0", 10, Exact, "-4.0", Equal);
    test("-1.5", "0.5", 10, Exact, "0.0", Equal);
}

#[test]
fn test_beta_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = beta_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "4.0", Greater);
    test("0.5", "0.5", 20, "3.141594", Greater);
    test("0.5", "0.5", 53, "3.1415926535897931", Less);
    test(
        "0.5",
        "0.5",
        200,
        "3.141592653589793238462643383279502884197169399375105820974944",
        Less,
    );
    test("1.0", "3.0", 1, "0.25", Less);
    test("1.0", "3.0", 20, "0.33333349", Greater);
    test("1.0", "3.0", 53, "0.33333333333333331", Less);
    test(
        "1.0",
        "3.0",
        200,
        "0.33333333333333333333333333333333333333333333333333333333333344",
        Greater,
    );
    test("-0.5", "2.0", 1, "-4.0", Equal);
    test("-0.5", "2.0", 20, "-4.0", Equal);
    test("-0.5", "2.0", 53, "-4.0", Equal);
    test("-0.5", "2.0", 200, "-4.0", Equal);
    test("2.0", "3.0", 1, "0.062", Less);
    test("2.0", "3.0", 20, "0.083333373", Greater);
    test("2.0", "3.0", 53, "0.083333333333333329", Less);
    test(
        "2.0",
        "3.0",
        200,
        "0.083333333333333333333333333333333333333333333333333333333333359",
        Greater,
    );
    test("10.0", "0.25", 1, "2.0", Less);
    test("10.0", "0.25", 20, "2.058189", Greater);
    test("10.0", "0.25", 53, "2.0581887187972381", Greater);
    test(
        "10.0",
        "0.25",
        200,
        "2.0581887187972380670149432826917613935869513962820250852705205",
        Less,
    );
    test("0.75", "-2.25", 1, "-1.0", Less);
    test("0.75", "-2.25", 20, "-0.9036942", Less);
    test("0.75", "-2.25", 53, "-0.90369395711357769", Less);
    test(
        "0.75",
        "-2.25",
        200,
        "-0.90369395711357769238026573171433774558020897101540499739795158",
        Less,
    );
    test("-0.75", "-2.5", 1, "8.0", Less);
    test("-0.75", "-2.5", 20, "8.5216827", Less);
    test("-0.75", "-2.5", 53, "8.5216870514493888", Less);
    test(
        "-0.75",
        "-2.5",
        200,
        "8.521687051449389384010728667146138094468953592152775279154673",
        Greater,
    );
    test("-1.5", "0.5", 1, "0.0", Equal);
    test("-1.5", "0.5", 20, "0.0", Equal);
    test("-1.5", "0.5", 53, "0.0", Equal);
    test("-1.5", "0.5", 200, "0.0", Equal);
    test("100.0", "200.0", 1, "4.1e-84", Greater);
    test("100.0", "200.0", 20, "3.6072844e-84", Less);
    test("100.0", "200.0", 53, "3.6072854497946658e-84", Less);
    test(
        "100.0",
        "200.0",
        200,
        "3.6072854497946660515160454411648416777593516429867694156436644e-84",
        Greater,
    );
    test("0.125", "65.0", 1, "4.0", Less);
    test("0.125", "65.0", 20, "4.474808", Greater);
    test("0.125", "65.0", 53, "4.474805599198618", Less);
    test(
        "0.125",
        "65.0",
        200,
        "4.4748055991986178321772657293104448916328206303452882264110377",
        Greater,
    );
    test("1.0e-30", "0.5", 1, "1.3e30", Greater);
    test("1.0e-30", "0.5", 20, "1.001600e30", Less);
    test("1.0e-30", "0.5", 53, "1.001600474254403e30", Less);
    test(
        "1.0e-30",
        "0.5",
        200,
        "1001600474254403477725790186965.1393807808729770385875506626684",
        Less,
    );
    test("1.0e30", "2.5", 1, "1.1e-75", Less);
    test("1.0e30", "2.5", 20, "1.3284919e-75", Greater);
    test("1.0e30", "2.5", 53, "1.3284914797167262e-75", Greater);
    test(
        "1.0e30",
        "2.5",
        200,
        "1.328491479716726162068943710948290614953762292527648956399257e-75",
        Less,
    );
    test("-1000.5", "3.25", 1, "-2.3e-10", Greater);
    test("-1000.5", "3.25", 20, "-3.212044e-10", Greater);
    test("-1000.5", "3.25", 53, "-3.2120449669202069e-10", Less);
    test(
        "-1000.5",
        "3.25",
        200,
        "-3.2120449669202068241296329691785359460475845164095320975904503e-10",
        Less,
    );
    test("-0.5", "100.0", 1, "-32.0", Greater);
    test("-0.5", "100.0", 20, "-35.315979", Less);
    test("-0.5", "100.0", 53, "-35.315948806233095", Greater);
    test(
        "-0.5",
        "100.0",
        200,
        "-35.31594880623309576443774363783112352607484321721989160481538",
        Greater,
    );
    test("-13.625", "2.4375", 1, "0.0020", Greater);
    test("-13.625", "2.4375", 20, "0.001506016", Greater);
    test("-13.625", "2.4375", 53, "0.0015060152338240490", Less);
    test(
        "-13.625",
        "2.4375",
        200,
        "0.0015060152338240490176778791638111471697110708260824848892702544",
        Greater,
    );
    test("-13.625", "-2.5625", 1, "5.1e2", Less);
    test("-13.625", "-2.5625", 20, "596.0547", Greater);
    test("-13.625", "-2.5625", 53, "596.05464340823414", Less);
    test(
        "-13.625",
        "-2.5625",
        200,
        "596.05464340823419037811002678671997569350515794339773754884502",
        Greater,
    );
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_big_exponent_float_rational_prec_round_all(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_big_exponent_float_rational_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_big_exponent_float_rational_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone()
            .beta_big_exponent_float_rational_prec_round(y.clone(), prec, rm),
        x.clone()
            .beta_big_exponent_float_rational_prec_round_val_ref(&y, prec, rm),
        x.beta_big_exponent_float_rational_prec_round_ref_val(y.clone(), prec, rm),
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
fn beta_big_exponent_float_rational_prec_all(
    x: BigExponentFloat,
    y: Rational,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.beta_big_exponent_float_rational_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.beta_big_exponent_float_rational_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.beta_big_exponent_float_rational_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone()
            .beta_big_exponent_float_rational_prec(y.clone(), prec),
        x.clone()
            .beta_big_exponent_float_rational_prec_val_ref(&y, prec),
        x.beta_big_exponent_float_rational_prec_ref_val(y.clone(), prec),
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
fn test_beta_big_exponent_float_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_big_exponent_float_rational_prec_round_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, Floor, "2.0", Less);
    test("0.5", "1/2", 1, Ceiling, "4.0", Greater);
    test("0.5", "1/2", 1, Down, "2.0", Less);
    test("0.5", "1/2", 1, Up, "4.0", Greater);
    test("0.5", "1/2", 1, Nearest, "4.0", Greater);
    test("0.5", "1/2", 10, Floor, "3.141", Less);
    test("0.5", "1/2", 10, Ceiling, "3.1445", Greater);
    test("0.5", "1/2", 10, Down, "3.141", Less);
    test("0.5", "1/2", 10, Up, "3.1445", Greater);
    test("0.5", "1/2", 10, Nearest, "3.141", Less);
    test(
        "0.5",
        "1/2",
        100,
        Floor,
        "3.141592653589793238462643383279",
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Ceiling,
        "3.1415926535897932384626433832825",
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Down,
        "3.141592653589793238462643383279",
        Less,
    );
    test(
        "0.5",
        "1/2",
        100,
        Up,
        "3.1415926535897932384626433832825",
        Greater,
    );
    test(
        "0.5",
        "1/2",
        100,
        Nearest,
        "3.141592653589793238462643383279",
        Less,
    );
    test("0.75", "1/3", 1, Floor, "2.0", Less);
    test("0.75", "1/3", 1, Ceiling, "4.0", Greater);
    test("0.75", "1/3", 1, Down, "2.0", Less);
    test("0.75", "1/3", 1, Up, "4.0", Greater);
    test("0.75", "1/3", 1, Nearest, "4.0", Greater);
    test("0.75", "1/3", 10, Floor, "3.422", Less);
    test("0.75", "1/3", 10, Ceiling, "3.4258", Greater);
    test("0.75", "1/3", 10, Down, "3.422", Less);
    test("0.75", "1/3", 10, Up, "3.4258", Greater);
    test("0.75", "1/3", 10, Nearest, "3.4258", Greater);
    test(
        "0.75",
        "1/3",
        100,
        Floor,
        "3.425717493623563760877733540323",
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Ceiling,
        "3.4257174936235637608777335403258",
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Down,
        "3.425717493623563760877733540323",
        Less,
    );
    test(
        "0.75",
        "1/3",
        100,
        Up,
        "3.4257174936235637608777335403258",
        Greater,
    );
    test(
        "0.75",
        "1/3",
        100,
        Nearest,
        "3.425717493623563760877733540323",
        Less,
    );
    test("-2.5", "1/3", 1, Floor, "0.50", Less);
    test("-2.5", "1/3", 1, Ceiling, "1.0", Greater);
    test("-2.5", "1/3", 1, Down, "0.50", Less);
    test("-2.5", "1/3", 1, Up, "1.0", Greater);
    test("-2.5", "1/3", 1, Nearest, "1.0", Greater);
    test("-2.5", "1/3", 10, Floor, "0.94434", Less);
    test("-2.5", "1/3", 10, Ceiling, "0.9453", Greater);
    test("-2.5", "1/3", 10, Down, "0.94434", Less);
    test("-2.5", "1/3", 10, Up, "0.9453", Greater);
    test("-2.5", "1/3", 10, Nearest, "0.9453", Greater);
    test(
        "-2.5",
        "1/3",
        100,
        Floor,
        "0.9451746043304913908661239718042",
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Ceiling,
        "0.94517460433049139086612397180502",
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Down,
        "0.9451746043304913908661239718042",
        Less,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Up,
        "0.94517460433049139086612397180502",
        Greater,
    );
    test(
        "-2.5",
        "1/3",
        100,
        Nearest,
        "0.9451746043304913908661239718042",
        Less,
    );
    test("-2.5", "-1/3", 1, Floor, "-4.0", Less);
    test("-2.5", "-1/3", 1, Ceiling, "-2.0", Greater);
    test("-2.5", "-1/3", 1, Down, "-2.0", Greater);
    test("-2.5", "-1/3", 1, Up, "-4.0", Less);
    test("-2.5", "-1/3", 1, Nearest, "-2.0", Greater);
    test("-2.5", "-1/3", 10, Floor, "-2.9883", Less);
    test("-2.5", "-1/3", 10, Ceiling, "-2.984", Greater);
    test("-2.5", "-1/3", 10, Down, "-2.984", Greater);
    test("-2.5", "-1/3", 10, Up, "-2.9883", Less);
    test("-2.5", "-1/3", 10, Nearest, "-2.9883", Less);
    test(
        "-2.5",
        "-1/3",
        100,
        Floor,
        "-2.9863548615800668520759710475282",
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Ceiling,
        "-2.986354861580066852075971047525",
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Down,
        "-2.986354861580066852075971047525",
        Greater,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Up,
        "-2.9863548615800668520759710475282",
        Less,
    );
    test(
        "-2.5",
        "-1/3",
        100,
        Nearest,
        "-2.9863548615800668520759710475282",
        Less,
    );
    test("1.0e-30", "1/3", 1, Floor, "6.3e29", Less);
    test("1.0e-30", "1/3", 1, Ceiling, "1.3e30", Greater);
    test("1.0e-30", "1/3", 1, Down, "6.3e29", Less);
    test("1.0e-30", "1/3", 1, Up, "1.3e30", Greater);
    test("1.0e-30", "1/3", 1, Nearest, "1.3e30", Greater);
    test("1.0e-30", "1/3", 10, Floor, "1.0015e30", Less);
    test("1.0e-30", "1/3", 10, Ceiling, "1.003e30", Greater);
    test("1.0e-30", "1/3", 10, Down, "1.0015e30", Less);
    test("1.0e-30", "1/3", 10, Up, "1.003e30", Greater);
    test("1.0e-30", "1/3", 10, Nearest, "1.0015e30", Less);
    test(
        "1.0e-30",
        "1/3",
        100,
        Floor,
        "1001600474254403477725790186966.0",
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Ceiling,
        "1001600474254403477725790186967.0",
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Down,
        "1001600474254403477725790186966.0",
        Less,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Up,
        "1001600474254403477725790186967.0",
        Greater,
    );
    test(
        "1.0e-30",
        "1/3",
        100,
        Nearest,
        "1001600474254403477725790186966.0",
        Less,
    );
    test("3.0", "-1/3", 1, Floor, "-8.0", Less);
    test("3.0", "-1/3", 1, Ceiling, "-4.0", Greater);
    test("3.0", "-1/3", 1, Down, "-4.0", Greater);
    test("3.0", "-1/3", 1, Up, "-8.0", Less);
    test("3.0", "-1/3", 1, Nearest, "-4.0", Greater);
    test("3.0", "-1/3", 10, Floor, "-5.406", Less);
    test("3.0", "-1/3", 10, Ceiling, "-5.3984", Greater);
    test("3.0", "-1/3", 10, Down, "-5.3984", Greater);
    test("3.0", "-1/3", 10, Up, "-5.406", Less);
    test("3.0", "-1/3", 10, Nearest, "-5.3984", Greater);
    test(
        "3.0",
        "-1/3",
        100,
        Floor,
        "-5.4000000000000000000000000000013",
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Ceiling,
        "-5.399999999999999999999999999995",
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Down,
        "-5.399999999999999999999999999995",
        Greater,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Up,
        "-5.4000000000000000000000000000013",
        Less,
    );
    test(
        "3.0",
        "-1/3",
        100,
        Nearest,
        "-5.4000000000000000000000000000013",
        Less,
    );
    test("1.0e30", "-7/3", 1, Floor, "-1.4e70", Less);
    test("1.0e30", "-7/3", 1, Ceiling, "-6.9e69", Greater);
    test("1.0e30", "-7/3", 1, Down, "-6.9e69", Greater);
    test("1.0e30", "-7/3", 1, Up, "-1.4e70", Less);
    test("1.0e30", "-7/3", 1, Nearest, "-1.4e70", Less);
    test("1.0e30", "-7/3", 10, Floor, "-1.308e70", Less);
    test("1.0e30", "-7/3", 10, Ceiling, "-1.3062e70", Greater);
    test("1.0e30", "-7/3", 10, Down, "-1.3062e70", Greater);
    test("1.0e30", "-7/3", 10, Up, "-1.308e70", Less);
    test("1.0e30", "-7/3", 10, Nearest, "-1.3062e70", Greater);
    test(
        "1.0e30",
        "-7/3",
        100,
        Floor,
        "-1.306535323298050056830731774008e70",
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Ceiling,
        "-1.3065353232980500568307317740068e70",
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Down,
        "-1.3065353232980500568307317740068e70",
        Greater,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Up,
        "-1.306535323298050056830731774008e70",
        Less,
    );
    test(
        "1.0e30",
        "-7/3",
        100,
        Nearest,
        "-1.306535323298050056830731774008e70",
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
    test("1.0", "2/3", 1, Floor, "1.0", Less);
    test("1.0", "2/3", 1, Ceiling, "2.0", Greater);
    test("1.0", "2/3", 1, Down, "1.0", Less);
    test("1.0", "2/3", 1, Up, "2.0", Greater);
    test("1.0", "2/3", 1, Nearest, "2.0", Greater);
    test("1.0", "2/3", 10, Floor, "1.5", Equal);
    test("1.0", "2/3", 10, Ceiling, "1.5", Equal);
    test("1.0", "2/3", 10, Down, "1.5", Equal);
    test("1.0", "2/3", 10, Up, "1.5", Equal);
    test("1.0", "2/3", 10, Nearest, "1.5", Equal);
    test("1.0", "2/3", 100, Floor, "1.5", Equal);
    test("1.0", "2/3", 100, Ceiling, "1.5", Equal);
    test("1.0", "2/3", 100, Down, "1.5", Equal);
    test("1.0", "2/3", 100, Up, "1.5", Equal);
    test("1.0", "2/3", 100, Nearest, "1.5", Equal);
    test("-0.75", "22/7", 1, Floor, "-16.0", Less);
    test("-0.75", "22/7", 1, Ceiling, "-8.0", Greater);
    test("-0.75", "22/7", 1, Down, "-8.0", Greater);
    test("-0.75", "22/7", 1, Up, "-16.0", Less);
    test("-0.75", "22/7", 1, Nearest, "-8.0", Greater);
    test("-0.75", "22/7", 10, Floor, "-8.969", Less);
    test("-0.75", "22/7", 10, Ceiling, "-8.9531", Greater);
    test("-0.75", "22/7", 10, Down, "-8.9531", Greater);
    test("-0.75", "22/7", 10, Up, "-8.969", Less);
    test("-0.75", "22/7", 10, Nearest, "-8.9531", Greater);
    test(
        "-0.75",
        "22/7",
        100,
        Floor,
        "-8.9569186235309307412541370105290",
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Ceiling,
        "-8.956918623530930741254137010516",
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Down,
        "-8.956918623530930741254137010516",
        Greater,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Up,
        "-8.9569186235309307412541370105290",
        Less,
    );
    test(
        "-0.75",
        "22/7",
        100,
        Nearest,
        "-8.956918623530930741254137010516",
        Greater,
    );
    test("0.5", "-1/2", 10, Exact, "0.0", Equal);
    test("1.0", "2/3", 10, Exact, "1.5", Equal);
}

#[test]
fn test_beta_big_exponent_float_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = beta_big_exponent_float_rational_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "1/2", 1, "4.0", Greater);
    test("0.5", "1/2", 20, "3.141594", Greater);
    test("0.5", "1/2", 53, "3.1415926535897931", Less);
    test(
        "0.5",
        "1/2",
        200,
        "3.141592653589793238462643383279502884197169399375105820974944",
        Less,
    );
    test("0.75", "1/3", 1, "4.0", Greater);
    test("0.75", "1/3", 20, "3.4257164", Less);
    test("0.75", "1/3", 53, "3.4257174936235639", Greater);
    test(
        "0.75",
        "1/3",
        200,
        "3.425717493623563760877733540324068916774903908156820433415448",
        Greater,
    );
    test("-2.5", "1/3", 1, "1.0", Greater);
    test("-2.5", "1/3", 20, "0.94517422", Less);
    test("-2.5", "1/3", 53, "0.94517460433049139", Less);
    test(
        "-2.5",
        "1/3",
        200,
        "0.9451746043304913908661239718042723431639631162487609981671219",
        Greater,
    );
    test("-2.5", "-1/3", 1, "-2.0", Greater);
    test("-2.5", "-1/3", 20, "-2.9863548", Greater);
    test("-2.5", "-1/3", 53, "-2.9863548615800668", Greater);
    test(
        "-2.5",
        "-1/3",
        200,
        "-2.9863548615800668520759710475280035570495033473775005850520531",
        Less,
    );
    test("1.0e-30", "1/3", 1, "1.3e30", Greater);
    test("1.0e-30", "1/3", 20, "1.001600e30", Less);
    test("1.0e-30", "1/3", 53, "1.001600474254403e30", Less);
    test(
        "1.0e-30",
        "1/3",
        200,
        "1001600474254403477725790186966.3079045348723598821429934039570",
        Greater,
    );
    test("3.0", "-1/3", 1, "-4.0", Greater);
    test("3.0", "-1/3", 20, "-5.4000015", Less);
    test("3.0", "-1/3", 53, "-5.4000000000000004", Less);
    test(
        "3.0",
        "-1/3",
        200,
        "-5.4000000000000000000000000000000000000000000000000000000000010",
        Less,
    );
    test("1.0e30", "-7/3", 1, "-1.4e70", Less);
    test("1.0e30", "-7/3", 20, "-1.306536e70", Less);
    test("1.0e30", "-7/3", 53, "-1.3065353232980501e70", Less);
    test(
        "1.0e30",
        "-7/3",
        200,
        "-1.306535323298050056830731774007452300692597333321765473105892e70",
        Greater,
    );
    test("0.5", "-1/2", 1, "0.0", Equal);
    test("0.5", "-1/2", 20, "0.0", Equal);
    test("0.5", "-1/2", 53, "0.0", Equal);
    test("0.5", "-1/2", 200, "0.0", Equal);
    test("1.0", "2/3", 1, "2.0", Greater);
    test("1.0", "2/3", 20, "1.5", Equal);
    test("1.0", "2/3", 53, "1.5", Equal);
    test("1.0", "2/3", 200, "1.5", Equal);
    test("-0.75", "22/7", 1, "-8.0", Greater);
    test("-0.75", "22/7", 20, "-8.9569244", Less);
    test("-0.75", "22/7", 53, "-8.9569186235309299", Greater);
    test(
        "-0.75",
        "22/7",
        200,
        "-8.9569186235309307412541370105179354244909711250401096251725916",
        Greater,
    );
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn beta_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = BigExponentFloat::beta_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        BigExponentFloat::beta_rational_prec_round(x.clone(), y.clone(), prec, rm),
        BigExponentFloat::beta_rational_prec_round_val_ref(x.clone(), &y, prec, rm),
        BigExponentFloat::beta_rational_prec_round_ref_val(&x, y.clone(), prec, rm),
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
fn beta_rational_prec_all(x: Rational, y: Rational, prec: u64) -> (BigExponentFloat, Ordering) {
    let (z, o) = BigExponentFloat::beta_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        BigExponentFloat::beta_rational_prec(x.clone(), y.clone(), prec),
        BigExponentFloat::beta_rational_prec_val_ref(x.clone(), &y, prec),
        BigExponentFloat::beta_rational_prec_ref_val(&x, y.clone(), prec),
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
fn test_beta_rational_prec_round() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let (z, o) = beta_rational_prec_round_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, Floor, "2.0", Less);
    test("1/2", "1/2", 1, Ceiling, "4.0", Greater);
    test("1/2", "1/2", 1, Down, "2.0", Less);
    test("1/2", "1/2", 1, Up, "4.0", Greater);
    test("1/2", "1/2", 1, Nearest, "4.0", Greater);
    test("1/2", "1/2", 10, Floor, "3.141", Less);
    test("1/2", "1/2", 10, Ceiling, "3.1445", Greater);
    test("1/2", "1/2", 10, Down, "3.141", Less);
    test("1/2", "1/2", 10, Up, "3.1445", Greater);
    test("1/2", "1/2", 10, Nearest, "3.141", Less);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "3.141592653589793238462643383279",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "3.1415926535897932384626433832825",
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Down,
        "3.141592653589793238462643383279",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Up,
        "3.1415926535897932384626433832825",
        Greater,
    );
    test(
        "1/2",
        "1/2",
        100,
        Nearest,
        "3.141592653589793238462643383279",
        Less,
    );
    test("1/3", "2/7", 1, Floor, "4.0", Less);
    test("1/3", "2/7", 1, Ceiling, "8.0", Greater);
    test("1/3", "2/7", 1, Down, "4.0", Less);
    test("1/3", "2/7", 1, Up, "8.0", Greater);
    test("1/3", "2/7", 1, Nearest, "4.0", Less);
    test("1/3", "2/7", 10, Floor, "5.828", Less);
    test("1/3", "2/7", 10, Ceiling, "5.8359", Greater);
    test("1/3", "2/7", 10, Down, "5.828", Less);
    test("1/3", "2/7", 10, Up, "5.8359", Greater);
    test("1/3", "2/7", 10, Nearest, "5.828", Less);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "5.8299300767503492901168463633181",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "5.829930076750349290116846363324",
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Down,
        "5.8299300767503492901168463633181",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Up,
        "5.829930076750349290116846363324",
        Greater,
    );
    test(
        "1/3",
        "2/7",
        100,
        Nearest,
        "5.8299300767503492901168463633181",
        Less,
    );
    test("1/3", "2", 1, Floor, "2.0", Less);
    test("1/3", "2", 1, Ceiling, "4.0", Greater);
    test("1/3", "2", 1, Down, "2.0", Less);
    test("1/3", "2", 1, Up, "4.0", Greater);
    test("1/3", "2", 1, Nearest, "2.0", Less);
    test("1/3", "2", 10, Floor, "2.25", Equal);
    test("1/3", "2", 10, Ceiling, "2.25", Equal);
    test("1/3", "2", 10, Down, "2.25", Equal);
    test("1/3", "2", 10, Up, "2.25", Equal);
    test("1/3", "2", 10, Nearest, "2.25", Equal);
    test("1/3", "2", 100, Floor, "2.25", Equal);
    test("1/3", "2", 100, Ceiling, "2.25", Equal);
    test("1/3", "2", 100, Down, "2.25", Equal);
    test("1/3", "2", 100, Up, "2.25", Equal);
    test("1/3", "2", 100, Nearest, "2.25", Equal);
    test("-10/3", "2/7", 1, Floor, "0.25", Less);
    test("-10/3", "2/7", 1, Ceiling, "0.50", Greater);
    test("-10/3", "2/7", 1, Down, "0.25", Less);
    test("-10/3", "2/7", 1, Up, "0.50", Greater);
    test("-10/3", "2/7", 1, Nearest, "0.25", Less);
    test("-10/3", "2/7", 10, Floor, "0.37256", Less);
    test("-10/3", "2/7", 10, Ceiling, "0.3730", Greater);
    test("-10/3", "2/7", 10, Down, "0.37256", Less);
    test("-10/3", "2/7", 10, Up, "0.3730", Greater);
    test("-10/3", "2/7", 10, Nearest, "0.3730", Greater);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "0.37290598264964068610103784570170",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "0.3729059826496406861010378457021",
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Down,
        "0.37290598264964068610103784570170",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Up,
        "0.3729059826496406861010378457021",
        Greater,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Nearest,
        "0.37290598264964068610103784570170",
        Less,
    );
    test("-10/3", "-2/7", 1, Floor, "-8.0", Less);
    test("-10/3", "-2/7", 1, Ceiling, "-4.0", Greater);
    test("-10/3", "-2/7", 1, Down, "-4.0", Greater);
    test("-10/3", "-2/7", 1, Up, "-8.0", Less);
    test("-10/3", "-2/7", 1, Nearest, "-8.0", Less);
    test("-10/3", "-2/7", 10, Floor, "-7.1328", Less);
    test("-10/3", "-2/7", 10, Ceiling, "-7.12", Greater);
    test("-10/3", "-2/7", 10, Down, "-7.12", Greater);
    test("-10/3", "-2/7", 10, Up, "-7.1328", Less);
    test("-10/3", "-2/7", 10, Nearest, "-7.12", Greater);
    test(
        "-10/3",
        "-2/7",
        100,
        Floor,
        "-7.126067433600521968707671689413",
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Ceiling,
        "-7.1260674336005219687076716894068",
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Down,
        "-7.1260674336005219687076716894068",
        Greater,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Up,
        "-7.126067433600521968707671689413",
        Less,
    );
    test(
        "-10/3",
        "-2/7",
        100,
        Nearest,
        "-7.1260674336005219687076716894068",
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
    test("22/7", "100", 1, Floor, "9.5e-7", Less);
    test("22/7", "100", 1, Ceiling, "1.9e-6", Greater);
    test("22/7", "100", 1, Down, "9.5e-7", Less);
    test("22/7", "100", 1, Up, "1.9e-6", Greater);
    test("22/7", "100", 1, Nearest, "9.5e-7", Less);
    test("22/7", "100", 10, Floor, "1.147e-6", Less);
    test("22/7", "100", 10, Ceiling, "1.1493e-6", Greater);
    test("22/7", "100", 10, Down, "1.147e-6", Less);
    test("22/7", "100", 10, Up, "1.1493e-6", Greater);
    test("22/7", "100", 10, Nearest, "1.147e-6", Less);
    test(
        "22/7",
        "100",
        100,
        Floor,
        "1.1475951355119358613367231102665e-6",
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Ceiling,
        "1.147595135511935861336723110268e-6",
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Down,
        "1.1475951355119358613367231102665e-6",
        Less,
    );
    test(
        "22/7",
        "100",
        100,
        Up,
        "1.147595135511935861336723110268e-6",
        Greater,
    );
    test(
        "22/7",
        "100",
        100,
        Nearest,
        "1.147595135511935861336723110268e-6",
        Greater,
    );
    test("1/1000000000000", "1/3", 1, Floor, "5.5e11", Less);
    test("1/1000000000000", "1/3", 1, Ceiling, "1.1e12", Greater);
    test("1/1000000000000", "1/3", 1, Down, "5.5e11", Less);
    test("1/1000000000000", "1/3", 1, Up, "1.1e12", Greater);
    test("1/1000000000000", "1/3", 1, Nearest, "1.1e12", Greater);
    test("1/1000000000000", "1/3", 10, Floor, "9.9965e11", Less);
    test("1/1000000000000", "1/3", 10, Ceiling, "1.001e12", Greater);
    test("1/1000000000000", "1/3", 10, Down, "9.9965e11", Less);
    test("1/1000000000000", "1/3", 10, Up, "1.001e12", Greater);
    test("1/1000000000000", "1/3", 10, Nearest, "9.9965e11", Less);
    test(
        "1/1000000000000",
        "1/3",
        100,
        Floor,
        "1000000000002.5548181151183116779",
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Ceiling,
        "1000000000002.554818115118311679",
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Down,
        "1000000000002.5548181151183116779",
        Less,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Up,
        "1000000000002.554818115118311679",
        Greater,
    );
    test(
        "1/1000000000000",
        "1/3",
        100,
        Nearest,
        "1000000000002.554818115118311679",
        Greater,
    );
    test("-1/3", "65", 1, Floor, "-32.0", Less);
    test("-1/3", "65", 1, Ceiling, "-16.0", Greater);
    test("-1/3", "65", 1, Down, "-16.0", Greater);
    test("-1/3", "65", 1, Up, "-32.0", Less);
    test("-1/3", "65", 1, Nearest, "-16.0", Greater);
    test("-1/3", "65", 10, Floor, "-16.281", Less);
    test("-1/3", "65", 10, Ceiling, "-16.25", Greater);
    test("-1/3", "65", 10, Down, "-16.25", Greater);
    test("-1/3", "65", 10, Up, "-16.281", Less);
    test("-1/3", "65", 10, Nearest, "-16.281", Less);
    test(
        "-1/3",
        "65",
        100,
        Floor,
        "-16.27762578065033753348919123904",
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Ceiling,
        "-16.277625780650337533489191239015",
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Down,
        "-16.277625780650337533489191239015",
        Greater,
    );
    test(
        "-1/3",
        "65",
        100,
        Up,
        "-16.27762578065033753348919123904",
        Less,
    );
    test(
        "-1/3",
        "65",
        100,
        Nearest,
        "-16.277625780650337533489191239015",
        Greater,
    );
    test("3", "1/3", 1, Floor, "1.0", Less);
    test("3", "1/3", 1, Ceiling, "2.0", Greater);
    test("3", "1/3", 1, Down, "1.0", Less);
    test("3", "1/3", 1, Up, "2.0", Greater);
    test("3", "1/3", 1, Nearest, "2.0", Greater);
    test("3", "1/3", 10, Floor, "1.9277", Less);
    test("3", "1/3", 10, Ceiling, "1.930", Greater);
    test("3", "1/3", 10, Down, "1.9277", Less);
    test("3", "1/3", 10, Up, "1.930", Greater);
    test("3", "1/3", 10, Nearest, "1.9277", Less);
    test(
        "3",
        "1/3",
        100,
        Floor,
        "1.9285714285714285714285714285708",
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Ceiling,
        "1.928571428571428571428571428572",
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Down,
        "1.9285714285714285714285714285708",
        Less,
    );
    test(
        "3",
        "1/3",
        100,
        Up,
        "1.928571428571428571428571428572",
        Greater,
    );
    test(
        "3",
        "1/3",
        100,
        Nearest,
        "1.9285714285714285714285714285708",
        Less,
    );
    test("1/3", "2/3", 1, Floor, "2.0", Less);
    test("1/3", "2/3", 1, Ceiling, "4.0", Greater);
    test("1/3", "2/3", 1, Down, "2.0", Less);
    test("1/3", "2/3", 1, Up, "4.0", Greater);
    test("1/3", "2/3", 1, Nearest, "4.0", Greater);
    test("1/3", "2/3", 10, Floor, "3.62", Less);
    test("1/3", "2/3", 10, Ceiling, "3.6289", Greater);
    test("1/3", "2/3", 10, Down, "3.62", Less);
    test("1/3", "2/3", 10, Up, "3.6289", Greater);
    test("1/3", "2/3", 10, Nearest, "3.6289", Greater);
    test(
        "1/3",
        "2/3",
        100,
        Floor,
        "3.6275987284684357011881565152816",
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Ceiling,
        "3.627598728468435701188156515285",
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Down,
        "3.6275987284684357011881565152816",
        Less,
    );
    test(
        "1/3",
        "2/3",
        100,
        Up,
        "3.627598728468435701188156515285",
        Greater,
    );
    test(
        "1/3",
        "2/3",
        100,
        Nearest,
        "3.627598728468435701188156515285",
        Greater,
    );
    test("-1/1000000000000", "1/1000000000001", 1, Floor, "1.0", Less);
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Ceiling,
        "2.0",
        Greater,
    );
    test("-1/1000000000000", "1/1000000000001", 1, Down, "1.0", Less);
    test("-1/1000000000000", "1/1000000000001", 1, Up, "2.0", Greater);
    test(
        "-1/1000000000000",
        "1/1000000000001",
        1,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Floor,
        "1.0",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Ceiling,
        "1.0020",
        Greater,
    );
    test("-1/1000000000000", "1/1000000000001", 10, Down, "1.0", Less);
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Up,
        "1.0020",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        10,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Floor,
        "1.000000000000000000000001644933",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Ceiling,
        "1.0000000000000000000000016449343",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Down,
        "1.000000000000000000000001644933",
        Less,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Up,
        "1.0000000000000000000000016449343",
        Greater,
    );
    test(
        "-1/1000000000000",
        "1/1000000000001",
        100,
        Nearest,
        "1.0000000000000000000000016449343",
        Greater,
    );
    test("-13/5", "-8/5", 1, Floor, "8.0", Less);
    test("-13/5", "-8/5", 1, Ceiling, "16.0", Greater);
    test("-13/5", "-8/5", 1, Down, "8.0", Less);
    test("-13/5", "-8/5", 1, Up, "16.0", Greater);
    test("-13/5", "-8/5", 1, Nearest, "16.0", Greater);
    test("-13/5", "-8/5", 10, Floor, "12.516", Less);
    test("-13/5", "-8/5", 10, Ceiling, "12.53", Greater);
    test("-13/5", "-8/5", 10, Down, "12.516", Less);
    test("-13/5", "-8/5", 10, Up, "12.53", Greater);
    test("-13/5", "-8/5", 10, Nearest, "12.516", Less);
    test(
        "-13/5",
        "-8/5",
        100,
        Floor,
        "12.515962640162428321445595096513",
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Ceiling,
        "12.5159626401624283214455950965",
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Down,
        "12.515962640162428321445595096513",
        Less,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Up,
        "12.5159626401624283214455950965",
        Greater,
    );
    test(
        "-13/5",
        "-8/5",
        100,
        Nearest,
        "12.515962640162428321445595096513",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Floor,
        "-8.0",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Ceiling,
        "-4.0",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Down,
        "-4.0",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Up,
        "-8.0",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        Nearest,
        "-8.0",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Floor,
        "-7.766",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Ceiling,
        "-7.7578",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Down,
        "-7.7578",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Up,
        "-7.766",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        10,
        Nearest,
        "-7.7578",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Floor,
        "-7.761328677689371604860545075398",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Ceiling,
        "-7.7613286776893716048605450753917",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Down,
        "-7.7613286776893716048605450753917",
        Greater,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Up,
        "-7.761328677689371604860545075398",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        100,
        Nearest,
        "-7.7613286776893716048605450753917",
        Greater,
    );
    test("1/3", "2", 10, Exact, "2.25", Equal);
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
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "4.0", Greater);
    test("1/2", "1/2", 20, "3.141594", Greater);
    test("1/2", "1/2", 53, "3.1415926535897931", Less);
    test(
        "1/2",
        "1/2",
        200,
        "3.141592653589793238462643383279502884197169399375105820974944",
        Less,
    );
    test("1/3", "2/7", 1, "4.0", Less);
    test("1/3", "2/7", 20, "5.8299332", Greater);
    test("1/3", "2/7", 53, "5.8299300767503492", Less);
    test(
        "1/3",
        "2/7",
        200,
        "5.8299300767503492901168463633211587917218614182794373935402909",
        Less,
    );
    test("1/3", "2", 1, "2.0", Less);
    test("1/3", "2", 20, "2.25", Equal);
    test("1/3", "2", 53, "2.25", Equal);
    test("1/3", "2", 200, "2.25", Equal);
    test("-10/3", "2/7", 1, "0.25", Less);
    test("-10/3", "2/7", 20, "0.37290621", Greater);
    test("-10/3", "2/7", 53, "0.37290598264964070", Greater);
    test(
        "-10/3",
        "2/7",
        200,
        "0.37290598264964068610103784570174274724027198517978691485795020",
        Less,
    );
    test("-10/3", "-2/7", 1, "-8.0", Less);
    test("-10/3", "-2/7", 20, "-7.126068", Less);
    test("-10/3", "-2/7", 53, "-7.1260674336005216", Greater);
    test(
        "-10/3",
        "-2/7",
        200,
        "-7.126067433600521968707671689409882412866878096630798099753213",
        Less,
    );
    test("1/3", "-4/3", 1, "0.0", Equal);
    test("1/3", "-4/3", 20, "0.0", Equal);
    test("1/3", "-4/3", 53, "0.0", Equal);
    test("1/3", "-4/3", 200, "0.0", Equal);
    test("22/7", "100", 1, "9.5e-7", Less);
    test("22/7", "100", 20, "1.1475950e-6", Less);
    test("22/7", "100", 53, "1.1475951355119358e-6", Less);
    test(
        "22/7",
        "100",
        200,
        "1.147595135511935861336723110267938509294087996322906537193768e-6",
        Greater,
    );
    test("1/1000000000000", "1/3", 1, "1.1e12", Greater);
    test("1/1000000000000", "1/3", 20, "9.999997e11", Less);
    test("1/1000000000000", "1/3", 53, "1000000000002.5548", Less);
    test(
        "1/1000000000000",
        "1/3",
        200,
        "1000000000002.554818115118311678661289119635311917513147811111",
        Less,
    );
    test("-1/3", "65", 1, "-16.0", Greater);
    test("-1/3", "65", 20, "-16.277618", Greater);
    test("-1/3", "65", 53, "-16.277625780650336", Greater);
    test(
        "-1/3",
        "65",
        200,
        "-16.27762578065033753348919123902646645279844679172308363117533",
        Greater,
    );
    test("3", "1/3", 1, "2.0", Greater);
    test("3", "1/3", 20, "1.9285717", Greater);
    test("3", "1/3", 53, "1.9285714285714286", Greater);
    test(
        "3",
        "1/3",
        200,
        "1.9285714285714285714285714285714285714285714285714285714285716",
        Greater,
    );
    test("1/3", "2/3", 1, "4.0", Greater);
    test("1/3", "2/3", 20, "3.6275978", Less);
    test("1/3", "2/3", 53, "3.6275987284684357", Less);
    test(
        "1/3",
        "2/3",
        200,
        "3.6275987284684357011881565152843114645681324961854811511397699",
        Greater,
    );
    test("-1/1000000000000", "1/1000000000001", 1, "1.0", Less);
    test("-1/1000000000000", "1/1000000000001", 20, "1.0", Less);
    test("-1/1000000000000", "1/1000000000001", 53, "1.0", Less);
    test(
        "-1/1000000000000",
        "1/1000000000001",
        200,
        "1.000000000000000000000001644934066846581502405571681266181769",
        Greater,
    );
    test("-13/5", "-8/5", 1, "16.0", Greater);
    test("-13/5", "-8/5", 20, "12.51596", Less);
    test("-13/5", "-8/5", 53, "12.51596264016243", Less);
    test(
        "-13/5",
        "-8/5",
        200,
        "12.515962640162428321445595096515921903766719947448065049357723",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        1,
        "-8.0",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        20,
        "-7.7613297",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        53,
        "-7.7613286776893720",
        Less,
    );
    test(
        "-3333333333333333333333333333333333333333/10000000000000000000000000000000000000001",
        "-1666666666666666666666666666666666666668/10000000000000000000000000000000000000001",
        200,
        "-7.7613286776893716048605450753936349129698335024471310506333648",
        Greater,
    );
}

#[test]
fn test_beta_special() {
    let test = |s, t, out: &str| {
        let z = beta_prec_all(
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
    test("Infinity", "Infinity", "0.0");
    test("Infinity", "-Infinity", "NaN");
    test("Infinity", "0.0", "NaN");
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
    test("-Infinity", "1.0", "NaN");
    test("-Infinity", "2.0", "NaN");
    test("-Infinity", "-1.0", "NaN");
    test("-Infinity", "-2.0", "NaN");
    test("-Infinity", "0.5", "NaN");
    test("-Infinity", "-0.5", "NaN");
    test("0.0", "NaN", "NaN");
    test("0.0", "Infinity", "NaN");
    test("0.0", "-Infinity", "NaN");
    test("0.0", "0.0", "NaN");
    test("0.0", "1.0", "NaN");
    test("0.0", "2.0", "NaN");
    test("0.0", "-1.0", "NaN");
    test("0.0", "-2.0", "NaN");
    test("0.0", "0.5", "NaN");
    test("0.0", "-0.5", "NaN");
    test("1.0", "NaN", "NaN");
    test("1.0", "Infinity", "0.0");
    test("1.0", "-Infinity", "NaN");
    test("1.0", "0.0", "NaN");
    test("1.0", "1.0", "1.0");
    test("1.0", "2.0", "0.50");
    test("1.0", "-1.0", "NaN");
    test("1.0", "-2.0", "NaN");
    test("1.0", "0.5", "2.0");
    test("1.0", "-0.5", "-2.0");
    test("2.0", "NaN", "NaN");
    test("2.0", "Infinity", "0.0");
    test("2.0", "-Infinity", "NaN");
    test("2.0", "0.0", "NaN");
    test("2.0", "1.0", "0.50");
    test("2.0", "2.0", "0.19");
    test("2.0", "-1.0", "NaN");
    test("2.0", "-2.0", "NaN");
    test("2.0", "0.5", "1.5");
    test("2.0", "-0.5", "-4.0");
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
    test("0.5", "Infinity", "0.0");
    test("0.5", "-Infinity", "NaN");
    test("0.5", "0.0", "NaN");
    test("0.5", "1.0", "2.0");
    test("0.5", "2.0", "1.5");
    test("0.5", "-1.0", "NaN");
    test("0.5", "-2.0", "NaN");
    test("0.5", "0.5", "3.0");
    test("0.5", "-0.5", "0.0");
    test("-0.5", "NaN", "NaN");
    test("-0.5", "Infinity", "NaN");
    test("-0.5", "-Infinity", "NaN");
    test("-0.5", "0.0", "NaN");
    test("-0.5", "1.0", "-2.0");
    test("-0.5", "2.0", "-4.0");
    test("-0.5", "-1.0", "NaN");
    test("-0.5", "-2.0", "NaN");
    test("-0.5", "0.5", "0.0");
    test("-0.5", "-0.5", "0.0");
}

#[test]
fn test_beta_big_exponent_float_rational_special() {
    let test = |s, t, out: &str| {
        let z = beta_big_exponent_float_rational_prec_all(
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
    test("0.0", "0", "NaN");
    test("0.0", "1", "NaN");
    test("0.0", "2", "NaN");
    test("0.0", "-1", "NaN");
    test("0.0", "-2", "NaN");
    test("0.0", "1/2", "NaN");
    test("0.0", "-1/2", "NaN");
    test("0.0", "1/3", "NaN");
    test("0.0", "-1/3", "NaN");
    test("1.0", "0", "NaN");
    test("1.0", "1", "1.0");
    test("1.0", "2", "0.50");
    test("1.0", "-1", "NaN");
    test("1.0", "-2", "NaN");
    test("1.0", "1/2", "2.0");
    test("1.0", "-1/2", "-2.0");
    test("1.0", "1/3", "3.0");
    test("1.0", "-1/3", "-3.0");
    test("2.0", "0", "NaN");
    test("2.0", "1", "0.50");
    test("2.0", "2", "0.19");
    test("2.0", "-1", "NaN");
    test("2.0", "-2", "NaN");
    test("2.0", "1/2", "1.5");
    test("2.0", "-1/2", "-4.0");
    test("2.0", "1/3", "2.0");
    test("2.0", "-1/3", "-4.0");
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
    test("0.5", "0", "NaN");
    test("0.5", "1", "2.0");
    test("0.5", "2", "1.5");
    test("0.5", "-1", "NaN");
    test("0.5", "-2", "NaN");
    test("0.5", "1/2", "3.0");
    test("0.5", "-1/2", "0.0");
    test("0.5", "1/3", "4.0");
    test("0.5", "-1/3", "-1.5");
    test("-0.5", "0", "NaN");
    test("-0.5", "1", "-2.0");
    test("-0.5", "2", "-4.0");
    test("-0.5", "-1", "NaN");
    test("-0.5", "-2", "NaN");
    test("-0.5", "1/2", "0.0");
    test("-0.5", "-1/2", "0.0");
    test("-0.5", "1/3", "1.5");
    test("-0.5", "-1/3", "-2.0");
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
        assert_eq!(z.to_string(), out);
    };
    test("0", "0", "NaN");
    test("0", "1", "NaN");
    test("0", "2", "NaN");
    test("0", "-1", "NaN");
    test("0", "-2", "NaN");
    test("0", "1/2", "NaN");
    test("0", "-1/2", "NaN");
    test("0", "1/3", "NaN");
    test("0", "-1/3", "NaN");
    test("1", "0", "NaN");
    test("1", "1", "1.0");
    test("1", "2", "0.50");
    test("1", "-1", "NaN");
    test("1", "-2", "NaN");
    test("1", "1/2", "2.0");
    test("1", "-1/2", "-2.0");
    test("1", "1/3", "3.0");
    test("1", "-1/3", "-3.0");
    test("2", "0", "NaN");
    test("2", "1", "0.50");
    test("2", "2", "0.19");
    test("2", "-1", "NaN");
    test("2", "-2", "NaN");
    test("2", "1/2", "1.5");
    test("2", "-1/2", "-4.0");
    test("2", "1/3", "2.0");
    test("2", "-1/3", "-4.0");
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
    test("1/2", "0", "NaN");
    test("1/2", "1", "2.0");
    test("1/2", "2", "1.5");
    test("1/2", "-1", "NaN");
    test("1/2", "-2", "NaN");
    test("1/2", "1/2", "3.0");
    test("1/2", "-1/2", "0.0");
    test("1/2", "1/3", "4.0");
    test("1/2", "-1/3", "-1.5");
    test("-1/2", "0", "NaN");
    test("-1/2", "1", "-2.0");
    test("-1/2", "2", "-4.0");
    test("-1/2", "-1", "NaN");
    test("-1/2", "-2", "NaN");
    test("-1/2", "1/2", "0.0");
    test("-1/2", "-1/2", "0.0");
    test("-1/2", "1/3", "1.5");
    test("-1/2", "-1/3", "-2.0");
    test("1/3", "0", "NaN");
    test("1/3", "1", "3.0");
    test("1/3", "2", "2.0");
    test("1/3", "-1", "NaN");
    test("1/3", "-2", "NaN");
    test("1/3", "1/2", "4.0");
    test("1/3", "-1/2", "1.5");
    test("1/3", "1/3", "6.0");
    test("1/3", "-1/3", "0.0");
    test("-1/3", "0", "NaN");
    test("-1/3", "1", "-3.0");
    test("-1/3", "2", "-4.0");
    test("-1/3", "-1", "NaN");
    test("-1/3", "-2", "NaN");
    test("-1/3", "1/2", "-1.5");
    test("-1/3", "-1/2", "-2.0");
    test("-1/3", "1/3", "0.0");
    test("-1/3", "-1/3", "-4.0");
}

// Arguments with very large or very small exponents, or whose beta function is extremely close to a
// number with few bits
#[test]
fn test_beta_extreme() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let y = BigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o) = beta_prec_round_all(x, y, 20, rm);
        // The oracles take too much time and memory if an exponent is very large, or tiny.
        if ![s, t]
            .iter()
            .any(|x| x.contains("E-10000000") || x.contains("E+10000000"))
        {
            oracle_row!(
                "flint",
                "arf_beta",
                "({:#x}).beta_prec_round({:#x}, 20, {rm}) = ({z:#x}, {o:?})",
                BigExponentFloat::from_string_base(16, s).unwrap(),
                BigExponentFloat::from_string_base(16, t).unwrap()
            );
            // Azurite also takes much time if x and y are large, but x + y is small.
            if t != "10000000000000000000000001.0" {
                oracle_row!(
                    "azurite",
                    "az_big_exponent_float_beta",
                    "({:#x}).beta_prec_round({:#x}, 20, {rm}) = ({z:#x}, {o:?})",
                    BigExponentFloat::from_string_base(16, s).unwrap(),
                    BigExponentFloat::from_string_base(16, t).unwrap()
                );
            }
        }
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Floor,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Ceiling,
        "1.00002E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "0.8",
        Nearest,
        "1.0E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Floor,
        "f.ffffE+9999999999999999999999",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Ceiling,
        "1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "3.0",
        Nearest,
        "1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Floor,
        "5.5555E+9999999999999999999999",
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Ceiling,
        "5.55558E+9999999999999999999999",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "-0.8",
        Nearest,
        "5.55558E+9999999999999999999999",
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Floor,
        "0.0",
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Ceiling,
        "0.0",
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Nearest,
        "0.0",
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Floor,
        "a.aaaaE+9999999999999999999999",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Ceiling,
        "a.aaabE+9999999999999999999999",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "-3.0E-10000000000000000000000",
        Nearest,
        "a.aaabE+9999999999999999999999",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Floor,
        "1.ffffeE+10000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Ceiling,
        "2.0E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E-10000000000000000000000",
        Nearest,
        "2.0E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Floor,
        "f.ffffE+9999999999999999999999",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Ceiling,
        "1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1.0E+10000000000000000000000",
        Nearest,
        "1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Floor,
        "f.ffffE+99",
        Less,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Ceiling,
        "1.0E+100",
        Greater,
    );
    test(
        "1.0E-100",
        "1.0E+10000000000000000000000",
        Nearest,
        "1.0E+100",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Floor,
        "f.ffffE-20000000000000000000001",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Ceiling,
        "1.0E-20000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "2.0",
        Nearest,
        "1.0E-20000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Floor,
        "1.ffffeE-30000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Ceiling,
        "2.0E-30000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "3.0",
        Nearest,
        "2.0E-30000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Floor,
        "1.c5bf8E-5000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Ceiling,
        "1.c5bfaE-5000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "0.8",
        Nearest,
        "1.c5bf8E-5000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Floor,
        "5.01d28E-699999999999999999999919",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Ceiling,
        "5.01d3E-699999999999999999999919",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "46.0",
        Nearest,
        "5.01d3E-699999999999999999999919",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Floor,
        "-3.8b7f4E+5000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Ceiling,
        "-3.8b7fE+5000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-0.8",
        Nearest,
        "-3.8b7fE+5000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Floor,
        "8.947bE+32499999999999999999999",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Ceiling,
        "8.947cE+32499999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-3.4",
        Nearest,
        "8.947cE+32499999999999999999999",
        Greater,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Floor,
        "f.ffffE+9999999999999999999999",
        Less,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Ceiling,
        "1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "-0.8",
        "1.0E-10000000000000000000000",
        Nearest,
        "1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Floor,
        "1.c403cE-66461399789245793644989507938161748740893216703806672361955",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Ceiling,
        "1.c403eE-66461399789245793644989507938161748740893216703806672361955",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "5.0E+30",
        Nearest,
        "1.c403cE-66461399789245793644989507938161748740893216703806672361955",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Floor,
        "-1.928E+642499999999999999999926",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Ceiling,
        "-1.927feE+642499999999999999999926",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "-40.4",
        Nearest,
        "-1.927feE+642499999999999999999926",
        Greater,
    );
    test("1.0E+5", "1.0E+5", Floor, "e.2dfcE-524291", Less);
    test("1.0E+5", "1.0E+5", Ceiling, "e.2dfdE-524291", Greater);
    test("1.0E+5", "1.0E+5", Nearest, "e.2dfcE-524291", Less);
    test(
        "1.0E+30",
        "1.0E+30",
        Floor,
        "3.8b7fE-664613997892457936451903530140172303",
        Less,
    );
    test(
        "1.0E+30",
        "1.0E+30",
        Ceiling,
        "3.8b7f4E-664613997892457936451903530140172303",
        Greater,
    );
    test(
        "1.0E+30",
        "1.0E+30",
        Nearest,
        "3.8b7fE-664613997892457936451903530140172303",
        Less,
    );
    test(
        "1.0E+17",
        "1.0E+16",
        Floor,
        "d.f01aE-25303713829853667227",
        Less,
    );
    test(
        "1.0E+17",
        "1.0E+16",
        Ceiling,
        "d.f01bE-25303713829853667227",
        Greater,
    );
    test(
        "1.0E+17",
        "1.0E+16",
        Nearest,
        "d.f01bE-25303713829853667227",
        Greater,
    );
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
        "-7.16feE-13",
        Greater,
    );
    test(
        "-10000000000000000000000000.8",
        "10000000000000000000000001.0",
        Nearest,
        "-7.16feE-13",
        Greater,
    );
    test("1.0E+20", "1.8", Floor, "e.2dfcE-31", Less);
    test("1.0E+20", "1.8", Ceiling, "e.2dfdE-31", Greater);
    test("1.0E+20", "1.8", Nearest, "e.2dfcE-31", Less);
    test("1.0E+20", "-1.8", Floor, "2.5cff4E+30", Less);
    test("1.0E+20", "-1.8", Ceiling, "2.5cff8E+30", Greater);
    test("1.0E+20", "-1.8", Nearest, "2.5cff8E+30", Greater);
    test("1.0E+20", "1000.0", Floor, "4.21d4E-71111", Less);
    test("1.0E+20", "1000.0", Ceiling, "4.21d48E-71111", Greater);
    test("1.0E+20", "1000.0", Nearest, "4.21d4E-71111", Less);
    test("1.0E+10", "3.0E+10", Floor, "2.110f4E-892009731208", Less);
    test(
        "1.0E+10",
        "3.0E+10",
        Ceiling,
        "2.110f8E-892009731208",
        Greater,
    );
    test("1.0E+10", "3.0E+10", Nearest, "2.110f4E-892009731208", Less);
    test(
        "1.0E+18",
        "1.0E+18",
        Floor,
        "3.8b7fE-2361183241434822606857",
        Less,
    );
    test(
        "1.0E+18",
        "1.0E+18",
        Ceiling,
        "3.8b7f4E-2361183241434822606857",
        Greater,
    );
    test(
        "1.0E+18",
        "1.0E+18",
        Nearest,
        "3.8b7fE-2361183241434822606857",
        Less,
    );
    test("-1.0E-20", "0.8", Floor, "-1.0E+20", Less);
    test("-1.0E-20", "0.8", Ceiling, "-f.ffffE+19", Greater);
    test("-1.0E-20", "0.8", Nearest, "-1.0E+20", Less);
    test(
        "1.0E-50",
        "-1.000000000000000000000000000000000000000000000000000000000001",
        Floor,
        "-1.0E+60",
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
        "-1.0E+60",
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
        "1.0E+200",
        Greater,
    );
    test(
        "1.0E-200",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "1.0E+200",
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
        "1.0E+20",
        Greater,
    );
    test(
        "1.0E-20",
        "1.0000000000000000000000000000000000000000000000000000000000000000000001",
        Nearest,
        "1.0E+20",
        Greater,
    );
    test(
        "1.0E-20",
        "-0.FFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        Floor,
        "1.0E+30",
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
        "1.0E+30",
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
        "4.adb1E-17934",
        Greater,
    );
    test(
        "1.00000000000001E+300",
        "3C.0",
        Nearest,
        "4.adb1E-17934",
        Greater,
    );
    test(
        "7.FFFF7F5299B93DA97E597265E-10",
        "1.0E+250",
        Floor,
        "2.0E+9",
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
        "-2.0E+9",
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
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec(y, 0);
}

#[test]
#[should_panic]
fn beta_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn beta_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn beta_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.beta_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec(y, 0);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn beta_big_exponent_float_rational_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    x.beta_big_exponent_float_rational_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn beta_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn beta_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::beta_rational_prec_ref_ref(&x, &y, 0);
}

// The enclosure is correct and narrow.
fn check_bracket(x: &Rational, y: &Rational, w: u64) {
    let (lo, hi) = beta_bracket(x, y, w).unwrap();
    let floor = BigExponentFloat::beta_rational_prec_round_ref_ref(x, y, w + 100, Floor).0;
    let ceiling = BigExponentFloat::beta_rational_prec_round_ref_ref(x, y, w + 100, Ceiling).0;
    assert!(lo <= floor);
    assert!(hi >= ceiling);
    assert!(hi.sub_prec(lo, 10).0 <= floor.abs() >> (w - 10));
}

#[test]
fn test_beta_bracket() {
    for (x, y) in [
        ("1/2", "1/2"),
        ("1/3", "2/7"),
        ("22/7", "100"),
        ("-10/3", "2/7"),
        ("-10/3", "11/3"),
        ("-1/3", "100/3"),
        ("-10/3", "-2/7"),
        ("-100/3", "-100/7"),
        ("1/3", "-1000003/3000000"),
        ("-2999999/1000000", "1/3"),
        ("100000000000000000000000000/3", "1/3"),
        ("100000000000000000000000000/3", "-7/3"),
        ("-100000000000000000000000000/3", "7/5"),
        (
            "-100000000000000000000000000/3",
            "100000000000000000000000000/7",
        ),
        (
            "100000000000000000000000000/3",
            "100000000000000000000000000/7",
        ),
        (
            "-100000000000000000000000000/3",
            "-100000000000000000000000000/7",
        ),
        ("1/100000000000000000000000000", "1/3"),
    ] {
        let x = Rational::from_str(x).unwrap();
        let y = Rational::from_str(y).unwrap();
        for w in (64..150).step_by(3).chain([600]) {
            check_bracket(&x, &y, w);
        }
    }
}

fn beta_prec_round_helper(x: BigExponentFloat, y: BigExponentFloat, prec: u64, rm: RoundingMode) {
    let (z, o) = beta_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - B(x, y) = B(y, x)
    let (z_alt, o_alt) = y.beta_prec_round(x, prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&z_alt),
        ComparableBigExponentFloatRef(&z)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn beta_prec_round_properties() {
    big_exponent_float_pair_beta_prec_and_rm_gen()
        .test_properties(|(x, y, prec, rm)| beta_prec_round_helper(x, y, prec, rm));
}

#[test]
fn beta_prec_properties() {
    big_exponent_float_pair_beta_prec_gen().test_properties(|(x, y, prec)| {
        let (z, o) = beta_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.beta_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn beta_rational_prec_round_properties() {
    rational_rational_beta_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        let (z, o) = beta_rational_prec_round_all(x.clone(), y.clone(), prec, rm);
        if let Ok(x) = BigExponentFloat::try_from(&x) {
            let (z_alt, o_alt) =
                x.beta_big_exponent_float_rational_prec_round_ref_ref(&y, prec, rm);
            assert_eq!(
                ComparableBigExponentFloatRef(&z_alt),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        }

        if !z.is_nan() {
            // - B(x + 1, y) + B(x, y + 1) = B(x, y)
            const PREC: u64 = 100;
            let is_pole = |x: &Rational| *x <= 0u32 && x.is_integer();
            let x_1 = &x + Rational::ONE;
            let y_1 = &y + Rational::ONE;
            if !is_pole(&x_1) && !is_pole(&y_1) {
                let a = BigExponentFloat::beta_rational_prec_ref_ref(&x_1, &y, PREC).0;
                let b = BigExponentFloat::beta_rational_prec_ref_ref(&x, &y_1, PREC).0;
                let c = BigExponentFloat::beta_rational_prec_ref_ref(&x, &y, PREC).0;
                let size = (&a).abs().add_prec((&b).abs(), PREC).0;
                let difference = a.add_prec(b, PREC).0.sub_prec(c, PREC).0;
                assert!(difference.abs() <= size >> (PREC - 5));
            }
        }
    });
}

#[test]
fn beta_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, o) = beta_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = BigExponentFloat::beta_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn beta_big_exponent_float_rational_prec_round_properties() {
    big_exponent_float_rational_beta_prec_and_rm_gen().test_properties(|(x, y, prec, rm)| {
        let (z, o) =
            beta_big_exponent_float_rational_prec_round_all(x.clone(), y.clone(), prec, rm);

        // - the result agrees with that of the function of two `Rational`s
        if x.get_exponent().is_some_and(|e| (-1000..=1000).contains(e)) {
            let x = Rational::exact_from(&x);
            let (z_alt, o_alt) = BigExponentFloat::beta_rational_prec_round(x, y, prec, rm);
            assert_eq!(
                ComparableBigExponentFloatRef(&z_alt),
                ComparableBigExponentFloatRef(&z)
            );
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn beta_big_exponent_float_rational_prec_properties() {
    big_exponent_float_rational_unsigned_triple_gen_var_1().test_properties(|(x, y, prec)| {
        let (z, o) = beta_big_exponent_float_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.beta_big_exponent_float_rational_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

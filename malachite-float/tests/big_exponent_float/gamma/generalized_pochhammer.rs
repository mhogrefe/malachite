// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, PowerOf2, UnsignedAbs};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::generalized_pochhammer::generalized_pochhammer_bracket;
use malachite_float::test_util::generators::*;
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_prec_round_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.generalized_pochhammer_prec_round_ref_ref(&y, prec, rm);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.generalized_pochhammer_prec_round_assign(y.clone(), prec, rm);
    let mut z_2 = x.clone();
    let o_2 = z_2.generalized_pochhammer_prec_round_assign_ref(&y, prec, rm);
    for (z_alt, o_alt) in [
        x.clone()
            .generalized_pochhammer_prec_round(y.clone(), prec, rm),
        x.clone()
            .generalized_pochhammer_prec_round_val_ref(&y, prec, rm),
        x.generalized_pochhammer_prec_round_ref_val(y.clone(), prec, rm),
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
fn generalized_pochhammer_prec_all(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = x.generalized_pochhammer_prec_ref_ref(&y, prec);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let o_1 = z_1.generalized_pochhammer_prec_assign(y.clone(), prec);
    let mut z_2 = x.clone();
    let o_2 = z_2.generalized_pochhammer_prec_assign_ref(&y, prec);
    for (z_alt, o_alt) in [
        x.clone().generalized_pochhammer_prec(y.clone(), prec),
        x.clone().generalized_pochhammer_prec_val_ref(&y, prec),
        x.generalized_pochhammer_prec_ref_val(y.clone(), prec),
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
fn test_generalized_pochhammer_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_str(s).unwrap();
        let y = BigExponentFloat::from_str(t).unwrap();
        let (z, o) = generalized_pochhammer_prec_round_all(x.clone(), y.clone(), prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_generalized_pochhammer",
            "({:#x}).generalized_pochhammer_prec_round({:#x}, {prec}, {rm}) = ({:#x}, {o:?})",
            x,
            y,
            z
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, Floor, "0.50", Less);
    test("0.5", "0.5", 1, Ceiling, "1.0", Greater);
    test("0.5", "0.5", 1, Down, "0.50", Less);
    test("0.5", "0.5", 1, Up, "1.0", Greater);
    test("0.5", "0.5", 1, Nearest, "0.50", Less);
    test("0.5", "0.5", 20, Floor, "0.56418896", Less);
    test("0.5", "0.5", 20, Ceiling, "0.5641899", Greater);
    test("0.5", "0.5", 20, Down, "0.56418896", Less);
    test("0.5", "0.5", 20, Up, "0.5641899", Greater);
    test("0.5", "0.5", 20, Nearest, "0.5641899", Greater);
    test(
        "0.5",
        "0.5",
        100,
        Floor,
        "0.5641895835477562869480794515602",
        Less,
    );
    test(
        "0.5",
        "0.5",
        100,
        Ceiling,
        "0.56418958354775628694807945156097",
        Greater,
    );
    test("1.0", "0.5", 1, Floor, "0.50", Less);
    test("1.0", "0.5", 1, Ceiling, "1.0", Greater);
    test("1.0", "0.5", 1, Down, "0.50", Less);
    test("1.0", "0.5", 1, Up, "1.0", Greater);
    test("1.0", "0.5", 1, Nearest, "1.0", Greater);
    test("1.0", "0.5", 20, Floor, "0.8862267", Less);
    test("1.0", "0.5", 20, Ceiling, "0.88622761", Greater);
    test("1.0", "0.5", 20, Down, "0.8862267", Less);
    test("1.0", "0.5", 20, Up, "0.88622761", Greater);
    test("1.0", "0.5", 20, Nearest, "0.8862267", Less);
    test(
        "1.0",
        "0.5",
        100,
        Floor,
        "0.8862269254527580136490837416698",
        Less,
    );
    test(
        "1.0",
        "0.5",
        100,
        Ceiling,
        "0.88622692545275801364908374167063",
        Greater,
    );
    test("2.5", "3.0", 1, Floor, "32.0", Less);
    test("2.5", "3.0", 1, Ceiling, "64.0", Greater);
    test("2.5", "3.0", 1, Down, "32.0", Less);
    test("2.5", "3.0", 1, Up, "64.0", Greater);
    test("2.5", "3.0", 1, Nearest, "32.0", Less);
    test("2.5", "3.0", 20, Floor, "39.38", Equal);
    test("2.5", "3.0", 20, Ceiling, "39.38", Equal);
    test("2.5", "3.0", 20, Down, "39.38", Equal);
    test("2.5", "3.0", 20, Up, "39.38", Equal);
    test("2.5", "3.0", 20, Nearest, "39.38", Equal);
    test("2.5", "3.0", 100, Floor, "39.38", Equal);
    test("2.5", "3.0", 100, Ceiling, "39.38", Equal);
    test("2.5", "-2.0", 1, Floor, "1.0", Less);
    test("2.5", "-2.0", 1, Ceiling, "2.0", Greater);
    test("2.5", "-2.0", 1, Down, "1.0", Less);
    test("2.5", "-2.0", 1, Up, "2.0", Greater);
    test("2.5", "-2.0", 1, Nearest, "1.0", Less);
    test("2.5", "-2.0", 20, Floor, "1.333332", Less);
    test("2.5", "-2.0", 20, Ceiling, "1.3333340", Greater);
    test("2.5", "-2.0", 20, Down, "1.333332", Less);
    test("2.5", "-2.0", 20, Up, "1.3333340", Greater);
    test("2.5", "-2.0", 20, Nearest, "1.3333340", Greater);
    test(
        "2.5",
        "-2.0",
        100,
        Floor,
        "1.333333333333333333333333333332",
        Less,
    );
    test(
        "2.5",
        "-2.0",
        100,
        Ceiling,
        "1.3333333333333333333333333333339",
        Greater,
    );
    test("4.0", "-3.0", 1, Floor, "0.12", Less);
    test("4.0", "-3.0", 1, Ceiling, "0.25", Greater);
    test("4.0", "-3.0", 1, Down, "0.12", Less);
    test("4.0", "-3.0", 1, Up, "0.25", Greater);
    test("4.0", "-3.0", 1, Nearest, "0.12", Less);
    test("4.0", "-3.0", 20, Floor, "0.1666665", Less);
    test("4.0", "-3.0", 20, Ceiling, "0.16666675", Greater);
    test("4.0", "-3.0", 20, Down, "0.1666665", Less);
    test("4.0", "-3.0", 20, Up, "0.16666675", Greater);
    test("4.0", "-3.0", 20, Nearest, "0.16666675", Greater);
    test(
        "4.0",
        "-3.0",
        100,
        Floor,
        "0.1666666666666666666666666666665",
        Less,
    );
    test(
        "4.0",
        "-3.0",
        100,
        Ceiling,
        "0.16666666666666666666666666666673",
        Greater,
    );
    test("-2.0", "-3.0", 1, Floor, "-0.031", Less);
    test("-2.0", "-3.0", 1, Ceiling, "-0.016", Greater);
    test("-2.0", "-3.0", 1, Down, "-0.016", Greater);
    test("-2.0", "-3.0", 1, Up, "-0.031", Less);
    test("-2.0", "-3.0", 1, Nearest, "-0.016", Greater);
    test("-2.0", "-3.0", 20, Floor, "-0.016666681", Less);
    test("-2.0", "-3.0", 20, Ceiling, "-0.01666665", Greater);
    test("-2.0", "-3.0", 20, Down, "-0.01666665", Greater);
    test("-2.0", "-3.0", 20, Up, "-0.016666681", Less);
    test("-2.0", "-3.0", 20, Nearest, "-0.016666681", Less);
    test(
        "-2.0",
        "-3.0",
        100,
        Floor,
        "-0.016666666666666666666666666666678",
        Less,
    );
    test(
        "-2.0",
        "-3.0",
        100,
        Ceiling,
        "-0.01666666666666666666666666666665",
        Greater,
    );
    test("0.0", "-5.0", 1, Floor, "-0.016", Less);
    test("0.0", "-5.0", 1, Ceiling, "-0.0078", Greater);
    test("0.0", "-5.0", 1, Down, "-0.0078", Greater);
    test("0.0", "-5.0", 1, Up, "-0.016", Less);
    test("0.0", "-5.0", 1, Nearest, "-0.0078", Greater);
    test("0.0", "-5.0", 20, Floor, "-0.0083333403", Less);
    test("0.0", "-5.0", 20, Ceiling, "-0.008333325", Greater);
    test("0.0", "-5.0", 20, Down, "-0.008333325", Greater);
    test("0.0", "-5.0", 20, Up, "-0.0083333403", Less);
    test("0.0", "-5.0", 20, Nearest, "-0.0083333403", Less);
    test(
        "0.0",
        "-5.0",
        100,
        Floor,
        "-0.0083333333333333333333333333333391",
        Less,
    );
    test(
        "0.0",
        "-5.0",
        100,
        Ceiling,
        "-0.008333333333333333333333333333327",
        Greater,
    );
    test("0.5", "-1000.0", 1, Floor, "1.0e-2566", Less);
    test("0.5", "-1000.0", 1, Ceiling, "2.1e-2566", Greater);
    test("0.5", "-1000.0", 1, Down, "1.0e-2566", Less);
    test("0.5", "-1000.0", 1, Up, "2.1e-2566", Greater);
    test("0.5", "-1000.0", 1, Nearest, "1.0e-2566", Less);
    test("0.5", "-1000.0", 20, Floor, "1.39311e-2566", Less);
    test("0.5", "-1000.0", 20, Ceiling, "1.3931101e-2566", Greater);
    test("0.5", "-1000.0", 20, Down, "1.39311e-2566", Less);
    test("0.5", "-1000.0", 20, Up, "1.3931101e-2566", Greater);
    test("0.5", "-1000.0", 20, Nearest, "1.39311e-2566", Less);
    test(
        "0.5",
        "-1000.0",
        100,
        Floor,
        "1.393108689123905303510175338545e-2566",
        Less,
    );
    test(
        "0.5",
        "-1000.0",
        100,
        Ceiling,
        "1.3931086891239053035101753385471e-2566",
        Greater,
    );
    test("100.5", "-300.0", 1, Floor, "3.8e-531", Less);
    test("100.5", "-300.0", 1, Ceiling, "7.7e-531", Greater);
    test("100.5", "-300.0", 1, Down, "3.8e-531", Less);
    test("100.5", "-300.0", 1, Up, "7.7e-531", Greater);
    test("100.5", "-300.0", 1, Nearest, "7.7e-531", Greater);
    test("100.5", "-300.0", 20, Floor, "6.0476496e-531", Less);
    test("100.5", "-300.0", 20, Ceiling, "6.047657e-531", Greater);
    test("100.5", "-300.0", 20, Down, "6.0476496e-531", Less);
    test("100.5", "-300.0", 20, Up, "6.047657e-531", Greater);
    test("100.5", "-300.0", 20, Nearest, "6.0476496e-531", Less);
    test(
        "100.5",
        "-300.0",
        100,
        Floor,
        "6.047653152611967061549146290543e-531",
        Less,
    );
    test(
        "100.5",
        "-300.0",
        100,
        Ceiling,
        "6.0476531526119670615491462905490e-531",
        Greater,
    );
    test("-100.5", "-300.0", 1, Floor, "4.6e-712", Less);
    test("-100.5", "-300.0", 1, Ceiling, "9.3e-712", Greater);
    test("-100.5", "-300.0", 1, Down, "4.6e-712", Less);
    test("-100.5", "-300.0", 1, Up, "9.3e-712", Greater);
    test("-100.5", "-300.0", 1, Nearest, "9.3e-712", Greater);
    test("-100.5", "-300.0", 20, Floor, "7.3076181e-712", Less);
    test("-100.5", "-300.0", 20, Ceiling, "7.307627e-712", Greater);
    test("-100.5", "-300.0", 20, Down, "7.3076181e-712", Less);
    test("-100.5", "-300.0", 20, Up, "7.307627e-712", Greater);
    test("-100.5", "-300.0", 20, Nearest, "7.3076181e-712", Less);
    test(
        "-100.5",
        "-300.0",
        100,
        Floor,
        "7.3076184756808900007784059668969e-712",
        Less,
    );
    test(
        "-100.5",
        "-300.0",
        100,
        Ceiling,
        "7.307618475680890000778405966904e-712",
        Greater,
    );
    test("-7.0", "-200.0", 1, Floor, "3.8e-388", Less);
    test("-7.0", "-200.0", 1, Ceiling, "7.5e-388", Greater);
    test("-7.0", "-200.0", 1, Down, "3.8e-388", Less);
    test("-7.0", "-200.0", 1, Up, "7.5e-388", Greater);
    test("-7.0", "-200.0", 1, Nearest, "3.8e-388", Less);
    test("-7.0", "-200.0", 20, Floor, "4.347866e-388", Less);
    test("-7.0", "-200.0", 20, Ceiling, "4.3478730e-388", Greater);
    test("-7.0", "-200.0", 20, Down, "4.347866e-388", Less);
    test("-7.0", "-200.0", 20, Up, "4.3478730e-388", Greater);
    test("-7.0", "-200.0", 20, Nearest, "4.3478730e-388", Greater);
    test(
        "-7.0",
        "-200.0",
        100,
        Floor,
        "4.3478728730825176061781382442321e-388",
        Less,
    );
    test(
        "-7.0",
        "-200.0",
        100,
        Ceiling,
        "4.347872873082517606178138244238e-388",
        Greater,
    );
    test("0.75", "-0.25", 1, Floor, "1.0", Less);
    test("0.75", "-0.25", 1, Ceiling, "2.0", Greater);
    test("0.75", "-0.25", 1, Down, "1.0", Less);
    test("0.75", "-0.25", 1, Up, "2.0", Greater);
    test("0.75", "-0.25", 1, Nearest, "1.0", Less);
    test("0.75", "-0.25", 20, Floor, "1.446407", Less);
    test("0.75", "-0.25", 20, Ceiling, "1.4464092", Greater);
    test("0.75", "-0.25", 20, Down, "1.446407", Less);
    test("0.75", "-0.25", 20, Up, "1.4464092", Greater);
    test("0.75", "-0.25", 20, Nearest, "1.4464092", Greater);
    test(
        "0.75",
        "-0.25",
        100,
        Floor,
        "1.4464090846320771425357014498424",
        Less,
    );
    test(
        "0.75",
        "-0.25",
        100,
        Ceiling,
        "1.446409084632077142535701449844",
        Greater,
    );
    test("0.3", "2.5", 1, Floor, "0.50", Less);
    test("0.3", "2.5", 1, Ceiling, "1.0", Greater);
    test("0.3", "2.5", 1, Down, "0.50", Less);
    test("0.3", "2.5", 1, Up, "1.0", Greater);
    test("0.3", "2.5", 1, Nearest, "0.50", Less);
    test("0.3", "2.5", 20, Floor, "0.5911369", Less);
    test("0.3", "2.5", 20, Ceiling, "0.59113789", Greater);
    test("0.3", "2.5", 20, Down, "0.5911369", Less);
    test("0.3", "2.5", 20, Up, "0.59113789", Greater);
    test("0.3", "2.5", 20, Nearest, "0.59113789", Greater);
    test(
        "0.3",
        "2.5",
        100,
        Floor,
        "0.59113769279358942349212089118272",
        Less,
    );
    test(
        "0.3",
        "2.5",
        100,
        Ceiling,
        "0.5911376927935894234921208911835",
        Greater,
    );
    test("-2.5", "0.25", 1, Floor, "1.0", Less);
    test("-2.5", "0.25", 1, Ceiling, "2.0", Greater);
    test("-2.5", "0.25", 1, Down, "1.0", Less);
    test("-2.5", "0.25", 1, Up, "2.0", Greater);
    test("-2.5", "0.25", 1, Nearest, "2.0", Greater);
    test("-2.5", "0.25", 20, Floor, "1.8436451", Less);
    test("-2.5", "0.25", 20, Ceiling, "1.843647", Greater);
    test("-2.5", "0.25", 20, Down, "1.8436451", Less);
    test("-2.5", "0.25", 20, Up, "1.843647", Greater);
    test("-2.5", "0.25", 20, Nearest, "1.843647", Greater);
    test(
        "-2.5",
        "0.25",
        100,
        Floor,
        "1.843646237430115601420781598327",
        Less,
    );
    test(
        "-2.5",
        "0.25",
        100,
        Ceiling,
        "1.8436462374301156014207815983285",
        Greater,
    );
    test("-2.5", "5.25", 1, Floor, "-2.0", Less);
    test("-2.5", "5.25", 1, Ceiling, "-1.0", Greater);
    test("-2.5", "5.25", 1, Down, "-1.0", Greater);
    test("-2.5", "5.25", 1, Up, "-2.0", Less);
    test("-2.5", "5.25", 1, Nearest, "-2.0", Less);
    test("-2.5", "5.25", 20, Floor, "-1.701412", Less);
    test("-2.5", "5.25", 20, Ceiling, "-1.7014103", Greater);
    test("-2.5", "5.25", 20, Down, "-1.7014103", Greater);
    test("-2.5", "5.25", 20, Up, "-1.701412", Less);
    test("-2.5", "5.25", 20, Nearest, "-1.701412", Less);
    test(
        "-2.5",
        "5.25",
        100,
        Floor,
        "-1.7014118109096281673267955179896",
        Less,
    );
    test(
        "-2.5",
        "5.25",
        100,
        Ceiling,
        "-1.701411810909628167326795517988",
        Greater,
    );
    test("2.5", "-5.25", 1, Floor, "-1.0", Less);
    test("2.5", "-5.25", 1, Ceiling, "-0.50", Greater);
    test("2.5", "-5.25", 1, Down, "-0.50", Greater);
    test("2.5", "-5.25", 1, Up, "-1.0", Less);
    test("2.5", "-5.25", 1, Nearest, "-1.0", Less);
    test("2.5", "-5.25", 20, Floor, "-0.75563717", Less);
    test("2.5", "-5.25", 20, Ceiling, "-0.7556362", Greater);
    test("2.5", "-5.25", 20, Down, "-0.7556362", Greater);
    test("2.5", "-5.25", 20, Up, "-0.75563717", Less);
    test("2.5", "-5.25", 20, Nearest, "-0.7556362", Greater);
    test(
        "2.5",
        "-5.25",
        100,
        Floor,
        "-0.7556363984443612696462986148131",
        Less,
    );
    test(
        "2.5",
        "-5.25",
        100,
        Ceiling,
        "-0.75563639844436126964629861481226",
        Greater,
    );
    test("-3.7", "-2.6", 1, Floor, "-0.016", Less);
    test("-3.7", "-2.6", 1, Ceiling, "-0.0078", Greater);
    test("-3.7", "-2.6", 1, Down, "-0.0078", Greater);
    test("-3.7", "-2.6", 1, Up, "-0.016", Less);
    test("-3.7", "-2.6", 1, Nearest, "-0.016", Less);
    test("-3.7", "-2.6", 20, Floor, "-0.01329190", Less);
    test("-3.7", "-2.6", 20, Ceiling, "-0.013291880", Greater);
    test("-3.7", "-2.6", 20, Down, "-0.013291880", Greater);
    test("-3.7", "-2.6", 20, Up, "-0.01329190", Less);
    test("-3.7", "-2.6", 20, Nearest, "-0.01329190", Less);
    test(
        "-3.7",
        "-2.6",
        100,
        Floor,
        "-0.013291890631019080782981495044902",
        Less,
    );
    test(
        "-3.7",
        "-2.6",
        100,
        Ceiling,
        "-0.01329189063101908078298149504489",
        Greater,
    );
    test("-3.7", "1.2", 1, Floor, "-4.0", Less);
    test("-3.7", "1.2", 1, Ceiling, "-2.0", Greater);
    test("-3.7", "1.2", 1, Down, "-2.0", Greater);
    test("-3.7", "1.2", 1, Up, "-4.0", Less);
    test("-3.7", "1.2", 1, Nearest, "-4.0", Less);
    test("-3.7", "1.2", 20, Floor, "-3.8625374", Less);
    test("-3.7", "1.2", 20, Ceiling, "-3.862534", Greater);
    test("-3.7", "1.2", 20, Down, "-3.862534", Greater);
    test("-3.7", "1.2", 20, Up, "-3.8625374", Less);
    test("-3.7", "1.2", 20, Nearest, "-3.862534", Greater);
    test(
        "-3.7",
        "1.2",
        100,
        Floor,
        "-3.8625340179258384448218517289148",
        Less,
    );
    test(
        "-3.7",
        "1.2",
        100,
        Ceiling,
        "-3.862534017925838444821851728912",
        Greater,
    );
    test("100.5", "-1000.25", 1, Floor, "2.0e-2426", Less);
    test("100.5", "-1000.25", 1, Ceiling, "4.0e-2426", Greater);
    test("100.5", "-1000.25", 1, Down, "2.0e-2426", Less);
    test("100.5", "-1000.25", 1, Up, "4.0e-2426", Greater);
    test("100.5", "-1000.25", 1, Nearest, "4.0e-2426", Greater);
    test("100.5", "-1000.25", 20, Floor, "3.8666381e-2426", Less);
    test("100.5", "-1000.25", 20, Ceiling, "3.866642e-2426", Greater);
    test("100.5", "-1000.25", 20, Down, "3.8666381e-2426", Less);
    test("100.5", "-1000.25", 20, Up, "3.866642e-2426", Greater);
    test("100.5", "-1000.25", 20, Nearest, "3.866642e-2426", Greater);
    test(
        "100.5",
        "-1000.25",
        100,
        Floor,
        "3.8666401838635949698211444193e-2426",
        Less,
    );
    test(
        "100.5",
        "-1000.25",
        100,
        Ceiling,
        "3.8666401838635949698211444192857e-2426",
        Greater,
    );
    test("1000000.0", "0.5", 1, Floor, "5.1e2", Less);
    test("1000000.0", "0.5", 1, Ceiling, "1.0e3", Greater);
    test("1000000.0", "0.5", 1, Down, "5.1e2", Less);
    test("1000000.0", "0.5", 1, Up, "1.0e3", Greater);
    test("1000000.0", "0.5", 1, Nearest, "1.0e3", Greater);
    test("1000000.0", "0.5", 20, Floor, "999.99902", Less);
    test("1000000.0", "0.5", 20, Ceiling, "1000.0", Greater);
    test("1000000.0", "0.5", 20, Down, "999.99902", Less);
    test("1000000.0", "0.5", 20, Up, "1000.0", Greater);
    test("1000000.0", "0.5", 20, Nearest, "1000.0", Greater);
    test(
        "1000000.0",
        "0.5",
        100,
        Floor,
        "999.99987500000781250488281185866",
        Less,
    );
    test(
        "1000000.0",
        "0.5",
        100,
        Ceiling,
        "999.9998750000078125048828118595",
        Greater,
    );
    test("1.0e25", "100.3", 1, Floor, "1.9e2507", Less);
    test("1.0e25", "100.3", 1, Ceiling, "3.8e2507", Greater);
    test("1.0e25", "100.3", 1, Down, "1.9e2507", Less);
    test("1.0e25", "100.3", 1, Up, "3.8e2507", Greater);
    test("1.0e25", "100.3", 1, Nearest, "1.9e2507", Less);
    test("1.0e25", "100.3", 20, Floor, "2.027192e2507", Less);
    test("1.0e25", "100.3", 20, Ceiling, "2.0271953e2507", Greater);
    test("1.0e25", "100.3", 20, Down, "2.027192e2507", Less);
    test("1.0e25", "100.3", 20, Up, "2.0271953e2507", Greater);
    test("1.0e25", "100.3", 20, Nearest, "2.027192e2507", Less);
    test(
        "1.0e25",
        "100.3",
        100,
        Floor,
        "2.027191748736590308762086878408e2507",
        Less,
    );
    test(
        "1.0e25",
        "100.3",
        100,
        Ceiling,
        "2.0271917487365903087620868784114e2507",
        Greater,
    );
    test("1.0e25", "-100.3", 1, Floor, "2.6e-2508", Less);
    test("1.0e25", "-100.3", 1, Ceiling, "5.3e-2508", Greater);
    test("1.0e25", "-100.3", 1, Down, "2.6e-2508", Less);
    test("1.0e25", "-100.3", 1, Up, "5.3e-2508", Greater);
    test("1.0e25", "-100.3", 1, Nearest, "5.3e-2508", Greater);
    test("1.0e25", "-100.3", 20, Floor, "4.9329321e-2508", Less);
    test("1.0e25", "-100.3", 20, Ceiling, "4.932937e-2508", Greater);
    test("1.0e25", "-100.3", 20, Down, "4.9329321e-2508", Less);
    test("1.0e25", "-100.3", 20, Up, "4.932937e-2508", Greater);
    test("1.0e25", "-100.3", 20, Nearest, "4.9329321e-2508", Less);
    test(
        "1.0e25",
        "-100.3",
        100,
        Floor,
        "4.932932469872331854482421316187e-2508",
        Less,
    );
    test(
        "1.0e25",
        "-100.3",
        100,
        Ceiling,
        "4.9329324698723318544824213161916e-2508",
        Greater,
    );
    test("-1000000.3", "500000.1", 1, Floor, "2.7e2933368", Less);
    test("-1000000.3", "500000.1", 1, Ceiling, "5.4e2933368", Greater);
    test("-1000000.3", "500000.1", 1, Down, "2.7e2933368", Less);
    test("-1000000.3", "500000.1", 1, Up, "5.4e2933368", Greater);
    test("-1000000.3", "500000.1", 1, Nearest, "5.4e2933368", Greater);
    test(
        "-1000000.3",
        "500000.1",
        20,
        Floor,
        "4.579756e2933368",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Ceiling,
        "4.5797613e2933368",
        Greater,
    );
    test("-1000000.3", "500000.1", 20, Down, "4.579756e2933368", Less);
    test(
        "-1000000.3",
        "500000.1",
        20,
        Up,
        "4.5797613e2933368",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        20,
        Nearest,
        "4.5797613e2933368",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        100,
        Floor,
        "4.5797598006762860655704418204930e2933368",
        Less,
    );
    test(
        "-1000000.3",
        "500000.1",
        100,
        Ceiling,
        "4.579759800676286065570441820497e2933368",
        Greater,
    );
    test("-1000000.3", "-500000.1", 1, Floor, "2.0e-3046991", Less);
    test(
        "-1000000.3",
        "-500000.1",
        1,
        Ceiling,
        "4.0e-3046991",
        Greater,
    );
    test("-1000000.3", "-500000.1", 1, Down, "2.0e-3046991", Less);
    test("-1000000.3", "-500000.1", 1, Up, "4.0e-3046991", Greater);
    test(
        "-1000000.3",
        "-500000.1",
        1,
        Nearest,
        "4.0e-3046991",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Floor,
        "3.6645744e-3046991",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Ceiling,
        "3.66458e-3046991",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Down,
        "3.6645744e-3046991",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Up,
        "3.66458e-3046991",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        20,
        Nearest,
        "3.66458e-3046991",
        Greater,
    );
    test(
        "-1000000.3",
        "-500000.1",
        100,
        Floor,
        "3.6645779605173508454379769305061e-3046991",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        100,
        Ceiling,
        "3.664577960517350845437976930509e-3046991",
        Greater,
    );
    test("-2047.984375", "2048.25", 1, Floor, "4.6e5892", Less);
    test("-2047.984375", "2048.25", 1, Ceiling, "9.2e5892", Greater);
    test("-2047.984375", "2048.25", 1, Down, "4.6e5892", Less);
    test("-2047.984375", "2048.25", 1, Up, "9.2e5892", Greater);
    test("-2047.984375", "2048.25", 1, Nearest, "9.2e5892", Greater);
    test("-2047.984375", "2048.25", 20, Floor, "7.88664e5892", Less);
    test(
        "-2047.984375",
        "2048.25",
        20,
        Ceiling,
        "7.8866440e5892",
        Greater,
    );
    test("-2047.984375", "2048.25", 20, Down, "7.88664e5892", Less);
    test("-2047.984375", "2048.25", 20, Up, "7.8866440e5892", Greater);
    test(
        "-2047.984375",
        "2048.25",
        20,
        Nearest,
        "7.8866440e5892",
        Greater,
    );
    test(
        "-2047.984375",
        "2048.25",
        100,
        Floor,
        "7.8866430476146120677319244100406e5892",
        Less,
    );
    test(
        "-2047.984375",
        "2048.25",
        100,
        Ceiling,
        "7.886643047614612067731924410048e5892",
        Greater,
    );
    test("3.0", "-2.0", 10, Exact, "0.50", Equal);
    test("0.0", "-1.0", 10, Exact, "-1.0", Equal);
    test("0.5", "-1.0", 10, Exact, "-2.0", Equal);
    test("2.5", "3.0", 10, Exact, "39.38", Equal);
    test("-2.0", "0.5", 10, Exact, "0.0", Equal);
}

#[test]
fn test_generalized_pochhammer_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_prec_all(
            BigExponentFloat::from_str(s).unwrap(),
            BigExponentFloat::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("0.5", "0.5", 1, "0.50", Less);
    test("0.5", "0.5", 20, "0.5641899", Greater);
    test("0.5", "0.5", 53, "0.56418958354775628", Less);
    test(
        "0.5",
        "0.5",
        200,
        "0.5641895835477562869480794515607725858440506293289988568440860",
        Greater,
    );
    test("1.0", "0.5", 1, "1.0", Greater);
    test("1.0", "0.5", 20, "0.8862267", Less);
    test("1.0", "0.5", 53, "0.88622692545275805", Greater);
    test(
        "1.0",
        "0.5",
        200,
        "0.88622692545275801364908374167057259139877472806119356410690388",
        Less,
    );
    test("2.5", "3.0", 1, "32.0", Less);
    test("2.5", "3.0", 20, "39.38", Equal);
    test("2.5", "3.0", 53, "39.38", Equal);
    test("2.5", "3.0", 200, "39.38", Equal);
    test("2.5", "-2.0", 1, "1.0", Less);
    test("2.5", "-2.0", 20, "1.3333340", Greater);
    test("2.5", "-2.0", 53, "1.3333333333333333", Less);
    test(
        "2.5",
        "-2.0",
        200,
        "1.3333333333333333333333333333333333333333333333333333333333337",
        Greater,
    );
    test("4.0", "-3.0", 1, "0.12", Less);
    test("4.0", "-3.0", 20, "0.16666675", Greater);
    test("4.0", "-3.0", 53, "0.16666666666666666", Less);
    test(
        "4.0",
        "-3.0",
        200,
        "0.16666666666666666666666666666666666666666666666666666666666672",
        Greater,
    );
    test("-2.0", "-3.0", 1, "-0.016", Greater);
    test("-2.0", "-3.0", 20, "-0.016666681", Less);
    test("-2.0", "-3.0", 53, "-0.016666666666666666", Greater);
    test(
        "-2.0",
        "-3.0",
        200,
        "-0.016666666666666666666666666666666666666666666666666666666666676",
        Less,
    );
    test("0.0", "-5.0", 1, "-0.0078", Greater);
    test("0.0", "-5.0", 20, "-0.0083333403", Less);
    test("0.0", "-5.0", 53, "-0.0083333333333333332", Greater);
    test(
        "0.0",
        "-5.0",
        200,
        "-0.0083333333333333333333333333333333333333333333333333333333333379",
        Less,
    );
    test("0.5", "-1000.0", 1, "1.0e-2566", Less);
    test("0.5", "-1000.0", 20, "1.39311e-2566", Less);
    test("0.5", "-1000.0", 53, "1.3931086891239053e-2566", Less);
    test(
        "0.5",
        "-1000.0",
        200,
        "1.393108689123905303510175338546103530355359537176257785057419e-2566",
        Greater,
    );
    test("100.5", "-300.0", 1, "7.7e-531", Greater);
    test("100.5", "-300.0", 20, "6.0476496e-531", Less);
    test("100.5", "-300.0", 53, "6.0476531526119672e-531", Greater);
    test(
        "100.5",
        "-300.0",
        200,
        "6.0476531526119670615491462905455813923716128975912284832008357e-531",
        Greater,
    );
    test("-100.5", "-300.0", 1, "9.3e-712", Greater);
    test("-100.5", "-300.0", 20, "7.3076181e-712", Less);
    test("-100.5", "-300.0", 53, "7.3076184756808903e-712", Greater);
    test(
        "-100.5",
        "-300.0",
        200,
        "7.307618475680890000778405966897751674900986887097646348238524e-712",
        Greater,
    );
    test("-7.0", "-200.0", 1, "3.8e-388", Less);
    test("-7.0", "-200.0", 20, "4.3478730e-388", Greater);
    test("-7.0", "-200.0", 53, "4.3478728730825179e-388", Greater);
    test(
        "-7.0",
        "-200.0",
        200,
        "4.3478728730825176061781382442374513581564969103112934312704230e-388",
        Greater,
    );
    test("0.75", "-0.25", 1, "1.0", Less);
    test("0.75", "-0.25", 20, "1.4464092", Greater);
    test("0.75", "-0.25", 53, "1.4464090846320772", Greater);
    test(
        "0.75",
        "-0.25",
        200,
        "1.446409084632077142535701449843129003398744062829433434874646",
        Less,
    );
    test("0.3", "2.5", 1, "0.50", Less);
    test("0.3", "2.5", 20, "0.59113789", Greater);
    test("0.3", "2.5", 53, "0.5911376927935894", Less);
    test(
        "0.3",
        "2.5",
        200,
        "0.59113769279358942349212089118304395998155723345238557822492725",
        Less,
    );
    test("-2.5", "0.25", 1, "2.0", Greater);
    test("-2.5", "0.25", 20, "1.843647", Greater);
    test("-2.5", "0.25", 53, "1.8436462374301157", Greater);
    test(
        "-2.5",
        "0.25",
        200,
        "1.84364623743011560142078159832814304689910619376672409900901",
        Greater,
    );
    test("-2.5", "5.25", 1, "-2.0", Less);
    test("-2.5", "5.25", 20, "-1.701412", Less);
    test("-2.5", "5.25", 53, "-1.7014118109096281", Greater);
    test(
        "-2.5",
        "5.25",
        200,
        "-1.701411810909628167326795517988374198554350930771049095276868",
        Greater,
    );
    test("2.5", "-5.25", 1, "-1.0", Less);
    test("2.5", "-5.25", 20, "-0.7556362", Greater);
    test("2.5", "-5.25", 53, "-0.75563639844436126", Greater);
    test(
        "2.5",
        "-5.25",
        200,
        "-0.75563639844436126964629861481254910633448242052077468827274922",
        Greater,
    );
    test("-3.7", "-2.6", 1, "-0.016", Less);
    test("-3.7", "-2.6", 20, "-0.01329190", Less);
    test("-3.7", "-2.6", 53, "-0.013291890631019081", Less);
    test(
        "-3.7",
        "-2.6",
        200,
        "-0.013291890631019080782981495044899912148371959552643947986627148",
        Greater,
    );
    test("-3.7", "1.2", 1, "-4.0", Less);
    test("-3.7", "1.2", 20, "-3.862534", Greater);
    test("-3.7", "1.2", 53, "-3.8625340179258383", Greater);
    test(
        "-3.7",
        "1.2",
        200,
        "-3.8625340179258384448218517289138592198169693366925008365406395",
        Greater,
    );
    test("100.5", "-1000.25", 1, "4.0e-2426", Greater);
    test("100.5", "-1000.25", 20, "3.866642e-2426", Greater);
    test("100.5", "-1000.25", 53, "3.8666401838635951e-2426", Greater);
    test(
        "100.5",
        "-1000.25",
        200,
        "3.8666401838635949698211444192827651312132835406297586600872346e-2426",
        Greater,
    );
    test("1000000.0", "0.5", 1, "1.0e3", Greater);
    test("1000000.0", "0.5", 20, "1000.0", Greater);
    test("1000000.0", "0.5", 53, "999.99987500000782", Greater);
    test(
        "1000000.0",
        "0.5",
        200,
        "999.9998750000078125048828118591293373109982025422154299539561",
        Less,
    );
    test("1.0e25", "100.3", 1, "1.9e2507", Less);
    test("1.0e25", "100.3", 20, "2.027192e2507", Less);
    test("1.0e25", "100.3", 53, "2.0271917487365905e2507", Greater);
    test(
        "1.0e25",
        "100.3",
        200,
        "2.0271917487365903087620868784084520772472922182906363908393871e2507",
        Greater,
    );
    test("1.0e25", "-100.3", 1, "5.3e-2508", Greater);
    test("1.0e25", "-100.3", 20, "4.9329321e-2508", Less);
    test("1.0e25", "-100.3", 53, "4.9329324698723321e-2508", Greater);
    test(
        "1.0e25",
        "-100.3",
        200,
        "4.932932469872331854482421316188652780437887167955686810686986e-2508",
        Greater,
    );
    test("-1000000.3", "500000.1", 1, "5.4e2933368", Greater);
    test("-1000000.3", "500000.1", 20, "4.5797613e2933368", Greater);
    test(
        "-1000000.3",
        "500000.1",
        53,
        "4.5797598006762863e2933368",
        Greater,
    );
    test(
        "-1000000.3",
        "500000.1",
        200,
        "4.579759800676286065570441820494279602332893175946960036466376e2933368",
        Less,
    );
    test("-1000000.3", "-500000.1", 1, "4.0e-3046991", Greater);
    test("-1000000.3", "-500000.1", 20, "3.66458e-3046991", Greater);
    test(
        "-1000000.3",
        "-500000.1",
        53,
        "3.6645779605173507e-3046991",
        Less,
    );
    test(
        "-1000000.3",
        "-500000.1",
        200,
        "3.664577960517350845437976930507558865252195260365242597084141e-3046991",
        Less,
    );
    test("-2047.984375", "2048.25", 1, "9.2e5892", Greater);
    test("-2047.984375", "2048.25", 20, "7.8866440e5892", Greater);
    test(
        "-2047.984375",
        "2048.25",
        53,
        "7.8866430476146121e5892",
        Greater,
    );
    test(
        "-2047.984375",
        "2048.25",
        200,
        "7.886643047614612067731924410045642236376068165630842294785700e5892",
        Less,
    );
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn generalized_pochhammer_rational_prec_round_all(
    x: Rational,
    y: Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (z, o) =
        BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, prec, rm);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        BigExponentFloat::generalized_pochhammer_rational_prec_round(
            x.clone(),
            y.clone(),
            prec,
            rm,
        ),
        BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref(
            x.clone(),
            &y,
            prec,
            rm,
        ),
        BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val(
            &x,
            y.clone(),
            prec,
            rm,
        ),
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
fn generalized_pochhammer_rational_prec_all(
    x: Rational,
    y: Rational,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    let (z, o) = BigExponentFloat::generalized_pochhammer_rational_prec_ref_ref(&x, &y, prec);
    assert!(z.is_valid());
    for (z_alt, o_alt) in [
        BigExponentFloat::generalized_pochhammer_rational_prec(x.clone(), y.clone(), prec),
        BigExponentFloat::generalized_pochhammer_rational_prec_val_ref(x.clone(), &y, prec),
        BigExponentFloat::generalized_pochhammer_rational_prec_ref_val(&x, y.clone(), prec),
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
fn test_generalized_pochhammer_rational_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_rational_prec_round_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
            rm,
        );
        oracle_row!(
            "azurite",
            "az_big_exponent_float_generalized_pochhammer_rational",
            "BigExponentFloat::generalized_pochhammer_rational_prec_round({s}, {t}, {prec}, {rm}) = ({:#x}, {o:?})",
            z
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, Floor, "0.50", Less);
    test("1/2", "1/2", 1, Ceiling, "1.0", Greater);
    test("1/2", "1/2", 1, Down, "0.50", Less);
    test("1/2", "1/2", 1, Up, "1.0", Greater);
    test("1/2", "1/2", 1, Nearest, "0.50", Less);
    test("1/2", "1/2", 20, Floor, "0.56418896", Less);
    test("1/2", "1/2", 20, Ceiling, "0.5641899", Greater);
    test("1/2", "1/2", 20, Down, "0.56418896", Less);
    test("1/2", "1/2", 20, Up, "0.5641899", Greater);
    test("1/2", "1/2", 20, Nearest, "0.5641899", Greater);
    test(
        "1/2",
        "1/2",
        100,
        Floor,
        "0.5641895835477562869480794515602",
        Less,
    );
    test(
        "1/2",
        "1/2",
        100,
        Ceiling,
        "0.56418958354775628694807945156097",
        Greater,
    );
    test("1/3", "2/7", 1, Floor, "0.50", Less);
    test("1/3", "2/7", 1, Ceiling, "1.0", Greater);
    test("1/3", "2/7", 1, Down, "0.50", Less);
    test("1/3", "2/7", 1, Up, "1.0", Greater);
    test("1/3", "2/7", 1, Nearest, "0.50", Less);
    test("1/3", "2/7", 20, Floor, "0.5401630", Less);
    test("1/3", "2/7", 20, Ceiling, "0.54016399", Greater);
    test("1/3", "2/7", 20, Down, "0.5401630", Less);
    test("1/3", "2/7", 20, Up, "0.54016399", Greater);
    test("1/3", "2/7", 20, Nearest, "0.5401630", Less);
    test(
        "1/3",
        "2/7",
        100,
        Floor,
        "0.5401634455820573263819960743683",
        Less,
    );
    test(
        "1/3",
        "2/7",
        100,
        Ceiling,
        "0.54016344558205732638199607436909",
        Greater,
    );
    test("1/3", "-1", 1, Floor, "-2.0", Less);
    test("1/3", "-1", 1, Ceiling, "-1.0", Greater);
    test("1/3", "-1", 1, Down, "-1.0", Greater);
    test("1/3", "-1", 1, Up, "-2.0", Less);
    test("1/3", "-1", 1, Nearest, "-2.0", Less);
    test("1/3", "-1", 20, Floor, "-1.5", Equal);
    test("1/3", "-1", 20, Ceiling, "-1.5", Equal);
    test("1/3", "-1", 20, Down, "-1.5", Equal);
    test("1/3", "-1", 20, Up, "-1.5", Equal);
    test("1/3", "-1", 20, Nearest, "-1.5", Equal);
    test("1/3", "-1", 100, Floor, "-1.5", Equal);
    test("1/3", "-1", 100, Ceiling, "-1.5", Equal);
    test("1/3", "-3", 1, Floor, "-0.50", Less);
    test("1/3", "-3", 1, Ceiling, "-0.25", Greater);
    test("1/3", "-3", 1, Down, "-0.25", Greater);
    test("1/3", "-3", 1, Up, "-0.50", Less);
    test("1/3", "-3", 1, Nearest, "-0.25", Greater);
    test("1/3", "-3", 20, Floor, "-0.33750010", Less);
    test("1/3", "-3", 20, Ceiling, "-0.3374996", Greater);
    test("1/3", "-3", 20, Down, "-0.3374996", Greater);
    test("1/3", "-3", 20, Up, "-0.33750010", Less);
    test("1/3", "-3", 20, Nearest, "-0.33750010", Less);
    test(
        "1/3",
        "-3",
        100,
        Floor,
        "-0.33750000000000000000000000000008",
        Less,
    );
    test(
        "1/3",
        "-3",
        100,
        Ceiling,
        "-0.3374999999999999999999999999997",
        Greater,
    );
    test("1/3", "10", 1, Floor, "2.6e5", Less);
    test("1/3", "10", 1, Ceiling, "5.2e5", Greater);
    test("1/3", "10", 1, Down, "2.6e5", Less);
    test("1/3", "10", 1, Up, "5.2e5", Greater);
    test("1/3", "10", 1, Nearest, "2.6e5", Less);
    test("1/3", "10", 20, Floor, "288591.0", Less);
    test("1/3", "10", 20, Ceiling, "288591.50", Greater);
    test("1/3", "10", 20, Down, "288591.0", Less);
    test("1/3", "10", 20, Up, "288591.50", Greater);
    test("1/3", "10", 20, Nearest, "288591.0", Less);
    test(
        "1/3",
        "10",
        100,
        Floor,
        "288591.23778556791816965570966478",
        Less,
    );
    test(
        "1/3",
        "10",
        100,
        Ceiling,
        "288591.2377855679181696557096652",
        Greater,
    );
    test("4/3", "-3", 1, Floor, "2.0", Less);
    test("4/3", "-3", 1, Ceiling, "4.0", Greater);
    test("4/3", "-3", 1, Down, "2.0", Less);
    test("4/3", "-3", 1, Up, "4.0", Greater);
    test("4/3", "-3", 1, Nearest, "2.0", Less);
    test("4/3", "-3", 20, Floor, "2.699997", Less);
    test("4/3", "-3", 20, Ceiling, "2.7000008", Greater);
    test("4/3", "-3", 20, Down, "2.699997", Less);
    test("4/3", "-3", 20, Up, "2.7000008", Greater);
    test("4/3", "-3", 20, Nearest, "2.7000008", Greater);
    test(
        "4/3",
        "-3",
        100,
        Floor,
        "2.699999999999999999999999999997",
        Less,
    );
    test(
        "4/3",
        "-3",
        100,
        Ceiling,
        "2.7000000000000000000000000000006",
        Greater,
    );
    test("-10/3", "-7", 1, Floor, "-1.9e-6", Less);
    test("-10/3", "-7", 1, Ceiling, "-9.5e-7", Greater);
    test("-10/3", "-7", 1, Down, "-9.5e-7", Greater);
    test("-10/3", "-7", 1, Up, "-1.9e-6", Less);
    test("-10/3", "-7", 1, Nearest, "-9.5e-7", Greater);
    test("-10/3", "-7", 20, Floor, "-1.15918e-6", Less);
    test("-10/3", "-7", 20, Ceiling, "-1.1591746e-6", Greater);
    test("-10/3", "-7", 20, Down, "-1.1591746e-6", Greater);
    test("-10/3", "-7", 20, Up, "-1.15918e-6", Less);
    test("-10/3", "-7", 20, Nearest, "-1.15918e-6", Less);
    test(
        "-10/3",
        "-7",
        100,
        Floor,
        "-1.159176137953727087852724525051e-6",
        Less,
    );
    test(
        "-10/3",
        "-7",
        100,
        Ceiling,
        "-1.1591761379537270878527245250496e-6",
        Greater,
    );
    test("22/7", "-1000", 1, Floor, "-2.8e-2558", Less);
    test("22/7", "-1000", 1, Ceiling, "-1.4e-2558", Greater);
    test("22/7", "-1000", 1, Down, "-1.4e-2558", Greater);
    test("22/7", "-1000", 1, Up, "-2.8e-2558", Less);
    test("22/7", "-1000", 1, Nearest, "-1.4e-2558", Greater);
    test("22/7", "-1000", 20, Floor, "-2.1001024e-2558", Less);
    test("22/7", "-1000", 20, Ceiling, "-2.100100e-2558", Greater);
    test("22/7", "-1000", 20, Down, "-2.100100e-2558", Greater);
    test("22/7", "-1000", 20, Up, "-2.1001024e-2558", Less);
    test("22/7", "-1000", 20, Nearest, "-2.100100e-2558", Greater);
    test(
        "22/7",
        "-1000",
        100,
        Floor,
        "-2.1001002353111759605339595470839e-2558",
        Less,
    );
    test(
        "22/7",
        "-1000",
        100,
        Ceiling,
        "-2.100100235311175960533959547082e-2558",
        Greater,
    );
    test("-22/7", "-1000", 1, Floor, "6.1e-2577", Less);
    test("-22/7", "-1000", 1, Ceiling, "1.2e-2576", Greater);
    test("-22/7", "-1000", 1, Down, "6.1e-2577", Less);
    test("-22/7", "-1000", 1, Up, "1.2e-2576", Greater);
    test("-22/7", "-1000", 1, Nearest, "6.1e-2577", Less);
    test("-22/7", "-1000", 20, Floor, "6.62651e-2577", Less);
    test("-22/7", "-1000", 20, Ceiling, "6.6265234e-2577", Greater);
    test("-22/7", "-1000", 20, Down, "6.62651e-2577", Less);
    test("-22/7", "-1000", 20, Up, "6.6265234e-2577", Greater);
    test("-22/7", "-1000", 20, Nearest, "6.62651e-2577", Less);
    test(
        "-22/7",
        "-1000",
        100,
        Floor,
        "6.6265128228146903146531682562912e-2577",
        Less,
    );
    test(
        "-22/7",
        "-1000",
        100,
        Ceiling,
        "6.626512822814690314653168256301e-2577",
        Greater,
    );
    test("5", "-4", 1, Floor, "0.031", Less);
    test("5", "-4", 1, Ceiling, "0.062", Greater);
    test("5", "-4", 1, Down, "0.031", Less);
    test("5", "-4", 1, Up, "0.062", Greater);
    test("5", "-4", 1, Nearest, "0.031", Less);
    test("5", "-4", 20, Floor, "0.04166663", Less);
    test("5", "-4", 20, Ceiling, "0.041666687", Greater);
    test("5", "-4", 20, Down, "0.04166663", Less);
    test("5", "-4", 20, Up, "0.041666687", Greater);
    test("5", "-4", 20, Nearest, "0.041666687", Greater);
    test(
        "5",
        "-4",
        100,
        Floor,
        "0.04166666666666666666666666666663",
        Less,
    );
    test(
        "5",
        "-4",
        100,
        Ceiling,
        "0.041666666666666666666666666666683",
        Greater,
    );
    test("-5", "-4", 1, Floor, "0.00024", Less);
    test("-5", "-4", 1, Ceiling, "0.00049", Greater);
    test("-5", "-4", 1, Down, "0.00024", Less);
    test("-5", "-4", 1, Up, "0.00049", Greater);
    test("-5", "-4", 1, Nearest, "0.00024", Less);
    test("-5", "-4", 20, Floor, "0.0003306875", Less);
    test("-5", "-4", 20, Ceiling, "0.00033068797", Greater);
    test("-5", "-4", 20, Down, "0.0003306875", Less);
    test("-5", "-4", 20, Up, "0.00033068797", Greater);
    test("-5", "-4", 20, Nearest, "0.00033068797", Greater);
    test(
        "-5",
        "-4",
        100,
        Floor,
        "0.00033068783068783068783068783068764",
        Less,
    );
    test(
        "-5",
        "-4",
        100,
        Ceiling,
        "0.0003306878306878306878306878306880",
        Greater,
    );
    test("-10/3", "2/7", 1, Floor, "8.0", Less);
    test("-10/3", "2/7", 1, Ceiling, "16.0", Greater);
    test("-10/3", "2/7", 1, Down, "8.0", Less);
    test("-10/3", "2/7", 1, Up, "16.0", Greater);
    test("-10/3", "2/7", 1, Nearest, "8.0", Less);
    test("-10/3", "2/7", 20, Floor, "8.444794", Less);
    test("-10/3", "2/7", 20, Ceiling, "8.4448090", Greater);
    test("-10/3", "2/7", 20, Down, "8.444794", Less);
    test("-10/3", "2/7", 20, Up, "8.4448090", Greater);
    test("-10/3", "2/7", 20, Nearest, "8.444794", Less);
    test(
        "-10/3",
        "2/7",
        100,
        Floor,
        "8.4447964481134368942198762432102",
        Less,
    );
    test(
        "-10/3",
        "2/7",
        100,
        Ceiling,
        "8.444796448113436894219876243223",
        Greater,
    );
    test("-10/3", "11/3", 1, Floor, "4.0", Less);
    test("-10/3", "11/3", 1, Ceiling, "8.0", Greater);
    test("-10/3", "11/3", 1, Down, "4.0", Less);
    test("-10/3", "11/3", 1, Up, "8.0", Greater);
    test("-10/3", "11/3", 1, Nearest, "8.0", Greater);
    test("-10/3", "11/3", 20, Floor, "6.8387833", Less);
    test("-10/3", "11/3", 20, Ceiling, "6.838791", Greater);
    test("-10/3", "11/3", 20, Down, "6.8387833", Less);
    test("-10/3", "11/3", 20, Up, "6.838791", Greater);
    test("-10/3", "11/3", 20, Nearest, "6.838791", Greater);
    test(
        "-10/3",
        "11/3",
        100,
        Floor,
        "6.838790033346928767021906776129",
        Less,
    );
    test(
        "-10/3",
        "11/3",
        100,
        Ceiling,
        "6.8387900333469287670219067761354",
        Greater,
    );
    test("10/3", "-11/2", 1, Floor, "-1.0", Less);
    test("10/3", "-11/2", 1, Ceiling, "-0.50", Greater);
    test("10/3", "-11/2", 1, Down, "-0.50", Greater);
    test("10/3", "-11/2", 1, Up, "-1.0", Less);
    test("10/3", "-11/2", 1, Nearest, "-1.0", Less);
    test("10/3", "-11/2", 20, Floor, "-0.96442318", Less);
    test("10/3", "-11/2", 20, Ceiling, "-0.9644222", Greater);
    test("10/3", "-11/2", 20, Down, "-0.9644222", Greater);
    test("10/3", "-11/2", 20, Up, "-0.96442318", Less);
    test("10/3", "-11/2", 20, Nearest, "-0.9644222", Greater);
    test(
        "10/3",
        "-11/2",
        100,
        Floor,
        "-0.9644225422212834817651649324801",
        Less,
    );
    test(
        "10/3",
        "-11/2",
        100,
        Ceiling,
        "-0.96442254222128348176516493247931",
        Greater,
    );
    test("-1/3", "-100/3", 1, Floor, "-1.2e-38", Less);
    test("-1/3", "-100/3", 1, Ceiling, "-5.9e-39", Greater);
    test("-1/3", "-100/3", 1, Down, "-5.9e-39", Greater);
    test("-1/3", "-100/3", 1, Up, "-1.2e-38", Less);
    test("-1/3", "-100/3", 1, Nearest, "-1.2e-38", Less);
    test("-1/3", "-100/3", 20, Floor, "-9.8307589e-39", Less);
    test("-1/3", "-100/3", 20, Ceiling, "-9.830748e-39", Greater);
    test("-1/3", "-100/3", 20, Down, "-9.830748e-39", Greater);
    test("-1/3", "-100/3", 20, Up, "-9.8307589e-39", Less);
    test("-1/3", "-100/3", 20, Nearest, "-9.830748e-39", Greater);
    test(
        "-1/3",
        "-100/3",
        100,
        Floor,
        "-9.830752485799202982790910708129e-39",
        Less,
    );
    test(
        "-1/3",
        "-100/3",
        100,
        Ceiling,
        "-9.8307524857992029827909107081200e-39",
        Greater,
    );
    test("1000/3", "1000/7", 1, Floor, "5.9e371", Less);
    test("1000/3", "1000/7", 1, Ceiling, "1.2e372", Greater);
    test("1000/3", "1000/7", 1, Down, "5.9e371", Less);
    test("1000/3", "1000/7", 1, Up, "1.2e372", Greater);
    test("1000/3", "1000/7", 1, Nearest, "1.2e372", Greater);
    test("1000/3", "1000/7", 20, Floor, "1.1337960e372", Less);
    test("1000/3", "1000/7", 20, Ceiling, "1.133797e372", Greater);
    test("1000/3", "1000/7", 20, Down, "1.1337960e372", Less);
    test("1000/3", "1000/7", 20, Up, "1.133797e372", Greater);
    test("1000/3", "1000/7", 20, Nearest, "1.1337960e372", Less);
    test(
        "1000/3",
        "1000/7",
        100,
        Floor,
        "1.1337962567670814468840540199368e372",
        Less,
    );
    test(
        "1000/3",
        "1000/7",
        100,
        Ceiling,
        "1.133796256767081446884054019938e372",
        Greater,
    );
    test("1000/3", "-1000/7", 1, Floor, "2.1e-345", Less);
    test("1000/3", "-1000/7", 1, Ceiling, "4.2e-345", Greater);
    test("1000/3", "-1000/7", 1, Down, "2.1e-345", Less);
    test("1000/3", "-1000/7", 1, Up, "4.2e-345", Greater);
    test("1000/3", "-1000/7", 1, Nearest, "2.1e-345", Less);
    test("1000/3", "-1000/7", 20, Floor, "2.8804345e-345", Less);
    test("1000/3", "-1000/7", 20, Ceiling, "2.88044e-345", Greater);
    test("1000/3", "-1000/7", 20, Down, "2.8804345e-345", Less);
    test("1000/3", "-1000/7", 20, Up, "2.88044e-345", Greater);
    test("1000/3", "-1000/7", 20, Nearest, "2.88044e-345", Greater);
    test(
        "1000/3",
        "-1000/7",
        100,
        Floor,
        "2.8804365790216675640284870897258e-345",
        Less,
    );
    test(
        "1000/3",
        "-1000/7",
        100,
        Ceiling,
        "2.880436579021667564028487089729e-345",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Floor,
        "2.7e8",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Ceiling,
        "5.4e8",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Down,
        "2.7e8",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Up,
        "5.4e8",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        1,
        Nearest,
        "2.7e8",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Floor,
        "3.2182938e8",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Ceiling,
        "3.218299e8",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Down,
        "3.2182938e8",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Up,
        "3.218299e8",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        Nearest,
        "3.218299e8",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        100,
        Floor,
        "321829794.8685432526199775937388",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        100,
        Ceiling,
        "321829794.86854325261997759373921",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Floor,
        "2.5e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Ceiling,
        "5.0e-60",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Down,
        "2.5e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Up,
        "5.0e-60",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        1,
        Nearest,
        "2.5e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Floor,
        "2.7965064e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Ceiling,
        "2.796511e-60",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Down,
        "2.7965064e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Up,
        "2.796511e-60",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        Nearest,
        "2.796511e-60",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        100,
        Floor,
        "2.796509255358472980189896511028e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        100,
        Ceiling,
        "2.7965092553584729801898965110323e-60",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Floor,
        "1.3e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Ceiling,
        "2.7e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Down,
        "1.3e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Up,
        "2.7e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        Nearest,
        "2.7e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Floor,
        "2.247408e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Ceiling,
        "2.2474101e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Down,
        "2.247408e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Up,
        "2.2474101e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        Nearest,
        "2.247408e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        100,
        Floor,
        "2.247408219103453587377748987498e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        100,
        Ceiling,
        "2.2474082191034535873777489875000e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Floor,
        "-3.0e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Ceiling,
        "-1.5e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Down,
        "-1.5e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Up,
        "-3.0e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        Nearest,
        "-1.5e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Floor,
        "-2.159868e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Ceiling,
        "-2.1598647e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Down,
        "-2.1598647e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Up,
        "-2.159868e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        Nearest,
        "-2.159868e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        100,
        Floor,
        "-2.1598666076722390930228496859476e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        100,
        Ceiling,
        "-2.159866607672239093022849685945e-36",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Floor,
        "2.6e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Ceiling,
        "5.2e-26",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Down,
        "2.6e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Up,
        "5.2e-26",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        1,
        Nearest,
        "2.6e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Floor,
        "2.6789371e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Ceiling,
        "2.678942e-26",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Down,
        "2.6789371e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Up,
        "2.678942e-26",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        Nearest,
        "2.6789371e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        100,
        Floor,
        "2.678938534707747633655692872529e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        100,
        Ceiling,
        "2.6789385347077476336556928725332e-26",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Floor,
        "0.50",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Ceiling,
        "1.0",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Down,
        "0.50",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Up,
        "1.0",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        1,
        Nearest,
        "1.0",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Floor,
        "0.99999905",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Ceiling,
        "1.0",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Down,
        "0.99999905",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Up,
        "1.0",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        20,
        Nearest,
        "1.0",
        Greater,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        100,
        Floor,
        "0.9999999999999999999999999686791",
        Less,
    );
    test(
        "1/3",
        "1/100000000000000000000000000",
        100,
        Ceiling,
        "0.99999999999999999999999996867986",
        Greater,
    );
}

#[test]
fn test_generalized_pochhammer_rational_prec() {
    let test = |s, t, prec, out: &str, o_out: Ordering| {
        let (z, o) = generalized_pochhammer_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            prec,
        );
        assert_eq!(z.to_string(), out);
        assert_eq!(o, o_out);
    };
    test("1/2", "1/2", 1, "0.50", Less);
    test("1/2", "1/2", 20, "0.5641899", Greater);
    test("1/2", "1/2", 53, "0.56418958354775628", Less);
    test(
        "1/2",
        "1/2",
        200,
        "0.5641895835477562869480794515607725858440506293289988568440860",
        Greater,
    );
    test("1/3", "2/7", 1, "0.50", Less);
    test("1/3", "2/7", 20, "0.5401630", Less);
    test("1/3", "2/7", 53, "0.54016344558205731", Less);
    test(
        "1/3",
        "2/7",
        200,
        "0.5401634455820573263819960743686027380894815359727823330343356",
        Greater,
    );
    test("1/3", "-1", 1, "-2.0", Less);
    test("1/3", "-1", 20, "-1.5", Equal);
    test("1/3", "-1", 53, "-1.5", Equal);
    test("1/3", "-1", 200, "-1.5", Equal);
    test("1/3", "-3", 1, "-0.25", Greater);
    test("1/3", "-3", 20, "-0.33750010", Less);
    test("1/3", "-3", 53, "-0.33750000000000002", Less);
    test(
        "1/3",
        "-3",
        200,
        "-0.33750000000000000000000000000000000000000000000000000000000006",
        Less,
    );
    test("1/3", "10", 1, "2.6e5", Less);
    test("1/3", "10", 20, "288591.0", Less);
    test("1/3", "10", 53, "288591.23778556794", Greater);
    test(
        "1/3",
        "10",
        200,
        "288591.23778556791816965570966485461227116462598858575081711787",
        Less,
    );
    test("4/3", "-3", 1, "2.0", Less);
    test("4/3", "-3", 20, "2.7000008", Greater);
    test("4/3", "-3", 53, "2.7000000000000002", Greater);
    test(
        "4/3",
        "-3",
        200,
        "2.7000000000000000000000000000000000000000000000000000000000005",
        Greater,
    );
    test("-10/3", "-7", 1, "-9.5e-7", Greater);
    test("-10/3", "-7", 20, "-1.15918e-6", Less);
    test("-10/3", "-7", 53, "-1.1591761379537271e-6", Less);
    test(
        "-10/3",
        "-7",
        200,
        "-1.159176137953727087852724525050501281401111621824694829788209e-6",
        Less,
    );
    test("22/7", "-1000", 1, "-1.4e-2558", Greater);
    test("22/7", "-1000", 20, "-2.100100e-2558", Greater);
    test("22/7", "-1000", 53, "-2.1001002353111759e-2558", Greater);
    test(
        "22/7",
        "-1000",
        200,
        "-2.10010023531117596053395954708363451396095579218133804318851e-2558",
        Less,
    );
    test("-22/7", "-1000", 1, "6.1e-2577", Less);
    test("-22/7", "-1000", 20, "6.62651e-2577", Less);
    test("-22/7", "-1000", 53, "6.6265128228146902e-2577", Less);
    test(
        "-22/7",
        "-1000",
        200,
        "6.6265128228146903146531682562957275318331342188474122597661087e-2577",
        Less,
    );
    test("5", "-4", 1, "0.031", Less);
    test("5", "-4", 20, "0.041666687", Greater);
    test("5", "-4", 53, "0.041666666666666664", Less);
    test(
        "5",
        "-4",
        200,
        "0.041666666666666666666666666666666666666666666666666666666666680",
        Greater,
    );
    test("-5", "-4", 1, "0.00024", Less);
    test("-5", "-4", 20, "0.00033068797", Greater);
    test("-5", "-4", 53, "0.0003306878306878307", Less);
    test(
        "-5",
        "-4",
        200,
        "0.00033068783068783068783068783068783068783068783068783068783068792",
        Greater,
    );
    test("-10/3", "2/7", 1, "8.0", Less);
    test("-10/3", "2/7", 20, "8.444794", Less);
    test("-10/3", "2/7", 53, "8.444796448113436", Less);
    test(
        "-10/3",
        "2/7",
        200,
        "8.444796448113436894219876243216040487203350336401994446476488",
        Less,
    );
    test("-10/3", "11/3", 1, "8.0", Greater);
    test("-10/3", "11/3", 20, "6.838791", Greater);
    test("-10/3", "11/3", 53, "6.8387900333469291", Greater);
    test(
        "-10/3",
        "11/3",
        200,
        "6.838790033346928767021906776134340145691012076683776367251748",
        Greater,
    );
    test("10/3", "-11/2", 1, "-1.0", Less);
    test("10/3", "-11/2", 20, "-0.9644222", Greater);
    test("10/3", "-11/2", 53, "-0.96442254222128343", Greater);
    test(
        "10/3",
        "-11/2",
        200,
        "-0.96442254222128348176516493247934453432047492831209883369506049",
        Greater,
    );
    test("-1/3", "-100/3", 1, "-1.2e-38", Less);
    test("-1/3", "-100/3", 20, "-9.830748e-39", Greater);
    test("-1/3", "-100/3", 53, "-9.8307524857992024e-39", Greater);
    test(
        "-1/3",
        "-100/3",
        200,
        "-9.8307524857992029827909107081282762501991978732549408475551471e-39",
        Greater,
    );
    test("1000/3", "1000/7", 1, "1.2e372", Greater);
    test("1000/3", "1000/7", 20, "1.1337960e372", Less);
    test("1000/3", "1000/7", 53, "1.1337962567670815e372", Greater);
    test(
        "1000/3",
        "1000/7",
        200,
        "1.133796256767081446884054019937606720252994243298750056333595e372",
        Greater,
    );
    test("1000/3", "-1000/7", 1, "2.1e-345", Less);
    test("1000/3", "-1000/7", 20, "2.88044e-345", Greater);
    test("1000/3", "-1000/7", 53, "2.8804365790216675e-345", Less);
    test(
        "1000/3",
        "-1000/7",
        200,
        "2.880436579021667564028487089727186240032150550237486143449125e-345",
        Less,
    );
    test("100000000000000000000000000/3", "1/3", 1, "2.7e8", Less);
    test(
        "100000000000000000000000000/3",
        "1/3",
        20,
        "3.218299e8",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        53,
        "321829794.86854327",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "1/3",
        200,
        "321829794.8685432526199775937389229896424523187369855158093208",
        Greater,
    );
    test("100000000000000000000000000/3", "-7/3", 1, "2.5e-60", Less);
    test(
        "100000000000000000000000000/3",
        "-7/3",
        20,
        "2.796511e-60",
        Greater,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        53,
        "2.796509255358473e-60",
        Less,
    );
    test(
        "100000000000000000000000000/3",
        "-7/3",
        200,
        "2.7965092553584729801898965110295608517245971683152629669903082e-60",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        1,
        "2.7e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        20,
        "2.247408e36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        53,
        "2.2474082191034537e36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "7/5",
        200,
        "2247408219103453587377748987499793005.275142522932880841149020",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        1,
        "-1.5e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        20,
        "-2.159868e-36",
        Less,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        53,
        "-2.159866607672239e-36",
        Greater,
    );
    test(
        "-100000000000000000000000000/3",
        "-7/5",
        200,
        "-2.159866607672239093022849685946653244153395939699517722738054e-36",
        Less,
    );
    test("1/100000000000000000000000000", "1/3", 1, "2.6e-26", Less);
    test(
        "1/100000000000000000000000000",
        "1/3",
        20,
        "2.6789371e-26",
        Less,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        53,
        "2.6789385347077478e-26",
        Greater,
    );
    test(
        "1/100000000000000000000000000",
        "1/3",
        200,
        "2.6789385347077476336556928725326706665043277791944524881126077e-26",
        Less,
    );
    test("1/3", "1/100000000000000000000000000", 1, "1.0", Greater);
    test("1/3", "1/100000000000000000000000000", 20, "1.0", Greater);
    test("1/3", "1/100000000000000000000000000", 53, "1.0", Greater);
    test(
        "1/3",
        "1/100000000000000000000000000",
        200,
        "0.9999999999999999999999999686796621997919367700358102523889475",
        Less,
    );
}

#[test]
fn test_generalized_pochhammer_special() {
    let test = |s, t, out: &str| {
        let z = generalized_pochhammer_prec_all(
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
    test("NaN", "3.0", "NaN");
    test("NaN", "-1.0", "NaN");
    test("NaN", "-2.0", "NaN");
    test("NaN", "0.5", "NaN");
    test("NaN", "-0.5", "NaN");
    test("NaN", "-1.5", "NaN");
    test("NaN", "2.5", "NaN");
    test("Infinity", "NaN", "NaN");
    test("Infinity", "Infinity", "NaN");
    test("Infinity", "-Infinity", "NaN");
    test("Infinity", "0.0", "NaN");
    test("Infinity", "1.0", "NaN");
    test("Infinity", "3.0", "NaN");
    test("Infinity", "-1.0", "NaN");
    test("Infinity", "-2.0", "NaN");
    test("Infinity", "0.5", "NaN");
    test("Infinity", "-0.5", "NaN");
    test("Infinity", "-1.5", "NaN");
    test("Infinity", "2.5", "NaN");
    test("-Infinity", "NaN", "NaN");
    test("-Infinity", "Infinity", "NaN");
    test("-Infinity", "-Infinity", "NaN");
    test("-Infinity", "0.0", "NaN");
    test("-Infinity", "1.0", "NaN");
    test("-Infinity", "3.0", "NaN");
    test("-Infinity", "-1.0", "NaN");
    test("-Infinity", "-2.0", "NaN");
    test("-Infinity", "0.5", "NaN");
    test("-Infinity", "-0.5", "NaN");
    test("-Infinity", "-1.5", "NaN");
    test("-Infinity", "2.5", "NaN");
    test("0.0", "NaN", "NaN");
    test("0.0", "Infinity", "NaN");
    test("0.0", "-Infinity", "NaN");
    test("0.0", "0.0", "1.0");
    test("0.0", "1.0", "0.0");
    test("0.0", "3.0", "0.0");
    test("0.0", "-1.0", "-1.0");
    test("0.0", "-2.0", "0.50");
    test("0.0", "0.5", "0.0");
    test("0.0", "-0.5", "0.0");
    test("0.0", "-1.5", "0.0");
    test("0.0", "2.5", "0.0");
    test("1.0", "NaN", "NaN");
    test("1.0", "Infinity", "NaN");
    test("1.0", "-Infinity", "NaN");
    test("1.0", "0.0", "1.0");
    test("1.0", "1.0", "1.0");
    test("1.0", "3.0", "6.0");
    test("1.0", "-1.0", "NaN");
    test("1.0", "-2.0", "NaN");
    test("1.0", "0.5", "1.0");
    test("1.0", "-0.5", "2.0");
    test("1.0", "-1.5", "-4.0");
    test("1.0", "2.5", "3.0");
    test("3.0", "NaN", "NaN");
    test("3.0", "Infinity", "NaN");
    test("3.0", "-Infinity", "NaN");
    test("3.0", "0.0", "1.0");
    test("3.0", "1.0", "3.0");
    test("3.0", "3.0", "64.0");
    test("3.0", "-1.0", "0.50");
    test("3.0", "-2.0", "0.50");
    test("3.0", "0.5", "1.5");
    test("3.0", "-0.5", "0.75");
    test("3.0", "-1.5", "0.50");
    test("3.0", "2.5", "24.0");
    test("-1.0", "NaN", "NaN");
    test("-1.0", "Infinity", "NaN");
    test("-1.0", "-Infinity", "NaN");
    test("-1.0", "0.0", "1.0");
    test("-1.0", "1.0", "-1.0");
    test("-1.0", "3.0", "0.0");
    test("-1.0", "-1.0", "-0.50");
    test("-1.0", "-2.0", "0.19");
    test("-1.0", "0.5", "0.0");
    test("-1.0", "-0.5", "0.0");
    test("-1.0", "-1.5", "0.0");
    test("-1.0", "2.5", "0.0");
    test("-2.0", "NaN", "NaN");
    test("-2.0", "Infinity", "NaN");
    test("-2.0", "-Infinity", "NaN");
    test("-2.0", "0.0", "1.0");
    test("-2.0", "1.0", "-2.0");
    test("-2.0", "3.0", "0.0");
    test("-2.0", "-1.0", "-0.38");
    test("-2.0", "-2.0", "0.094");
    test("-2.0", "0.5", "0.0");
    test("-2.0", "-0.5", "0.0");
    test("-2.0", "-1.5", "0.0");
    test("-2.0", "2.5", "0.0");
    test("0.5", "NaN", "NaN");
    test("0.5", "Infinity", "NaN");
    test("0.5", "-Infinity", "NaN");
    test("0.5", "0.0", "1.0");
    test("0.5", "1.0", "0.50");
    test("0.5", "3.0", "2.0");
    test("0.5", "-1.0", "-2.0");
    test("0.5", "-2.0", "1.5");
    test("0.5", "0.5", "0.50");
    test("0.5", "-0.5", "NaN");
    test("0.5", "-1.5", "NaN");
    test("0.5", "2.5", "1.0");
    test("-0.5", "NaN", "NaN");
    test("-0.5", "Infinity", "NaN");
    test("-0.5", "-Infinity", "NaN");
    test("-0.5", "0.0", "1.0");
    test("-0.5", "1.0", "-0.50");
    test("-0.5", "3.0", "-0.38");
    test("-0.5", "-1.0", "-0.75");
    test("-0.5", "-2.0", "0.25");
    test("-0.5", "0.5", "NaN");
    test("-0.5", "-0.5", "NaN");
    test("-0.5", "-1.5", "NaN");
    test("-0.5", "2.5", "-0.25");
    test("-1.5", "NaN", "NaN");
    test("-1.5", "Infinity", "NaN");
    test("-1.5", "-Infinity", "NaN");
    test("-1.5", "0.0", "1.0");
    test("-1.5", "1.0", "-1.5");
    test("-1.5", "3.0", "0.38");
    test("-1.5", "-1.0", "-0.38");
    test("-1.5", "-2.0", "0.12");
    test("-1.5", "0.5", "NaN");
    test("-1.5", "-0.5", "NaN");
    test("-1.5", "-1.5", "NaN");
    test("-1.5", "2.5", "0.38");
    test("2.5", "NaN", "NaN");
    test("2.5", "Infinity", "NaN");
    test("2.5", "-Infinity", "NaN");
    test("2.5", "0.0", "1.0");
    test("2.5", "1.0", "2.0");
    test("2.5", "3.0", "32.0");
    test("2.5", "-1.0", "0.75");
    test("2.5", "-2.0", "1.5");
    test("2.5", "0.5", "1.5");
    test("2.5", "-0.5", "0.75");
    test("2.5", "-1.5", "0.75");
    test("2.5", "2.5", "16.0");
}

#[test]
fn test_generalized_pochhammer_rational_special() {
    let test = |s, t, out: &str| {
        let z = generalized_pochhammer_rational_prec_all(
            Rational::from_str(s).unwrap(),
            Rational::from_str(t).unwrap(),
            2,
        )
        .0;
        assert_eq!(z.to_string(), out);
    };
    test("0", "0", "1.0");
    test("0", "1", "0.0");
    test("0", "3", "0.0");
    test("0", "-1", "-1.0");
    test("0", "-2", "0.50");
    test("0", "1/2", "0.0");
    test("0", "-1/2", "0.0");
    test("0", "1/3", "0.0");
    test("0", "-1/3", "0.0");
    test("0", "-4/3", "0.0");
    test("1", "0", "1.0");
    test("1", "1", "1.0");
    test("1", "3", "6.0");
    test("1", "-1", "NaN");
    test("1", "-2", "NaN");
    test("1", "1/2", "1.0");
    test("1", "-1/2", "2.0");
    test("1", "1/3", "1.0");
    test("1", "-1/3", "1.5");
    test("1", "-4/3", "-4.0");
    test("3", "0", "1.0");
    test("3", "1", "3.0");
    test("3", "3", "64.0");
    test("3", "-1", "0.50");
    test("3", "-2", "0.50");
    test("3", "1/2", "1.5");
    test("3", "-1/2", "0.75");
    test("3", "1/3", "1.5");
    test("3", "-1/3", "0.75");
    test("3", "-4/3", "0.50");
    test("-1", "0", "1.0");
    test("-1", "1", "-1.0");
    test("-1", "3", "0.0");
    test("-1", "-1", "-0.50");
    test("-1", "-2", "0.19");
    test("-1", "1/2", "0.0");
    test("-1", "-1/2", "0.0");
    test("-1", "1/3", "0.0");
    test("-1", "-1/3", "0.0");
    test("-1", "-4/3", "0.0");
    test("-2", "0", "1.0");
    test("-2", "1", "-2.0");
    test("-2", "3", "0.0");
    test("-2", "-1", "-0.38");
    test("-2", "-2", "0.094");
    test("-2", "1/2", "0.0");
    test("-2", "-1/2", "0.0");
    test("-2", "1/3", "0.0");
    test("-2", "-1/3", "0.0");
    test("-2", "-4/3", "0.0");
    test("1/2", "0", "1.0");
    test("1/2", "1", "0.50");
    test("1/2", "3", "2.0");
    test("1/2", "-1", "-2.0");
    test("1/2", "-2", "1.5");
    test("1/2", "1/2", "0.50");
    test("1/2", "-1/2", "NaN");
    test("1/2", "1/3", "0.75");
    test("1/2", "-1/3", "3.0");
    test("1/2", "-4/3", "-4.0");
    test("-1/2", "0", "1.0");
    test("-1/2", "1", "-0.50");
    test("-1/2", "3", "-0.38");
    test("-1/2", "-1", "-0.75");
    test("-1/2", "-2", "0.25");
    test("-1/2", "1/2", "NaN");
    test("-1/2", "-1/2", "NaN");
    test("-1/2", "1/3", "2.0");
    test("-1/2", "-1/3", "2.0");
    test("-1/2", "-4/3", "-1.0");
    test("1/3", "0", "1.0");
    test("1/3", "1", "0.38");
    test("1/3", "3", "1.0");
    test("1/3", "-1", "-1.5");
    test("1/3", "-2", "1.0");
    test("1/3", "1/2", "0.38");
    test("1/3", "-1/2", "-3.0");
    test("1/3", "1/3", "0.50");
    test("1/3", "-1/3", "NaN");
    test("1/3", "-4/3", "NaN");
    test("-1/3", "0", "1.0");
    test("-1/3", "1", "-0.38");
    test("-1/3", "3", "-0.38");
    test("-1/3", "-1", "-0.75");
    test("-1/3", "-2", "0.38");
    test("-1/3", "1/2", "-1.5");
    test("-1/3", "-1/2", "1.5");
    test("-1/3", "1/3", "NaN");
    test("-1/3", "-1/3", "1.0");
    test("-1/3", "-4/3", "-0.50");
    test("-4/3", "0", "1.0");
    test("-4/3", "1", "-1.5");
    test("-4/3", "3", "0.25");
    test("-4/3", "-1", "-0.38");
    test("-4/3", "-2", "0.12");
    test("-4/3", "1/2", "-2.0");
    test("-4/3", "-1/2", "1.0");
    test("-4/3", "1/3", "NaN");
    test("-4/3", "-1/3", "0.75");
    test("-4/3", "-4/3", "-0.25");
}

// Arguments with very large or very small exponents, or results that are extremely close to a
// number with few bits
#[test]
fn test_generalized_pochhammer_extreme() {
    let test = |s, t, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let y = BigExponentFloat::from_string_base(16, t).unwrap();
        let (z, o) = generalized_pochhammer_prec_round_all(x, y, 20, rm);
        // The oracles take too much time and memory if an exponent is very large, or tiny.
        if ![s, t]
            .iter()
            .any(|x| x.contains("E-10000000") || x.contains("E+10000000"))
        {
            oracle_row!(
                "flint",
                "arf_generalized_pochhammer",
                "({:#x}).generalized_pochhammer_prec_round({:#x}, 20, {rm}) = ({z:#x}, {o:?})",
                BigExponentFloat::from_string_base(16, s).unwrap(),
                BigExponentFloat::from_string_base(16, t).unwrap()
            );
            // Azurite also takes much time if x and y are large, but x + y is small.
            if t != "10000000000000000000000001.0" {
                oracle_row!(
                    "azurite",
                    "az_big_exponent_float_generalized_pochhammer",
                    "({:#x}).generalized_pochhammer_prec_round({:#x}, 20, {rm}) = ({z:#x}, {o:?})",
                    BigExponentFloat::from_string_base(16, s).unwrap(),
                    BigExponentFloat::from_string_base(16, t).unwrap()
                );
            }
        }
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-100000000000000",
        "0.8",
        Floor,
        "1.c5bf8E-100000000000000",
        Less,
    );
    test(
        "1.0E-100000000000000",
        "0.8",
        Ceiling,
        "1.c5bfaE-100000000000000",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "0.8",
        Nearest,
        "1.c5bf8E-100000000000000",
        Less,
    );
    test(
        "1.0E-100000000000000",
        "-0.8",
        Floor,
        "-3.8b7f4E-100000000000000",
        Less,
    );
    test(
        "1.0E-100000000000000",
        "-0.8",
        Ceiling,
        "-3.8b7fE-100000000000000",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "-0.8",
        Nearest,
        "-3.8b7fE-100000000000000",
        Greater,
    );
    test(
        "-1.0E-100000000000000",
        "0.8",
        Floor,
        "-1.c5bfaE-100000000000000",
        Less,
    );
    test(
        "-1.0E-100000000000000",
        "0.8",
        Ceiling,
        "-1.c5bf8E-100000000000000",
        Greater,
    );
    test(
        "-1.0E-100000000000000",
        "0.8",
        Nearest,
        "-1.c5bf8E-100000000000000",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "1.0E-100000000000000",
        Floor,
        "0.7ffff8",
        Less,
    );
    test(
        "1.0E-100000000000000",
        "1.0E-100000000000000",
        Ceiling,
        "0.8",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "1.0E-100000000000000",
        Nearest,
        "0.8",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "-3.0E-100000000000000",
        Floor,
        "-0.80001",
        Less,
    );
    test(
        "1.0E-100000000000000",
        "-3.0E-100000000000000",
        Ceiling,
        "-0.8",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "-3.0E-100000000000000",
        Nearest,
        "-0.8",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "1.0E-200000000000000",
        Floor,
        "0.fffff",
        Less,
    );
    test(
        "1.0E-100000000000000",
        "1.0E-200000000000000",
        Ceiling,
        "1.0",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "1.0E-200000000000000",
        Nearest,
        "1.0",
        Greater,
    );
    test(
        "1.0E-200000000000000",
        "1.0E-100000000000000",
        Floor,
        "f.ffffE-100000000000001",
        Less,
    );
    test(
        "1.0E-200000000000000",
        "1.0E-100000000000000",
        Ceiling,
        "1.0E-100000000000000",
        Greater,
    );
    test(
        "1.0E-200000000000000",
        "1.0E-100000000000000",
        Nearest,
        "1.0E-100000000000000",
        Greater,
    );
    test("1.0E-100000000000000", "-1.0", Floor, "-1.00002", Less);
    test("1.0E-100000000000000", "-1.0", Ceiling, "-1.0", Greater);
    test("1.0E-100000000000000", "-1.0", Nearest, "-1.0", Greater);
    test("1.0E-100000000000000", "-2.0", Floor, "0.8", Less);
    test("1.0E-100000000000000", "-2.0", Ceiling, "0.80001", Greater);
    test("1.0E-100000000000000", "-2.0", Nearest, "0.8", Less);
    test("1.0E-100000000000000", "-3.0", Floor, "-0.2aaaac", Less);
    test(
        "1.0E-100000000000000",
        "-3.0",
        Ceiling,
        "-0.2aaaa8",
        Greater,
    );
    test("1.0E-100000000000000", "-3.0", Nearest, "-0.2aaaac", Less);
    test("1.0E-100000000000000", "-64.0", Floor, "9.6a5E-132", Less);
    test(
        "1.0E-100000000000000",
        "-64.0",
        Ceiling,
        "9.6a51E-132",
        Greater,
    );
    test(
        "1.0E-100000000000000",
        "-64.0",
        Nearest,
        "9.6a51E-132",
        Greater,
    );
    test("-1.0E-100000000000000", "-1.0", Floor, "-1.0", Less);
    test(
        "-1.0E-100000000000000",
        "-1.0",
        Ceiling,
        "-0.fffff",
        Greater,
    );
    test("-1.0E-100000000000000", "-1.0", Nearest, "-1.0", Less);
    test("3.0", "1.0E-100000000000000", Floor, "1.0", Less);
    test("3.0", "1.0E-100000000000000", Ceiling, "1.00002", Greater);
    test("3.0", "1.0E-100000000000000", Nearest, "1.0", Less);
    test("3.0", "-1.0E-100000000000000", Floor, "0.fffff", Less);
    test("3.0", "-1.0E-100000000000000", Ceiling, "1.0", Greater);
    test("3.0", "-1.0E-100000000000000", Nearest, "1.0", Greater);
    test("-0.8", "1.0E-100000000000000", Floor, "1.0", Less);
    test("-0.8", "1.0E-100000000000000", Ceiling, "1.00002", Greater);
    test("-0.8", "1.0E-100000000000000", Nearest, "1.0", Less);
    test("1.0", "1.0E-100000000000000", Floor, "0.fffff", Less);
    test("1.0", "1.0E-100000000000000", Ceiling, "1.0", Greater);
    test("1.0", "1.0E-100000000000000", Nearest, "1.0", Greater);
    test("0.01", "1.0E-100000000000000", Floor, "0.fffff", Less);
    test("0.01", "1.0E-100000000000000", Ceiling, "1.0", Greater);
    test("0.01", "1.0E-100000000000000", Nearest, "1.0", Greater);
    test("-2.8", "-1.0E-100000000000000", Floor, "0.fffff", Less);
    test("-2.8", "-1.0E-100000000000000", Ceiling, "1.0", Greater);
    test("-2.8", "-1.0E-100000000000000", Nearest, "1.0", Greater);
    test(
        "1.0E+100000000000000",
        "1.0E-200000000000000",
        Floor,
        "1.0",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "1.0E-200000000000000",
        Ceiling,
        "1.00002",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "1.0E-200000000000000",
        Nearest,
        "1.0",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "0.8",
        Floor,
        "f.ffffE+49999999999999",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "0.8",
        Ceiling,
        "1.0E+50000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "0.8",
        Nearest,
        "1.0E+50000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "1.8",
        Floor,
        "1.0E+150000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "1.8",
        Ceiling,
        "1.00002E+150000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "1.8",
        Nearest,
        "1.0E+150000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-0.8",
        Floor,
        "1.0E-50000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-0.8",
        Ceiling,
        "1.00002E-50000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "-0.8",
        Nearest,
        "1.0E-50000000000000",
        Less,
    );
    test(
        "4.0E+100000000000000",
        "0.4",
        Floor,
        "1.6a09eE+25000000000000",
        Less,
    );
    test(
        "4.0E+100000000000000",
        "0.4",
        Ceiling,
        "1.6a0aE+25000000000000",
        Greater,
    );
    test(
        "4.0E+100000000000000",
        "0.4",
        Nearest,
        "1.6a09eE+25000000000000",
        Less,
    );
    test(
        "3.0E+100000000000000",
        "0.8",
        Floor,
        "1.bb67aE+50000000000000",
        Less,
    );
    test(
        "3.0E+100000000000000",
        "0.8",
        Ceiling,
        "1.bb67cE+50000000000000",
        Greater,
    );
    test(
        "3.0E+100000000000000",
        "0.8",
        Nearest,
        "1.bb67aE+50000000000000",
        Less,
    );
    test(
        "2.0E+100000000000001",
        "0.8",
        Floor,
        "5.a8278E+50000000000000",
        Less,
    );
    test(
        "2.0E+100000000000001",
        "0.8",
        Ceiling,
        "5.a828E+50000000000000",
        Greater,
    );
    test(
        "2.0E+100000000000001",
        "0.8",
        Nearest,
        "5.a8278E+50000000000000",
        Less,
    );
    test(
        "9.0E+100000000000000",
        "1.8",
        Floor,
        "1.bE+150000000000001",
        Less,
    );
    test(
        "9.0E+100000000000000",
        "1.8",
        Ceiling,
        "1.b0002E+150000000000001",
        Greater,
    );
    test(
        "9.0E+100000000000000",
        "1.8",
        Nearest,
        "1.bE+150000000000001",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-1.0",
        Floor,
        "1.0E-100000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-1.0",
        Ceiling,
        "1.00002E-100000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "-1.0",
        Nearest,
        "1.0E-100000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-2.0",
        Floor,
        "1.0E-200000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-2.0",
        Ceiling,
        "1.00002E-200000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "-2.0",
        Nearest,
        "1.0E-200000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-3.0",
        Floor,
        "1.0E-300000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-3.0",
        Ceiling,
        "1.00002E-300000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "-3.0",
        Nearest,
        "1.0E-300000000000000",
        Less,
    );
    test(
        "3.0E+100000000000000",
        "-3.0",
        Floor,
        "9.7b42E-300000000000002",
        Less,
    );
    test(
        "3.0E+100000000000000",
        "-3.0",
        Ceiling,
        "9.7b43E-300000000000002",
        Greater,
    );
    test(
        "3.0E+100000000000000",
        "-3.0",
        Nearest,
        "9.7b42E-300000000000002",
        Less,
    );
    test(
        "-1.0E+100000000000000",
        "-3.0",
        Floor,
        "-1.0E-300000000000000",
        Less,
    );
    test(
        "-1.0E+100000000000000",
        "-3.0",
        Ceiling,
        "-f.ffffE-300000000000001",
        Greater,
    );
    test(
        "-1.0E+100000000000000",
        "-3.0",
        Nearest,
        "-1.0E-300000000000000",
        Less,
    );
    test(
        "-1.0E+100000000000000",
        "-4.0",
        Floor,
        "f.ffffE-400000000000001",
        Less,
    );
    test(
        "-1.0E+100000000000000",
        "-4.0",
        Ceiling,
        "1.0E-400000000000000",
        Greater,
    );
    test(
        "-1.0E+100000000000000",
        "-4.0",
        Nearest,
        "1.0E-400000000000000",
        Greater,
    );
    test("-1.0E+100000000000000", "0.8", Floor, "0.0", Equal);
    test("-1.0E+100000000000000", "0.8", Ceiling, "0.0", Equal);
    test("-1.0E+100000000000000", "0.8", Nearest, "0.0", Equal);
    test(
        "1.0E+100000000000000",
        "1000.8",
        Floor,
        "1.0E+409650000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "1000.8",
        Ceiling,
        "1.00002E+409650000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "1000.8",
        Nearest,
        "1.0E+409650000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-1000000.0",
        Floor,
        "1.0E-1677721600000000000000",
        Less,
    );
    test(
        "1.0E+100000000000000",
        "-1000000.0",
        Ceiling,
        "1.00002E-1677721600000000000000",
        Greater,
    );
    test(
        "1.0E+100000000000000",
        "-1000000.0",
        Nearest,
        "1.0E-1677721600000000000000",
        Less,
    );
    test(
        "-1.0E+100000000000000",
        "-1000000.0",
        Floor,
        "f.ffffE-1677721600000000000001",
        Less,
    );
    test(
        "-1.0E+100000000000000",
        "-1000000.0",
        Ceiling,
        "1.0E-1677721600000000000000",
        Greater,
    );
    test(
        "-1.0E+100000000000000",
        "-1000000.0",
        Nearest,
        "1.0E-1677721600000000000000",
        Greater,
    );
    test(
        "0.8",
        "1.0E+20",
        Floor,
        "1.6c5fE+23742488571102420734714044",
        Less,
    );
    test(
        "0.8",
        "1.0E+20",
        Ceiling,
        "1.6c5f2E+23742488571102420734714044",
        Greater,
    );
    test(
        "0.8",
        "1.0E+20",
        Nearest,
        "1.6c5fE+23742488571102420734714044",
        Less,
    );
    test(
        "0.8",
        "-1.0E+20",
        Floor,
        "b.3dc4E-23742488571102420734714045",
        Less,
    );
    test(
        "0.8",
        "-1.0E+20",
        Ceiling,
        "b.3dc5E-23742488571102420734714045",
        Greater,
    );
    test(
        "0.8",
        "-1.0E+20",
        Nearest,
        "b.3dc5E-23742488571102420734714045",
        Greater,
    );
    test(
        "0.0",
        "-1.0E+20",
        Floor,
        "6.579bE-23742488571102420734714055",
        Less,
    );
    test(
        "0.0",
        "-1.0E+20",
        Ceiling,
        "6.579b8E-23742488571102420734714055",
        Greater,
    );
    test(
        "0.0",
        "-1.0E+20",
        Nearest,
        "6.579b8E-23742488571102420734714055",
        Greater,
    );
    test(
        "-5.0",
        "-1.0E+20",
        Floor,
        "2.f910cE-23742488571102420734714153",
        Less,
    );
    test(
        "-5.0",
        "-1.0E+20",
        Ceiling,
        "2.f911E-23742488571102420734714153",
        Greater,
    );
    test(
        "-5.0",
        "-1.0E+20",
        Nearest,
        "2.f911E-23742488571102420734714153",
        Greater,
    );
    test(
        "0.8",
        "-1.4E+20",
        Floor,
        "c.ad9E-29799731709493238617900131",
        Less,
    );
    test(
        "0.8",
        "-1.4E+20",
        Ceiling,
        "c.ad91E-29799731709493238617900131",
        Greater,
    );
    test(
        "0.8",
        "-1.4E+20",
        Nearest,
        "c.ad9E-29799731709493238617900131",
        Less,
    );
    test(
        "0.4",
        "10000000000000000000000.8",
        Floor,
        "e.5049E+6697047093844909845536357381",
        Less,
    );
    test(
        "0.4",
        "10000000000000000000000.8",
        Ceiling,
        "e.504aE+6697047093844909845536357381",
        Greater,
    );
    test(
        "0.4",
        "10000000000000000000000.8",
        Nearest,
        "e.5049E+6697047093844909845536357381",
        Less,
    );
    test(
        "0.4",
        "-10000000000000000000000.8",
        Floor,
        "-6.0b828E-6697047093844909845536357394",
        Less,
    );
    test(
        "0.4",
        "-10000000000000000000000.8",
        Ceiling,
        "-6.0b82E-6697047093844909845536357394",
        Greater,
    );
    test(
        "0.4",
        "-10000000000000000000000.8",
        Nearest,
        "-6.0b828E-6697047093844909845536357394",
        Less,
    );
    test(
        "-10000000000000000000000.4",
        "0.8",
        Floor,
        "-1.00002E+11",
        Less,
    );
    test(
        "-10000000000000000000000.4",
        "0.8",
        Ceiling,
        "-1.0E+11",
        Greater,
    );
    test(
        "-10000000000000000000000.4",
        "0.8",
        Nearest,
        "-1.0E+11",
        Greater,
    );
    test(
        "-10000000000000000000000.4",
        "10000000000000000000000.8",
        Floor,
        "-2.a597E+6697047093844909845536357393",
        Less,
    );
    test(
        "-10000000000000000000000.4",
        "10000000000000000000000.8",
        Ceiling,
        "-2.a596cE+6697047093844909845536357393",
        Greater,
    );
    test(
        "-10000000000000000000000.4",
        "10000000000000000000000.8",
        Nearest,
        "-2.a597E+6697047093844909845536357393",
        Less,
    );
    test(
        "10000000000000000000000.4",
        "-20000000000000000000000.8",
        Floor,
        "-6.c1d5E-13394094187689819691072714765",
        Less,
    );
    test(
        "10000000000000000000000.4",
        "-20000000000000000000000.8",
        Ceiling,
        "-6.c1d48E-13394094187689819691072714765",
        Greater,
    );
    test(
        "10000000000000000000000.4",
        "-20000000000000000000000.8",
        Nearest,
        "-6.c1d5E-13394094187689819691072714765",
        Less,
    );
    test("1.0E+20", "0.0000000001", Floor, "1.0", Less);
    test("1.0E+20", "0.0000000001", Ceiling, "1.00002", Greater);
    test("1.0E+20", "0.0000000001", Nearest, "1.0", Less);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round(y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_val_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_val(y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign(y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign_ref(&y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round(y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_val_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_val_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_val_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_val(y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_ref_ref_fail_2() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_ref_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign(y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_round_assign_ref_fail_2() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_round_assign_ref(&y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec(y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_val_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_val_ref(&y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_ref_val_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_ref_val(y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_ref_ref_fail_1() {
    let x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_ref_ref(&y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_assign_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_assign(y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_prec_assign_ref_fail_1() {
    let mut x = BigExponentFloat::from_str("0.75").unwrap();
    let y = BigExponentFloat::from_str("0.75").unwrap();
    x.generalized_pochhammer_prec_assign_ref(&y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round(x, y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref(x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val(&x, y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 0, Floor);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round(x, y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_val_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round_val_ref(x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_val_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_val(&x, y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_round_ref_ref_fail_2() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(&x, &y, 10, Exact);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec(x, y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_val_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_val_ref(x, &y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_ref_val_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_ref_val(&x, y, 0);
}

#[test]
#[should_panic]
fn generalized_pochhammer_rational_prec_ref_ref_fail_1() {
    let x = Rational::from_str("1/3").unwrap();
    let y = Rational::from_str("1/3").unwrap();
    BigExponentFloat::generalized_pochhammer_rational_prec_ref_ref(&x, &y, 0);
}

// The enclosure is correct and narrow.
fn check_bracket(x: &Rational, y: &Rational, w: u64) {
    let (lo, hi) = generalized_pochhammer_bracket(x, y, w).unwrap();
    let floor =
        BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(x, y, w + 100, Floor)
            .0;
    let ceiling = BigExponentFloat::generalized_pochhammer_rational_prec_round_ref_ref(
        x,
        y,
        w + 100,
        Ceiling,
    )
    .0;
    assert!(lo <= floor);
    assert!(hi >= ceiling);
    assert!(hi.sub_prec(lo, 10).0 <= floor.abs() >> (w - 10));
}

#[test]
fn test_generalized_pochhammer_bracket() {
    for (x, y) in [
        ("1/2", "1/2"),
        ("1/3", "-100"),
        ("-10/3", "-100"),
        ("10/3", "-100"),
        ("0", "-100"),
        ("-5", "-100"),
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

fn generalized_pochhammer_prec_round_helper(
    x: BigExponentFloat,
    y: BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) {
    let (z, o) = generalized_pochhammer_prec_round_all(x.clone(), y.clone(), prec, rm);

    // - (x)_y * (x + y)_-y = 1, if both are finite and not 0
    let is_moderate =
        |x: &BigExponentFloat| x.get_exponent().is_none_or(|e| e.unsigned_abs() < 1000u32);
    if z != 0u32 && z.is_finite() && is_moderate(&x) && is_moderate(&y) {
        const PREC: u64 = 100;
        let s = &x + &y;
        let z = x.generalized_pochhammer_prec(y.clone(), PREC).0;
        let w = s.generalized_pochhammer_prec(-y, PREC).0;
        if w != 0u32 && w.is_finite() {
            let error = (z * w - BigExponentFloat::ONE).abs();
            assert!(error <= BigExponentFloat::power_of_2(-97i64));
        }
    }
    assert!(!(z.is_nan() && o != Equal));
}

#[test]
fn generalized_pochhammer_rational_prec_round_properties() {
    rational_rational_generalized_pochhammer_prec_and_rm_gen().test_properties(
        |(x, y, prec, rm)| {
            let (z, o) =
                generalized_pochhammer_rational_prec_round_all(x.clone(), y.clone(), prec, rm);
            if let Ok(x) = BigExponentFloat::try_from(&x)
                && let Ok(y) = BigExponentFloat::try_from(&y)
            {
                let (z_alt, o_alt) = x.generalized_pochhammer_prec_round(y, prec, rm);
                assert_eq!(
                    ComparableBigExponentFloatRef(&z_alt),
                    ComparableBigExponentFloatRef(&z)
                );
                assert_eq!(o_alt, o);
            }

            // - (x)_(y + 1) = (x + y) * (x)_y
            if !z.is_nan() {
                const PREC: u64 = 100;
                let s = &x + &y;
                let a = BigExponentFloat::generalized_pochhammer_rational_prec_ref_val(
                    &x,
                    &y + Rational::ONE,
                    PREC,
                )
                .0;
                let b = BigExponentFloat::generalized_pochhammer_rational_prec(x, y, PREC)
                    .0
                    .mul_rational_prec(s, PREC)
                    .0;
                assert!((&a - &b).abs() <= a.abs() >> (PREC - 3));
            }
        },
    );
}

#[test]
fn generalized_pochhammer_prec_round_properties() {
    big_exponent_float_pair_generalized_pochhammer_prec_and_rm_gen().test_properties(
        |(x, y, prec, rm)| generalized_pochhammer_prec_round_helper(x, y, prec, rm),
    );
}

#[test]
fn generalized_pochhammer_prec_properties() {
    big_exponent_float_pair_generalized_pochhammer_prec_gen().test_properties(|(x, y, prec)| {
        let (z, o) = generalized_pochhammer_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) = x.generalized_pochhammer_prec_round(y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn generalized_pochhammer_rational_prec_properties() {
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (z, o) = generalized_pochhammer_rational_prec_all(x.clone(), y.clone(), prec);
        let (z_alt, o_alt) =
            BigExponentFloat::generalized_pochhammer_rational_prec_round(x, y, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&z_alt),
            ComparableBigExponentFloatRef(&z)
        );
        assert_eq!(o_alt, o);
    });
}

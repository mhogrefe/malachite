// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, Floor as _};
use malachite_base::num::basic::traits::{One, OneHalf};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{FromStringBase, IsInteger, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::barnes_g::barnes_g_rational_prec_round_direct;
use malachite_float::test_util::generators::{
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9,
    rational_unsigned_rounding_mode_triple_gen_var_10,
};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
fn barnes_g_prec_round_all(
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = x.barnes_g_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.barnes_g_prec_round_assign(prec, rm);
    let mut results = vec![x.clone().barnes_g_prec_round(prec, rm), (y_1, o_1)];
    if rm == Nearest {
        let mut y_2 = x.clone();
        let o_2 = y_2.barnes_g_prec_assign(prec);
        results.extend([x.clone().barnes_g_prec(prec), x.barnes_g_prec_ref(prec), (y_2, o_2)]);
    }
    for (y_alt, o_alt) in results {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

fn barnes_g_rational_prec_round_all(
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(x, prec, rm);
    assert!(y.is_valid());
    let mut results = vec![BigExponentFloat::barnes_g_rational_prec_round(x.clone(), prec, rm)];
    if rm == Nearest {
        results.extend([
            BigExponentFloat::barnes_g_rational_prec(x.clone(), prec),
            BigExponentFloat::barnes_g_rational_prec_ref(x, prec),
        ]);
    }
    for (y_alt, o_alt) in results {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

#[test]
fn test_barnes_g_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = barnes_g_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_barnes_g",
            "({x:#x}).barnes_g_prec_round({prec}, {rm}) = ({y:#x}, {o:?})"
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("NaN", 1, Nearest, "NaN", Equal);
    test("NaN", 20, Floor, "NaN", Equal);
    test("NaN", 20, Ceiling, "NaN", Equal);
    test("NaN", 20, Down, "NaN", Equal);
    test("NaN", 20, Up, "NaN", Equal);
    test("NaN", 20, Nearest, "NaN", Equal);
    test("NaN", 53, Nearest, "NaN", Equal);
    test("NaN", 100, Nearest, "NaN", Equal);
    test("Infinity", 1, Nearest, "Infinity", Equal);
    test("Infinity", 20, Floor, "Infinity", Equal);
    test("Infinity", 20, Ceiling, "Infinity", Equal);
    test("Infinity", 20, Down, "Infinity", Equal);
    test("Infinity", 20, Up, "Infinity", Equal);
    test("Infinity", 20, Nearest, "Infinity", Equal);
    test("Infinity", 53, Nearest, "Infinity", Equal);
    test("Infinity", 100, Nearest, "Infinity", Equal);
    test("-Infinity", 1, Nearest, "NaN", Equal);
    test("-Infinity", 20, Floor, "NaN", Equal);
    test("-Infinity", 20, Ceiling, "NaN", Equal);
    test("-Infinity", 20, Down, "NaN", Equal);
    test("-Infinity", 20, Up, "NaN", Equal);
    test("-Infinity", 20, Nearest, "NaN", Equal);
    test("-Infinity", 53, Nearest, "NaN", Equal);
    test("-Infinity", 100, Nearest, "NaN", Equal);
    test("0.0", 1, Nearest, "0.0", Equal);
    test("0.0", 20, Floor, "0.0", Equal);
    test("0.0", 20, Ceiling, "0.0", Equal);
    test("0.0", 20, Down, "0.0", Equal);
    test("0.0", 20, Up, "0.0", Equal);
    test("0.0", 20, Nearest, "0.0", Equal);
    test("0.0", 53, Nearest, "0.0", Equal);
    test("0.0", 100, Nearest, "0.0", Equal);
    test("1.0", 1, Nearest, "1.0", Equal);
    test("1.0", 20, Floor, "1.0", Equal);
    test("1.0", 20, Ceiling, "1.0", Equal);
    test("1.0", 20, Down, "1.0", Equal);
    test("1.0", 20, Up, "1.0", Equal);
    test("1.0", 20, Nearest, "1.0", Equal);
    test("1.0", 53, Nearest, "1.0", Equal);
    test("1.0", 100, Nearest, "1.0", Equal);
    test("2.0", 1, Nearest, "1.0", Equal);
    test("2.0", 20, Floor, "1.0", Equal);
    test("2.0", 20, Ceiling, "1.0", Equal);
    test("2.0", 20, Down, "1.0", Equal);
    test("2.0", 20, Up, "1.0", Equal);
    test("2.0", 20, Nearest, "1.0", Equal);
    test("2.0", 53, Nearest, "1.0", Equal);
    test("2.0", 100, Nearest, "1.0", Equal);
    test("3.0", 1, Nearest, "1.0", Equal);
    test("3.0", 20, Floor, "1.0", Equal);
    test("3.0", 20, Ceiling, "1.0", Equal);
    test("3.0", 20, Down, "1.0", Equal);
    test("3.0", 20, Up, "1.0", Equal);
    test("3.0", 20, Nearest, "1.0", Equal);
    test("3.0", 53, Nearest, "1.0", Equal);
    test("3.0", 100, Nearest, "1.0", Equal);
    test("4.0", 1, Nearest, "2.0", Equal);
    test("4.0", 20, Floor, "2.0", Equal);
    test("4.0", 20, Ceiling, "2.0", Equal);
    test("4.0", 20, Down, "2.0", Equal);
    test("4.0", 20, Up, "2.0", Equal);
    test("4.0", 20, Nearest, "2.0", Equal);
    test("4.0", 53, Nearest, "2.0", Equal);
    test("4.0", 100, Nearest, "2.0", Equal);
    test("5.0", 1, Nearest, "1.0E+1", Greater);
    test("5.0", 20, Floor, "c.0", Equal);
    test("5.0", 20, Ceiling, "c.0", Equal);
    test("5.0", 20, Down, "c.0", Equal);
    test("5.0", 20, Up, "c.0", Equal);
    test("5.0", 20, Nearest, "c.0", Equal);
    test("5.0", 53, Nearest, "c.0", Equal);
    test("5.0", 100, Nearest, "c.0", Equal);
    test("a.0", 1, Nearest, "1.0E+13", Less);
    test("a.0", 20, Floor, "1.1f6eeE+13", Less);
    test("a.0", 20, Ceiling, "1.1f6fE+13", Greater);
    test("a.0", 20, Down, "1.1f6eeE+13", Less);
    test("a.0", 20, Up, "1.1f6fE+13", Greater);
    test("a.0", 20, Nearest, "1.1f6fE+13", Greater);
    test("a.0", 53, Nearest, "1.1f6efe18E+13", Equal);
    test("a.0", 100, Nearest, "1.1f6efe18E+13", Equal);
    test("14.0", 1, Nearest, "2.0E+100", Greater);
    test("14.0", 20, Floor, "1.aae8aE+100", Less);
    test("14.0", 20, Ceiling, "1.aae8cE+100", Greater);
    test("14.0", 20, Down, "1.aae8aE+100", Less);
    test("14.0", 20, Up, "1.aae8cE+100", Greater);
    test("14.0", 20, Nearest, "1.aae8aE+100", Less);
    test("14.0", 53, Nearest, "1.aae8a9a6de323E+100", Greater);
    test(
        "14.0",
        100,
        Nearest,
        "1.aae8a9a6de322f676bc0c21e6E+100",
        Greater,
    );
    test("40.0", 1, Nearest, "4.0E+1912", Less);
    test("40.0", 20, Floor, "4.7413E+1912", Less);
    test("40.0", 20, Ceiling, "4.74138E+1912", Greater);
    test("40.0", 20, Down, "4.7413E+1912", Less);
    test("40.0", 20, Up, "4.74138E+1912", Greater);
    test("40.0", 20, Nearest, "4.7413E+1912", Less);
    test("40.0", 53, Nearest, "4.74132adfdecb4E+1912", Less);
    test(
        "40.0",
        100,
        Nearest,
        "4.74132adfdecb43be70858d34E+1912",
        Less,
    );
    test("41.0", 1, Nearest, "1.0E+1985", Less);
    test("41.0", 20, Floor, "1.1c0f8E+1985", Less);
    test("41.0", 20, Ceiling, "1.1c0faE+1985", Greater);
    test("41.0", 20, Down, "1.1c0f8E+1985", Less);
    test("41.0", 20, Up, "1.1c0faE+1985", Greater);
    test("41.0", 20, Nearest, "1.1c0faE+1985", Greater);
    test("41.0", 53, Nearest, "1.1c0f9ba23651cE+1985", Greater);
    test(
        "41.0",
        100,
        Nearest,
        "1.1c0f9ba23651bd0c98fd449a2E+1985",
        Greater,
    );
    test("64.0", 1, Nearest, "2.0E+5503", Greater);
    test("64.0", 20, Floor, "1.a8772E+5503", Less);
    test("64.0", 20, Ceiling, "1.a8774E+5503", Greater);
    test("64.0", 20, Down, "1.a8772E+5503", Less);
    test("64.0", 20, Up, "1.a8774E+5503", Greater);
    test("64.0", 20, Nearest, "1.a8774E+5503", Greater);
    test("64.0", 53, Nearest, "1.a8773581d3a56E+5503", Less);
    test(
        "64.0",
        100,
        Nearest,
        "1.a8773581d3a563cbc73ded0eeE+5503",
        Less,
    );
    test("0.8", 1, Nearest, "0.8", Less);
    test("0.8", 20, Floor, "0.9a6e3", Less);
    test("0.8", 20, Ceiling, "0.9a6e4", Greater);
    test("0.8", 20, Down, "0.9a6e3", Less);
    test("0.8", 20, Up, "0.9a6e4", Greater);
    test("0.8", 20, Nearest, "0.9a6e3", Less);
    test("0.8", 53, Nearest, "0.9a6e379b4b2948", Less);
    test("0.8", 100, Nearest, "0.9a6e379b4b294a2e3fbeb8e7d", Less);
    test("-0.8", 1, Nearest, "-0.2", Greater);
    test("-0.8", 20, Floor, "-0.2b9068", Less);
    test("-0.8", 20, Ceiling, "-0.2b9064", Greater);
    test("-0.8", 20, Down, "-0.2b9064", Greater);
    test("-0.8", 20, Up, "-0.2b9068", Less);
    test("-0.8", 20, Nearest, "-0.2b9064", Greater);
    test("-0.8", 53, Nearest, "-0.2b906592e5fac8", Less);
    test(
        "-0.8",
        100,
        Nearest,
        "-0.2b906592e5fac751ee238627f4",
        Greater,
    );
    test("1.8", 1, Nearest, "1.0", Less);
    test("1.8", 20, Floor, "1.11b88", Less);
    test("1.8", 20, Ceiling, "1.11b8a", Greater);
    test("1.8", 20, Down, "1.11b88", Less);
    test("1.8", 20, Up, "1.11b8a", Greater);
    test("1.8", 20, Nearest, "1.11b8a", Greater);
    test("1.8", 53, Nearest, "1.11b89356bde18", Greater);
    test("1.8", 100, Nearest, "1.11b89356bde17e5d9a8e27b42", Less);
    test("2.8", 1, Nearest, "1.0", Greater);
    test("2.8", 20, Floor, "0.f2943", Less);
    test("2.8", 20, Ceiling, "0.f2944", Greater);
    test("2.8", 20, Down, "0.f2943", Less);
    test("2.8", 20, Up, "0.f2944", Greater);
    test("2.8", 20, Nearest, "0.f2943", Less);
    test("2.8", 53, Nearest, "0.f2943403b2bb5", Less);
    test("2.8", 100, Nearest, "0.f2943403b2bb5012b2216805", Less);
    test("0.4", 1, Nearest, "0.4", Less);
    test("0.4", 20, Floor, "0.4b339", Less);
    test("0.4", 20, Ceiling, "0.4b3398", Greater);
    test("0.4", 20, Down, "0.4b339", Less);
    test("0.4", 20, Up, "0.4b3398", Greater);
    test("0.4", 20, Nearest, "0.4b3398", Greater);
    test("0.4", 53, Nearest, "0.4b339748225d84", Greater);
    test("0.4", 100, Nearest, "0.4b339748225d821829b008ad38", Less);
    test("-0.4", 1, Nearest, "-0.2", Greater);
    test("-0.4", 20, Floor, "-0.2c537c", Less);
    test("-0.4", 20, Ceiling, "-0.2c5378", Greater);
    test("-0.4", 20, Down, "-0.2c5378", Greater);
    test("-0.4", 20, Up, "-0.2c537c", Less);
    test("-0.4", 20, Nearest, "-0.2c537c", Less);
    test("-0.4", 53, Nearest, "-0.2c537a510f2cac", Less);
    test(
        "-0.4",
        100,
        Nearest,
        "-0.2c537a510f2cab343aa665dea4",
        Greater,
    );
    test("-1.0", 1, Nearest, "0.0", Equal);
    test("-1.0", 20, Floor, "0.0", Equal);
    test("-1.0", 20, Ceiling, "0.0", Equal);
    test("-1.0", 20, Down, "0.0", Equal);
    test("-1.0", 20, Up, "0.0", Equal);
    test("-1.0", 20, Nearest, "0.0", Equal);
    test("-1.0", 53, Nearest, "0.0", Equal);
    test("-1.0", 100, Nearest, "0.0", Equal);
    test("-2.0", 1, Nearest, "0.0", Equal);
    test("-2.0", 20, Floor, "0.0", Equal);
    test("-2.0", 20, Ceiling, "0.0", Equal);
    test("-2.0", 20, Down, "0.0", Equal);
    test("-2.0", 20, Up, "0.0", Equal);
    test("-2.0", 20, Nearest, "0.0", Equal);
    test("-2.0", 53, Nearest, "0.0", Equal);
    test("-2.0", 100, Nearest, "0.0", Equal);
    test("-64.0", 1, Nearest, "0.0", Equal);
    test("-64.0", 20, Floor, "0.0", Equal);
    test("-64.0", 20, Ceiling, "0.0", Equal);
    test("-64.0", 20, Down, "0.0", Equal);
    test("-64.0", 20, Up, "0.0", Equal);
    test("-64.0", 20, Nearest, "0.0", Equal);
    test("-64.0", 53, Nearest, "0.0", Equal);
    test("-64.0", 100, Nearest, "0.0", Equal);
    test("-1.8", 1, Nearest, "-0.1", Greater);
    test("-1.8", 20, Floor, "-0.126f0e", Less);
    test("-1.8", 20, Ceiling, "-0.126f0c", Greater);
    test("-1.8", 20, Down, "-0.126f0c", Greater);
    test("-1.8", 20, Up, "-0.126f0e", Less);
    test("-1.8", 20, Nearest, "-0.126f0c", Greater);
    test("-1.8", 53, Nearest, "-0.126f0cb07e5e9c", Less);
    test(
        "-1.8",
        100,
        Nearest,
        "-0.126f0cb07e5e9bdd5e57ef55da",
        Greater,
    );
    test("-2.8", 1, Nearest, "0.1", Less);
    test("-2.8", 20, Floor, "0.138012", Less);
    test("-2.8", 20, Ceiling, "0.138014", Greater);
    test("-2.8", 20, Down, "0.138012", Less);
    test("-2.8", 20, Up, "0.138014", Greater);
    test("-2.8", 20, Nearest, "0.138012", Less);
    test("-2.8", 53, Nearest, "0.13801288771041", Less);
    test("-2.8", 100, Nearest, "0.13801288771041298697cf2ff8", Less);
    test("-3.8", 1, Nearest, "0.4", Less);
    test("-3.8", 20, Floor, "0.483318", Less);
    test("-3.8", 20, Ceiling, "0.48332", Greater);
    test("-3.8", 20, Down, "0.483318", Less);
    test("-3.8", 20, Up, "0.48332", Greater);
    test("-3.8", 20, Nearest, "0.48332", Greater);
    test("-3.8", 53, Nearest, "0.48331e69910a84", Less);
    test(
        "-3.8",
        100,
        Nearest,
        "0.48331e69910a848dda404efc88",
        Greater,
    );
    test("-4.8", 1, Nearest, "-4.0", Greater);
    test("-4.8", 20, Floor, "-4.b2ef8", Less);
    test("-4.8", 20, Ceiling, "-4.b2ef", Greater);
    test("-4.8", 20, Down, "-4.b2ef", Greater);
    test("-4.8", 20, Up, "-4.b2ef8", Less);
    test("-4.8", 20, Nearest, "-4.b2ef8", Less);
    test("-4.8", 53, Nearest, "-4.b2ef60378d49c", Less);
    test("-4.8", 100, Nearest, "-4.b2ef60378d49a323589a88488", Less);
    test("3.243f6a8885a30", 1, Nearest, "1.0", Less);
    test("3.243f6a8885a30", 20, Floor, "1.0bbc2", Less);
    test("3.243f6a8885a30", 20, Ceiling, "1.0bbc4", Greater);
    test("3.243f6a8885a30", 20, Down, "1.0bbc2", Less);
    test("3.243f6a8885a30", 20, Up, "1.0bbc4", Greater);
    test("3.243f6a8885a30", 20, Nearest, "1.0bbc2", Less);
    test("3.243f6a8885a30", 53, Nearest, "1.0bbc29b6ee485", Less);
    test(
        "3.243f6a8885a30",
        100,
        Nearest,
        "1.0bbc29b6ee485682130c29046",
        Less,
    );
    test("-3.243f6a8885a30", 1, Nearest, "0.01", Less);
    test("-3.243f6a8885a30", 20, Floor, "0.015f41e", Less);
    test("-3.243f6a8885a30", 20, Ceiling, "0.015f42", Greater);
    test("-3.243f6a8885a30", 20, Down, "0.015f41e", Less);
    test("-3.243f6a8885a30", 20, Up, "0.015f42", Greater);
    test("-3.243f6a8885a30", 20, Nearest, "0.015f42", Greater);
    test("-3.243f6a8885a30", 53, Nearest, "0.015f41faea383c9", Less);
    test(
        "-3.243f6a8885a30",
        100,
        Nearest,
        "0.015f41faea383c97b7ac4f27c76",
        Less,
    );
    test("0.0001", 1, Nearest, "0.0001", Less);
    test("0.0001", 20, Floor, "0.00010000e", Less);
    test("0.0001", 20, Ceiling, "0.00010001", Greater);
    test("0.0001", 20, Down, "0.00010000e", Less);
    test("0.0001", 20, Up, "0.00010001", Greater);
    test("0.0001", 20, Nearest, "0.00010001", Greater);
    test("0.0001", 53, Nearest, "0.00010000ff02d8bb3", Less);
    test(
        "0.0001",
        100,
        Nearest,
        "0.00010000ff02d8bb3120951f2189c",
        Greater,
    );
    test("-0.0001", 1, Nearest, "-0.0001", Less);
    test("-0.0001", 20, Floor, "-0.0000ffff1", Less);
    test("-0.0001", 20, Ceiling, "-0.0000ffff", Greater);
    test("-0.0001", 20, Down, "-0.0000ffff", Greater);
    test("-0.0001", 20, Up, "-0.0000ffff1", Less);
    test("-0.0001", 20, Nearest, "-0.0000ffff", Greater);
    test("-0.0001", 53, Nearest, "-0.0000ffff00faec6ee8", Less);
    test(
        "-0.0001",
        100,
        Nearest,
        "-0.0000ffff00faec6ee5493c2045418",
        Less,
    );
    test("1.0000000001", 1, Nearest, "1.0", Less);
    test("1.0000000001", 20, Floor, "1.0", Less);
    test("1.0000000001", 20, Ceiling, "1.00002", Greater);
    test("1.0000000001", 20, Down, "1.0", Less);
    test("1.0000000001", 20, Up, "1.00002", Greater);
    test("1.0000000001", 20, Nearest, "1.0", Less);
    test("1.0000000001", 53, Nearest, "1.00000000006b4", Greater);
    test(
        "1.0000000001",
        100,
        Nearest,
        "1.00000000006b3f8e4325423a2",
        Greater,
    );
    test("0.ffffffffff", 1, Nearest, "1.0", Greater);
    test("0.ffffffffff", 20, Floor, "0.fffff", Less);
    test("0.ffffffffff", 20, Ceiling, "1.0", Greater);
    test("0.ffffffffff", 20, Down, "0.fffff", Less);
    test("0.ffffffffff", 20, Up, "1.0", Greater);
    test("0.ffffffffff", 20, Nearest, "1.0", Greater);
    test("0.ffffffffff", 53, Nearest, "0.ffffffffff94c", Less);
    test(
        "0.ffffffffff",
        100,
        Nearest,
        "0.ffffffffff94c071bcd956efb",
        Greater,
    );
    test("-1.0000000001", 1, Nearest, "-1.0E-20", Less);
    test("-1.0000000001", 20, Floor, "-1.0E-20", Less);
    test("-1.0000000001", 20, Ceiling, "-f.ffffE-21", Greater);
    test("-1.0000000001", 20, Down, "-f.ffffE-21", Greater);
    test("-1.0000000001", 20, Up, "-1.0E-20", Less);
    test("-1.0000000001", 20, Nearest, "-1.0E-20", Less);
    test("-1.0000000001", 53, Nearest, "-f.fffffffff6d38E-21", Less);
    test(
        "-1.0000000001",
        100,
        Nearest,
        "-f.fffffffff6d37a1f5dbe3e38E-21",
        Less,
    );
    test("-0.ffffffffff", 1, Nearest, "-1.0E-20", Greater);
    test("-0.ffffffffff", 20, Floor, "-1.00002E-20", Less);
    test("-0.ffffffffff", 20, Ceiling, "-1.0E-20", Greater);
    test("-0.ffffffffff", 20, Down, "-1.0E-20", Greater);
    test("-0.ffffffffff", 20, Up, "-1.00002E-20", Less);
    test("-0.ffffffffff", 20, Nearest, "-1.0E-20", Greater);
    test("-0.ffffffffff", 53, Nearest, "-1.000000000092dE-20", Less);
    test(
        "-0.ffffffffff",
        100,
        Nearest,
        "-1.000000000092c85e0a1e924c8E-20",
        Less,
    );
    test("64.4", 1, Nearest, "4.0E+5535", Greater);
    test("64.4", 20, Floor, "3.1c9a4E+5535", Less);
    test("64.4", 20, Ceiling, "3.1c9a8E+5535", Greater);
    test("64.4", 20, Down, "3.1c9a4E+5535", Less);
    test("64.4", 20, Up, "3.1c9a8E+5535", Greater);
    test("64.4", 20, Nearest, "3.1c9a8E+5535", Greater);
    test("64.4", 53, Nearest, "3.1c9a6340ae03E+5535", Less);
    test(
        "64.4",
        100,
        Nearest,
        "3.1c9a6340ae03046d4f907b09E+5535",
        Greater,
    );
    test("-1f.8", 1, Nearest, "4.0E+374", Less);
    test("-1f.8", 20, Floor, "4.f4998E+374", Less);
    test("-1f.8", 20, Ceiling, "4.f49aE+374", Greater);
    test("-1f.8", 20, Down, "4.f4998E+374", Less);
    test("-1f.8", 20, Up, "4.f49aE+374", Greater);
    test("-1f.8", 20, Nearest, "4.f49aE+374", Greater);
    test("-1f.8", 53, Nearest, "4.f499e525ef52cE+374", Less);
    test(
        "-1f.8",
        100,
        Nearest,
        "4.f499e525ef52d9967c315724E+374",
        Less,
    );
    test("-20.8", 1, Nearest, "-2.0E+404", Less);
    test("-20.8", 20, Floor, "-1.c9778E+404", Less);
    test("-20.8", 20, Ceiling, "-1.c9776E+404", Greater);
    test("-20.8", 20, Down, "-1.c9776E+404", Greater);
    test("-20.8", 20, Up, "-1.c9778E+404", Less);
    test("-20.8", 20, Nearest, "-1.c9778E+404", Less);
    test("-20.8", 53, Nearest, "-1.c97778d4968a7E+404", Greater);
    test(
        "-20.8",
        100,
        Nearest,
        "-1.c97778d4968a7254540527d7cE+404",
        Greater,
    );
    test("-45.4", 1, Nearest, "-4.0E+2434", Greater);
    test("-45.4", 20, Floor, "-5.a5cfE+2434", Less);
    test("-45.4", 20, Ceiling, "-5.a5ce8E+2434", Greater);
    test("-45.4", 20, Down, "-5.a5ce8E+2434", Greater);
    test("-45.4", 20, Up, "-5.a5cfE+2434", Less);
    test("-45.4", 20, Nearest, "-5.a5ce8E+2434", Greater);
    test("-45.4", 53, Nearest, "-5.a5ce8a0ed26fcE+2434", Less);
    test(
        "-45.4",
        100,
        Nearest,
        "-5.a5ce8a0ed26fb30f8f2ee3518E+2434",
        Less,
    );
    test("-64.4", 1, Nearest, "-4.0E+5742", Greater);
    test("-64.4", 20, Floor, "-4.a70aE+5742", Less);
    test("-64.4", 20, Ceiling, "-4.a7098E+5742", Greater);
    test("-64.4", 20, Down, "-4.a7098E+5742", Greater);
    test("-64.4", 20, Up, "-4.a70aE+5742", Less);
    test("-64.4", 20, Nearest, "-4.a70aE+5742", Less);
    test("-64.4", 53, Nearest, "-4.a709d8da96d3E+5742", Greater);
    test(
        "-64.4",
        100,
        Nearest,
        "-4.a709d8da96d3076c8f59e6958E+5742",
        Less,
    );
    test("-64.243f6a8885a30", 1, Nearest, "-2.0E+5710", Less);
    test("-64.243f6a8885a30", 20, Floor, "-1.85512E+5710", Less);
    test("-64.243f6a8885a30", 20, Ceiling, "-1.8551E+5710", Greater);
    test("-64.243f6a8885a30", 20, Down, "-1.8551E+5710", Greater);
    test("-64.243f6a8885a30", 20, Up, "-1.85512E+5710", Less);
    test("-64.243f6a8885a30", 20, Nearest, "-1.85512E+5710", Less);
    test(
        "-64.243f6a8885a30",
        53,
        Nearest,
        "-1.8551124f278fcE+5710",
        Greater,
    );
    test(
        "-64.243f6a8885a30",
        100,
        Nearest,
        "-1.8551124f278fc59d838b540faE+5710",
        Less,
    );
    test("-c8.243f6a8885a30", 1, Nearest, "-4.0E+27676", Greater);
    test("-c8.243f6a8885a30", 20, Floor, "-4.aaf78E+27676", Less);
    test("-c8.243f6a8885a30", 20, Ceiling, "-4.aaf7E+27676", Greater);
    test("-c8.243f6a8885a30", 20, Down, "-4.aaf7E+27676", Greater);
    test("-c8.243f6a8885a30", 20, Up, "-4.aaf78E+27676", Less);
    test("-c8.243f6a8885a30", 20, Nearest, "-4.aaf7E+27676", Greater);
    test(
        "-c8.243f6a8885a30",
        53,
        Nearest,
        "-4.aaf71a7534588E+27676",
        Less,
    );
    test(
        "-c8.243f6a8885a30",
        100,
        Nearest,
        "-4.aaf71a753458621abe340d31E+27676",
        Less,
    );
    test("-64.00000000001", 1, Nearest, "-1.0E+4653", Less);
    test("-64.00000000001", 20, Floor, "-c.4203E+4652", Less);
    test("-64.00000000001", 20, Ceiling, "-c.4202E+4652", Greater);
    test("-64.00000000001", 20, Down, "-c.4202E+4652", Greater);
    test("-64.00000000001", 20, Up, "-c.4203E+4652", Less);
    test("-64.00000000001", 20, Nearest, "-c.4203E+4652", Less);
    test(
        "-64.00000000001",
        53,
        Nearest,
        "-c.4202aa3689ab8E+4652",
        Greater,
    );
    test(
        "-64.00000000001",
        100,
        Nearest,
        "-c.4202aa3689abb8436f4f899aE+4652",
        Greater,
    );
    test("3e8.8", 1, Nearest, "4.0E+974483", Less);
    test("3e8.8", 20, Floor, "5.f982E+974483", Less);
    test("3e8.8", 20, Ceiling, "5.f9828E+974483", Greater);
    test("3e8.8", 20, Down, "5.f982E+974483", Less);
    test("3e8.8", 20, Up, "5.f9828E+974483", Greater);
    test("3e8.8", 20, Nearest, "5.f982E+974483", Less);
    test("3e8.8", 53, Nearest, "5.f9820d008d7dE+974483", Less);
    test(
        "3e8.8",
        100,
        Nearest,
        "5.f9820d008d7d04d41a26337c8E+974483",
        Less,
    );
    test("-3e8.8", 1, Nearest, "-8.0E+978334", Greater);
    test("-3e8.8", 20, Floor, "-a.91d1E+978334", Less);
    test("-3e8.8", 20, Ceiling, "-a.91dE+978334", Greater);
    test("-3e8.8", 20, Down, "-a.91dE+978334", Greater);
    test("-3e8.8", 20, Up, "-a.91d1E+978334", Less);
    test("-3e8.8", 20, Nearest, "-a.91dE+978334", Greater);
    test("-3e8.8", 53, Nearest, "-a.91d07e7471068E+978334", Greater);
    test(
        "-3e8.8",
        100,
        Nearest,
        "-a.91d07e74710686e6fc8ea9c2E+978334",
        Less,
    );
    test("6.487ed5110b4611a6", 1, Nearest, "4.0E+2", Greater);
    test("6.487ed5110b4611a6", 20, Floor, "3ac.e14", Less);
    test("6.487ed5110b4611a6", 20, Ceiling, "3ac.e18", Greater);
    test("6.487ed5110b4611a6", 20, Down, "3ac.e14", Less);
    test("6.487ed5110b4611a6", 20, Up, "3ac.e18", Greater);
    test("6.487ed5110b4611a6", 20, Nearest, "3ac.e14", Less);
    test("6.487ed5110b4611a6", 53, Nearest, "3ac.e159f9b1be4", Less);
    test(
        "6.487ed5110b4611a6",
        100,
        Nearest,
        "3ac.e159f9b1be4b4d19135b4a8",
        Greater,
    );
    test("1.0E-20", 1, Nearest, "1.0E-20", Less);
    test("1.0E-20", 20, Floor, "1.0E-20", Less);
    test("1.0E-20", 20, Ceiling, "1.00002E-20", Greater);
    test("1.0E-20", 20, Down, "1.0E-20", Less);
    test("1.0E-20", 20, Up, "1.00002E-20", Greater);
    test("1.0E-20", 20, Nearest, "1.0E-20", Less);
    test("1.0E-20", 53, Nearest, "1.0E-20", Less);
    test(
        "1.0E-20",
        100,
        Nearest,
        "1.00000000000000000000ff04E-20",
        Greater,
    );
    test("-1.0E-20", 1, Nearest, "-1.0E-20", Less);
    test("-1.0E-20", 20, Floor, "-1.0E-20", Less);
    test("-1.0E-20", 20, Ceiling, "-f.ffffE-21", Greater);
    test("-1.0E-20", 20, Down, "-f.ffffE-21", Greater);
    test("-1.0E-20", 20, Up, "-1.0E-20", Less);
    test("-1.0E-20", 20, Nearest, "-1.0E-20", Less);
    test("-1.0E-20", 53, Nearest, "-1.0E-20", Less);
    test(
        "-1.0E-20",
        100,
        Nearest,
        "-f.fffffffffffffffffff00fc1E-21",
        Less,
    );
    test("1.8E-40", 1, Nearest, "2.0E-40", Greater);
    test("1.8E-40", 20, Floor, "1.8E-40", Less);
    test("1.8E-40", 20, Ceiling, "1.80002E-40", Greater);
    test("1.8E-40", 20, Down, "1.8E-40", Less);
    test("1.8E-40", 20, Up, "1.80002E-40", Greater);
    test("1.8E-40", 20, Nearest, "1.8E-40", Less);
    test("1.8E-40", 53, Nearest, "1.8E-40", Less);
    test("1.8E-40", 100, Nearest, "1.8E-40", Less);
    test("-1.8E-40", 1, Nearest, "-1.0E-40", Greater);
    test("-1.8E-40", 20, Floor, "-1.8E-40", Less);
    test("-1.8E-40", 20, Ceiling, "-1.7fffeE-40", Greater);
    test("-1.8E-40", 20, Down, "-1.7fffeE-40", Greater);
    test("-1.8E-40", 20, Up, "-1.8E-40", Less);
    test("-1.8E-40", 20, Nearest, "-1.8E-40", Less);
    test("-1.8E-40", 53, Nearest, "-1.8E-40", Less);
    test("-1.8E-40", 100, Nearest, "-1.8E-40", Less);
    test("3480.8", 1, Nearest, "8.0E+260778180", Less);
    test("3480.8", 20, Floor, "9.a78aE+260778180", Less);
    test("3480.8", 20, Ceiling, "9.a78bE+260778180", Greater);
    test("3480.8", 20, Down, "9.a78aE+260778180", Less);
    test("3480.8", 20, Up, "9.a78bE+260778180", Greater);
    test("3480.8", 20, Nearest, "9.a78bE+260778180", Greater);
    test("3480.8", 53, Nearest, "9.a78aee91133a8E+260778180", Less);
    test(
        "3480.8",
        100,
        Nearest,
        "9.a78aee91133a88e372f554b8E+260778180",
        Greater,
    );
    test("4000.8", 1, Nearest, "8.0E+397128541", Less);
    test("4000.8", 20, Floor, "a.b10aE+397128541", Less);
    test("4000.8", 20, Ceiling, "a.b10bE+397128541", Greater);
    test("4000.8", 20, Down, "a.b10aE+397128541", Less);
    test("4000.8", 20, Up, "a.b10bE+397128541", Greater);
    test("4000.8", 20, Nearest, "a.b10aE+397128541", Less);
    test("4000.8", 53, Nearest, "a.b10a3f434ebaE+397128541", Greater);
    test(
        "4000.8",
        100,
        Nearest,
        "a.b10a3f434eb9d440e368742dE+397128541",
        Less,
    );
    test("-4000.8", 1, Nearest, "-2.0E+397224650", Greater);
    test("-4000.8", 20, Floor, "-2.60744E+397224650", Less);
    test("-4000.8", 20, Ceiling, "-2.6074E+397224650", Greater);
    test("-4000.8", 20, Down, "-2.6074E+397224650", Greater);
    test("-4000.8", 20, Up, "-2.60744E+397224650", Less);
    test("-4000.8", 20, Nearest, "-2.60744E+397224650", Less);
    test(
        "-4000.8",
        53,
        Nearest,
        "-2.6074377296154E+397224650",
        Greater,
    );
    test(
        "-4000.8",
        100,
        Nearest,
        "-2.6074377296154affde2f5de74E+397224650",
        Less,
    );
    test(
        "100000000000.8",
        1,
        Nearest,
        "8.0E+1618450212348798874378028428",
        Less,
    );
    test(
        "100000000000.8",
        20,
        Floor,
        "9.2059E+1618450212348798874378028428",
        Less,
    );
    test(
        "100000000000.8",
        20,
        Ceiling,
        "9.205aE+1618450212348798874378028428",
        Greater,
    );
    test(
        "100000000000.8",
        20,
        Down,
        "9.2059E+1618450212348798874378028428",
        Less,
    );
    test(
        "100000000000.8",
        20,
        Up,
        "9.205aE+1618450212348798874378028428",
        Greater,
    );
    test(
        "100000000000.8",
        20,
        Nearest,
        "9.205aE+1618450212348798874378028428",
        Greater,
    );
    test(
        "100000000000.8",
        53,
        Nearest,
        "9.2059865667ce8E+1618450212348798874378028428",
        Less,
    );
    test(
        "100000000000.8",
        100,
        Nearest,
        "9.2059865667ce9a2016bec6f5E+1618450212348798874378028428",
        Less,
    );
}

// Very large and very small arguments for which Azurite is too slow
#[test]
fn test_barnes_g_extreme() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = barnes_g_prec_round_all(&x, prec, rm);
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-1000000000000", 1, Nearest, "1.0E-1000000000000", Less);
    test("1.0E-1000000000000", 20, Floor, "1.0E-1000000000000", Less);
    test(
        "1.0E-1000000000000",
        20,
        Ceiling,
        "1.00002E-1000000000000",
        Greater,
    );
    test("1.0E-1000000000000", 20, Down, "1.0E-1000000000000", Less);
    test(
        "1.0E-1000000000000",
        20,
        Up,
        "1.00002E-1000000000000",
        Greater,
    );
    test(
        "1.0E-1000000000000",
        20,
        Nearest,
        "1.0E-1000000000000",
        Less,
    );
    test(
        "1.0E-1000000000000",
        53,
        Nearest,
        "1.0E-1000000000000",
        Less,
    );
    test(
        "1.0E-1000000000000",
        100,
        Nearest,
        "1.0E-1000000000000",
        Less,
    );
    test(
        "-1.0E-1000000000000",
        1,
        Nearest,
        "-1.0E-1000000000000",
        Less,
    );
    test(
        "-1.0E-1000000000000",
        20,
        Floor,
        "-1.0E-1000000000000",
        Less,
    );
    test(
        "-1.0E-1000000000000",
        20,
        Ceiling,
        "-f.ffffE-1000000000001",
        Greater,
    );
    test(
        "-1.0E-1000000000000",
        20,
        Down,
        "-f.ffffE-1000000000001",
        Greater,
    );
    test("-1.0E-1000000000000", 20, Up, "-1.0E-1000000000000", Less);
    test(
        "-1.0E-1000000000000",
        20,
        Nearest,
        "-1.0E-1000000000000",
        Less,
    );
    test(
        "-1.0E-1000000000000",
        53,
        Nearest,
        "-1.0E-1000000000000",
        Less,
    );
    test(
        "-1.0E-1000000000000",
        100,
        Nearest,
        "-1.0E-1000000000000",
        Less,
    );
    test(
        "-100000000000.8",
        1,
        Nearest,
        "-8.0E+1618450212349165949034432926",
        Greater,
    );
    test(
        "-100000000000.8",
        20,
        Floor,
        "-a.a6c1E+1618450212349165949034432926",
        Less,
    );
    test(
        "-100000000000.8",
        20,
        Ceiling,
        "-a.a6cE+1618450212349165949034432926",
        Greater,
    );
    test(
        "-100000000000.8",
        20,
        Down,
        "-a.a6cE+1618450212349165949034432926",
        Greater,
    );
    test(
        "-100000000000.8",
        20,
        Up,
        "-a.a6c1E+1618450212349165949034432926",
        Less,
    );
    test(
        "-100000000000.8",
        20,
        Nearest,
        "-a.a6c1E+1618450212349165949034432926",
        Less,
    );
    test(
        "-100000000000.8",
        53,
        Nearest,
        "-a.a6c0b1486c978E+1618450212349165949034432926",
        Less,
    );
    test(
        "-100000000000.8",
        100,
        Nearest,
        "-a.a6c0b1486c976c8c1061d5f2E+1618450212349165949034432926",
        Less,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        1,
        Nearest,
        "-2.0E+1618450212348534270120547617",
        Greater,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        20,
        Floor,
        "-2.48024E+1618450212348534270120547617",
        Less,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        20,
        Ceiling,
        "-2.4802E+1618450212348534270120547617",
        Greater,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        20,
        Down,
        "-2.4802E+1618450212348534270120547617",
        Greater,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        20,
        Up,
        "-2.48024E+1618450212348534270120547617",
        Less,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        20,
        Nearest,
        "-2.4802E+1618450212348534270120547617",
        Greater,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        53,
        Nearest,
        "-2.480209b82eb8eE+1618450212348534270120547617",
        Less,
    );
    test(
        "-100000000000.0000000000000000000000000000001",
        100,
        Nearest,
        "-2.480209b82eb8dfb8fc06548ecE+1618450212348534270120547617",
        Greater,
    );
}

#[test]
fn test_barnes_g_rational_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        let (y, o) = barnes_g_rational_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_barnes_g_rational",
            "BigExponentFloat::barnes_g_rational_prec_round({s}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("0", 1, Nearest, "0.0", Equal);
    test("0", 20, Floor, "0.0", Equal);
    test("0", 20, Ceiling, "0.0", Equal);
    test("0", 20, Down, "0.0", Equal);
    test("0", 20, Up, "0.0", Equal);
    test("0", 20, Nearest, "0.0", Equal);
    test("0", 53, Nearest, "0.0", Equal);
    test("0", 100, Nearest, "0.0", Equal);
    test("1", 1, Nearest, "1.0", Equal);
    test("1", 20, Floor, "1.0", Equal);
    test("1", 20, Ceiling, "1.0", Equal);
    test("1", 20, Down, "1.0", Equal);
    test("1", 20, Up, "1.0", Equal);
    test("1", 20, Nearest, "1.0", Equal);
    test("1", 53, Nearest, "1.0", Equal);
    test("1", 100, Nearest, "1.0", Equal);
    test("2", 1, Nearest, "1.0", Equal);
    test("2", 20, Floor, "1.0", Equal);
    test("2", 20, Ceiling, "1.0", Equal);
    test("2", 20, Down, "1.0", Equal);
    test("2", 20, Up, "1.0", Equal);
    test("2", 20, Nearest, "1.0", Equal);
    test("2", 53, Nearest, "1.0", Equal);
    test("2", 100, Nearest, "1.0", Equal);
    test("10", 1, Nearest, "1.0E+13", Less);
    test("10", 20, Floor, "1.1f6eeE+13", Less);
    test("10", 20, Ceiling, "1.1f6fE+13", Greater);
    test("10", 20, Down, "1.1f6eeE+13", Less);
    test("10", 20, Up, "1.1f6fE+13", Greater);
    test("10", 20, Nearest, "1.1f6fE+13", Greater);
    test("10", 53, Nearest, "1.1f6efe18E+13", Equal);
    test("10", 100, Nearest, "1.1f6efe18E+13", Equal);
    test("64", 1, Nearest, "4.0E+1912", Less);
    test("64", 20, Floor, "4.7413E+1912", Less);
    test("64", 20, Ceiling, "4.74138E+1912", Greater);
    test("64", 20, Down, "4.7413E+1912", Less);
    test("64", 20, Up, "4.74138E+1912", Greater);
    test("64", 20, Nearest, "4.7413E+1912", Less);
    test("64", 53, Nearest, "4.74132adfdecb4E+1912", Less);
    test("64", 100, Nearest, "4.74132adfdecb43be70858d34E+1912", Less);
    test("65", 1, Nearest, "1.0E+1985", Less);
    test("65", 20, Floor, "1.1c0f8E+1985", Less);
    test("65", 20, Ceiling, "1.1c0faE+1985", Greater);
    test("65", 20, Down, "1.1c0f8E+1985", Less);
    test("65", 20, Up, "1.1c0faE+1985", Greater);
    test("65", 20, Nearest, "1.1c0faE+1985", Greater);
    test("65", 53, Nearest, "1.1c0f9ba23651cE+1985", Greater);
    test(
        "65",
        100,
        Nearest,
        "1.1c0f9ba23651bd0c98fd449a2E+1985",
        Greater,
    );
    test("100", 1, Nearest, "2.0E+5503", Greater);
    test("100", 20, Floor, "1.a8772E+5503", Less);
    test("100", 20, Ceiling, "1.a8774E+5503", Greater);
    test("100", 20, Down, "1.a8772E+5503", Less);
    test("100", 20, Up, "1.a8774E+5503", Greater);
    test("100", 20, Nearest, "1.a8774E+5503", Greater);
    test("100", 53, Nearest, "1.a8773581d3a56E+5503", Less);
    test(
        "100",
        100,
        Nearest,
        "1.a8773581d3a563cbc73ded0eeE+5503",
        Less,
    );
    test("-1", 1, Nearest, "0.0", Equal);
    test("-1", 20, Floor, "0.0", Equal);
    test("-1", 20, Ceiling, "0.0", Equal);
    test("-1", 20, Down, "0.0", Equal);
    test("-1", 20, Up, "0.0", Equal);
    test("-1", 20, Nearest, "0.0", Equal);
    test("-1", 53, Nearest, "0.0", Equal);
    test("-1", 100, Nearest, "0.0", Equal);
    test("-100", 1, Nearest, "0.0", Equal);
    test("-100", 20, Floor, "0.0", Equal);
    test("-100", 20, Ceiling, "0.0", Equal);
    test("-100", 20, Down, "0.0", Equal);
    test("-100", 20, Up, "0.0", Equal);
    test("-100", 20, Nearest, "0.0", Equal);
    test("-100", 53, Nearest, "0.0", Equal);
    test("-100", 100, Nearest, "0.0", Equal);
    test("1/2", 1, Nearest, "0.8", Less);
    test("1/2", 20, Floor, "0.9a6e3", Less);
    test("1/2", 20, Ceiling, "0.9a6e4", Greater);
    test("1/2", 20, Down, "0.9a6e3", Less);
    test("1/2", 20, Up, "0.9a6e4", Greater);
    test("1/2", 20, Nearest, "0.9a6e3", Less);
    test("1/2", 53, Nearest, "0.9a6e379b4b2948", Less);
    test("1/2", 100, Nearest, "0.9a6e379b4b294a2e3fbeb8e7d", Less);
    test("-1/2", 1, Nearest, "-0.2", Greater);
    test("-1/2", 20, Floor, "-0.2b9068", Less);
    test("-1/2", 20, Ceiling, "-0.2b9064", Greater);
    test("-1/2", 20, Down, "-0.2b9064", Greater);
    test("-1/2", 20, Up, "-0.2b9068", Less);
    test("-1/2", 20, Nearest, "-0.2b9064", Greater);
    test("-1/2", 53, Nearest, "-0.2b906592e5fac8", Less);
    test(
        "-1/2",
        100,
        Nearest,
        "-0.2b906592e5fac751ee238627f4",
        Greater,
    );
    test("1/3", 1, Nearest, "0.8", Greater);
    test("1/3", 20, Floor, "0.666b88", Less);
    test("1/3", 20, Ceiling, "0.666b9", Greater);
    test("1/3", 20, Down, "0.666b88", Less);
    test("1/3", 20, Up, "0.666b9", Greater);
    test("1/3", 20, Nearest, "0.666b88", Less);
    test("1/3", 53, Nearest, "0.666b8bcc81bfa", Less);
    test("1/3", 100, Nearest, "0.666b8bcc81bfa0e31a997b8c1", Less);
    test("-1/3", 1, Nearest, "-0.4", Less);
    test("-1/3", 20, Floor, "-0.30f48c", Less);
    test("-1/3", 20, Ceiling, "-0.30f488", Greater);
    test("-1/3", 20, Down, "-0.30f488", Greater);
    test("-1/3", 20, Up, "-0.30f48c", Less);
    test("-1/3", 20, Nearest, "-0.30f488", Greater);
    test("-1/3", 53, Nearest, "-0.30f489960e914a", Greater);
    test(
        "-1/3",
        100,
        Nearest,
        "-0.30f489960e914a77a2cf6de39c",
        Greater,
    );
    test("2/3", 1, Nearest, "1.0", Greater);
    test("2/3", 20, Floor, "0.c6df9", Less);
    test("2/3", 20, Ceiling, "0.c6dfa", Greater);
    test("2/3", 20, Down, "0.c6df9", Less);
    test("2/3", 20, Up, "0.c6dfa", Greater);
    test("2/3", 20, Nearest, "0.c6dfa", Greater);
    test("2/3", 53, Nearest, "0.c6df99f1d38e18", Less);
    test("2/3", 100, Nearest, "0.c6df99f1d38e198c0b4942d4", Less);
    test("-2/3", 1, Nearest, "-0.2", Less);
    test("-2/3", 20, Floor, "-0.197cde", Less);
    test("-2/3", 20, Ceiling, "-0.197cdc", Greater);
    test("-2/3", 20, Down, "-0.197cdc", Greater);
    test("-2/3", 20, Up, "-0.197cde", Less);
    test("-2/3", 20, Nearest, "-0.197cdc", Greater);
    test("-2/3", 53, Nearest, "-0.197cdc0464dc1e", Greater);
    test("-2/3", 100, Nearest, "-0.197cdc0464dc1e5c124ce81c8e", Less);
    test("10/3", 1, Nearest, "1.0", Less);
    test("10/3", 20, Floor, "1.23b8e", Less);
    test("10/3", 20, Ceiling, "1.23b9", Greater);
    test("10/3", 20, Down, "1.23b8e", Less);
    test("10/3", 20, Up, "1.23b9", Greater);
    test("10/3", 20, Nearest, "1.23b8e", Less);
    test("10/3", 53, Nearest, "1.23b8ead80a5b7", Less);
    test("10/3", 100, Nearest, "1.23b8ead80a5b758607fba7804", Greater);
    test("-10/3", 1, Nearest, "0.2", Greater);
    test("-10/3", 20, Floor, "0.1f69d", Less);
    test("-10/3", 20, Ceiling, "0.1f69d2", Greater);
    test("-10/3", 20, Down, "0.1f69d", Less);
    test("-10/3", 20, Up, "0.1f69d2", Greater);
    test("-10/3", 20, Nearest, "0.1f69d2", Greater);
    test("-10/3", 53, Nearest, "0.1f69d1ae088f06", Less);
    test(
        "-10/3",
        100,
        Nearest,
        "0.1f69d1ae088f06303b32bbcf2e",
        Greater,
    );
    test("22/7", 1, Nearest, "1.0", Less);
    test("22/7", 20, Floor, "1.0bdc4", Less);
    test("22/7", 20, Ceiling, "1.0bdc6", Greater);
    test("22/7", 20, Down, "1.0bdc4", Less);
    test("22/7", 20, Up, "1.0bdc6", Greater);
    test("22/7", 20, Nearest, "1.0bdc4", Less);
    test("22/7", 53, Nearest, "1.0bdc4addef83f", Greater);
    test("22/7", 100, Nearest, "1.0bdc4addef83e8dafe7602c0a", Less);
    test("-22/7", 1, Nearest, "0.01", Less);
    test("-22/7", 20, Floor, "0.016be6c", Less);
    test("-22/7", 20, Ceiling, "0.016be6e", Greater);
    test("-22/7", 20, Down, "0.016be6c", Less);
    test("-22/7", 20, Up, "0.016be6e", Greater);
    test("-22/7", 20, Nearest, "0.016be6c", Less);
    test("-22/7", 53, Nearest, "0.016be6c549a813", Less);
    test(
        "-22/7",
        100,
        Nearest,
        "0.016be6c549a813038cbce444f24",
        Greater,
    );
    test(
        "1/1000000000000000000000000000000",
        1,
        Nearest,
        "1.0E-25",
        Less,
    );
    test(
        "1/1000000000000000000000000000000",
        20,
        Floor,
        "1.4484aE-25",
        Less,
    );
    test(
        "1/1000000000000000000000000000000",
        20,
        Ceiling,
        "1.4484cE-25",
        Greater,
    );
    test(
        "1/1000000000000000000000000000000",
        20,
        Down,
        "1.4484aE-25",
        Less,
    );
    test(
        "1/1000000000000000000000000000000",
        20,
        Up,
        "1.4484cE-25",
        Greater,
    );
    test(
        "1/1000000000000000000000000000000",
        20,
        Nearest,
        "1.4484cE-25",
        Greater,
    );
    test(
        "1/1000000000000000000000000000000",
        53,
        Nearest,
        "1.4484bfeebc2aE-25",
        Greater,
    );
    test(
        "1/1000000000000000000000000000000",
        100,
        Nearest,
        "1.4484bfeebc29f863424b06f36E-25",
        Less,
    );
    test(
        "-1/1000000000000000000000000000000",
        1,
        Nearest,
        "-1.0E-25",
        Greater,
    );
    test(
        "-1/1000000000000000000000000000000",
        20,
        Floor,
        "-1.4484cE-25",
        Less,
    );
    test(
        "-1/1000000000000000000000000000000",
        20,
        Ceiling,
        "-1.4484aE-25",
        Greater,
    );
    test(
        "-1/1000000000000000000000000000000",
        20,
        Down,
        "-1.4484aE-25",
        Greater,
    );
    test(
        "-1/1000000000000000000000000000000",
        20,
        Up,
        "-1.4484cE-25",
        Less,
    );
    test(
        "-1/1000000000000000000000000000000",
        20,
        Nearest,
        "-1.4484cE-25",
        Less,
    );
    test(
        "-1/1000000000000000000000000000000",
        53,
        Nearest,
        "-1.4484bfeebc2aE-25",
        Less,
    );
    test(
        "-1/1000000000000000000000000000000",
        100,
        Nearest,
        "-1.4484bfeebc29f863424b06f34E-25",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        1,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Floor,
        "1.0",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Ceiling,
        "1.00002",
        Greater,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Down,
        "1.0",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Up,
        "1.00002",
        Greater,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        53,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        100,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        1,
        Nearest,
        "-2.0E-50",
        Less,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Floor,
        "-1.9b606E-50",
        Less,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Ceiling,
        "-1.9b604E-50",
        Greater,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Down,
        "-1.9b604E-50",
        Greater,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Up,
        "-1.9b606E-50",
        Less,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        20,
        Nearest,
        "-1.9b604E-50",
        Greater,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        53,
        Nearest,
        "-1.9b604aaaca626E-50",
        Greater,
    );
    test(
        "-1000000000000000000000000000001/1000000000000000000000000000000",
        100,
        Nearest,
        "-1.9b604aaaca62636c6f25e8258E-50",
        Greater,
    );
    test("100/3", 1, Nearest, "1.0E+383", Less);
    test("100/3", 20, Floor, "1.5bceE+383", Less);
    test("100/3", 20, Ceiling, "1.5bce2E+383", Greater);
    test("100/3", 20, Down, "1.5bceE+383", Less);
    test("100/3", 20, Up, "1.5bce2E+383", Greater);
    test("100/3", 20, Nearest, "1.5bceE+383", Less);
    test("100/3", 53, Nearest, "1.5bce02a5c04d2E+383", Greater);
    test(
        "100/3",
        100,
        Nearest,
        "1.5bce02a5c04d1ebb56d3a146eE+383",
        Greater,
    );
    test("-100/3", 1, Nearest, "-1.0E+428", Greater);
    test("-100/3", 20, Floor, "-1.6c8aaE+428", Less);
    test("-100/3", 20, Ceiling, "-1.6c8a8E+428", Greater);
    test("-100/3", 20, Down, "-1.6c8a8E+428", Greater);
    test("-100/3", 20, Up, "-1.6c8aaE+428", Less);
    test("-100/3", 20, Nearest, "-1.6c8a8E+428", Greater);
    test("-100/3", 53, Nearest, "-1.6c8a8077696dcE+428", Greater);
    test(
        "-100/3",
        100,
        Nearest,
        "-1.6c8a8077696dc7a0daa143af2E+428",
        Greater,
    );
    test("-200/3", 1, Nearest, "2.0E+2232", Less);
    test("-200/3", 20, Floor, "2.06eE+2232", Less);
    test("-200/3", 20, Ceiling, "2.06e04E+2232", Greater);
    test("-200/3", 20, Down, "2.06eE+2232", Less);
    test("-200/3", 20, Up, "2.06e04E+2232", Greater);
    test("-200/3", 20, Nearest, "2.06eE+2232", Less);
    test("-200/3", 53, Nearest, "2.06e010ed7ad1cE+2232", Greater);
    test(
        "-200/3",
        100,
        Nearest,
        "2.06e010ed7ad1bc8e060ef7bf8E+2232",
        Greater,
    );
    test("-1000/3", 1, Nearest, "-4.0E+86878", Greater);
    test("-1000/3", 20, Floor, "-5.79598E+86878", Less);
    test("-1000/3", 20, Ceiling, "-5.7959E+86878", Greater);
    test("-1000/3", 20, Down, "-5.7959E+86878", Greater);
    test("-1000/3", 20, Up, "-5.79598E+86878", Less);
    test("-1000/3", 20, Nearest, "-5.79598E+86878", Less);
    test("-1000/3", 53, Nearest, "-5.795942f36e434E+86878", Greater);
    test(
        "-1000/3",
        100,
        Nearest,
        "-5.795942f36e43407f6d6ede17E+86878",
        Greater,
    );
    test("1000/3", 1, Nearest, "1.0E+85877", Greater);
    test("1000/3", 20, Floor, "d.871E+85876", Less);
    test("1000/3", 20, Ceiling, "d.8711E+85876", Greater);
    test("1000/3", 20, Down, "d.871E+85876", Less);
    test("1000/3", 20, Up, "d.8711E+85876", Greater);
    test("1000/3", 20, Nearest, "d.871E+85876", Less);
    test("1000/3", 53, Nearest, "d.8710733e11d38E+85876", Greater);
    test(
        "1000/3",
        100,
        Nearest,
        "d.8710733e11d36023ccf247fcE+85876",
        Greater,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        1,
        Nearest,
        "-1.0E+4254",
        Greater,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        20,
        Floor,
        "-1.465e6E+4254",
        Less,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        20,
        Ceiling,
        "-1.465e4E+4254",
        Greater,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        20,
        Down,
        "-1.465e4E+4254",
        Greater,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        20,
        Up,
        "-1.465e6E+4254",
        Less,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        20,
        Nearest,
        "-1.465e6E+4254",
        Less,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        53,
        Nearest,
        "-1.465e54a68957E+4254",
        Less,
    );
    test(
        "-100000000000000000001/1000000000000000000",
        100,
        Nearest,
        "-1.465e54a68956fa1dd99e30de6E+4254",
        Less,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        1,
        Nearest,
        "1.0",
        Less,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        20,
        Floor,
        "1.0bbc2",
        Less,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        20,
        Ceiling,
        "1.0bbc4",
        Greater,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        20,
        Down,
        "1.0bbc2",
        Less,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        20,
        Up,
        "1.0bbc4",
        Greater,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        20,
        Nearest,
        "1.0bbc2",
        Less,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        53,
        Nearest,
        "1.0bbc29b6ee486",
        Greater,
    );
    test(
        "31415926535897932384626433832795028841971693993751/\
        10000000000000000000000000000000000000000000000000",
        100,
        Nearest,
        "1.0bbc29b6ee4859ec934bca86a",
        Less,
    );
}

#[test]
#[should_panic]
fn barnes_g_prec_round_fail_1() {
    BigExponentFloat::ONE.barnes_g_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_fail_2() {
    BigExponentFloat::ONE_HALF.barnes_g_prec_round(10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_ref_fail_1() {
    BigExponentFloat::ONE.barnes_g_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_ref_fail_2() {
    BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::ONE;
    x.barnes_g_prec_round_assign(0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::ONE_HALF;
    x.barnes_g_prec_round_assign(10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_prec_fail() {
    BigExponentFloat::ONE.barnes_g_prec(0);
}

#[test]
#[should_panic]
fn barnes_g_prec_ref_fail() {
    BigExponentFloat::ONE.barnes_g_prec_ref(0);
}

#[test]
#[should_panic]
fn barnes_g_prec_assign_fail() {
    let mut x = BigExponentFloat::ONE;
    x.barnes_g_prec_assign(0);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_fail_1() {
    BigExponentFloat::barnes_g_rational_prec_round(Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_fail_2() {
    BigExponentFloat::barnes_g_rational_prec_round(Rational::ONE_HALF, 10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_ref_fail_1() {
    BigExponentFloat::barnes_g_rational_prec_round_ref(&Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_ref_fail_2() {
    BigExponentFloat::barnes_g_rational_prec_round_ref(&Rational::ONE_HALF, 10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_fail() {
    BigExponentFloat::barnes_g_rational_prec(Rational::ONE, 0);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_ref_fail() {
    BigExponentFloat::barnes_g_rational_prec_ref(&Rational::ONE, 0);
}

#[test]
fn barnes_g_prec_round_properties() {
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9().test_properties(
        |(x, prec, rm)| {
            barnes_g_prec_round_all(&x, prec, rm);
        },
    );
}

#[test]
fn barnes_g_rational_prec_round_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        let (y, o) = barnes_g_rational_prec_round_all(&x, prec, rm);
        if let Ok(x) = BigExponentFloat::try_from(&x) {
            let (y_alt, o_alt) = x.barnes_g_prec_round(prec, rm);
            assert_eq!(
                ComparableBigExponentFloatRef(&y_alt),
                ComparableBigExponentFloatRef(&y)
            );
            assert_eq!(o_alt, o);
        }

        // G(x + 1) = Gamma(x) * G(x)
        if !x.is_integer() && x.lt_abs(&1000u32) {
            const PREC: u64 = 100;
            let g = BigExponentFloat::barnes_g_rational_prec(&x + Rational::ONE, PREC).0;
            let g_alt = BigExponentFloat::gamma_rational_prec_ref(&x, PREC)
                .0
                .mul_prec(
                    BigExponentFloat::barnes_g_rational_prec_ref(&x, PREC).0,
                    PREC,
                )
                .0;
            assert!((&g - g_alt).abs() <= g.abs() >> (PREC - 5));
        }
    });
}

// The formula for large negative arguments is compared with the direct computation.
#[test]
fn barnes_g_negative_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        let x = -Rational::from(1000) - (&x - Rational::from((&x).floor()));
        if !x.is_integer() && rm != Exact {
            for x in [&x - Rational::from(prec), x] {
                let (y, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(&x, prec, rm);
                let (y_alt, o_alt) = barnes_g_rational_prec_round_direct(&x, prec, rm);
                assert_eq!(y_alt, y);
                assert_eq!(o_alt, o);
            }
        }
    });
}

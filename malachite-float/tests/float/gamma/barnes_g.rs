// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::{One, OneHalf};
use malachite_base::num::conversion::traits::{
    ExactFrom, FromStringBase, RoundingFrom, ToStringBase,
};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{BarnesG, BarnesGAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::primitive_float_gen;
use malachite_float::float::gamma::barnes_g::{
    primitive_float_barnes_g, primitive_float_barnes_g_rational,
};
use malachite_float::test_util::generators::{
    float_gen, float_gen_var_12, float_rounding_mode_pair_gen_var_47,
    float_unsigned_pair_gen_var_1, float_unsigned_rounding_mode_triple_gen_var_36,
    rational_unsigned_rounding_mode_triple_gen_var_10,
};
use malachite_float::{ComparableFloatRef, Float};
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_gen;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
fn barnes_g_prec_round_all(x: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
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
    if prec == x.significant_bits() {
        let mut y_3 = x.clone();
        let o_3 = y_3.barnes_g_round_assign(rm);
        results.extend([x.clone().barnes_g_round(rm), x.barnes_g_round_ref(rm), (y_3, o_3)]);
    }
    for (y_alt, o_alt) in results {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

fn barnes_g_rational_prec_round_all(
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = Float::barnes_g_rational_prec_round_ref(x, prec, rm);
    assert!(y.is_valid());
    let mut results = vec![Float::barnes_g_rational_prec_round(x.clone(), prec, rm)];
    if rm == Nearest {
        results.extend([
            Float::barnes_g_rational_prec(x.clone(), prec),
            Float::barnes_g_rational_prec_ref(x, prec),
        ]);
    }
    for (y_alt, o_alt) in results {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

#[test]
fn test_barnes_g_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let (y, o) = barnes_g_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_barnes_g",
            "({:#x}).barnes_g_prec_round({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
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
    test("-0.0", 1, Nearest, "-0.0", Equal);
    test("-0.0", 20, Floor, "-0.0", Equal);
    test("-0.0", 20, Ceiling, "-0.0", Equal);
    test("-0.0", 20, Down, "-0.0", Equal);
    test("-0.0", 20, Up, "-0.0", Equal);
    test("-0.0", 20, Nearest, "-0.0", Equal);
    test("-0.0", 53, Nearest, "-0.0", Equal);
    test("-0.0", 100, Nearest, "-0.0", Equal);
    test("1.0", 1, Nearest, "1.0", Equal);
    test("1.0", 20, Floor, "1.00000", Equal);
    test("1.0", 20, Ceiling, "1.00000", Equal);
    test("1.0", 20, Down, "1.00000", Equal);
    test("1.0", 20, Up, "1.00000", Equal);
    test("1.0", 20, Nearest, "1.00000", Equal);
    test("1.0", 53, Nearest, "1.0000000000000", Equal);
    test("1.0", 100, Nearest, "1.0000000000000000000000000", Equal);
    test("2.0", 1, Nearest, "1.0", Equal);
    test("2.0", 20, Floor, "1.00000", Equal);
    test("2.0", 20, Ceiling, "1.00000", Equal);
    test("2.0", 20, Down, "1.00000", Equal);
    test("2.0", 20, Up, "1.00000", Equal);
    test("2.0", 20, Nearest, "1.00000", Equal);
    test("2.0", 53, Nearest, "1.0000000000000", Equal);
    test("2.0", 100, Nearest, "1.0000000000000000000000000", Equal);
    test("3.0", 1, Nearest, "1.0", Equal);
    test("3.0", 20, Floor, "1.00000", Equal);
    test("3.0", 20, Ceiling, "1.00000", Equal);
    test("3.0", 20, Down, "1.00000", Equal);
    test("3.0", 20, Up, "1.00000", Equal);
    test("3.0", 20, Nearest, "1.00000", Equal);
    test("3.0", 53, Nearest, "1.0000000000000", Equal);
    test("3.0", 100, Nearest, "1.0000000000000000000000000", Equal);
    test("4.0", 1, Nearest, "2.0", Equal);
    test("4.0", 20, Floor, "2.00000", Equal);
    test("4.0", 20, Ceiling, "2.00000", Equal);
    test("4.0", 20, Down, "2.00000", Equal);
    test("4.0", 20, Up, "2.00000", Equal);
    test("4.0", 20, Nearest, "2.00000", Equal);
    test("4.0", 53, Nearest, "2.0000000000000", Equal);
    test("4.0", 100, Nearest, "2.0000000000000000000000000", Equal);
    test("5.0", 1, Nearest, "1.0E+1", Greater);
    test("5.0", 20, Floor, "c.0000", Equal);
    test("5.0", 20, Ceiling, "c.0000", Equal);
    test("5.0", 20, Down, "c.0000", Equal);
    test("5.0", 20, Up, "c.0000", Equal);
    test("5.0", 20, Nearest, "c.0000", Equal);
    test("5.0", 53, Nearest, "c.0000000000000", Equal);
    test("5.0", 100, Nearest, "c.000000000000000000000000", Equal);
    test("a.0", 1, Nearest, "1.0E+13", Less);
    test("a.0", 20, Floor, "1.1f6eeE+13", Less);
    test("a.0", 20, Ceiling, "1.1f6f0E+13", Greater);
    test("a.0", 20, Down, "1.1f6eeE+13", Less);
    test("a.0", 20, Up, "1.1f6f0E+13", Greater);
    test("a.0", 20, Nearest, "1.1f6f0E+13", Greater);
    test("a.0", 53, Nearest, "11f6efe1800000.0", Equal);
    test("a.0", 100, Nearest, "11f6efe1800000.000000000000", Equal);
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
    test("40.0", 20, Floor, "4.74130E+1912", Less);
    test("40.0", 20, Ceiling, "4.74138E+1912", Greater);
    test("40.0", 20, Down, "4.74130E+1912", Less);
    test("40.0", 20, Up, "4.74138E+1912", Greater);
    test("40.0", 20, Nearest, "4.74130E+1912", Less);
    test("40.0", 53, Nearest, "4.74132adfdecb4E+1912", Less);
    test(
        "40.0",
        100,
        Nearest,
        "4.74132adfdecb43be70858d340E+1912",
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
    test("2.8", 53, Nearest, "0.f2943403b2bb50", Less);
    test("2.8", 100, Nearest, "0.f2943403b2bb5012b22168050", Less);
    test("0.4", 1, Nearest, "0.4", Less);
    test("0.4", 20, Floor, "0.4b3390", Less);
    test("0.4", 20, Ceiling, "0.4b3398", Greater);
    test("0.4", 20, Down, "0.4b3390", Less);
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
    test("-3.8", 20, Ceiling, "0.483320", Greater);
    test("-3.8", 20, Down, "0.483318", Less);
    test("-3.8", 20, Up, "0.483320", Greater);
    test("-3.8", 20, Nearest, "0.483320", Greater);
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
    test("-4.8", 20, Ceiling, "-4.b2ef0", Greater);
    test("-4.8", 20, Down, "-4.b2ef0", Greater);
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
    test("-3.243f6a8885a30", 20, Ceiling, "0.015f420", Greater);
    test("-3.243f6a8885a30", 20, Down, "0.015f41e", Less);
    test("-3.243f6a8885a30", 20, Up, "0.015f420", Greater);
    test("-3.243f6a8885a30", 20, Nearest, "0.015f420", Greater);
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
    test("0.0001", 20, Ceiling, "0.000100010", Greater);
    test("0.0001", 20, Down, "0.00010000e", Less);
    test("0.0001", 20, Up, "0.000100010", Greater);
    test("0.0001", 20, Nearest, "0.000100010", Greater);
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
    test("-0.0001", 20, Ceiling, "-0.0000ffff0", Greater);
    test("-0.0001", 20, Down, "-0.0000ffff0", Greater);
    test("-0.0001", 20, Up, "-0.0000ffff1", Less);
    test("-0.0001", 20, Nearest, "-0.0000ffff0", Greater);
    test("-0.0001", 53, Nearest, "-0.0000ffff00faec6ee8", Less);
    test(
        "-0.0001",
        100,
        Nearest,
        "-0.0000ffff00faec6ee5493c2045418",
        Less,
    );
    test("1.0000000001", 1, Nearest, "1.0", Less);
    test("1.0000000001", 20, Floor, "1.00000", Less);
    test("1.0000000001", 20, Ceiling, "1.00002", Greater);
    test("1.0000000001", 20, Down, "1.00000", Less);
    test("1.0000000001", 20, Up, "1.00002", Greater);
    test("1.0000000001", 20, Nearest, "1.00000", Less);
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
    test("0.ffffffffff", 20, Ceiling, "1.00000", Greater);
    test("0.ffffffffff", 20, Down, "0.fffff", Less);
    test("0.ffffffffff", 20, Up, "1.00000", Greater);
    test("0.ffffffffff", 20, Nearest, "1.00000", Greater);
    test("0.ffffffffff", 53, Nearest, "0.ffffffffff94c0", Less);
    test(
        "0.ffffffffff",
        100,
        Nearest,
        "0.ffffffffff94c071bcd956efb",
        Greater,
    );
    test("-1.0000000001", 1, Nearest, "-1.0E-20", Less);
    test("-1.0000000001", 20, Floor, "-1.00000E-20", Less);
    test("-1.0000000001", 20, Ceiling, "-f.ffffE-21", Greater);
    test("-1.0000000001", 20, Down, "-f.ffffE-21", Greater);
    test("-1.0000000001", 20, Up, "-1.00000E-20", Less);
    test("-1.0000000001", 20, Nearest, "-1.00000E-20", Less);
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
    test("-0.ffffffffff", 20, Ceiling, "-1.00000E-20", Greater);
    test("-0.ffffffffff", 20, Down, "-1.00000E-20", Greater);
    test("-0.ffffffffff", 20, Up, "-1.00002E-20", Less);
    test("-0.ffffffffff", 20, Nearest, "-1.00000E-20", Greater);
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
    test("64.4", 53, Nearest, "3.1c9a6340ae030E+5535", Less);
    test(
        "64.4",
        100,
        Nearest,
        "3.1c9a6340ae03046d4f907b090E+5535",
        Greater,
    );
    test("-1f.8", 1, Nearest, "4.0E+374", Less);
    test("-1f.8", 20, Floor, "4.f4998E+374", Less);
    test("-1f.8", 20, Ceiling, "4.f49a0E+374", Greater);
    test("-1f.8", 20, Down, "4.f4998E+374", Less);
    test("-1f.8", 20, Up, "4.f49a0E+374", Greater);
    test("-1f.8", 20, Nearest, "4.f49a0E+374", Greater);
    test("-1f.8", 53, Nearest, "4.f499e525ef52cE+374", Less);
    test(
        "-1f.8",
        100,
        Nearest,
        "4.f499e525ef52d9967c3157240E+374",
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
    test("-45.4", 20, Floor, "-5.a5cf0E+2434", Less);
    test("-45.4", 20, Ceiling, "-5.a5ce8E+2434", Greater);
    test("-45.4", 20, Down, "-5.a5ce8E+2434", Greater);
    test("-45.4", 20, Up, "-5.a5cf0E+2434", Less);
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
    test("-64.4", 20, Floor, "-4.a70a0E+5742", Less);
    test("-64.4", 20, Ceiling, "-4.a7098E+5742", Greater);
    test("-64.4", 20, Down, "-4.a7098E+5742", Greater);
    test("-64.4", 20, Up, "-4.a70a0E+5742", Less);
    test("-64.4", 20, Nearest, "-4.a70a0E+5742", Less);
    test("-64.4", 53, Nearest, "-4.a709d8da96d30E+5742", Greater);
    test(
        "-64.4",
        100,
        Nearest,
        "-4.a709d8da96d3076c8f59e6958E+5742",
        Less,
    );
    test("-64.243f6a8885a30", 1, Nearest, "-2.0E+5710", Less);
    test("-64.243f6a8885a30", 20, Floor, "-1.85512E+5710", Less);
    test("-64.243f6a8885a30", 20, Ceiling, "-1.85510E+5710", Greater);
    test("-64.243f6a8885a30", 20, Down, "-1.85510E+5710", Greater);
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
    test("-c8.243f6a8885a30", 20, Ceiling, "-4.aaf70E+27676", Greater);
    test("-c8.243f6a8885a30", 20, Down, "-4.aaf70E+27676", Greater);
    test("-c8.243f6a8885a30", 20, Up, "-4.aaf78E+27676", Less);
    test("-c8.243f6a8885a30", 20, Nearest, "-4.aaf70E+27676", Greater);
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
        "-4.aaf71a753458621abe340d310E+27676",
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
    test("3e8.8", 20, Floor, "5.f9820E+974483", Less);
    test("3e8.8", 20, Ceiling, "5.f9828E+974483", Greater);
    test("3e8.8", 20, Down, "5.f9820E+974483", Less);
    test("3e8.8", 20, Up, "5.f9828E+974483", Greater);
    test("3e8.8", 20, Nearest, "5.f9820E+974483", Less);
    test("3e8.8", 53, Nearest, "5.f9820d008d7d0E+974483", Less);
    test(
        "3e8.8",
        100,
        Nearest,
        "5.f9820d008d7d04d41a26337c8E+974483",
        Less,
    );
    test("-3e8.8", 1, Nearest, "-8.0E+978334", Greater);
    test("-3e8.8", 20, Floor, "-a.91d1E+978334", Less);
    test("-3e8.8", 20, Ceiling, "-a.91d0E+978334", Greater);
    test("-3e8.8", 20, Down, "-a.91d0E+978334", Greater);
    test("-3e8.8", 20, Up, "-a.91d1E+978334", Less);
    test("-3e8.8", 20, Nearest, "-a.91d0E+978334", Greater);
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
    test("1.0E-20", 20, Floor, "1.00000E-20", Less);
    test("1.0E-20", 20, Ceiling, "1.00002E-20", Greater);
    test("1.0E-20", 20, Down, "1.00000E-20", Less);
    test("1.0E-20", 20, Up, "1.00002E-20", Greater);
    test("1.0E-20", 20, Nearest, "1.00000E-20", Less);
    test("1.0E-20", 53, Nearest, "1.0000000000000E-20", Less);
    test(
        "1.0E-20",
        100,
        Nearest,
        "1.00000000000000000000ff040E-20",
        Greater,
    );
    test("-1.0E-20", 1, Nearest, "-1.0E-20", Less);
    test("-1.0E-20", 20, Floor, "-1.00000E-20", Less);
    test("-1.0E-20", 20, Ceiling, "-f.ffffE-21", Greater);
    test("-1.0E-20", 20, Down, "-f.ffffE-21", Greater);
    test("-1.0E-20", 20, Up, "-1.00000E-20", Less);
    test("-1.0E-20", 20, Nearest, "-1.00000E-20", Less);
    test("-1.0E-20", 53, Nearest, "-1.0000000000000E-20", Less);
    test(
        "-1.0E-20",
        100,
        Nearest,
        "-f.fffffffffffffffffff00fc1E-21",
        Less,
    );
    test("1.8E-40", 1, Nearest, "2.0E-40", Greater);
    test("1.8E-40", 20, Floor, "1.80000E-40", Less);
    test("1.8E-40", 20, Ceiling, "1.80002E-40", Greater);
    test("1.8E-40", 20, Down, "1.80000E-40", Less);
    test("1.8E-40", 20, Up, "1.80002E-40", Greater);
    test("1.8E-40", 20, Nearest, "1.80000E-40", Less);
    test("1.8E-40", 53, Nearest, "1.8000000000000E-40", Less);
    test(
        "1.8E-40",
        100,
        Nearest,
        "1.8000000000000000000000000E-40",
        Less,
    );
    test("-1.8E-40", 1, Nearest, "-1.0E-40", Greater);
    test("-1.8E-40", 20, Floor, "-1.80000E-40", Less);
    test("-1.8E-40", 20, Ceiling, "-1.7fffeE-40", Greater);
    test("-1.8E-40", 20, Down, "-1.7fffeE-40", Greater);
    test("-1.8E-40", 20, Up, "-1.80000E-40", Less);
    test("-1.8E-40", 20, Nearest, "-1.80000E-40", Less);
    test("-1.8E-40", 53, Nearest, "-1.8000000000000E-40", Less);
    test(
        "-1.8E-40",
        100,
        Nearest,
        "-1.8000000000000000000000000E-40",
        Less,
    );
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
    test("3500.8", 1, Nearest, "2.0E+266083848", Less);
    test("3500.8", 20, Floor, "2.16f18E+266083848", Less);
    test("3500.8", 20, Ceiling, "2.16f1cE+266083848", Greater);
    test("3500.8", 20, Down, "2.16f18E+266083848", Less);
    test("3500.8", 20, Up, "2.16f1cE+266083848", Greater);
    test("3500.8", 20, Nearest, "2.16f1cE+266083848", Greater);
    test("3500.8", 53, Nearest, "2.16f1a7fb3de26E+266083848", Less);
    test(
        "3500.8",
        100,
        Nearest,
        "2.16f1a7fb3de2654604ca9591cE+266083848",
        Greater,
    );
    test("3fff.8", 1, Nearest, "Infinity", Greater);
    test("3fff.8", 20, Floor, "7.ffff8E+268435455", Less);
    test("3fff.8", 20, Ceiling, "Infinity", Greater);
    test("3fff.8", 20, Down, "7.ffff8E+268435455", Less);
    test("3fff.8", 20, Up, "Infinity", Greater);
    test("3fff.8", 20, Nearest, "Infinity", Greater);
    test("3fff.8", 53, Nearest, "Infinity", Greater);
    test("3fff.8", 100, Nearest, "Infinity", Greater);
    test("4000.0", 1, Nearest, "Infinity", Greater);
    test("4000.0", 20, Floor, "7.ffff8E+268435455", Less);
    test("4000.0", 20, Ceiling, "Infinity", Greater);
    test("4000.0", 20, Down, "7.ffff8E+268435455", Less);
    test("4000.0", 20, Up, "Infinity", Greater);
    test("4000.0", 20, Nearest, "Infinity", Greater);
    test("4000.0", 53, Nearest, "Infinity", Greater);
    test("4000.0", 100, Nearest, "Infinity", Greater);
    test("4000.8", 1, Nearest, "Infinity", Greater);
    test("4000.8", 20, Floor, "7.ffff8E+268435455", Less);
    test("4000.8", 20, Ceiling, "Infinity", Greater);
    test("4000.8", 20, Down, "7.ffff8E+268435455", Less);
    test("4000.8", 20, Up, "Infinity", Greater);
    test("4000.8", 20, Nearest, "Infinity", Greater);
    test("4000.8", 53, Nearest, "Infinity", Greater);
    test("4000.8", 100, Nearest, "Infinity", Greater);
    test("-3480.8", 1, Nearest, "-1.0E+260855100", Greater);
    test("-3480.8", 20, Floor, "-1.417a4E+260855100", Less);
    test("-3480.8", 20, Ceiling, "-1.417a2E+260855100", Greater);
    test("-3480.8", 20, Down, "-1.417a2E+260855100", Greater);
    test("-3480.8", 20, Up, "-1.417a4E+260855100", Less);
    test("-3480.8", 20, Nearest, "-1.417a4E+260855100", Less);
    test("-3480.8", 53, Nearest, "-1.417a3d7368e8cE+260855100", Less);
    test(
        "-3480.8",
        100,
        Nearest,
        "-1.417a3d7368e8b820c45906474E+260855100",
        Greater,
    );
    test("-4000.8", 1, Nearest, "-Infinity", Less);
    test("-4000.8", 20, Floor, "-Infinity", Less);
    test("-4000.8", 20, Ceiling, "-7.ffff8E+268435455", Greater);
    test("-4000.8", 20, Down, "-7.ffff8E+268435455", Greater);
    test("-4000.8", 20, Up, "-Infinity", Less);
    test("-4000.8", 20, Nearest, "-Infinity", Less);
    test("-4000.8", 53, Nearest, "-Infinity", Less);
    test("-4000.8", 100, Nearest, "-Infinity", Less);
    test("-3480.0000000001", 1, Nearest, "-2.0E+260705621", Less);
    test("-3480.0000000001", 20, Floor, "-1.d0bd6E+260705621", Less);
    test(
        "-3480.0000000001",
        20,
        Ceiling,
        "-1.d0bd4E+260705621",
        Greater,
    );
    test("-3480.0000000001", 20, Down, "-1.d0bd4E+260705621", Greater);
    test("-3480.0000000001", 20, Up, "-1.d0bd6E+260705621", Less);
    test("-3480.0000000001", 20, Nearest, "-1.d0bd6E+260705621", Less);
    test(
        "-3480.0000000001",
        53,
        Nearest,
        "-1.d0bd5aa669aefE+260705621",
        Less,
    );
    test(
        "-3480.0000000001",
        100,
        Nearest,
        "-1.d0bd5aa669aee80ab708d4ec0E+260705621",
        Less,
    );
    test("1.0E+1000", 1, Nearest, "Infinity", Greater);
    test("1.0E+1000", 20, Floor, "7.ffff8E+268435455", Less);
    test("1.0E+1000", 20, Ceiling, "Infinity", Greater);
    test("1.0E+1000", 20, Down, "7.ffff8E+268435455", Less);
    test("1.0E+1000", 20, Up, "Infinity", Greater);
    test("1.0E+1000", 20, Nearest, "Infinity", Greater);
    test("1.0E+1000", 53, Nearest, "Infinity", Greater);
    test("1.0E+1000", 100, Nearest, "Infinity", Greater);
}

// Very large and very small arguments for which Azurite is too slow
#[test]
fn test_barnes_g_extreme() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let (y, o) = barnes_g_prec_round_all(&x, prec, rm);
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-200000000", 1, Nearest, "1.0E-200000000", Less);
    test("1.0E-200000000", 20, Floor, "1.00000E-200000000", Less);
    test("1.0E-200000000", 20, Ceiling, "1.00002E-200000000", Greater);
    test("1.0E-200000000", 20, Down, "1.00000E-200000000", Less);
    test("1.0E-200000000", 20, Up, "1.00002E-200000000", Greater);
    test("1.0E-200000000", 20, Nearest, "1.00000E-200000000", Less);
    test(
        "1.0E-200000000",
        53,
        Nearest,
        "1.0000000000000E-200000000",
        Less,
    );
    test(
        "1.0E-200000000",
        100,
        Nearest,
        "1.0000000000000000000000000E-200000000",
        Less,
    );
    test("-1.0E-200000000", 1, Nearest, "-1.0E-200000000", Less);
    test("-1.0E-200000000", 20, Floor, "-1.00000E-200000000", Less);
    test(
        "-1.0E-200000000",
        20,
        Ceiling,
        "-f.ffffE-200000001",
        Greater,
    );
    test("-1.0E-200000000", 20, Down, "-f.ffffE-200000001", Greater);
    test("-1.0E-200000000", 20, Up, "-1.00000E-200000000", Less);
    test("-1.0E-200000000", 20, Nearest, "-1.00000E-200000000", Less);
    test(
        "-1.0E-200000000",
        53,
        Nearest,
        "-1.0000000000000E-200000000",
        Less,
    );
    test(
        "-1.0E-200000000",
        100,
        Nearest,
        "-1.0000000000000000000000000E-200000000",
        Less,
    );
    test("1.0E-268435456", 1, Nearest, "1.0E-268435456", Less);
    test("1.0E-268435456", 20, Floor, "1.00000E-268435456", Less);
    test("1.0E-268435456", 20, Ceiling, "1.00002E-268435456", Greater);
    test("1.0E-268435456", 20, Down, "1.00000E-268435456", Less);
    test("1.0E-268435456", 20, Up, "1.00002E-268435456", Greater);
    test("1.0E-268435456", 20, Nearest, "1.00000E-268435456", Less);
    test(
        "1.0E-268435456",
        53,
        Nearest,
        "1.0000000000000E-268435456",
        Less,
    );
    test(
        "1.0E-268435456",
        100,
        Nearest,
        "1.0000000000000000000000000E-268435456",
        Less,
    );
    test("-1.0E-268435456", 1, Nearest, "-1.0E-268435456", Less);
    test("-1.0E-268435456", 20, Floor, "-1.00000E-268435456", Less);
    test("-1.0E-268435456", 20, Ceiling, "-0.0", Greater);
    test("-1.0E-268435456", 20, Down, "-0.0", Greater);
    test("-1.0E-268435456", 20, Up, "-1.00000E-268435456", Less);
    test("-1.0E-268435456", 20, Nearest, "-1.00000E-268435456", Less);
    test(
        "-1.0E-268435456",
        53,
        Nearest,
        "-1.0000000000000E-268435456",
        Less,
    );
    test(
        "-1.0E-268435456",
        100,
        Nearest,
        "-1.0000000000000000000000000E-268435456",
        Less,
    );
    test("1.8E-268435456", 1, Nearest, "2.0E-268435456", Greater);
    test("1.8E-268435456", 20, Floor, "1.80000E-268435456", Less);
    test("1.8E-268435456", 20, Ceiling, "1.80002E-268435456", Greater);
    test("1.8E-268435456", 20, Down, "1.80000E-268435456", Less);
    test("1.8E-268435456", 20, Up, "1.80002E-268435456", Greater);
    test("1.8E-268435456", 20, Nearest, "1.80000E-268435456", Less);
    test(
        "1.8E-268435456",
        53,
        Nearest,
        "1.8000000000000E-268435456",
        Less,
    );
    test(
        "1.8E-268435456",
        100,
        Nearest,
        "1.8000000000000000000000000E-268435456",
        Less,
    );
    test("-1.8E-268435456", 1, Nearest, "-1.0E-268435456", Greater);
    test("-1.8E-268435456", 20, Floor, "-1.80000E-268435456", Less);
    test(
        "-1.8E-268435456",
        20,
        Ceiling,
        "-1.7fffeE-268435456",
        Greater,
    );
    test("-1.8E-268435456", 20, Down, "-1.7fffeE-268435456", Greater);
    test("-1.8E-268435456", 20, Up, "-1.80000E-268435456", Less);
    test("-1.8E-268435456", 20, Nearest, "-1.80000E-268435456", Less);
    test(
        "-1.8E-268435456",
        53,
        Nearest,
        "-1.8000000000000E-268435456",
        Less,
    );
    test(
        "-1.8E-268435456",
        100,
        Nearest,
        "-1.8000000000000000000000000E-268435456",
        Less,
    );
}

#[test]
fn test_barnes_g_rational_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        let (y, o) = barnes_g_rational_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_barnes_g_rational",
            "Float::barnes_g_rational_prec_round({s}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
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
    test("1", 20, Floor, "1.00000", Equal);
    test("1", 20, Ceiling, "1.00000", Equal);
    test("1", 20, Down, "1.00000", Equal);
    test("1", 20, Up, "1.00000", Equal);
    test("1", 20, Nearest, "1.00000", Equal);
    test("1", 53, Nearest, "1.0000000000000", Equal);
    test("1", 100, Nearest, "1.0000000000000000000000000", Equal);
    test("2", 1, Nearest, "1.0", Equal);
    test("2", 20, Floor, "1.00000", Equal);
    test("2", 20, Ceiling, "1.00000", Equal);
    test("2", 20, Down, "1.00000", Equal);
    test("2", 20, Up, "1.00000", Equal);
    test("2", 20, Nearest, "1.00000", Equal);
    test("2", 53, Nearest, "1.0000000000000", Equal);
    test("2", 100, Nearest, "1.0000000000000000000000000", Equal);
    test("10", 1, Nearest, "1.0E+13", Less);
    test("10", 20, Floor, "1.1f6eeE+13", Less);
    test("10", 20, Ceiling, "1.1f6f0E+13", Greater);
    test("10", 20, Down, "1.1f6eeE+13", Less);
    test("10", 20, Up, "1.1f6f0E+13", Greater);
    test("10", 20, Nearest, "1.1f6f0E+13", Greater);
    test("10", 53, Nearest, "11f6efe1800000.0", Equal);
    test("10", 100, Nearest, "11f6efe1800000.000000000000", Equal);
    test("64", 1, Nearest, "4.0E+1912", Less);
    test("64", 20, Floor, "4.74130E+1912", Less);
    test("64", 20, Ceiling, "4.74138E+1912", Greater);
    test("64", 20, Down, "4.74130E+1912", Less);
    test("64", 20, Up, "4.74138E+1912", Greater);
    test("64", 20, Nearest, "4.74130E+1912", Less);
    test("64", 53, Nearest, "4.74132adfdecb4E+1912", Less);
    test(
        "64",
        100,
        Nearest,
        "4.74132adfdecb43be70858d340E+1912",
        Less,
    );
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
    test("1/3", 20, Ceiling, "0.666b90", Greater);
    test("1/3", 20, Down, "0.666b88", Less);
    test("1/3", 20, Up, "0.666b90", Greater);
    test("1/3", 20, Nearest, "0.666b88", Less);
    test("1/3", 53, Nearest, "0.666b8bcc81bfa0", Less);
    test("1/3", 100, Nearest, "0.666b8bcc81bfa0e31a997b8c10", Less);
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
    test("2/3", 100, Nearest, "0.c6df99f1d38e198c0b4942d40", Less);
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
    test("10/3", 20, Ceiling, "1.23b90", Greater);
    test("10/3", 20, Down, "1.23b8e", Less);
    test("10/3", 20, Up, "1.23b90", Greater);
    test("10/3", 20, Nearest, "1.23b8e", Less);
    test("10/3", 53, Nearest, "1.23b8ead80a5b7", Less);
    test("10/3", 100, Nearest, "1.23b8ead80a5b758607fba7804", Greater);
    test("-10/3", 1, Nearest, "0.2", Greater);
    test("-10/3", 20, Floor, "0.1f69d0", Less);
    test("-10/3", 20, Ceiling, "0.1f69d2", Greater);
    test("-10/3", 20, Down, "0.1f69d0", Less);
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
    test("-22/7", 53, Nearest, "0.016be6c549a8130", Less);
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
        "1.4484bfeebc2a0E-25",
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
        "-1.4484bfeebc2a0E-25",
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
        "1.00000",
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
        "1.00000",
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
        "1.00000",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        53,
        Nearest,
        "1.0000000000000",
        Less,
    );
    test(
        "1000000000000000000000000000001/1000000000000000000000000000000",
        100,
        Nearest,
        "1.0000000000000000000000000",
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
    test("100/3", 20, Floor, "1.5bce0E+383", Less);
    test("100/3", 20, Ceiling, "1.5bce2E+383", Greater);
    test("100/3", 20, Down, "1.5bce0E+383", Less);
    test("100/3", 20, Up, "1.5bce2E+383", Greater);
    test("100/3", 20, Nearest, "1.5bce0E+383", Less);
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
    test("-200/3", 20, Floor, "2.06e00E+2232", Less);
    test("-200/3", 20, Ceiling, "2.06e04E+2232", Greater);
    test("-200/3", 20, Down, "2.06e00E+2232", Less);
    test("-200/3", 20, Up, "2.06e04E+2232", Greater);
    test("-200/3", 20, Nearest, "2.06e00E+2232", Less);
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
    test("-1000/3", 20, Ceiling, "-5.79590E+86878", Greater);
    test("-1000/3", 20, Down, "-5.79590E+86878", Greater);
    test("-1000/3", 20, Up, "-5.79598E+86878", Less);
    test("-1000/3", 20, Nearest, "-5.79598E+86878", Less);
    test("-1000/3", 53, Nearest, "-5.795942f36e434E+86878", Greater);
    test(
        "-1000/3",
        100,
        Nearest,
        "-5.795942f36e43407f6d6ede170E+86878",
        Greater,
    );
    test("1000/3", 1, Nearest, "1.0E+85877", Greater);
    test("1000/3", 20, Floor, "d.8710E+85876", Less);
    test("1000/3", 20, Ceiling, "d.8711E+85876", Greater);
    test("1000/3", 20, Down, "d.8710E+85876", Less);
    test("1000/3", 20, Up, "d.8711E+85876", Greater);
    test("1000/3", 20, Nearest, "d.8710E+85876", Less);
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
        "-1.465e54a689570E+4254",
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
    Float::ONE.barnes_g_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_fail_2() {
    Float::ONE_HALF.barnes_g_prec_round(10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_ref_fail_1() {
    Float::ONE.barnes_g_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_ref_fail_2() {
    Float::ONE_HALF.barnes_g_prec_round_ref(10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_assign_fail_1() {
    let mut x = Float::ONE;
    x.barnes_g_prec_round_assign(0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_prec_round_assign_fail_2() {
    let mut x = Float::ONE_HALF;
    x.barnes_g_prec_round_assign(10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_prec_fail() {
    Float::ONE.barnes_g_prec(0);
}

#[test]
#[should_panic]
fn barnes_g_prec_ref_fail() {
    Float::ONE.barnes_g_prec_ref(0);
}

#[test]
#[should_panic]
fn barnes_g_prec_assign_fail() {
    let mut x = Float::ONE;
    x.barnes_g_prec_assign(0);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_fail_1() {
    Float::barnes_g_rational_prec_round(Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_fail_2() {
    Float::barnes_g_rational_prec_round(Rational::ONE_HALF, 10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_ref_fail_1() {
    Float::barnes_g_rational_prec_round_ref(&Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_round_ref_fail_2() {
    Float::barnes_g_rational_prec_round_ref(&Rational::ONE_HALF, 10, Exact);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_fail() {
    Float::barnes_g_rational_prec(Rational::ONE, 0);
}

#[test]
#[should_panic]
fn barnes_g_rational_prec_ref_fail() {
    Float::barnes_g_rational_prec_ref(&Rational::ONE, 0);
}

#[test]
#[should_panic]
fn barnes_g_round_fail() {
    Float::ONE_HALF.barnes_g_round(Exact);
}

#[test]
#[should_panic]
fn barnes_g_round_ref_fail() {
    Float::ONE_HALF.barnes_g_round_ref(Exact);
}

#[test]
#[should_panic]
fn barnes_g_round_assign_fail() {
    let mut x = Float::ONE_HALF;
    x.barnes_g_round_assign(Exact);
}

#[test]
fn barnes_g_prec_round_properties() {
    float_unsigned_rounding_mode_triple_gen_var_36().test_properties(|(x, prec, rm)| {
        let y = barnes_g_prec_round_all(&x, prec, rm).0;
        if y.is_normal() {
            assert_eq!(y.get_prec(), Some(prec));
        }
    });
    float_unsigned_pair_gen_var_1().test_properties(|(x, prec)| {
        barnes_g_prec_round_all(&x, prec, Nearest);
    });
}

#[test]
fn barnes_g_round_properties() {
    float_rounding_mode_pair_gen_var_47().test_properties(|(x, rm)| {
        barnes_g_prec_round_all(&x, x.significant_bits(), rm);
    });
}

#[test]
fn barnes_g_properties() {
    for g in [float_gen(), float_gen_var_12()] {
        g.test_properties(|x| {
            let y = x.barnes_g_round_ref(Nearest).0;
            let mut y_1 = x.clone();
            y_1.barnes_g_assign();
            for y_alt in [(&x).barnes_g(), x.barnes_g(), y_1] {
                assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            }
        });
    }
}

#[test]
fn barnes_g_rational_prec_round_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        let (y, o) = barnes_g_rational_prec_round_all(&x, prec, rm);
        if let Ok(x) = Float::try_from(&x) {
            let (y_alt, o_alt) = x.barnes_g_prec_round(prec, rm);
            assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            assert_eq!(o_alt, o);
        }
    });
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_barnes_g() {
    fn test<T: PrimitiveFloat>(x: T, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(NiceFloat(primitive_float_barnes_g(x)), NiceFloat(out));
    }
    test::<f32>(f32::NAN, f32::NAN);
    test::<f32>(f32::INFINITY, f32::INFINITY);
    test::<f32>(f32::NEG_INFINITY, f32::NAN);
    test::<f32>(0.0, 0.0);
    test::<f32>(-0.0, -0.0);
    test::<f32>(1.0, 1.0);
    test::<f32>(2.0, 1.0);
    test::<f32>(3.0, 1.0);
    test::<f32>(4.0, 2.0);
    test::<f32>(5.0, 12.0);
    test::<f32>(10.0, 5.0565847e15);
    test::<f32>(0.5, 0.6032443);
    test::<f32>(-0.5, -0.17017207);
    test::<f32>(1.5, 1.0692227);
    test::<f32>(-1.5, -0.072006986);
    test::<f32>(0.1, 0.10880645);
    test::<f32>(-0.1, -0.08898193);
    test::<f32>(-1.0, 0.0);
    test::<f32>(-10.0, 0.0);
    test::<f32>(3.3, 1.1202109);
    test::<f32>(-3.3, 0.088291);
    test::<f32>(12.5, 3.0999049e31);
    test::<f32>(13.0, 2.6579026e35);
    test::<f32>(14.0, f32::INFINITY);
    test::<f32>(14.5, f32::INFINITY);
    test::<f32>(28.0, f32::INFINITY);
    test::<f32>(29.0, f32::INFINITY);
    test::<f32>(30.5, f32::INFINITY);
    test::<f32>(100.5, f32::INFINITY);
    test::<f32>(-5.5, -430.5978);
    test::<f32>(-12.5, f32::NEG_INFINITY);
    test::<f32>(-20.5, f32::NEG_INFINITY);
    test::<f32>(-29.5, f32::NEG_INFINITY);
    test::<f32>(-100.5, f32::NEG_INFINITY);
    test::<f32>(1.0e-40, 1.0e-40);
    test::<f32>(1.0e30, f32::INFINITY);
    test::<f64>(f64::NAN, f64::NAN);
    test::<f64>(f64::INFINITY, f64::INFINITY);
    test::<f64>(f64::NEG_INFINITY, f64::NAN);
    test::<f64>(0.0, 0.0);
    test::<f64>(-0.0, -0.0);
    test::<f64>(1.0, 1.0);
    test::<f64>(2.0, 1.0);
    test::<f64>(3.0, 1.0);
    test::<f64>(4.0, 2.0);
    test::<f64>(5.0, 12.0);
    test::<f64>(10.0, 5056584744960000.0);
    test::<f64>(0.5, 0.6032442812094462);
    test::<f64>(-0.5, -0.17017206989656153);
    test::<f64>(1.5, 1.069222649266413);
    test::<f64>(-1.5, -0.07200698193480054);
    test::<f64>(0.1, 0.10880645561709085);
    test::<f64>(-0.1, -0.08898192849049119);
    test::<f64>(-1.0, 0.0);
    test::<f64>(-10.0, 0.0);
    test::<f64>(3.3, 1.1202109434586904);
    test::<f64>(-3.3, 0.0882910449455523);
    test::<f64>(12.5, 3.0999049506817615e31);
    test::<f64>(13.0, 2.6579026729639196e35);
    test::<f64>(14.0, 1.2731396329939943e44);
    test::<f64>(14.5, 7.256143847418635e48);
    test::<f64>(28.0, 7.34324457583598e294);
    test::<f64>(29.0, f64::INFINITY);
    test::<f64>(30.5, f64::INFINITY);
    test::<f64>(100.5, f64::INFINITY);
    test::<f64>(-5.5, -430.59779489731454);
    test::<f64>(-12.5, -1.4098814688772478e42);
    test::<f64>(-20.5, -1.271160046436095e155);
    test::<f64>(-29.5, f64::NEG_INFINITY);
    test::<f64>(-100.5, f64::NEG_INFINITY);
    test::<f64>(1.0e-40, 1.0e-40);
    test::<f64>(1.0e30, f64::INFINITY);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_barnes_g_rational() {
    fn test<T: PrimitiveFloat>(s: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let x = Rational::from_str(s).unwrap();
        assert_eq!(
            NiceFloat(primitive_float_barnes_g_rational::<T>(&x)),
            NiceFloat(out)
        );
    }
    test::<f32>("0", 0.0);
    test::<f32>("1", 1.0);
    test::<f32>("4", 2.0);
    test::<f32>("10", 5.0565847e15);
    test::<f32>("1/3", 0.40007854);
    test::<f32>("-1/3", -0.19123134);
    test::<f32>("-1", 0.0);
    test::<f32>("22/7", 1.0463301);
    test::<f32>("-22/7", 0.0055526956);
    test::<f32>("100/3", f32::INFINITY);
    test::<f32>("-100/3", f32::NEG_INFINITY);
    test::<f32>("1/1000000000000", 1.0e-12);
    test::<f64>("0", 0.0);
    test::<f64>("1", 1.0);
    test::<f64>("4", 2.0);
    test::<f64>("10", 5056584744960000.0);
    test::<f64>("1/3", 0.4000785230907682);
    test::<f64>("-1/3", -0.19123134530542987);
    test::<f64>("-1", 0.0);
    test::<f64>("22/7", 1.0463301460108736);
    test::<f64>("-22/7", 0.0055526954326128725);
    test::<f64>("100/3", f64::INFINITY);
    test::<f64>("-100/3", f64::NEG_INFINITY);
    test::<f64>("1/1000000000000", 1.0000000000009962e-12);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_barnes_g_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_gen::<T>().test_properties(|x| {
        let y = primitive_float_barnes_g(x);
        // A value slightly below the least positive normal number may be rounded to it.
        if y.is_normal() && y.abs() != T::MIN_POSITIVE_NORMAL {
            let y_alt = Float::from(x).barnes_g_prec(T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&y_alt)), NiceFloat(y));
        }
    });
    rational_gen().test_properties(|x| {
        let y = primitive_float_barnes_g_rational::<T>(&x);
        // A value slightly below the least positive normal number may be rounded to it.
        if y.is_normal() && y.abs() != T::MIN_POSITIVE_NORMAL {
            let y_alt = Float::barnes_g_rational_prec(x, T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&y_alt)), NiceFloat(y));
        }
    });
}

#[test]
fn primitive_float_barnes_g_properties() {
    primitive_float_barnes_g_properties_helper::<f32>();
    primitive_float_barnes_g_properties_helper::<f64>();
}

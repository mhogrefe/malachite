// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::cmp::Ordering::{self, *};
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Pow, PowerOf2};
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::{NegativeInfinity, NegativeOne, One};
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom, SaturatingFrom};
use malachite_base::num::factorization::traits::ExpressAsPower;
use malachite_base::num::float::NiceFloat;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::primitive_float_unsigned_pair_gen_var_4;
use malachite_float::float::exponential::unsigned_pow_x_minus_1::*;
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, parse_hex_string, rug_round_try_from_rounding_mode,
    to_hex_string,
};
use malachite_float::test_util::float::exponential::unsigned_pow_x_minus_1::*;
use malachite_float::test_util::generators::{
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35,
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
};
use malachite_float::{ComparableFloatRef, Float};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_unsigned_pair_gen_var_1;
use std::panic::catch_unwind;

// If base^x is rational, returns r and n such that it is r^n and r is not a perfect power. base >
// 1.
fn root_and_exponent(x: &Rational, base: u64) -> Option<(u64, i64)> {
    let (root, k) = base.express_as_power().unwrap_or((base, 1));
    let n = Integer::try_from(x * Rational::from(k)).ok()?;
    Some((root, i64::saturating_from(&n)))
}

// base^x - 1, if it is rational. base > 1, and |x| is not very large.
fn exact_value(x: &Rational, base: u64) -> Option<Rational> {
    let (root, n) = root_and_exponent(x, base)?;
    Some(Rational::from(root).pow(n) - Rational::ONE)
}

// A number greater than -1, but closer to it than any other number with `prec` + 1 bits.
fn above_negative_one(prec: u64) -> Rational {
    Rational::NEGATIVE_ONE + Rational::power_of_2(-i64::exact_from(prec) - 10)
}

// base^x - 1, where base > 1 and x is nonzero.
fn expected_rational(x: &Rational, base: u64, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    if *x < -10000i32 {
        return Float::from_rational_prec_round(above_negative_one(prec), prec, rm);
    }
    if *x < 10000u32
        && let Some(y) = exact_value(x, base)
    {
        return Float::from_rational_prec_round(y, prec, rm);
    }
    if let Some((2, n)) = root_and_exponent(x, base)
        && n < i64::from(Float::MAX_EXPONENT)
    {
        // 2^n - 1 is less than 2^n, but closer to it than any other number with `prec` + 1 bits.
        let (y, o) = Float::from_rational_prec_round(-above_negative_one(prec), prec, rm);
        return (y << n, o);
    }
    let rm = rug_round_try_from_rounding_mode(rm).unwrap();
    let (y, o) = rug_unsigned_pow_x_minus_1_rational_prec_round(base, x, prec, rm);
    (Float::from(&y), o)
}

// base^x - 1, where base > 1 and x is finite and nonzero.
fn expected_float(x: &Float, base: u64, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    if *x < -10000i32 {
        return Float::from_rational_prec_round(above_negative_one(prec), prec, rm);
    }
    let exponent = x.get_exponent().unwrap();
    if !(-1000..=100).contains(&exponent) {
        // The result overflows or is irrational. If the base is 2, it may underflow.
        if base == 2 {
            return x.power_of_2_x_minus_1_prec_round_ref(prec, rm);
        }
        let rm = rug_round_try_from_rounding_mode(rm).unwrap();
        let (y, o) =
            rug_unsigned_pow_x_minus_1_prec_round(base, &rug::Float::exact_from(x), prec, rm);
        return (Float::from(&y), o);
    }
    expected_rational(&Rational::exact_from(x), base, prec, rm)
}

fn unsigned_pow_x_minus_1_prec_round_all(
    base: u64,
    x: &Float,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = Float::unsigned_pow_x_minus_1_prec_round(base, x.clone(), prec, rm);
    assert!(y.is_valid());
    let same = |(y_alt, o_alt): (Float, Ordering)| {
        assert!(y_alt.is_valid());
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    };
    same(Float::unsigned_pow_x_minus_1_prec_round_ref(
        base, x, prec, rm,
    ));
    if rm == Nearest {
        same(Float::unsigned_pow_x_minus_1_prec(base, x.clone(), prec));
        same(Float::unsigned_pow_x_minus_1_prec_ref(base, x, prec));
    }
    (y, o)
}

#[test]
fn test_unsigned_pow_x_minus_1() {
    let test = |base: u64, x: &str, prec: u64, rm, out: &str, out_hex: &str, o_out| {
        let x = Float::from_str(x).unwrap();
        let (y, o) = unsigned_pow_x_minus_1_prec_round_all(base, &x, prec, rm);
        assert_eq!(y.to_string(), out);
        assert_eq!(to_hex_string(&y), out_hex);
        assert_eq!(o, o_out);
    };
    // - special values
    test(0, "NaN", 10, Exact, "NaN", "NaN", Equal);
    test(0, "Infinity", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(0, "-Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    test(0, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    test(0, "-0.0", 10, Exact, "-0.0", "-0x0.0", Equal);
    test(1, "NaN", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "Infinity", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "-Infinity", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "-0.0", 10, Exact, "-0.0", "-0x0.0", Equal);
    test(2, "NaN", 10, Exact, "NaN", "NaN", Equal);
    test(2, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    test(2, "-Infinity", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(2, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    test(2, "-0.0", 10, Exact, "-0.0", "-0x0.0", Equal);
    test(3, "NaN", 10, Exact, "NaN", "NaN", Equal);
    test(3, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    test(3, "-Infinity", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(3, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    test(3, "-0.0", 10, Exact, "-0.0", "-0x0.0", Equal);
    test(4, "NaN", 10, Exact, "NaN", "NaN", Equal);
    test(4, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    test(4, "-Infinity", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(4, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    test(4, "-0.0", 10, Exact, "-0.0", "-0x0.0", Equal);
    test(10, "NaN", 10, Exact, "NaN", "NaN", Equal);
    test(10, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    test(10, "-Infinity", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(10, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    test(10, "-0.0", 10, Exact, "-0.0", "-0x0.0", Equal);
    // - the base is 0 or 1
    test(0, "0.5", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(0, "2.0", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(0, "-0.5", 10, Exact, "Infinity", "Infinity", Equal);
    test(0, "-2.0", 10, Exact, "Infinity", "Infinity", Equal);
    test(0, "-1.0", 10, Exact, "Infinity", "Infinity", Equal);
    test(0, "-3.0", 10, Exact, "Infinity", "Infinity", Equal);
    test(1, "0.5", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "-3.0", 10, Exact, "0.0", "0x0.0", Equal);
    // - the base is 2 or 10
    test(2, "0.5", 10, Floor, "0.41406", "0x0.6a0#10", Less);
    test(2, "0.5", 10, Ceiling, "0.41455", "0x0.6a2#10", Greater);
    test(2, "0.5", 10, Nearest, "0.41406", "0x0.6a0#10", Less);
    test(
        2,
        "0.5",
        53,
        Floor,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8#53",
        Less,
    );
    test(
        2,
        "0.5",
        53,
        Ceiling,
        "0.41421356237309509",
        "0x0.6a09e667f3bccc#53",
        Greater,
    );
    test(
        2,
        "0.5",
        53,
        Nearest,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8#53",
        Less,
    );
    test(2, "-1.5", 10, Floor, "-0.64648", "-0x0.a58#10", Less);
    test(2, "-1.5", 10, Ceiling, "-0.64551", "-0x0.a54#10", Greater);
    test(2, "-1.5", 10, Nearest, "-0.64648", "-0x0.a58#10", Less);
    test(
        2,
        "-1.5",
        53,
        Floor,
        "-0.64644660940672627",
        "-0x0.a57d86660310d0#53",
        Less,
    );
    test(
        2,
        "-1.5",
        53,
        Ceiling,
        "-0.64644660940672616",
        "-0x0.a57d86660310c8#53",
        Greater,
    );
    test(
        2,
        "-1.5",
        53,
        Nearest,
        "-0.64644660940672627",
        "-0x0.a57d86660310d0#53",
        Less,
    );
    test(10, "0.5", 10, Floor, "2.1602", "0x2.29#10", Less);
    test(10, "0.5", 10, Ceiling, "2.1641", "0x2.2a#10", Greater);
    test(10, "0.5", 10, Nearest, "2.1641", "0x2.2a#10", Greater);
    test(
        10,
        "0.5",
        53,
        Floor,
        "2.1622776601683791",
        "0x2.298b075b4b6a4#53",
        Less,
    );
    test(
        10,
        "0.5",
        53,
        Ceiling,
        "2.1622776601683795",
        "0x2.298b075b4b6a6#53",
        Greater,
    );
    test(
        10,
        "0.5",
        53,
        Nearest,
        "2.1622776601683795",
        "0x2.298b075b4b6a6#53",
        Greater,
    );
    test(10, "-3.0", 10, Floor, "-0.99902", "-0x0.ffc#10", Less);
    test(10, "-3.0", 10, Ceiling, "-0.99805", "-0x0.ff8#10", Greater);
    test(10, "-3.0", 10, Nearest, "-0.99902", "-0x0.ffc#10", Less);
    test(
        10,
        "-3.0",
        53,
        Floor,
        "-0.99900000000000011",
        "-0x0.ffbe76c8b43960#53",
        Less,
    );
    test(
        10,
        "-3.0",
        53,
        Ceiling,
        "-0.99900000000000000",
        "-0x0.ffbe76c8b43958#53",
        Greater,
    );
    test(
        10,
        "-3.0",
        53,
        Nearest,
        "-0.99900000000000000",
        "-0x0.ffbe76c8b43958#53",
        Greater,
    );
    test(2, "10.0", 10, Exact, "1023.0", "0x3ff.0#10", Equal);
    test(10, "3.0", 10, Exact, "999.00", "0x3e7.0#10", Equal);
    // - the exponent is a small nonnegative integer
    test(3, "1.0", 1, Exact, "2.0", "0x2.0#1", Equal);
    test(3, "2.0", 1, Exact, "8.0", "0x8.0#1", Equal);
    test(3, "5.0", 7, Exact, "242.0", "0xf2.0#7", Equal);
    test(7, "2.0", 2, Exact, "48.0", "0x3.0E+1#2", Equal);
    test(
        18446744073709551615,
        "1.0",
        64,
        Exact,
        "18446744073709551614.0",
        "0xfffffffffffffffe.0#64",
        Equal,
    );
    test(
        18446744073709551615,
        "2.0",
        128,
        Exact,
        "340282366920938463426481119284349108224.0",
        "0xfffffffffffffffe0000000000000000.0#128",
        Equal,
    );
    test(3, "5.0", 1, Floor, "1.3e2", "0x8.0E+1#1", Less);
    test(3, "5.0", 1, Ceiling, "2.6e2", "0x1.0E+2#1", Greater);
    test(3, "5.0", 1, Down, "1.3e2", "0x8.0E+1#1", Less);
    test(3, "5.0", 1, Up, "2.6e2", "0x1.0E+2#1", Greater);
    test(3, "5.0", 1, Nearest, "2.6e2", "0x1.0E+2#1", Greater);
    test(3, "5.0", 5, Floor, "240.0", "0xf0.0#5", Less);
    test(3, "5.0", 5, Ceiling, "248.0", "0xf8.0#5", Greater);
    test(3, "5.0", 5, Down, "240.0", "0xf0.0#5", Less);
    test(3, "5.0", 5, Up, "248.0", "0xf8.0#5", Greater);
    test(3, "5.0", 5, Nearest, "240.0", "0xf0.0#5", Less);
    test(
        18446744073709551615,
        "2.0",
        10,
        Floor,
        "3.3995e38",
        "0xf.fcE+31#10",
        Less,
    );
    test(
        18446744073709551615,
        "2.0",
        10,
        Ceiling,
        "3.4028e38",
        "0x1.000E+32#10",
        Greater,
    );
    test(
        18446744073709551615,
        "2.0",
        10,
        Down,
        "3.3995e38",
        "0xf.fcE+31#10",
        Less,
    );
    test(
        18446744073709551615,
        "2.0",
        10,
        Up,
        "3.4028e38",
        "0x1.000E+32#10",
        Greater,
    );
    test(
        18446744073709551615,
        "2.0",
        10,
        Nearest,
        "3.4028e38",
        "0x1.000E+32#10",
        Greater,
    );
    test(3, "76.0", 10, Floor, "1.8225e36", "0x1.5f0E+30#10", Less);
    test(
        3,
        "76.0",
        10,
        Ceiling,
        "1.8251e36",
        "0x1.5f8E+30#10",
        Greater,
    );
    test(
        3,
        "76.0",
        10,
        Nearest,
        "1.8251e36",
        "0x1.5f8E+30#10",
        Greater,
    );
    // - the exponent is a larger integer
    test(3, "77.0", 10, Floor, "5.4727e36", "0x4.1eE+30#10", Less);
    test(
        3,
        "77.0",
        10,
        Ceiling,
        "5.4831e36",
        "0x4.20E+30#10",
        Greater,
    );
    test(3, "77.0", 10, Nearest, "5.4727e36", "0x4.1eE+30#10", Less);
    test(
        3,
        "1000.0",
        10,
        Floor,
        "1.3211e477",
        "0x1.f28E+396#10",
        Less,
    );
    test(
        3,
        "1000.0",
        10,
        Ceiling,
        "1.3224e477",
        "0x1.f30E+396#10",
        Greater,
    );
    test(
        3,
        "1000.0",
        10,
        Nearest,
        "1.3224e477",
        "0x1.f30E+396#10",
        Greater,
    );
    test(
        3,
        "1000.0",
        53,
        Floor,
        "1.3220708194808065e477",
        "0x1.f2dd011353698E+396#53",
        Less,
    );
    test(
        3,
        "1000.0",
        53,
        Ceiling,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396#53",
        Greater,
    );
    test(
        3,
        "1000.0",
        53,
        Nearest,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396#53",
        Greater,
    );
    // - the exponent is a negative integer
    test(3, "-1.0", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(3, "-1.0", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(3, "-1.0", 1, Nearest, "-0.50", "-0x0.8#1", Greater);
    test(3, "-1.0", 10, Floor, "-0.66699", "-0x0.aac#10", Less);
    test(3, "-1.0", 10, Ceiling, "-0.66602", "-0x0.aa8#10", Greater);
    test(3, "-1.0", 10, Nearest, "-0.66699", "-0x0.aac#10", Less);
    test(
        3,
        "-1.0",
        53,
        Floor,
        "-0.66666666666666674",
        "-0x0.aaaaaaaaaaaab0#53",
        Less,
    );
    test(
        3,
        "-1.0",
        53,
        Ceiling,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8#53",
        Greater,
    );
    test(
        3,
        "-1.0",
        53,
        Nearest,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8#53",
        Greater,
    );
    test(3, "-5.0", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(3, "-5.0", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(3, "-5.0", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test(3, "-5.0", 10, Floor, "-0.99609", "-0x0.ff0#10", Less);
    test(3, "-5.0", 10, Ceiling, "-0.99512", "-0x0.fec#10", Greater);
    test(3, "-5.0", 10, Nearest, "-0.99609", "-0x0.ff0#10", Less);
    test(
        3,
        "-5.0",
        53,
        Floor,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98#53",
        Less,
    );
    test(
        3,
        "-5.0",
        53,
        Ceiling,
        "-0.99588477366255135",
        "-0x0.fef24df5770b90#53",
        Greater,
    );
    test(
        3,
        "-5.0",
        53,
        Nearest,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98#53",
        Less,
    );
    test(
        18446744073709551615,
        "-1.0",
        1,
        Floor,
        "-1.0",
        "-0x1.0#1",
        Less,
    );
    test(
        18446744073709551615,
        "-1.0",
        1,
        Ceiling,
        "-0.50",
        "-0x0.8#1",
        Greater,
    );
    test(
        18446744073709551615,
        "-1.0",
        1,
        Nearest,
        "-1.0",
        "-0x1.0#1",
        Less,
    );
    test(
        18446744073709551615,
        "-1.0",
        10,
        Floor,
        "-1.0000",
        "-0x1.000#10",
        Less,
    );
    test(
        18446744073709551615,
        "-1.0",
        10,
        Ceiling,
        "-0.99902",
        "-0x0.ffc#10",
        Greater,
    );
    test(
        18446744073709551615,
        "-1.0",
        10,
        Nearest,
        "-1.0000",
        "-0x1.000#10",
        Less,
    );
    test(
        18446744073709551615,
        "-1.0",
        53,
        Floor,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        18446744073709551615,
        "-1.0",
        53,
        Ceiling,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8#53",
        Greater,
    );
    test(
        18446744073709551615,
        "-1.0",
        53,
        Nearest,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    // - the exponent is not an integer
    test(3, "0.5", 1, Floor, "0.50", "0x0.8#1", Less);
    test(3, "0.5", 1, Ceiling, "1.0", "0x1.0#1", Greater);
    test(3, "0.5", 1, Nearest, "0.50", "0x0.8#1", Less);
    test(3, "0.5", 10, Floor, "0.73145", "0x0.bb4#10", Less);
    test(3, "0.5", 10, Ceiling, "0.73242", "0x0.bb8#10", Greater);
    test(3, "0.5", 10, Nearest, "0.73242", "0x0.bb8#10", Greater);
    test(
        3,
        "0.5",
        53,
        Floor,
        "0.73205080756887719",
        "0x0.bb67ae8584caa0#53",
        Less,
    );
    test(
        3,
        "0.5",
        53,
        Ceiling,
        "0.73205080756887730",
        "0x0.bb67ae8584caa8#53",
        Greater,
    );
    test(
        3,
        "0.5",
        53,
        Nearest,
        "0.73205080756887730",
        "0x0.bb67ae8584caa8#53",
        Greater,
    );
    test(
        3,
        "0.5",
        100,
        Floor,
        "0.73205080756887729352744634150544",
        "0x0.bb67ae8584caa73b25742d707#100",
        Less,
    );
    test(
        3,
        "0.5",
        100,
        Ceiling,
        "0.73205080756887729352744634150623",
        "0x0.bb67ae8584caa73b25742d708#100",
        Greater,
    );
    test(
        3,
        "0.5",
        100,
        Nearest,
        "0.73205080756887729352744634150623",
        "0x0.bb67ae8584caa73b25742d708#100",
        Greater,
    );
    test(3, "2.5", 1, Floor, "8.0", "0x8.0#1", Less);
    test(3, "2.5", 1, Ceiling, "16.0", "0x1.0E+1#1", Greater);
    test(3, "2.5", 1, Nearest, "16.0", "0x1.0E+1#1", Greater);
    test(3, "2.5", 10, Floor, "14.578", "0xe.94#10", Less);
    test(3, "2.5", 10, Ceiling, "14.594", "0xe.98#10", Greater);
    test(3, "2.5", 10, Nearest, "14.594", "0xe.98#10", Greater);
    test(
        3,
        "2.5",
        53,
        Floor,
        "14.588457268119894",
        "0xe.96a522b1ab1f8#53",
        Less,
    );
    test(
        3,
        "2.5",
        53,
        Ceiling,
        "14.588457268119896",
        "0xe.96a522b1ab200#53",
        Greater,
    );
    test(
        3,
        "2.5",
        53,
        Nearest,
        "14.588457268119896",
        "0xe.96a522b1ab200#53",
        Greater,
    );
    test(
        3,
        "2.5",
        100,
        Floor,
        "14.588457268119895641747017073550",
        "0xe.96a522b1ab1fe114511598f4#100",
        Less,
    );
    test(
        3,
        "2.5",
        100,
        Ceiling,
        "14.588457268119895641747017073562",
        "0xe.96a522b1ab1fe114511598f5#100",
        Greater,
    );
    test(
        3,
        "2.5",
        100,
        Nearest,
        "14.588457268119895641747017073550",
        "0xe.96a522b1ab1fe114511598f4#100",
        Less,
    );
    test(3, "-2.5", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(3, "-2.5", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(3, "-2.5", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test(3, "-2.5", 10, Floor, "-0.93652", "-0x0.efc#10", Less);
    test(3, "-2.5", 10, Ceiling, "-0.93555", "-0x0.ef8#10", Greater);
    test(3, "-2.5", 10, Nearest, "-0.93555", "-0x0.ef8#10", Greater);
    test(
        3,
        "-2.5",
        53,
        Floor,
        "-0.93584997009004167",
        "-0x0.ef93dd177fd298#53",
        Less,
    );
    test(
        3,
        "-2.5",
        53,
        Ceiling,
        "-0.93584997009004156",
        "-0x0.ef93dd177fd290#53",
        Greater,
    );
    test(
        3,
        "-2.5",
        53,
        Nearest,
        "-0.93584997009004156",
        "-0x0.ef93dd177fd290#53",
        Greater,
    );
    test(
        3,
        "-2.5",
        100,
        Floor,
        "-0.93584997009004158172120569105550",
        "-0x0.ef93dd177fd291828cd5c56da#100",
        Less,
    );
    test(
        3,
        "-2.5",
        100,
        Ceiling,
        "-0.93584997009004158172120569105471",
        "-0x0.ef93dd177fd291828cd5c56d9#100",
        Greater,
    );
    test(
        3,
        "-2.5",
        100,
        Nearest,
        "-0.93584997009004158172120569105550",
        "-0x0.ef93dd177fd291828cd5c56da#100",
        Less,
    );
    test(6, "0.75", 1, Floor, "2.0", "0x2.0#1", Less);
    test(6, "0.75", 1, Ceiling, "4.0", "0x4.0#1", Greater);
    test(6, "0.75", 1, Nearest, "2.0", "0x2.0#1", Less);
    test(6, "0.75", 10, Floor, "2.8320", "0x2.d5#10", Less);
    test(6, "0.75", 10, Ceiling, "2.8359", "0x2.d6#10", Greater);
    test(6, "0.75", 10, Nearest, "2.8320", "0x2.d5#10", Less);
    test(
        6,
        "0.75",
        53,
        Floor,
        "2.8336586254776348",
        "0x2.d56aa6d4746ac#53",
        Less,
    );
    test(
        6,
        "0.75",
        53,
        Ceiling,
        "2.8336586254776353",
        "0x2.d56aa6d4746ae#53",
        Greater,
    );
    test(
        6,
        "0.75",
        53,
        Nearest,
        "2.8336586254776348",
        "0x2.d56aa6d4746ac#53",
        Less,
    );
    test(
        6,
        "0.75",
        100,
        Floor,
        "2.8336586254776348551320958309619",
        "0x2.d56aa6d4746ac376ddbf15eb4#100",
        Less,
    );
    test(
        6,
        "0.75",
        100,
        Ceiling,
        "2.8336586254776348551320958309651",
        "0x2.d56aa6d4746ac376ddbf15eb8#100",
        Greater,
    );
    test(
        6,
        "0.75",
        100,
        Nearest,
        "2.8336586254776348551320958309619",
        "0x2.d56aa6d4746ac376ddbf15eb4#100",
        Less,
    );
    test(1000000007, "-0.25", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(
        1000000007, "-0.25", 1, Ceiling, "-0.50", "-0x0.8#1", Greater,
    );
    test(1000000007, "-0.25", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test(
        1000000007,
        "-0.25",
        10,
        Floor,
        "-0.99512",
        "-0x0.fec#10",
        Less,
    );
    test(
        1000000007,
        "-0.25",
        10,
        Ceiling,
        "-0.99414",
        "-0x0.fe8#10",
        Greater,
    );
    test(
        1000000007,
        "-0.25",
        10,
        Nearest,
        "-0.99414",
        "-0x0.fe8#10",
        Greater,
    );
    test(
        1000000007,
        "-0.25",
        53,
        Floor,
        "-0.99437658675793750",
        "-0x0.fe8f76c8089010#53",
        Less,
    );
    test(
        1000000007,
        "-0.25",
        53,
        Ceiling,
        "-0.99437658675793739",
        "-0x0.fe8f76c8089008#53",
        Greater,
    );
    test(
        1000000007,
        "-0.25",
        53,
        Nearest,
        "-0.99437658675793750",
        "-0x0.fe8f76c8089010#53",
        Less,
    );
    test(
        1000000007,
        "-0.25",
        100,
        Floor,
        "-0.99437658675793748234382734102576",
        "-0x0.fe8f76c808900eec2d5cd751c#100",
        Less,
    );
    test(
        1000000007,
        "-0.25",
        100,
        Ceiling,
        "-0.99437658675793748234382734102497",
        "-0x0.fe8f76c808900eec2d5cd751b#100",
        Greater,
    );
    test(
        1000000007,
        "-0.25",
        100,
        Nearest,
        "-0.99437658675793748234382734102497",
        "-0x0.fe8f76c808900eec2d5cd751b#100",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        1,
        Floor,
        "2.1e9",
        "0x8.0E+7#1",
        Less,
    );
    test(
        18446744073709551615,
        "0.5",
        1,
        Ceiling,
        "4.3e9",
        "0x1.0E+8#1",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        1,
        Nearest,
        "4.3e9",
        "0x1.0E+8#1",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        10,
        Floor,
        "4.2908e9",
        "0xf.fcE+7#10",
        Less,
    );
    test(
        18446744073709551615,
        "0.5",
        10,
        Ceiling,
        "4.2950e9",
        "0x1.000E+8#10",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        10,
        Nearest,
        "4.2950e9",
        "0x1.000E+8#10",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        53,
        Floor,
        "4294967294.9999995",
        "0xfffffffe.fffff8#53",
        Less,
    );
    test(
        18446744073709551615,
        "0.5",
        53,
        Ceiling,
        "4294967295.0000000",
        "0xffffffff.000000#53",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        53,
        Nearest,
        "4294967295.0000000",
        "0xffffffff.000000#53",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        100,
        Floor,
        "4294967294.9999999998835846781697",
        "0xfffffffe.ffffffff7ffffffff#100",
        Less,
    );
    test(
        18446744073709551615,
        "0.5",
        100,
        Ceiling,
        "4294967294.9999999998835846781731",
        "0xfffffffe.ffffffff800000000#100",
        Greater,
    );
    test(
        18446744073709551615,
        "0.5",
        100,
        Nearest,
        "4294967294.9999999998835846781731",
        "0xfffffffe.ffffffff800000000#100",
        Greater,
    );
    test(
        18446744073709551615,
        "-0.03125",
        1,
        Floor,
        "-1.0",
        "-0x1.0#1",
        Less,
    );
    test(
        18446744073709551615,
        "-0.03125",
        1,
        Ceiling,
        "-0.50",
        "-0x0.8#1",
        Greater,
    );
    test(
        18446744073709551615,
        "-0.03125",
        1,
        Nearest,
        "-0.50",
        "-0x0.8#1",
        Greater,
    );
    test(
        18446744073709551615,
        "-0.03125",
        10,
        Floor,
        "-0.75000",
        "-0x0.c00#10",
        Less,
    );
    test(
        18446744073709551615,
        "-0.03125",
        10,
        Ceiling,
        "-0.74902",
        "-0x0.bfc#10",
        Greater,
    );
    test(
        18446744073709551615,
        "-0.03125",
        10,
        Nearest,
        "-0.75000",
        "-0x0.c00#10",
        Less,
    );
    test(
        18446744073709551615,
        "-0.03125",
        53,
        Floor,
        "-0.75000000000000000",
        "-0x0.c0000000000000#53",
        Less,
    );
    test(
        18446744073709551615,
        "-0.03125",
        53,
        Ceiling,
        "-0.74999999999999989",
        "-0x0.bffffffffffff8#53",
        Greater,
    );
    test(
        18446744073709551615,
        "-0.03125",
        53,
        Nearest,
        "-0.75000000000000000",
        "-0x0.c0000000000000#53",
        Less,
    );
    test(
        18446744073709551615,
        "-0.03125",
        100,
        Floor,
        "-0.74999999999999999999957648352637",
        "-0x0.bffffffffffffffffe0000000#100",
        Less,
    );
    test(
        18446744073709551615,
        "-0.03125",
        100,
        Ceiling,
        "-0.74999999999999999999957648352558",
        "-0x0.bffffffffffffffffdfffffff#100",
        Greater,
    );
    test(
        18446744073709551615,
        "-0.03125",
        100,
        Nearest,
        "-0.74999999999999999999957648352637",
        "-0x0.bffffffffffffffffe0000000#100",
        Less,
    );
    // - the exponent is close to 0
    test(3, "1.0e-30", 1, Floor, "7.9e-31", "0x1.0E-25#1", Less);
    test(3, "1.0e-30", 1, Ceiling, "1.6e-30", "0x2.0E-25#1", Greater);
    test(3, "1.0e-30", 1, Down, "7.9e-31", "0x1.0E-25#1", Less);
    test(3, "1.0e-30", 1, Up, "1.6e-30", "0x2.0E-25#1", Greater);
    test(3, "1.0e-30", 1, Nearest, "7.9e-31", "0x1.0E-25#1", Less);
    test(
        3,
        "1.0e-30",
        53,
        Floor,
        "1.0968567976027789e-30",
        "0x1.63f34c342f7d9E-25#53",
        Less,
    );
    test(
        3,
        "1.0e-30",
        53,
        Ceiling,
        "1.0968567976027791e-30",
        "0x1.63f34c342f7daE-25#53",
        Greater,
    );
    test(
        3,
        "1.0e-30",
        53,
        Down,
        "1.0968567976027789e-30",
        "0x1.63f34c342f7d9E-25#53",
        Less,
    );
    test(
        3,
        "1.0e-30",
        53,
        Up,
        "1.0968567976027791e-30",
        "0x1.63f34c342f7daE-25#53",
        Greater,
    );
    test(
        3,
        "1.0e-30",
        53,
        Nearest,
        "1.0968567976027789e-30",
        "0x1.63f34c342f7d9E-25#53",
        Less,
    );
    test(3, "-1.0e-30", 1, Floor, "-1.6e-30", "-0x2.0E-25#1", Less);
    test(
        3,
        "-1.0e-30",
        1,
        Ceiling,
        "-7.9e-31",
        "-0x1.0E-25#1",
        Greater,
    );
    test(3, "-1.0e-30", 1, Down, "-7.9e-31", "-0x1.0E-25#1", Greater);
    test(3, "-1.0e-30", 1, Up, "-1.6e-30", "-0x2.0E-25#1", Less);
    test(
        3,
        "-1.0e-30",
        1,
        Nearest,
        "-7.9e-31",
        "-0x1.0E-25#1",
        Greater,
    );
    test(
        3,
        "-1.0e-30",
        53,
        Floor,
        "-1.0968567976027791e-30",
        "-0x1.63f34c342f7daE-25#53",
        Less,
    );
    test(
        3,
        "-1.0e-30",
        53,
        Ceiling,
        "-1.0968567976027789e-30",
        "-0x1.63f34c342f7d9E-25#53",
        Greater,
    );
    test(
        3,
        "-1.0e-30",
        53,
        Down,
        "-1.0968567976027789e-30",
        "-0x1.63f34c342f7d9E-25#53",
        Greater,
    );
    test(
        3,
        "-1.0e-30",
        53,
        Up,
        "-1.0968567976027791e-30",
        "-0x1.63f34c342f7daE-25#53",
        Less,
    );
    test(
        3,
        "-1.0e-30",
        53,
        Nearest,
        "-1.0968567976027789e-30",
        "-0x1.63f34c342f7d9E-25#53",
        Greater,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        1,
        Floor,
        "2.5e-29",
        "0x2.0E-24#1",
        Less,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        1,
        Ceiling,
        "5.0e-29",
        "0x4.0E-24#1",
        Greater,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        1,
        Down,
        "2.5e-29",
        "0x2.0E-24#1",
        Less,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        1,
        Up,
        "5.0e-29",
        "0x4.0E-24#1",
        Greater,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        1,
        Nearest,
        "5.0e-29",
        "0x4.0E-24#1",
        Greater,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        53,
        Floor,
        "4.4290533696940752e-29",
        "0x3.82519956962a4E-24#53",
        Less,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        53,
        Ceiling,
        "4.4290533696940758e-29",
        "0x3.82519956962a6E-24#53",
        Greater,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        53,
        Down,
        "4.4290533696940752e-29",
        "0x3.82519956962a4E-24#53",
        Less,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        53,
        Up,
        "4.4290533696940758e-29",
        "0x3.82519956962a6E-24#53",
        Greater,
    );
    test(
        18446744073709551615,
        "1.0e-30",
        53,
        Nearest,
        "4.4290533696940758e-29",
        "0x3.82519956962a6E-24#53",
        Greater,
    );
    // - the result is close to -1
    test(3, "-100.0", 10, Floor, "-1.0000", "-0x1.000#10", Less);
    test(3, "-100.0", 10, Ceiling, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-100.0", 10, Down, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-100.0", 10, Up, "-1.0000", "-0x1.000#10", Less);
    test(3, "-100.0", 10, Nearest, "-1.0000", "-0x1.000#10", Less);
    test(
        3,
        "-100.0",
        53,
        Floor,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        3,
        "-100.0",
        53,
        Ceiling,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8#53",
        Greater,
    );
    test(
        3,
        "-100.0",
        53,
        Down,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8#53",
        Greater,
    );
    test(
        3,
        "-100.0",
        53,
        Up,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        3,
        "-100.0",
        53,
        Nearest,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        3,
        "-100.0",
        200,
        Floor,
        "-0.99999999999999999999999999999999999999999999999805967478251795",
        "-0x0.fffffffffffffffffffffffffffffffffffffffd2a09c41a21#200",
        Less,
    );
    test(
        3,
        "-100.0",
        200,
        Ceiling,
        "-0.99999999999999999999999999999999999999999999999805967478251733",
        "-0x0.fffffffffffffffffffffffffffffffffffffffd2a09c41a20#200",
        Greater,
    );
    test(
        3,
        "-100.0",
        200,
        Nearest,
        "-0.99999999999999999999999999999999999999999999999805967478251733",
        "-0x0.fffffffffffffffffffffffffffffffffffffffd2a09c41a20#200",
        Greater,
    );
    test(3, "-1.0e30", 10, Floor, "-1.0000", "-0x1.000#10", Less);
    test(
        3,
        "-1.0e30",
        10,
        Ceiling,
        "-0.99902",
        "-0x0.ffc#10",
        Greater,
    );
    test(3, "-1.0e30", 10, Down, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-1.0e30", 10, Up, "-1.0000", "-0x1.000#10", Less);
    test(3, "-1.0e30", 10, Nearest, "-1.0000", "-0x1.000#10", Less);
    test(3, "-11.0", 9, Floor, "-1.000", "-0x1.00#9", Less);
    test(3, "-11.0", 9, Ceiling, "-0.9980", "-0x0.ff8#9", Greater);
    test(3, "-11.0", 9, Down, "-0.9980", "-0x0.ff8#9", Greater);
    test(3, "-11.0", 9, Up, "-1.000", "-0x1.00#9", Less);
    test(3, "-11.0", 9, Nearest, "-1.000", "-0x1.00#9", Less);
    test(3, "-11.0", 10, Floor, "-1.0000", "-0x1.000#10", Less);
    test(3, "-11.0", 10, Ceiling, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-11.0", 10, Down, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-11.0", 10, Up, "-1.0000", "-0x1.000#10", Less);
    test(3, "-11.0", 10, Nearest, "-1.0000", "-0x1.000#10", Less);
    test(3, "-12.0", 9, Floor, "-1.000", "-0x1.00#9", Less);
    test(3, "-12.0", 9, Ceiling, "-0.9980", "-0x0.ff8#9", Greater);
    test(3, "-12.0", 9, Down, "-0.9980", "-0x0.ff8#9", Greater);
    test(3, "-12.0", 9, Up, "-1.000", "-0x1.00#9", Less);
    test(3, "-12.0", 9, Nearest, "-1.000", "-0x1.00#9", Less);
    test(3, "-12.0", 10, Floor, "-1.0000", "-0x1.000#10", Less);
    test(3, "-12.0", 10, Ceiling, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-12.0", 10, Down, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-12.0", 10, Up, "-1.0000", "-0x1.000#10", Less);
    test(3, "-12.0", 10, Nearest, "-1.0000", "-0x1.000#10", Less);
    test(3, "-12.0", 11, Floor, "-1.0000", "-0x1.000#11", Less);
    test(3, "-12.0", 11, Ceiling, "-0.99951", "-0x0.ffe#11", Greater);
    test(3, "-12.0", 11, Down, "-0.99951", "-0x0.ffe#11", Greater);
    test(3, "-12.0", 11, Up, "-1.0000", "-0x1.000#11", Less);
    test(3, "-12.0", 11, Nearest, "-1.0000", "-0x1.000#11", Less);
    // - the base is a power of a smaller number, and the result is exact
    test(4, "0.5", 1, Exact, "1.0", "0x1.0#1", Equal);
    test(4, "1.5", 3, Exact, "7.0", "0x7.0#3", Equal);
    test(4, "-0.5", 1, Exact, "-0.50", "-0x0.8#1", Equal);
    test(4, "-1.5", 3, Exact, "-0.88", "-0x0.e#3", Equal);
    test(9, "0.5", 1, Exact, "2.0", "0x2.0#1", Equal);
    test(9, "1.5", 4, Exact, "26.0", "0x1a.0#4", Equal);
    test(8, "3.0", 9, Exact, "511.0", "0x1ff.0#9", Equal);
    test(4294967296, "0.03125", 1, Exact, "1.0", "0x1.0#1", Equal);
    test(10000, "0.25", 4, Exact, "9.00", "0x9.0#4", Equal);
    // - the base is a power of a smaller number, and the result is inexact
    test(4, "0.25", 1, Floor, "0.25", "0x0.4#1", Less);
    test(4, "0.25", 1, Ceiling, "0.50", "0x0.8#1", Greater);
    test(4, "0.25", 1, Nearest, "0.50", "0x0.8#1", Greater);
    test(4, "0.25", 10, Floor, "0.41406", "0x0.6a0#10", Less);
    test(4, "0.25", 10, Ceiling, "0.41455", "0x0.6a2#10", Greater);
    test(4, "0.25", 10, Nearest, "0.41406", "0x0.6a0#10", Less);
    test(
        4,
        "0.25",
        53,
        Floor,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8#53",
        Less,
    );
    test(
        4,
        "0.25",
        53,
        Ceiling,
        "0.41421356237309509",
        "0x0.6a09e667f3bccc#53",
        Greater,
    );
    test(
        4,
        "0.25",
        53,
        Nearest,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8#53",
        Less,
    );
    test(8, "-1.25", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(8, "-1.25", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(8, "-1.25", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test(8, "-1.25", 10, Floor, "-0.92578", "-0x0.ed0#10", Less);
    test(8, "-1.25", 10, Ceiling, "-0.92480", "-0x0.ecc#10", Greater);
    test(8, "-1.25", 10, Nearest, "-0.92578", "-0x0.ed0#10", Less);
    test(
        8,
        "-1.25",
        53,
        Floor,
        "-0.92567455531233001",
        "-0x0.ecf901f5ce48f0#53",
        Less,
    );
    test(
        8,
        "-1.25",
        53,
        Ceiling,
        "-0.92567455531232989",
        "-0x0.ecf901f5ce48e8#53",
        Greater,
    );
    test(
        8,
        "-1.25",
        53,
        Nearest,
        "-0.92567455531232989",
        "-0x0.ecf901f5ce48e8#53",
        Greater,
    );
    test(9, "-0.5", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(9, "-0.5", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(9, "-0.5", 1, Nearest, "-0.50", "-0x0.8#1", Greater);
    test(9, "-0.5", 10, Floor, "-0.66699", "-0x0.aac#10", Less);
    test(9, "-0.5", 10, Ceiling, "-0.66602", "-0x0.aa8#10", Greater);
    test(9, "-0.5", 10, Nearest, "-0.66699", "-0x0.aac#10", Less);
    test(
        9,
        "-0.5",
        53,
        Floor,
        "-0.66666666666666674",
        "-0x0.aaaaaaaaaaaab0#53",
        Less,
    );
    test(
        9,
        "-0.5",
        53,
        Ceiling,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8#53",
        Greater,
    );
    test(
        9,
        "-0.5",
        53,
        Nearest,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8#53",
        Greater,
    );
    test(9, "0.33333", 1, Floor, "1.0", "0x1.0#1", Less);
    test(9, "0.33333", 1, Ceiling, "2.0", "0x2.0#1", Greater);
    test(9, "0.33333", 1, Nearest, "1.0", "0x1.0#1", Less);
    test(9, "0.33333", 10, Floor, "1.0781", "0x1.140#10", Less);
    test(9, "0.33333", 10, Ceiling, "1.0801", "0x1.148#10", Greater);
    test(9, "0.33333", 10, Nearest, "1.0801", "0x1.148#10", Greater);
    test(
        9,
        "0.33333",
        53,
        Floor,
        "1.0800605768678202",
        "0x1.147ed997589f6#53",
        Less,
    );
    test(
        9,
        "0.33333",
        53,
        Ceiling,
        "1.0800605768678204",
        "0x1.147ed997589f7#53",
        Greater,
    );
    test(
        9,
        "0.33333",
        53,
        Nearest,
        "1.0800605768678204",
        "0x1.147ed997589f7#53",
        Greater,
    );
    test(
        9223372036854775808,
        "0.5",
        1,
        Floor,
        "2.1e9",
        "0x8.0E+7#1",
        Less,
    );
    test(
        9223372036854775808,
        "0.5",
        1,
        Ceiling,
        "4.3e9",
        "0x1.0E+8#1",
        Greater,
    );
    test(
        9223372036854775808,
        "0.5",
        1,
        Nearest,
        "2.1e9",
        "0x8.0E+7#1",
        Less,
    );
    test(
        9223372036854775808,
        "0.5",
        10,
        Floor,
        "3.0367e9",
        "0xb.50E+7#10",
        Less,
    );
    test(
        9223372036854775808,
        "0.5",
        10,
        Ceiling,
        "3.0409e9",
        "0xb.54E+7#10",
        Greater,
    );
    test(
        9223372036854775808,
        "0.5",
        10,
        Nearest,
        "3.0367e9",
        "0xb.50E+7#10",
        Less,
    );
    test(
        9223372036854775808,
        "0.5",
        53,
        Floor,
        "3037000498.9760494",
        "0xb504f332.f9de60#53",
        Less,
    );
    test(
        9223372036854775808,
        "0.5",
        53,
        Ceiling,
        "3037000498.9760499",
        "0xb504f332.f9de68#53",
        Greater,
    );
    test(
        9223372036854775808,
        "0.5",
        53,
        Nearest,
        "3037000498.9760499",
        "0xb504f332.f9de68#53",
        Greater,
    );
    test(100, "0.25", 1, Floor, "2.0", "0x2.0#1", Less);
    test(100, "0.25", 1, Ceiling, "4.0", "0x4.0#1", Greater);
    test(100, "0.25", 1, Nearest, "2.0", "0x2.0#1", Less);
    test(100, "0.25", 10, Floor, "2.1602", "0x2.29#10", Less);
    test(100, "0.25", 10, Ceiling, "2.1641", "0x2.2a#10", Greater);
    test(100, "0.25", 10, Nearest, "2.1641", "0x2.2a#10", Greater);
    test(
        100,
        "0.25",
        53,
        Floor,
        "2.1622776601683791",
        "0x2.298b075b4b6a4#53",
        Less,
    );
    test(
        100,
        "0.25",
        53,
        Ceiling,
        "2.1622776601683795",
        "0x2.298b075b4b6a6#53",
        Greater,
    );
    test(
        100,
        "0.25",
        53,
        Nearest,
        "2.1622776601683795",
        "0x2.298b075b4b6a6#53",
        Greater,
    );
}

#[test]
fn test_unsigned_pow_x_minus_1_extreme() {
    let test = |base: u64, x_hex: &str, prec: u64, rm, out_hex: &str, o_out| {
        let x = parse_hex_string(x_hex);
        let (y, o) = unsigned_pow_x_minus_1_prec_round_all(base, &x, prec, rm);
        assert_eq!(to_hex_string(&y), out_hex);
        assert_eq!(o, o_out);
    };
    // - the exponent is extremely large
    test(3, "0x1.0E+250#1", 10, Floor, "0x7.feE+268435455#10", Less);
    test(3, "0x1.0E+250#1", 10, Ceiling, "Infinity", Greater);
    test(3, "0x1.0E+250#1", 10, Down, "0x7.feE+268435455#10", Less);
    test(3, "0x1.0E+250#1", 10, Up, "Infinity", Greater);
    test(3, "0x1.0E+250#1", 10, Nearest, "Infinity", Greater);
    test(3, "-0x1.0E+250#1", 10, Floor, "-0x1.000#10", Less);
    test(3, "-0x1.0E+250#1", 10, Ceiling, "-0x0.ffc#10", Greater);
    test(3, "-0x1.0E+250#1", 10, Down, "-0x0.ffc#10", Greater);
    test(3, "-0x1.0E+250#1", 10, Up, "-0x1.000#10", Less);
    test(3, "-0x1.0E+250#1", 10, Nearest, "-0x1.000#10", Less);
    test(4, "0x1.0E+250#1", 10, Floor, "0x7.feE+268435455#10", Less);
    test(4, "0x1.0E+250#1", 10, Ceiling, "Infinity", Greater);
    test(4, "0x1.0E+250#1", 10, Nearest, "Infinity", Greater);
    // - the result almost overflows, or just overflows
    test(
        3,
        "0x28612210.0#30",
        10,
        Floor,
        "0xe.9cE+268434935#10",
        Less,
    );
    test(
        3,
        "0x28612210.0#30",
        10,
        Ceiling,
        "0xe.a0E+268434935#10",
        Greater,
    );
    test(
        3,
        "0x28612210.0#30",
        10,
        Nearest,
        "0xe.a0E+268434935#10",
        Greater,
    );
    test(
        3,
        "0x28612211.0#30",
        10,
        Floor,
        "0x2.bdE+268434936#10",
        Less,
    );
    test(
        3,
        "0x28612211.0#30",
        10,
        Ceiling,
        "0x2.beE+268434936#10",
        Greater,
    );
    test(
        3,
        "0x28612211.0#30",
        10,
        Nearest,
        "0x2.beE+268434936#10",
        Greater,
    );
    // - the exponent is extremely close to 0
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Floor,
        "0x1.190E-200000000#10",
        Less,
    );
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Ceiling,
        "0x1.198E-200000000#10",
        Greater,
    );
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Down,
        "0x1.190E-200000000#10",
        Less,
    );
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Up,
        "0x1.198E-200000000#10",
        Greater,
    );
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Nearest,
        "0x1.190E-200000000#10",
        Less,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Floor,
        "-0x1.198E-200000000#10",
        Less,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Ceiling,
        "-0x1.190E-200000000#10",
        Greater,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Down,
        "-0x1.190E-200000000#10",
        Greater,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Up,
        "-0x1.198E-200000000#10",
        Less,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Nearest,
        "-0x1.190E-200000000#10",
        Greater,
    );
    test(
        18446744073709551615,
        "0x1.0E-200000000#1",
        10,
        Floor,
        "0x2.c5E-199999999#10",
        Less,
    );
    test(
        18446744073709551615,
        "0x1.0E-200000000#1",
        10,
        Ceiling,
        "0x2.c6E-199999999#10",
        Greater,
    );
    test(
        18446744073709551615,
        "0x1.0E-200000000#1",
        10,
        Nearest,
        "0x2.c6E-199999999#10",
        Greater,
    );
    // - the result underflows
    test(2, "0x1.0E-268435456#1", 10, Floor, "0x0.0", Less);
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Ceiling,
        "0x1.000E-268435456#10",
        Greater,
    );
    test(2, "0x1.0E-268435456#1", 10, Down, "0x0.0", Less);
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Up,
        "0x1.000E-268435456#10",
        Greater,
    );
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Nearest,
        "0x1.000E-268435456#10",
        Greater,
    );
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Floor,
        "-0x1.000E-268435456#10",
        Less,
    );
    test(2, "-0x1.0E-268435456#1", 10, Ceiling, "-0x0.0", Greater);
    test(2, "-0x1.0E-268435456#1", 10, Down, "-0x0.0", Greater);
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Up,
        "-0x1.000E-268435456#10",
        Less,
    );
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Nearest,
        "-0x1.000E-268435456#10",
        Less,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_1() {
    Float::unsigned_pow_x_minus_1_prec_round(3, Float::from_str("0.5").unwrap(), 0, Floor);
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_2() {
    Float::unsigned_pow_x_minus_1_prec_round(3, Float::from_str("0.5").unwrap(), 10, Exact);
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_3() {
    Float::unsigned_pow_x_minus_1_prec_round(9, Float::from_str("0.5").unwrap(), 0, Nearest);
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_4() {
    Float::unsigned_pow_x_minus_1_prec_round(0, Float::from_str("0.5").unwrap(), 0, Floor);
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_fail() {
    Float::unsigned_pow_x_minus_1_prec(3, Float::from_str("0.5").unwrap(), 0);
}

fn unsigned_pow_x_minus_1_prec_round_properties_helper(
    x: &Float,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) {
    let (y, o) = unsigned_pow_x_minus_1_prec_round_all(base, x, prec, rm);
    assert_rounding_ordering_consistent(&y, rm, o);
    if y.is_normal() {
        assert_eq!(y.get_prec(), Some(prec));
    }
    if !x.is_finite() || *x == 0u32 || base < 2 {
        assert_eq!(o, Equal);
        let p = Float::unsigned_pow_prec_ref(base, x, 1).0;
        if p.is_finite() {
            assert_eq!(y, p - Float::ONE);
        } else {
            assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&p));
        }
        return;
    }
    let (expected, expected_o) = expected_float(x, base, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&expected));
    assert_eq!(o, expected_o);
    if rm != Exact && o == Equal {
        let (y_alt, o_alt) = unsigned_pow_x_minus_1_prec_round_all(base, x, prec, Exact);
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, Equal);
    } else if o != Equal {
        assert_panic!(Float::unsigned_pow_x_minus_1_prec_round_ref(
            base, x, prec, Exact
        ));
    }
}

#[test]
fn unsigned_pow_x_minus_1_prec_round_properties() {
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().test_properties(
        |(x, base, prec, rm)| {
            unsigned_pow_x_minus_1_prec_round_properties_helper(&x, base, prec, rm);
        },
    );

    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_35().test_properties(
        |(x, base, prec, rm)| {
            unsigned_pow_x_minus_1_prec_round_properties_helper(&x, base, prec, rm);
        },
    );
}

#[test]
fn unsigned_pow_x_minus_1_prec_properties() {
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().test_properties(
        |(x, base, prec, _)| {
            unsigned_pow_x_minus_1_prec_round_all(base, &x, prec, Nearest);
        },
    );
}

fn unsigned_pow_x_minus_1_rational_prec_round_all(
    base: u64,
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = Float::unsigned_pow_x_minus_1_rational_prec_round(base, x.clone(), prec, rm);
    assert!(y.is_valid());
    let same = |(y_alt, o_alt): (Float, Ordering)| {
        assert!(y_alt.is_valid());
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    };
    same(Float::unsigned_pow_x_minus_1_rational_prec_round_ref(
        base, x, prec, rm,
    ));
    if rm == Nearest {
        same(Float::unsigned_pow_x_minus_1_rational_prec(
            base,
            x.clone(),
            prec,
        ));
        same(Float::unsigned_pow_x_minus_1_rational_prec_ref(
            base, x, prec,
        ));
    }
    (y, o)
}

#[test]
fn test_unsigned_pow_x_minus_1_rational() {
    let test = |base: u64, x: &str, prec: u64, rm, out: &str, out_hex: &str, o_out| {
        let x = Rational::from_str(x).unwrap();
        let (y, o) = unsigned_pow_x_minus_1_rational_prec_round_all(base, &x, prec, rm);
        assert_eq!(y.to_string(), out);
        assert_eq!(to_hex_string(&y), out_hex);
        assert_eq!(o, o_out);
    };
    // - the exponent is 0, or the base is 0 or 1
    test(0, "0", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "0", 10, Exact, "0.0", "0x0.0", Equal);
    test(2, "0", 10, Exact, "0.0", "0x0.0", Equal);
    test(3, "0", 10, Exact, "0.0", "0x0.0", Equal);
    test(0, "1/3", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(0, "2", 10, Exact, "-1.0000", "-0x1.000#10", Equal);
    test(0, "-1/3", 10, Exact, "Infinity", "Infinity", Equal);
    test(0, "-2", 10, Exact, "Infinity", "Infinity", Equal);
    test(0, "-1", 10, Exact, "Infinity", "Infinity", Equal);
    test(1, "1/3", 10, Exact, "0.0", "0x0.0", Equal);
    test(1, "-3", 10, Exact, "0.0", "0x0.0", Equal);
    // - the base is 2 or 10
    test(2, "1/3", 10, Floor, "0.25977", "0x0.428#10", Less);
    test(2, "1/3", 10, Ceiling, "0.26025", "0x0.42a#10", Greater);
    test(2, "1/3", 10, Nearest, "0.25977", "0x0.428#10", Less);
    test(
        2,
        "1/3",
        53,
        Floor,
        "0.25992104989487314",
        "0x0.428a2f98d728ac#53",
        Less,
    );
    test(
        2,
        "1/3",
        53,
        Ceiling,
        "0.25992104989487319",
        "0x0.428a2f98d728b0#53",
        Greater,
    );
    test(
        2,
        "1/3",
        53,
        Nearest,
        "0.25992104989487319",
        "0x0.428a2f98d728b0#53",
        Greater,
    );
    test(2, "-2/3", 10, Floor, "-0.37012", "-0x0.5ec#10", Less);
    test(2, "-2/3", 10, Ceiling, "-0.36963", "-0x0.5ea#10", Greater);
    test(2, "-2/3", 10, Nearest, "-0.37012", "-0x0.5ec#10", Less);
    test(
        2,
        "-2/3",
        53,
        Floor,
        "-0.37003947505256346",
        "-0x0.5ebae833946bac#53",
        Less,
    );
    test(
        2,
        "-2/3",
        53,
        Ceiling,
        "-0.37003947505256340",
        "-0x0.5ebae833946ba8#53",
        Greater,
    );
    test(
        2,
        "-2/3",
        53,
        Nearest,
        "-0.37003947505256340",
        "-0x0.5ebae833946ba8#53",
        Greater,
    );
    test(10, "1/3", 10, Floor, "1.1543", "0x1.278#10", Less);
    test(10, "1/3", 10, Ceiling, "1.1562", "0x1.280#10", Greater);
    test(10, "1/3", 10, Nearest, "1.1543", "0x1.278#10", Less);
    test(
        10,
        "1/3",
        53,
        Floor,
        "1.1544346900318836",
        "0x1.278908270e09d#53",
        Less,
    );
    test(
        10,
        "1/3",
        53,
        Ceiling,
        "1.1544346900318838",
        "0x1.278908270e09e#53",
        Greater,
    );
    test(
        10,
        "1/3",
        53,
        Nearest,
        "1.1544346900318838",
        "0x1.278908270e09e#53",
        Greater,
    );
    test(10, "-2/3", 10, Floor, "-0.78516", "-0x0.c90#10", Less);
    test(10, "-2/3", 10, Ceiling, "-0.78418", "-0x0.c8c#10", Greater);
    test(10, "-2/3", 10, Nearest, "-0.78418", "-0x0.c8c#10", Greater);
    test(
        10,
        "-2/3",
        53,
        Floor,
        "-0.78455653099681166",
        "-0x0.c8d8b2627e98a0#53",
        Less,
    );
    test(
        10,
        "-2/3",
        53,
        Ceiling,
        "-0.78455653099681155",
        "-0x0.c8d8b2627e9898#53",
        Greater,
    );
    test(
        10,
        "-2/3",
        53,
        Nearest,
        "-0.78455653099681166",
        "-0x0.c8d8b2627e98a0#53",
        Less,
    );
    // - the exponent is an integer
    test(3, "1", 1, Exact, "2.0", "0x2.0#1", Equal);
    test(3, "2", 1, Exact, "8.0", "0x8.0#1", Equal);
    test(3, "5", 7, Exact, "242.0", "0xf2.0#7", Equal);
    test(
        18446744073709551615,
        "2",
        128,
        Exact,
        "340282366920938463426481119284349108224.0",
        "0xfffffffffffffffe0000000000000000.0#128",
        Equal,
    );
    test(3, "5", 1, Floor, "1.3e2", "0x8.0E+1#1", Less);
    test(3, "5", 1, Ceiling, "2.6e2", "0x1.0E+2#1", Greater);
    test(3, "5", 1, Down, "1.3e2", "0x8.0E+1#1", Less);
    test(3, "5", 1, Up, "2.6e2", "0x1.0E+2#1", Greater);
    test(3, "5", 1, Nearest, "2.6e2", "0x1.0E+2#1", Greater);
    test(3, "5", 5, Floor, "240.0", "0xf0.0#5", Less);
    test(3, "5", 5, Ceiling, "248.0", "0xf8.0#5", Greater);
    test(3, "5", 5, Down, "240.0", "0xf0.0#5", Less);
    test(3, "5", 5, Up, "248.0", "0xf8.0#5", Greater);
    test(3, "5", 5, Nearest, "240.0", "0xf0.0#5", Less);
    test(3, "77", 10, Floor, "5.4727e36", "0x4.1eE+30#10", Less);
    test(3, "77", 10, Ceiling, "5.4831e36", "0x4.20E+30#10", Greater);
    test(3, "77", 10, Nearest, "5.4727e36", "0x4.1eE+30#10", Less);
    test(3, "-5", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(3, "-5", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(3, "-5", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test(3, "-5", 10, Floor, "-0.99609", "-0x0.ff0#10", Less);
    test(3, "-5", 10, Ceiling, "-0.99512", "-0x0.fec#10", Greater);
    test(3, "-5", 10, Nearest, "-0.99609", "-0x0.ff0#10", Less);
    test(
        3,
        "-5",
        53,
        Floor,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98#53",
        Less,
    );
    test(
        3,
        "-5",
        53,
        Ceiling,
        "-0.99588477366255135",
        "-0x0.fef24df5770b90#53",
        Greater,
    );
    test(
        3,
        "-5",
        53,
        Nearest,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98#53",
        Less,
    );
    test(
        3,
        "1000",
        53,
        Floor,
        "1.3220708194808065e477",
        "0x1.f2dd011353698E+396#53",
        Less,
    );
    test(
        3,
        "1000",
        53,
        Ceiling,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396#53",
        Greater,
    );
    test(
        3,
        "1000",
        53,
        Nearest,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396#53",
        Greater,
    );
    // - the exponent is not an integer
    test(3, "1/3", 1, Floor, "0.25", "0x0.4#1", Less);
    test(3, "1/3", 1, Ceiling, "0.50", "0x0.8#1", Greater);
    test(3, "1/3", 1, Nearest, "0.50", "0x0.8#1", Greater);
    test(3, "1/3", 10, Floor, "0.44189", "0x0.712#10", Less);
    test(3, "1/3", 10, Ceiling, "0.44238", "0x0.714#10", Greater);
    test(3, "1/3", 10, Nearest, "0.44238", "0x0.714#10", Greater);
    test(
        3,
        "1/3",
        53,
        Floor,
        "0.44224957030740836",
        "0x0.7137449123ef64#53",
        Less,
    );
    test(
        3,
        "1/3",
        53,
        Ceiling,
        "0.44224957030740841",
        "0x0.7137449123ef68#53",
        Greater,
    );
    test(
        3,
        "1/3",
        53,
        Nearest,
        "0.44224957030740836",
        "0x0.7137449123ef64#53",
        Less,
    );
    test(
        3,
        "1/3",
        100,
        Floor,
        "0.44224957030740838232163831077980",
        "0x0.7137449123ef65cdde7f16c568#100",
        Less,
    );
    test(
        3,
        "1/3",
        100,
        Ceiling,
        "0.44224957030740838232163831078020",
        "0x0.7137449123ef65cdde7f16c570#100",
        Greater,
    );
    test(
        3,
        "1/3",
        100,
        Nearest,
        "0.44224957030740838232163831078020",
        "0x0.7137449123ef65cdde7f16c570#100",
        Greater,
    );
    test(3, "22/7", 1, Floor, "16.0", "0x1.0E+1#1", Less);
    test(3, "22/7", 1, Ceiling, "32.0", "0x2.0E+1#1", Greater);
    test(3, "22/7", 1, Nearest, "32.0", "0x2.0E+1#1", Greater);
    test(3, "22/7", 10, Floor, "30.562", "0x1e.90#10", Less);
    test(3, "22/7", 10, Ceiling, "30.594", "0x1e.98#10", Greater);
    test(3, "22/7", 10, Nearest, "30.594", "0x1e.98#10", Greater);
    test(
        3,
        "22/7",
        53,
        Floor,
        "30.588131944484545",
        "0x1e.968fd0ab4b44#53",
        Less,
    );
    test(
        3,
        "22/7",
        53,
        Ceiling,
        "30.588131944484548",
        "0x1e.968fd0ab4b45#53",
        Greater,
    );
    test(
        3,
        "22/7",
        53,
        Nearest,
        "30.588131944484545",
        "0x1e.968fd0ab4b44#53",
        Less,
    );
    test(
        3,
        "22/7",
        100,
        Floor,
        "30.588131944484545934500344588860",
        "0x1e.968fd0ab4b4464f8f8806ce6#100",
        Less,
    );
    test(
        3,
        "22/7",
        100,
        Ceiling,
        "30.588131944484545934500344588885",
        "0x1e.968fd0ab4b4464f8f8806ce8#100",
        Greater,
    );
    test(
        3,
        "22/7",
        100,
        Nearest,
        "30.588131944484545934500344588860",
        "0x1e.968fd0ab4b4464f8f8806ce6#100",
        Less,
    );
    test(3, "-22/7", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(3, "-22/7", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(3, "-22/7", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test(3, "-22/7", 10, Floor, "-0.96875", "-0x0.f80#10", Less);
    test(3, "-22/7", 10, Ceiling, "-0.96777", "-0x0.f7c#10", Greater);
    test(3, "-22/7", 10, Nearest, "-0.96875", "-0x0.f80#10", Less);
    test(
        3,
        "-22/7",
        53,
        Floor,
        "-0.96834254074417958",
        "-0x0.f7e54bf7d26168#53",
        Less,
    );
    test(
        3,
        "-22/7",
        53,
        Ceiling,
        "-0.96834254074417947",
        "-0x0.f7e54bf7d26160#53",
        Greater,
    );
    test(
        3,
        "-22/7",
        53,
        Nearest,
        "-0.96834254074417958",
        "-0x0.f7e54bf7d26168#53",
        Less,
    );
    test(
        3,
        "-22/7",
        100,
        Floor,
        "-0.96834254074417954739625226204502",
        "-0x0.f7e54bf7d2616599ce6444189#100",
        Less,
    );
    test(
        3,
        "-22/7",
        100,
        Ceiling,
        "-0.96834254074417954739625226204423",
        "-0x0.f7e54bf7d2616599ce6444188#100",
        Greater,
    );
    test(
        3,
        "-22/7",
        100,
        Nearest,
        "-0.96834254074417954739625226204502",
        "-0x0.f7e54bf7d2616599ce6444189#100",
        Less,
    );
    test(6, "1/2", 1, Floor, "1.0", "0x1.0#1", Less);
    test(6, "1/2", 1, Ceiling, "2.0", "0x2.0#1", Greater);
    test(6, "1/2", 1, Nearest, "1.0", "0x1.0#1", Less);
    test(6, "1/2", 10, Floor, "1.4492", "0x1.730#10", Less);
    test(6, "1/2", 10, Ceiling, "1.4512", "0x1.738#10", Greater);
    test(6, "1/2", 10, Nearest, "1.4492", "0x1.730#10", Less);
    test(
        6,
        "1/2",
        53,
        Floor,
        "1.4494897427831779",
        "0x1.7311c2812425c#53",
        Less,
    );
    test(
        6,
        "1/2",
        53,
        Ceiling,
        "1.4494897427831781",
        "0x1.7311c2812425d#53",
        Greater,
    );
    test(
        6,
        "1/2",
        53,
        Nearest,
        "1.4494897427831781",
        "0x1.7311c2812425d#53",
        Greater,
    );
    test(
        6,
        "1/2",
        100,
        Floor,
        "1.4494897427831780981972840747049",
        "0x1.7311c2812425cfa0643228642#100",
        Less,
    );
    test(
        6,
        "1/2",
        100,
        Ceiling,
        "1.4494897427831780981972840747065",
        "0x1.7311c2812425cfa0643228644#100",
        Greater,
    );
    test(
        6,
        "1/2",
        100,
        Nearest,
        "1.4494897427831780981972840747065",
        "0x1.7311c2812425cfa0643228644#100",
        Greater,
    );
    test(
        18446744073709551615,
        "1/3",
        1,
        Floor,
        "2.1e6",
        "0x2.0E+5#1",
        Less,
    );
    test(
        18446744073709551615,
        "1/3",
        1,
        Ceiling,
        "4.2e6",
        "0x4.0E+5#1",
        Greater,
    );
    test(
        18446744073709551615,
        "1/3",
        1,
        Nearest,
        "2.1e6",
        "0x2.0E+5#1",
        Less,
    );
    test(
        18446744073709551615,
        "1/3",
        10,
        Floor,
        "2.6419e6",
        "0x2.85E+5#10",
        Less,
    );
    test(
        18446744073709551615,
        "1/3",
        10,
        Ceiling,
        "2.6460e6",
        "0x2.86E+5#10",
        Greater,
    );
    test(
        18446744073709551615,
        "1/3",
        10,
        Nearest,
        "2.6419e6",
        "0x2.85E+5#10",
        Less,
    );
    test(
        18446744073709551615,
        "1/3",
        53,
        Floor,
        "2642244.9496291326",
        "0x285144.f31ae514#53",
        Less,
    );
    test(
        18446744073709551615,
        "1/3",
        53,
        Ceiling,
        "2642244.9496291331",
        "0x285144.f31ae516#53",
        Greater,
    );
    test(
        18446744073709551615,
        "1/3",
        53,
        Nearest,
        "2642244.9496291331",
        "0x285144.f31ae516#53",
        Greater,
    );
    test(
        18446744073709551615,
        "1/3",
        100,
        Floor,
        "2642244.9496291330471901397794931",
        "0x285144.f31ae515c43a4aea3c58#100",
        Less,
    );
    test(
        18446744073709551615,
        "1/3",
        100,
        Ceiling,
        "2642244.9496291330471901397794964",
        "0x285144.f31ae515c43a4aea3c5c#100",
        Greater,
    );
    test(
        18446744073709551615,
        "1/3",
        100,
        Nearest,
        "2642244.9496291330471901397794931",
        "0x285144.f31ae515c43a4aea3c58#100",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        1,
        Floor,
        "-0.50",
        "-0x0.8#1",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        1,
        Ceiling,
        "-0.25",
        "-0x0.4#1",
        Greater,
    );
    test(
        18446744073709551615,
        "-1/100",
        1,
        Nearest,
        "-0.25",
        "-0x0.4#1",
        Greater,
    );
    test(
        18446744073709551615,
        "-1/100",
        10,
        Floor,
        "-0.35840",
        "-0x0.5bc#10",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        10,
        Ceiling,
        "-0.35791",
        "-0x0.5ba#10",
        Greater,
    );
    test(
        18446744073709551615,
        "-1/100",
        10,
        Nearest,
        "-0.35840",
        "-0x0.5bc#10",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        53,
        Floor,
        "-0.35828705121854793",
        "-0x0.5bb8b33f905e64#53",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        53,
        Ceiling,
        "-0.35828705121854787",
        "-0x0.5bb8b33f905e60#53",
        Greater,
    );
    test(
        18446744073709551615,
        "-1/100",
        53,
        Nearest,
        "-0.35828705121854793",
        "-0x0.5bb8b33f905e64#53",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        100,
        Floor,
        "-0.35828705121854790096173503693228",
        "-0x0.5bb8b33f905e6243ea9dec7878#100",
        Less,
    );
    test(
        18446744073709551615,
        "-1/100",
        100,
        Ceiling,
        "-0.35828705121854790096173503693189",
        "-0x0.5bb8b33f905e6243ea9dec7870#100",
        Greater,
    );
    test(
        18446744073709551615,
        "-1/100",
        100,
        Nearest,
        "-0.35828705121854790096173503693189",
        "-0x0.5bb8b33f905e6243ea9dec7870#100",
        Greater,
    );
    // - the exponent is close to 0
    test(
        3,
        "1/1000000000000000000000000000000",
        1,
        Floor,
        "7.9e-31",
        "0x1.0E-25#1",
        Less,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        1,
        Ceiling,
        "1.6e-30",
        "0x2.0E-25#1",
        Greater,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        1,
        Down,
        "7.9e-31",
        "0x1.0E-25#1",
        Less,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        1,
        Up,
        "1.6e-30",
        "0x2.0E-25#1",
        Greater,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        1,
        Nearest,
        "7.9e-31",
        "0x1.0E-25#1",
        Less,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        53,
        Floor,
        "1.0986122886681097e-30",
        "0x1.6485235ea9a16E-25#53",
        Less,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        53,
        Ceiling,
        "1.0986122886681099e-30",
        "0x1.6485235ea9a17E-25#53",
        Greater,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        53,
        Down,
        "1.0986122886681097e-30",
        "0x1.6485235ea9a16E-25#53",
        Less,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        53,
        Up,
        "1.0986122886681099e-30",
        "0x1.6485235ea9a17E-25#53",
        Greater,
    );
    test(
        3,
        "1/1000000000000000000000000000000",
        53,
        Nearest,
        "1.0986122886681097e-30",
        "0x1.6485235ea9a16E-25#53",
        Less,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Floor,
        "-1.6e-30",
        "-0x2.0E-25#1",
        Less,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Ceiling,
        "-7.9e-31",
        "-0x1.0E-25#1",
        Greater,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Down,
        "-7.9e-31",
        "-0x1.0E-25#1",
        Greater,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Up,
        "-1.6e-30",
        "-0x2.0E-25#1",
        Less,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Nearest,
        "-7.9e-31",
        "-0x1.0E-25#1",
        Greater,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Floor,
        "-1.0986122886681099e-30",
        "-0x1.6485235ea9a17E-25#53",
        Less,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Ceiling,
        "-1.0986122886681097e-30",
        "-0x1.6485235ea9a16E-25#53",
        Greater,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Down,
        "-1.0986122886681097e-30",
        "-0x1.6485235ea9a16E-25#53",
        Greater,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Up,
        "-1.0986122886681099e-30",
        "-0x1.6485235ea9a17E-25#53",
        Less,
    );
    test(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Nearest,
        "-1.0986122886681097e-30",
        "-0x1.6485235ea9a16E-25#53",
        Greater,
    );
    // - the result is close to -1
    test(3, "-301/3", 10, Floor, "-1.0000", "-0x1.000#10", Less);
    test(3, "-301/3", 10, Ceiling, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-301/3", 10, Down, "-0.99902", "-0x0.ffc#10", Greater);
    test(3, "-301/3", 10, Up, "-1.0000", "-0x1.000#10", Less);
    test(3, "-301/3", 10, Nearest, "-1.0000", "-0x1.000#10", Less);
    test(
        3,
        "-301/3",
        53,
        Floor,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        3,
        "-301/3",
        53,
        Ceiling,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8#53",
        Greater,
    );
    test(
        3,
        "-301/3",
        53,
        Down,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8#53",
        Greater,
    );
    test(
        3,
        "-301/3",
        53,
        Up,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        3,
        "-301/3",
        53,
        Nearest,
        "-1.0000000000000000",
        "-0x1.0000000000000#53",
        Less,
    );
    test(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Floor,
        "-1.0000",
        "-0x1.000#10",
        Less,
    );
    test(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Ceiling,
        "-0.99902",
        "-0x0.ffc#10",
        Greater,
    );
    test(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Down,
        "-0.99902",
        "-0x0.ffc#10",
        Greater,
    );
    test(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Up,
        "-1.0000",
        "-0x1.000#10",
        Less,
    );
    test(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Nearest,
        "-1.0000",
        "-0x1.000#10",
        Less,
    );
    // - the base is a power of a smaller number
    test(8, "1/3", 1, Exact, "1.0", "0x1.0#1", Equal);
    test(8, "-1/3", 1, Exact, "-0.50", "-0x0.8#1", Equal);
    test(8, "5/3", 5, Exact, "31.0", "0x1f.0#5", Equal);
    test(27, "2/3", 1, Exact, "8.0", "0x8.0#1", Equal);
    test(
        9223372036854775808,
        "1/63",
        1,
        Exact,
        "1.0",
        "0x1.0#1",
        Equal,
    );
    test(10000, "3/4", 10, Exact, "999.00", "0x3e7.0#10", Equal);
    test(8, "1/2", 1, Floor, "1.0", "0x1.0#1", Less);
    test(8, "1/2", 1, Ceiling, "2.0", "0x2.0#1", Greater);
    test(8, "1/2", 1, Nearest, "2.0", "0x2.0#1", Greater);
    test(8, "1/2", 10, Floor, "1.8281", "0x1.d40#10", Less);
    test(8, "1/2", 10, Ceiling, "1.8301", "0x1.d48#10", Greater);
    test(8, "1/2", 10, Nearest, "1.8281", "0x1.d40#10", Less);
    test(
        8,
        "1/2",
        53,
        Floor,
        "1.8284271247461901",
        "0x1.d413cccfe7799#53",
        Less,
    );
    test(
        8,
        "1/2",
        53,
        Ceiling,
        "1.8284271247461903",
        "0x1.d413cccfe779a#53",
        Greater,
    );
    test(
        8,
        "1/2",
        53,
        Nearest,
        "1.8284271247461901",
        "0x1.d413cccfe7799#53",
        Less,
    );
    test(27, "-1/3", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(27, "-1/3", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(27, "-1/3", 1, Nearest, "-0.50", "-0x0.8#1", Greater);
    test(27, "-1/3", 10, Floor, "-0.66699", "-0x0.aac#10", Less);
    test(27, "-1/3", 10, Ceiling, "-0.66602", "-0x0.aa8#10", Greater);
    test(27, "-1/3", 10, Nearest, "-0.66699", "-0x0.aac#10", Less);
    test(
        27,
        "-1/3",
        53,
        Floor,
        "-0.66666666666666674",
        "-0x0.aaaaaaaaaaaab0#53",
        Less,
    );
    test(
        27,
        "-1/3",
        53,
        Ceiling,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8#53",
        Greater,
    );
    test(
        27,
        "-1/3",
        53,
        Nearest,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8#53",
        Greater,
    );
    test(27, "1/2", 1, Floor, "4.0", "0x4.0#1", Less);
    test(27, "1/2", 1, Ceiling, "8.0", "0x8.0#1", Greater);
    test(27, "1/2", 1, Nearest, "4.0", "0x4.0#1", Less);
    test(27, "1/2", 10, Floor, "4.1953", "0x4.32#10", Less);
    test(27, "1/2", 10, Ceiling, "4.2031", "0x4.34#10", Greater);
    test(27, "1/2", 10, Nearest, "4.1953", "0x4.32#10", Less);
    test(
        27,
        "1/2",
        53,
        Floor,
        "4.1961524227066311",
        "0x4.32370b908e5fc#53",
        Less,
    );
    test(
        27,
        "1/2",
        53,
        Ceiling,
        "4.1961524227066320",
        "0x4.32370b908e600#53",
        Greater,
    );
    test(
        27,
        "1/2",
        53,
        Nearest,
        "4.1961524227066320",
        "0x4.32370b908e600#53",
        Greater,
    );
    test(100, "1/3", 1, Floor, "2.0", "0x2.0#1", Less);
    test(100, "1/3", 1, Ceiling, "4.0", "0x4.0#1", Greater);
    test(100, "1/3", 1, Nearest, "4.0", "0x4.0#1", Greater);
    test(100, "1/3", 10, Floor, "3.6406", "0x3.a4#10", Less);
    test(100, "1/3", 10, Ceiling, "3.6445", "0x3.a5#10", Greater);
    test(100, "1/3", 10, Nearest, "3.6406", "0x3.a4#10", Less);
    test(
        100,
        "1/3",
        53,
        Floor,
        "3.6415888336127789",
        "0x3.a43f2a71d87de#53",
        Less,
    );
    test(
        100,
        "1/3",
        53,
        Ceiling,
        "3.6415888336127793",
        "0x3.a43f2a71d87e0#53",
        Greater,
    );
    test(
        100,
        "1/3",
        53,
        Nearest,
        "3.6415888336127789",
        "0x3.a43f2a71d87de#53",
        Less,
    );
}

#[test]
fn test_unsigned_pow_x_minus_1_rational_extreme() {
    let test = |base: u64, exponent: i64, neg: bool, prec: u64, rm, out_hex: &str, o_out| {
        let x = Rational::power_of_2(exponent);
        let x = if neg { -x } else { x };
        let (y, o) = unsigned_pow_x_minus_1_rational_prec_round_all(base, &x, prec, rm);
        assert_eq!(to_hex_string(&y), out_hex);
        assert_eq!(o, o_out);
    };
    // - the exponent is too large to be a `Float`
    test(
        3,
        1100000000,
        false,
        10,
        Floor,
        "0x7.feE+268435455#10",
        Less,
    );
    test(3, 1100000000, false, 10, Ceiling, "Infinity", Greater);
    test(3, 1100000000, false, 10, Down, "0x7.feE+268435455#10", Less);
    test(3, 1100000000, false, 10, Up, "Infinity", Greater);
    test(3, 1100000000, false, 10, Nearest, "Infinity", Greater);
    test(3, 1100000000, true, 10, Floor, "-0x1.000#10", Less);
    test(3, 1100000000, true, 10, Ceiling, "-0x0.ffc#10", Greater);
    test(3, 1100000000, true, 10, Down, "-0x0.ffc#10", Greater);
    test(3, 1100000000, true, 10, Up, "-0x1.000#10", Less);
    test(3, 1100000000, true, 10, Nearest, "-0x1.000#10", Less);
    // - the exponent is extremely close to 0
    test(3, -1100000000, false, 10, Floor, "0x0.0", Less);
    test(
        3,
        -1100000000,
        false,
        10,
        Ceiling,
        "0x1.000E-268435456#10",
        Greater,
    );
    test(3, -1100000000, false, 10, Down, "0x0.0", Less);
    test(
        3,
        -1100000000,
        false,
        10,
        Up,
        "0x1.000E-268435456#10",
        Greater,
    );
    test(3, -1100000000, false, 10, Nearest, "0x0.0", Less);
    test(
        3,
        -1100000000,
        true,
        10,
        Floor,
        "-0x1.000E-268435456#10",
        Less,
    );
    test(3, -1100000000, true, 10, Ceiling, "-0x0.0", Greater);
    test(3, -1100000000, true, 10, Down, "-0x0.0", Greater);
    test(3, -1100000000, true, 10, Up, "-0x1.000E-268435456#10", Less);
    test(3, -1100000000, true, 10, Nearest, "-0x0.0", Greater);
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_1() {
    Float::unsigned_pow_x_minus_1_rational_prec_round(
        3,
        Rational::from_str("1/3").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_2() {
    Float::unsigned_pow_x_minus_1_rational_prec_round(
        3,
        Rational::from_str("1/3").unwrap(),
        10,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_3() {
    Float::unsigned_pow_x_minus_1_rational_prec_round(
        27,
        Rational::from_str("1/3").unwrap(),
        0,
        Nearest,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_4() {
    Float::unsigned_pow_x_minus_1_rational_prec_round(
        0,
        Rational::from_str("1/3").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_fail() {
    Float::unsigned_pow_x_minus_1_rational_prec(3, Rational::from_str("1/3").unwrap(), 0);
}

fn unsigned_pow_x_minus_1_rational_prec_round_properties_helper(
    x: &Rational,
    base: u64,
    prec: u64,
    rm: RoundingMode,
) {
    let (y, o) = unsigned_pow_x_minus_1_rational_prec_round_all(base, x, prec, rm);
    assert_rounding_ordering_consistent(&y, rm, o);
    if y.is_normal() {
        assert_eq!(y.get_prec(), Some(prec));
    }
    if base < 2 || *x == 0u32 {
        assert_eq!(o, Equal);
        let p = Float::unsigned_pow_rational_prec_ref(base, x, 1).0;
        if p.is_finite() {
            assert_eq!(y, p - Float::ONE);
        } else {
            assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&p));
        }
        return;
    }
    let (expected, expected_o) = expected_rational(x, base, prec, rm);
    assert_eq!(ComparableFloatRef(&y), ComparableFloatRef(&expected));
    assert_eq!(o, expected_o);
    if rm != Exact && o == Equal {
        let (y_alt, o_alt) = unsigned_pow_x_minus_1_rational_prec_round_all(base, x, prec, Exact);
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, Equal);
    } else if o != Equal {
        assert_panic!(Float::unsigned_pow_x_minus_1_rational_prec_round_ref(
            base, x, prec, Exact
        ));
    }
}

#[test]
fn unsigned_pow_x_minus_1_rational_prec_round_properties() {
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().test_properties(
        |(x, base, prec, rm)| {
            unsigned_pow_x_minus_1_rational_prec_round_properties_helper(&x, base, prec, rm);
        },
    );
}

#[test]
fn unsigned_pow_x_minus_1_rational_prec_properties() {
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().test_properties(
        |(x, base, prec, _)| {
            unsigned_pow_x_minus_1_rational_prec_round_all(base, &x, prec, Nearest);
        },
    );
}

#[test]
#[allow(clippy::type_repetition_in_bounds)]
fn test_primitive_float_unsigned_pow_x_minus_1() {
    fn test<T: PrimitiveFloat>(base: u64, x: T, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(
            NiceFloat(primitive_float_unsigned_pow_x_minus_1::<T>(base, x)),
            NiceFloat(out)
        );
    }
    test::<f32>(0, f32::NAN, f32::NAN);
    test::<f32>(0, f32::INFINITY, -1.0);
    test::<f32>(0, f32::NEGATIVE_INFINITY, f32::INFINITY);
    test::<f32>(0, 0.0, 0.0);
    test::<f32>(0, -0.0, -0.0);
    test::<f32>(0, 0.5, -1.0);
    test::<f32>(0, -1.0, f32::INFINITY);
    test::<f32>(0, 2.0, -1.0);
    test::<f32>(1, f32::NAN, 0.0);
    test::<f32>(1, f32::INFINITY, 0.0);
    test::<f32>(1, f32::NEGATIVE_INFINITY, 0.0);
    test::<f32>(1, 0.0, 0.0);
    test::<f32>(1, -0.0, -0.0);
    test::<f32>(1, 0.5, 0.0);
    test::<f32>(1, -1.0, 0.0);
    test::<f32>(1, 2.0, 0.0);
    test::<f32>(3, f32::NAN, f32::NAN);
    test::<f32>(3, f32::INFINITY, f32::INFINITY);
    test::<f32>(3, f32::NEGATIVE_INFINITY, -1.0);
    test::<f32>(3, 0.0, 0.0);
    test::<f32>(3, -0.0, -0.0);
    test::<f32>(3, 0.5, 0.73205084);
    test::<f32>(3, -1.0, -0.6666667);
    test::<f32>(3, 2.0, 8.0);
    test::<f32>(2, 0.5, 0.41421357);
    test::<f32>(10, 3.0, 999.0);
    test::<f32>(9, -0.5, -0.6666667);
    test::<f32>(18446744073709551615, 0.5, 4294967300.0);
    test::<f32>(3, 1.0e-20, 1.09861226e-20);
    test::<f32>(3, -1.0e-20, -1.09861226e-20);
    test::<f32>(3, 1000.0, f32::INFINITY);
    test::<f32>(3, -1000.0, -1.0);
    test::<f64>(0, f64::NAN, f64::NAN);
    test::<f64>(0, f64::INFINITY, -1.0);
    test::<f64>(0, f64::NEGATIVE_INFINITY, f64::INFINITY);
    test::<f64>(0, 0.0, 0.0);
    test::<f64>(0, -0.0, -0.0);
    test::<f64>(0, 0.5, -1.0);
    test::<f64>(0, -1.0, f64::INFINITY);
    test::<f64>(0, 2.0, -1.0);
    test::<f64>(1, f64::NAN, 0.0);
    test::<f64>(1, f64::INFINITY, 0.0);
    test::<f64>(1, f64::NEGATIVE_INFINITY, 0.0);
    test::<f64>(1, 0.0, 0.0);
    test::<f64>(1, -0.0, -0.0);
    test::<f64>(1, 0.5, 0.0);
    test::<f64>(1, -1.0, 0.0);
    test::<f64>(1, 2.0, 0.0);
    test::<f64>(3, f64::NAN, f64::NAN);
    test::<f64>(3, f64::INFINITY, f64::INFINITY);
    test::<f64>(3, f64::NEGATIVE_INFINITY, -1.0);
    test::<f64>(3, 0.0, 0.0);
    test::<f64>(3, -0.0, -0.0);
    test::<f64>(3, 0.5, 0.7320508075688773);
    test::<f64>(3, -1.0, -0.6666666666666666);
    test::<f64>(3, 2.0, 8.0);
    test::<f64>(2, 0.5, 0.41421356237309503);
    test::<f64>(10, 3.0, 999.0);
    test::<f64>(9, -0.5, -0.6666666666666666);
    test::<f64>(18446744073709551615, 0.5, 4294967295.0);
    test::<f64>(3, 1.0e-20, 1.0986122886681096e-20);
    test::<f64>(3, -1.0e-20, -1.0986122886681096e-20);
    test::<f64>(3, 1000.0, f64::INFINITY);
    test::<f64>(3, -1000.0, -1.0);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_unsigned_pow_x_minus_1_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_unsigned_pair_gen_var_4::<T, u64>().test_properties(|(x, base)| {
        let y = primitive_float_unsigned_pow_x_minus_1::<T>(base, x);
        // An overestimate or underestimate of 2^-200, relatively, can't affect a result that isn't
        // halfway between two primitive floats.
        let (z, o) = Float::unsigned_pow_x_minus_1_prec(base, Float::from(x), 200);
        if z.is_nan() {
            assert!(y.is_nan());
        } else if o != Equal {
            assert_eq!(NiceFloat(y), NiceFloat(T::rounding_from(&z, Nearest).0));
        }
    });
}

#[test]
fn primitive_float_unsigned_pow_x_minus_1_properties() {
    apply_fn_to_primitive_floats!(primitive_float_unsigned_pow_x_minus_1_properties_helper);
}

#[test]
#[allow(clippy::type_repetition_in_bounds)]
fn test_primitive_float_unsigned_pow_x_minus_1_rational() {
    fn test<T: PrimitiveFloat>(base: u64, x: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(
            NiceFloat(primitive_float_unsigned_pow_x_minus_1_rational::<T>(
                base,
                &Rational::from_str(x).unwrap()
            )),
            NiceFloat(out)
        );
    }
    test::<f32>(0, "0", 0.0);
    test::<f32>(0, "1/3", -1.0);
    test::<f32>(0, "-1/2", f32::INFINITY);
    test::<f32>(0, "2", -1.0);
    test::<f32>(1, "0", 0.0);
    test::<f32>(1, "1/3", 0.0);
    test::<f32>(1, "-1/2", 0.0);
    test::<f32>(1, "2", 0.0);
    test::<f32>(3, "0", 0.0);
    test::<f32>(3, "1/3", 0.44224957);
    test::<f32>(3, "-1/2", -0.42264974);
    test::<f32>(3, "2", 8.0);
    test::<f32>(8, "1/3", 1.0);
    test::<f32>(18446744073709551615, "1/2", 4294967300.0);
    test::<f32>(3, "1/1000000000000", 1.0986123e-12);
    test::<f32>(3, "1000", f32::INFINITY);
    test::<f32>(3, "-1000", -1.0);
    test::<f64>(0, "0", 0.0);
    test::<f64>(0, "1/3", -1.0);
    test::<f64>(0, "-1/2", f64::INFINITY);
    test::<f64>(0, "2", -1.0);
    test::<f64>(1, "0", 0.0);
    test::<f64>(1, "1/3", 0.0);
    test::<f64>(1, "-1/2", 0.0);
    test::<f64>(1, "2", 0.0);
    test::<f64>(3, "0", 0.0);
    test::<f64>(3, "1/3", 0.44224957030740836);
    test::<f64>(3, "-1/2", -0.4226497308103742);
    test::<f64>(3, "2", 8.0);
    test::<f64>(8, "1/3", 1.0);
    test::<f64>(18446744073709551615, "1/2", 4294967295.0);
    test::<f64>(3, "1/1000000000000", 1.0986122886687131e-12);
    test::<f64>(3, "1000", f64::INFINITY);
    test::<f64>(3, "-1000", -1.0);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_unsigned_pow_x_minus_1_rational_properties_helper<T: PrimitiveFloat>()
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    rational_unsigned_pair_gen_var_1::<u64>().test_properties(|(x, base)| {
        let y = primitive_float_unsigned_pow_x_minus_1_rational::<T>(base, &x);
        // An overestimate or underestimate of 2^-200, relatively, can't affect a result that isn't
        // halfway between two primitive floats.
        let (z, o) = Float::unsigned_pow_x_minus_1_rational_prec(base, x, 200);
        if z.is_nan() {
            assert!(y.is_nan());
        } else if o != Equal {
            assert_eq!(NiceFloat(y), NiceFloat(T::rounding_from(&z, Nearest).0));
        }
    });
}

#[test]
fn primitive_float_unsigned_pow_x_minus_1_rational_properties() {
    apply_fn_to_primitive_floats!(
        primitive_float_unsigned_pow_x_minus_1_rational_properties_helper
    );
}

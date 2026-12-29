// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::cmp::Ordering::{self, *};
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::*;
use malachite_float::test_util::common::parse_hex_string;
use malachite_float::test_util::generators::exhaustive::big_exponent_float_pow_exponent_is_moderate;
use malachite_float::test_util::generators::{
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34,
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17,
};
use malachite_float::{BigExponentFloat, Float};
use malachite_q::Rational;

fn float_result_comparable(x: &Float, o: Ordering) -> bool {
    x.get_exponent().map_or_else(
        || !x.is_infinite() && (!x.is_zero() || o == Equal),
        |e| e > Float::MIN_EXPONENT + 1 && e < Float::MAX_EXPONENT - 1,
    )
}

fn unsigned_pow_x_minus_1_prec_round_all(
    base: u64,
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::unsigned_pow_x_minus_1_prec_round(base, x.clone(), prec, rm);
    assert!(y.is_valid());
    let same = |(y_alt, o_alt): (BigExponentFloat, Ordering)| {
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    };
    same(BigExponentFloat::unsigned_pow_x_minus_1_prec_round_ref(
        base, x, prec, rm,
    ));
    if rm == Nearest {
        same(BigExponentFloat::unsigned_pow_x_minus_1_prec(
            base,
            x.clone(),
            prec,
        ));
        same(BigExponentFloat::unsigned_pow_x_minus_1_prec_ref(
            base, x, prec,
        ));
    }
    (y, o)
}

#[test]
fn test_unsigned_pow_x_minus_1() {
    let check = |base: u64, x: &str, prec: u64, rm, out: &str, out_hex: &str, o_out| {
        let x = BigExponentFloat::from_str(x).unwrap();
        let (y, o) = unsigned_pow_x_minus_1_prec_round_all(base, &x, prec, rm);
        assert_eq!(y.to_string(), out);
        assert_eq!(format!("{y:#x}"), out_hex);
        assert_eq!(o, o_out);
    };
    // - special values
    check(0, "NaN", 10, Exact, "NaN", "NaN", Equal);
    check(0, "Infinity", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(0, "-Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    check(0, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(0, "-0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "NaN", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "Infinity", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "-Infinity", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "-0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(2, "NaN", 10, Exact, "NaN", "NaN", Equal);
    check(2, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    check(2, "-Infinity", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(2, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(2, "-0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(3, "NaN", 10, Exact, "NaN", "NaN", Equal);
    check(3, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    check(3, "-Infinity", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(3, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(3, "-0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(4, "NaN", 10, Exact, "NaN", "NaN", Equal);
    check(4, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    check(4, "-Infinity", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(4, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(4, "-0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(10, "NaN", 10, Exact, "NaN", "NaN", Equal);
    check(10, "Infinity", 10, Exact, "Infinity", "Infinity", Equal);
    check(10, "-Infinity", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(10, "0.0", 10, Exact, "0.0", "0x0.0", Equal);
    check(10, "-0.0", 10, Exact, "0.0", "0x0.0", Equal);
    // - the base is 0 or 1
    check(0, "0.5", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(0, "2.0", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(0, "-0.5", 10, Exact, "Infinity", "Infinity", Equal);
    check(0, "-2.0", 10, Exact, "Infinity", "Infinity", Equal);
    check(0, "-1.0", 10, Exact, "NaN", "NaN", Equal);
    check(0, "-3.0", 10, Exact, "NaN", "NaN", Equal);
    check(1, "0.5", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "-3.0", 10, Exact, "0.0", "0x0.0", Equal);
    // - the base is 2 or 10
    check(2, "0.5", 10, Floor, "0.414", "0x0.6a", Less);
    check(2, "0.5", 10, Ceiling, "0.41455", "0x0.6a2", Greater);
    check(2, "0.5", 10, Nearest, "0.414", "0x0.6a", Less);
    check(
        2,
        "0.5",
        53,
        Floor,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8",
        Less,
    );
    check(
        2,
        "0.5",
        53,
        Ceiling,
        "0.41421356237309509",
        "0x0.6a09e667f3bccc",
        Greater,
    );
    check(
        2,
        "0.5",
        53,
        Nearest,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8",
        Less,
    );
    check(2, "-1.5", 10, Floor, "-0.6465", "-0x0.a58", Less);
    check(2, "-1.5", 10, Ceiling, "-0.64551", "-0x0.a54", Greater);
    check(2, "-1.5", 10, Nearest, "-0.6465", "-0x0.a58", Less);
    check(
        2,
        "-1.5",
        53,
        Floor,
        "-0.64644660940672627",
        "-0x0.a57d86660310d",
        Less,
    );
    check(
        2,
        "-1.5",
        53,
        Ceiling,
        "-0.64644660940672616",
        "-0x0.a57d86660310c8",
        Greater,
    );
    check(
        2,
        "-1.5",
        53,
        Nearest,
        "-0.64644660940672627",
        "-0x0.a57d86660310d",
        Less,
    );
    check(10, "0.5", 10, Floor, "2.1602", "0x2.29", Less);
    check(10, "0.5", 10, Ceiling, "2.164", "0x2.2a", Greater);
    check(10, "0.5", 10, Nearest, "2.164", "0x2.2a", Greater);
    check(
        10,
        "0.5",
        53,
        Floor,
        "2.1622776601683791",
        "0x2.298b075b4b6a4",
        Less,
    );
    check(
        10,
        "0.5",
        53,
        Ceiling,
        "2.1622776601683795",
        "0x2.298b075b4b6a6",
        Greater,
    );
    check(
        10,
        "0.5",
        53,
        Nearest,
        "2.1622776601683795",
        "0x2.298b075b4b6a6",
        Greater,
    );
    check(10, "-3.0", 10, Floor, "-0.99902", "-0x0.ffc", Less);
    check(10, "-3.0", 10, Ceiling, "-0.9980", "-0x0.ff8", Greater);
    check(10, "-3.0", 10, Nearest, "-0.99902", "-0x0.ffc", Less);
    check(
        10,
        "-3.0",
        53,
        Floor,
        "-0.99900000000000011",
        "-0x0.ffbe76c8b4396",
        Less,
    );
    check(
        10,
        "-3.0",
        53,
        Ceiling,
        "-0.99900000000000000",
        "-0x0.ffbe76c8b43958",
        Greater,
    );
    check(
        10,
        "-3.0",
        53,
        Nearest,
        "-0.99900000000000000",
        "-0x0.ffbe76c8b43958",
        Greater,
    );
    check(2, "10.0", 10, Exact, "1023.0", "0x3ff.0", Equal);
    check(10, "3.0", 10, Exact, "999.00", "0x3e7.0", Equal);
    // - the exponent is a small nonnegative integer
    check(3, "1.0", 1, Exact, "2.0", "0x2.0", Equal);
    check(3, "2.0", 1, Exact, "8.0", "0x8.0", Equal);
    check(3, "5.0", 7, Exact, "242.0", "0xf2.0", Equal);
    check(7, "2.0", 2, Exact, "48.0", "0x3.0E+1", Equal);
    check(
        18446744073709551615,
        "1.0",
        64,
        Exact,
        "18446744073709551614.0",
        "0xfffffffffffffffe.0",
        Equal,
    );
    check(
        18446744073709551615,
        "2.0",
        128,
        Exact,
        "3.4028236692093846343e38",
        "0xf.ffffffffffffffeE+31",
        Equal,
    );
    check(3, "5.0", 1, Floor, "1.3e2", "0x8.0E+1", Less);
    check(3, "5.0", 1, Ceiling, "2.6e2", "0x1.0E+2", Greater);
    check(3, "5.0", 1, Down, "1.3e2", "0x8.0E+1", Less);
    check(3, "5.0", 1, Up, "2.6e2", "0x1.0E+2", Greater);
    check(3, "5.0", 1, Nearest, "2.6e2", "0x1.0E+2", Greater);
    check(3, "5.0", 5, Floor, "240.0", "0xf.0E+1", Less);
    check(3, "5.0", 5, Ceiling, "248.0", "0xf8.0", Greater);
    check(3, "5.0", 5, Down, "240.0", "0xf.0E+1", Less);
    check(3, "5.0", 5, Up, "248.0", "0xf8.0", Greater);
    check(3, "5.0", 5, Nearest, "240.0", "0xf.0E+1", Less);
    check(
        18446744073709551615,
        "2.0",
        10,
        Floor,
        "3.3995e38",
        "0xf.fcE+31",
        Less,
    );
    check(
        18446744073709551615,
        "2.0",
        10,
        Ceiling,
        "3.4e38",
        "0x1.0E+32",
        Greater,
    );
    check(
        18446744073709551615,
        "2.0",
        10,
        Down,
        "3.3995e38",
        "0xf.fcE+31",
        Less,
    );
    check(
        18446744073709551615,
        "2.0",
        10,
        Up,
        "3.4e38",
        "0x1.0E+32",
        Greater,
    );
    check(
        18446744073709551615,
        "2.0",
        10,
        Nearest,
        "3.4e38",
        "0x1.0E+32",
        Greater,
    );
    check(3, "76.0", 10, Floor, "1.822e36", "0x1.5fE+30", Less);
    check(3, "76.0", 10, Ceiling, "1.8251e36", "0x1.5f8E+30", Greater);
    check(3, "76.0", 10, Nearest, "1.8251e36", "0x1.5f8E+30", Greater);
    // - the exponent is a larger integer
    check(3, "77.0", 10, Floor, "5.4727e36", "0x4.1eE+30", Less);
    check(3, "77.0", 10, Ceiling, "5.48e36", "0x4.2E+30", Greater);
    check(3, "77.0", 10, Nearest, "5.4727e36", "0x4.1eE+30", Less);
    check(3, "1000.0", 10, Floor, "1.3211e477", "0x1.f28E+396", Less);
    check(
        3,
        "1000.0",
        10,
        Ceiling,
        "1.322e477",
        "0x1.f3E+396",
        Greater,
    );
    check(
        3,
        "1000.0",
        10,
        Nearest,
        "1.322e477",
        "0x1.f3E+396",
        Greater,
    );
    check(
        3,
        "1000.0",
        53,
        Floor,
        "1.3220708194808065e477",
        "0x1.f2dd011353698E+396",
        Less,
    );
    check(
        3,
        "1000.0",
        53,
        Ceiling,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396",
        Greater,
    );
    check(
        3,
        "1000.0",
        53,
        Nearest,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396",
        Greater,
    );
    // - the exponent is a negative integer
    check(3, "-1.0", 1, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-1.0", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(3, "-1.0", 1, Nearest, "-0.50", "-0x0.8", Greater);
    check(3, "-1.0", 10, Floor, "-0.66699", "-0x0.aac", Less);
    check(3, "-1.0", 10, Ceiling, "-0.6660", "-0x0.aa8", Greater);
    check(3, "-1.0", 10, Nearest, "-0.66699", "-0x0.aac", Less);
    check(
        3,
        "-1.0",
        53,
        Floor,
        "-0.66666666666666674",
        "-0x0.aaaaaaaaaaaab",
        Less,
    );
    check(
        3,
        "-1.0",
        53,
        Ceiling,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8",
        Greater,
    );
    check(
        3,
        "-1.0",
        53,
        Nearest,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8",
        Greater,
    );
    check(3, "-5.0", 1, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-5.0", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(3, "-5.0", 1, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-5.0", 10, Floor, "-0.9961", "-0x0.ff", Less);
    check(3, "-5.0", 10, Ceiling, "-0.99512", "-0x0.fec", Greater);
    check(3, "-5.0", 10, Nearest, "-0.9961", "-0x0.ff", Less);
    check(
        3,
        "-5.0",
        53,
        Floor,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98",
        Less,
    );
    check(
        3,
        "-5.0",
        53,
        Ceiling,
        "-0.99588477366255135",
        "-0x0.fef24df5770b9",
        Greater,
    );
    check(
        3,
        "-5.0",
        53,
        Nearest,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98",
        Less,
    );
    check(
        18446744073709551615,
        "-1.0",
        1,
        Floor,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        18446744073709551615,
        "-1.0",
        1,
        Ceiling,
        "-0.50",
        "-0x0.8",
        Greater,
    );
    check(
        18446744073709551615,
        "-1.0",
        1,
        Nearest,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        18446744073709551615,
        "-1.0",
        10,
        Floor,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        18446744073709551615,
        "-1.0",
        10,
        Ceiling,
        "-0.99902",
        "-0x0.ffc",
        Greater,
    );
    check(
        18446744073709551615,
        "-1.0",
        10,
        Nearest,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        18446744073709551615,
        "-1.0",
        53,
        Floor,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        18446744073709551615,
        "-1.0",
        53,
        Ceiling,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8",
        Greater,
    );
    check(
        18446744073709551615,
        "-1.0",
        53,
        Nearest,
        "-1.0",
        "-0x1.0",
        Less,
    );
    // - the exponent is not an integer
    check(3, "0.5", 1, Floor, "0.50", "0x0.8", Less);
    check(3, "0.5", 1, Ceiling, "1.0", "0x1.0", Greater);
    check(3, "0.5", 1, Nearest, "0.50", "0x0.8", Less);
    check(3, "0.5", 10, Floor, "0.73145", "0x0.bb4", Less);
    check(3, "0.5", 10, Ceiling, "0.7324", "0x0.bb8", Greater);
    check(3, "0.5", 10, Nearest, "0.7324", "0x0.bb8", Greater);
    check(
        3,
        "0.5",
        53,
        Floor,
        "0.73205080756887719",
        "0x0.bb67ae8584caa",
        Less,
    );
    check(
        3,
        "0.5",
        53,
        Ceiling,
        "0.73205080756887730",
        "0x0.bb67ae8584caa8",
        Greater,
    );
    check(
        3,
        "0.5",
        53,
        Nearest,
        "0.73205080756887730",
        "0x0.bb67ae8584caa8",
        Greater,
    );
    check(
        3,
        "0.5",
        100,
        Floor,
        "0.73205080756887729352744634150544",
        "0x0.bb67ae8584caa73b25742d707",
        Less,
    );
    check(
        3,
        "0.5",
        100,
        Ceiling,
        "0.7320508075688772935274463415062",
        "0x0.bb67ae8584caa73b25742d708",
        Greater,
    );
    check(
        3,
        "0.5",
        100,
        Nearest,
        "0.7320508075688772935274463415062",
        "0x0.bb67ae8584caa73b25742d708",
        Greater,
    );
    check(3, "2.5", 1, Floor, "8.0", "0x8.0", Less);
    check(3, "2.5", 1, Ceiling, "16.0", "0x1.0E+1", Greater);
    check(3, "2.5", 1, Nearest, "16.0", "0x1.0E+1", Greater);
    check(3, "2.5", 10, Floor, "14.578", "0xe.94", Less);
    check(3, "2.5", 10, Ceiling, "14.59", "0xe.98", Greater);
    check(3, "2.5", 10, Nearest, "14.59", "0xe.98", Greater);
    check(
        3,
        "2.5",
        53,
        Floor,
        "14.588457268119894",
        "0xe.96a522b1ab1f8",
        Less,
    );
    check(
        3,
        "2.5",
        53,
        Ceiling,
        "14.58845726811990",
        "0xe.96a522b1ab2",
        Greater,
    );
    check(
        3,
        "2.5",
        53,
        Nearest,
        "14.58845726811990",
        "0xe.96a522b1ab2",
        Greater,
    );
    check(
        3,
        "2.5",
        100,
        Floor,
        "14.58845726811989564174701707355",
        "0xe.96a522b1ab1fe114511598f4",
        Less,
    );
    check(
        3,
        "2.5",
        100,
        Ceiling,
        "14.588457268119895641747017073562",
        "0xe.96a522b1ab1fe114511598f5",
        Greater,
    );
    check(
        3,
        "2.5",
        100,
        Nearest,
        "14.58845726811989564174701707355",
        "0xe.96a522b1ab1fe114511598f4",
        Less,
    );
    check(3, "-2.5", 1, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-2.5", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(3, "-2.5", 1, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-2.5", 10, Floor, "-0.93652", "-0x0.efc", Less);
    check(3, "-2.5", 10, Ceiling, "-0.9355", "-0x0.ef8", Greater);
    check(3, "-2.5", 10, Nearest, "-0.9355", "-0x0.ef8", Greater);
    check(
        3,
        "-2.5",
        53,
        Floor,
        "-0.93584997009004167",
        "-0x0.ef93dd177fd298",
        Less,
    );
    check(
        3,
        "-2.5",
        53,
        Ceiling,
        "-0.93584997009004156",
        "-0x0.ef93dd177fd29",
        Greater,
    );
    check(
        3,
        "-2.5",
        53,
        Nearest,
        "-0.93584997009004156",
        "-0x0.ef93dd177fd29",
        Greater,
    );
    check(
        3,
        "-2.5",
        100,
        Floor,
        "-0.9358499700900415817212056910555",
        "-0x0.ef93dd177fd291828cd5c56da",
        Less,
    );
    check(
        3,
        "-2.5",
        100,
        Ceiling,
        "-0.93584997009004158172120569105471",
        "-0x0.ef93dd177fd291828cd5c56d9",
        Greater,
    );
    check(
        3,
        "-2.5",
        100,
        Nearest,
        "-0.9358499700900415817212056910555",
        "-0x0.ef93dd177fd291828cd5c56da",
        Less,
    );
    check(6, "0.75", 1, Floor, "2.0", "0x2.0", Less);
    check(6, "0.75", 1, Ceiling, "4.0", "0x4.0", Greater);
    check(6, "0.75", 1, Nearest, "2.0", "0x2.0", Less);
    check(6, "0.75", 10, Floor, "2.8320", "0x2.d5", Less);
    check(6, "0.75", 10, Ceiling, "2.836", "0x2.d6", Greater);
    check(6, "0.75", 10, Nearest, "2.8320", "0x2.d5", Less);
    check(
        6,
        "0.75",
        53,
        Floor,
        "2.8336586254776348",
        "0x2.d56aa6d4746ac",
        Less,
    );
    check(
        6,
        "0.75",
        53,
        Ceiling,
        "2.8336586254776353",
        "0x2.d56aa6d4746ae",
        Greater,
    );
    check(
        6,
        "0.75",
        53,
        Nearest,
        "2.8336586254776348",
        "0x2.d56aa6d4746ac",
        Less,
    );
    check(
        6,
        "0.75",
        100,
        Floor,
        "2.8336586254776348551320958309619",
        "0x2.d56aa6d4746ac376ddbf15eb4",
        Less,
    );
    check(
        6,
        "0.75",
        100,
        Ceiling,
        "2.833658625477634855132095830965",
        "0x2.d56aa6d4746ac376ddbf15eb8",
        Greater,
    );
    check(
        6,
        "0.75",
        100,
        Nearest,
        "2.8336586254776348551320958309619",
        "0x2.d56aa6d4746ac376ddbf15eb4",
        Less,
    );
    check(1000000007, "-0.25", 1, Floor, "-1.0", "-0x1.0", Less);
    check(1000000007, "-0.25", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(1000000007, "-0.25", 1, Nearest, "-1.0", "-0x1.0", Less);
    check(1000000007, "-0.25", 10, Floor, "-0.99512", "-0x0.fec", Less);
    check(
        1000000007, "-0.25", 10, Ceiling, "-0.9941", "-0x0.fe8", Greater,
    );
    check(
        1000000007, "-0.25", 10, Nearest, "-0.9941", "-0x0.fe8", Greater,
    );
    check(
        1000000007,
        "-0.25",
        53,
        Floor,
        "-0.99437658675793750",
        "-0x0.fe8f76c808901",
        Less,
    );
    check(
        1000000007,
        "-0.25",
        53,
        Ceiling,
        "-0.99437658675793739",
        "-0x0.fe8f76c8089008",
        Greater,
    );
    check(
        1000000007,
        "-0.25",
        53,
        Nearest,
        "-0.99437658675793750",
        "-0x0.fe8f76c808901",
        Less,
    );
    check(
        1000000007,
        "-0.25",
        100,
        Floor,
        "-0.9943765867579374823438273410258",
        "-0x0.fe8f76c808900eec2d5cd751c",
        Less,
    );
    check(
        1000000007,
        "-0.25",
        100,
        Ceiling,
        "-0.99437658675793748234382734102497",
        "-0x0.fe8f76c808900eec2d5cd751b",
        Greater,
    );
    check(
        1000000007,
        "-0.25",
        100,
        Nearest,
        "-0.99437658675793748234382734102497",
        "-0x0.fe8f76c808900eec2d5cd751b",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        1,
        Floor,
        "2.1e9",
        "0x8.0E+7",
        Less,
    );
    check(
        18446744073709551615,
        "0.5",
        1,
        Ceiling,
        "4.3e9",
        "0x1.0E+8",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        1,
        Nearest,
        "4.3e9",
        "0x1.0E+8",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        10,
        Floor,
        "4.2908e9",
        "0xf.fcE+7",
        Less,
    );
    check(
        18446744073709551615,
        "0.5",
        10,
        Ceiling,
        "4.3e9",
        "0x1.0E+8",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        10,
        Nearest,
        "4.3e9",
        "0x1.0E+8",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        53,
        Floor,
        "4294967294.9999995",
        "0xfffffffe.fffff8",
        Less,
    );
    check(
        18446744073709551615,
        "0.5",
        53,
        Ceiling,
        "4294967295.0",
        "0xffffffff.0",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        53,
        Nearest,
        "4294967295.0",
        "0xffffffff.0",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        100,
        Floor,
        "4294967294.9999999998835846781697",
        "0xfffffffe.ffffffff7ffffffff",
        Less,
    );
    check(
        18446744073709551615,
        "0.5",
        100,
        Ceiling,
        "4294967294.99999999988",
        "0xfffffffe.ffffffff8",
        Greater,
    );
    check(
        18446744073709551615,
        "0.5",
        100,
        Nearest,
        "4294967294.99999999988",
        "0xfffffffe.ffffffff8",
        Greater,
    );
    check(
        18446744073709551615,
        "-0.03125",
        1,
        Floor,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        18446744073709551615,
        "-0.03125",
        1,
        Ceiling,
        "-0.50",
        "-0x0.8",
        Greater,
    );
    check(
        18446744073709551615,
        "-0.03125",
        1,
        Nearest,
        "-0.50",
        "-0x0.8",
        Greater,
    );
    check(
        18446744073709551615,
        "-0.03125",
        10,
        Floor,
        "-0.75",
        "-0x0.c",
        Less,
    );
    check(
        18446744073709551615,
        "-0.03125",
        10,
        Ceiling,
        "-0.74902",
        "-0x0.bfc",
        Greater,
    );
    check(
        18446744073709551615,
        "-0.03125",
        10,
        Nearest,
        "-0.75",
        "-0x0.c",
        Less,
    );
    check(
        18446744073709551615,
        "-0.03125",
        53,
        Floor,
        "-0.75",
        "-0x0.c",
        Less,
    );
    check(
        18446744073709551615,
        "-0.03125",
        53,
        Ceiling,
        "-0.74999999999999989",
        "-0x0.bffffffffffff8",
        Greater,
    );
    check(
        18446744073709551615,
        "-0.03125",
        53,
        Nearest,
        "-0.75",
        "-0x0.c",
        Less,
    );
    check(
        18446744073709551615,
        "-0.03125",
        100,
        Floor,
        "-0.74999999999999999999958",
        "-0x0.bffffffffffffffffe",
        Less,
    );
    check(
        18446744073709551615,
        "-0.03125",
        100,
        Ceiling,
        "-0.74999999999999999999957648352558",
        "-0x0.bffffffffffffffffdfffffff",
        Greater,
    );
    check(
        18446744073709551615,
        "-0.03125",
        100,
        Nearest,
        "-0.74999999999999999999958",
        "-0x0.bffffffffffffffffe",
        Less,
    );
    // - the exponent is close to 0
    check(3, "1.0e-30", 1, Floor, "7.9e-31", "0x1.0E-25", Less);
    check(3, "1.0e-30", 1, Ceiling, "1.6e-30", "0x2.0E-25", Greater);
    check(3, "1.0e-30", 1, Down, "7.9e-31", "0x1.0E-25", Less);
    check(3, "1.0e-30", 1, Up, "1.6e-30", "0x2.0E-25", Greater);
    check(3, "1.0e-30", 1, Nearest, "7.9e-31", "0x1.0E-25", Less);
    check(
        3,
        "1.0e-30",
        53,
        Floor,
        "1.0968567976027789e-30",
        "0x1.63f34c342f7d9E-25",
        Less,
    );
    check(
        3,
        "1.0e-30",
        53,
        Ceiling,
        "1.0968567976027791e-30",
        "0x1.63f34c342f7daE-25",
        Greater,
    );
    check(
        3,
        "1.0e-30",
        53,
        Down,
        "1.0968567976027789e-30",
        "0x1.63f34c342f7d9E-25",
        Less,
    );
    check(
        3,
        "1.0e-30",
        53,
        Up,
        "1.0968567976027791e-30",
        "0x1.63f34c342f7daE-25",
        Greater,
    );
    check(
        3,
        "1.0e-30",
        53,
        Nearest,
        "1.0968567976027789e-30",
        "0x1.63f34c342f7d9E-25",
        Less,
    );
    check(3, "-1.0e-30", 1, Floor, "-1.6e-30", "-0x2.0E-25", Less);
    check(3, "-1.0e-30", 1, Ceiling, "-7.9e-31", "-0x1.0E-25", Greater);
    check(3, "-1.0e-30", 1, Down, "-7.9e-31", "-0x1.0E-25", Greater);
    check(3, "-1.0e-30", 1, Up, "-1.6e-30", "-0x2.0E-25", Less);
    check(3, "-1.0e-30", 1, Nearest, "-7.9e-31", "-0x1.0E-25", Greater);
    check(
        3,
        "-1.0e-30",
        53,
        Floor,
        "-1.0968567976027791e-30",
        "-0x1.63f34c342f7daE-25",
        Less,
    );
    check(
        3,
        "-1.0e-30",
        53,
        Ceiling,
        "-1.0968567976027789e-30",
        "-0x1.63f34c342f7d9E-25",
        Greater,
    );
    check(
        3,
        "-1.0e-30",
        53,
        Down,
        "-1.0968567976027789e-30",
        "-0x1.63f34c342f7d9E-25",
        Greater,
    );
    check(
        3,
        "-1.0e-30",
        53,
        Up,
        "-1.0968567976027791e-30",
        "-0x1.63f34c342f7daE-25",
        Less,
    );
    check(
        3,
        "-1.0e-30",
        53,
        Nearest,
        "-1.0968567976027789e-30",
        "-0x1.63f34c342f7d9E-25",
        Greater,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        1,
        Floor,
        "2.5e-29",
        "0x2.0E-24",
        Less,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        1,
        Ceiling,
        "5.0e-29",
        "0x4.0E-24",
        Greater,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        1,
        Down,
        "2.5e-29",
        "0x2.0E-24",
        Less,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        1,
        Up,
        "5.0e-29",
        "0x4.0E-24",
        Greater,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        1,
        Nearest,
        "5.0e-29",
        "0x4.0E-24",
        Greater,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        53,
        Floor,
        "4.4290533696940752e-29",
        "0x3.82519956962a4E-24",
        Less,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        53,
        Ceiling,
        "4.4290533696940758e-29",
        "0x3.82519956962a6E-24",
        Greater,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        53,
        Down,
        "4.4290533696940752e-29",
        "0x3.82519956962a4E-24",
        Less,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        53,
        Up,
        "4.4290533696940758e-29",
        "0x3.82519956962a6E-24",
        Greater,
    );
    check(
        18446744073709551615,
        "1.0e-30",
        53,
        Nearest,
        "4.4290533696940758e-29",
        "0x3.82519956962a6E-24",
        Greater,
    );
    // - the result is close to -1
    check(3, "-100.0", 10, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-100.0", 10, Ceiling, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-100.0", 10, Down, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-100.0", 10, Up, "-1.0", "-0x1.0", Less);
    check(3, "-100.0", 10, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-100.0", 53, Floor, "-1.0", "-0x1.0", Less);
    check(
        3,
        "-100.0",
        53,
        Ceiling,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8",
        Greater,
    );
    check(
        3,
        "-100.0",
        53,
        Down,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8",
        Greater,
    );
    check(3, "-100.0", 53, Up, "-1.0", "-0x1.0", Less);
    check(3, "-100.0", 53, Nearest, "-1.0", "-0x1.0", Less);
    check(
        3,
        "-100.0",
        200,
        Floor,
        "-0.99999999999999999999999999999999999999999999999805967478251795",
        "-0x0.fffffffffffffffffffffffffffffffffffffffd2a09c41a21",
        Less,
    );
    check(
        3,
        "-100.0",
        200,
        Ceiling,
        "-0.999999999999999999999999999999999999999999999998059674782517",
        "-0x0.fffffffffffffffffffffffffffffffffffffffd2a09c41a2",
        Greater,
    );
    check(
        3,
        "-100.0",
        200,
        Nearest,
        "-0.999999999999999999999999999999999999999999999998059674782517",
        "-0x0.fffffffffffffffffffffffffffffffffffffffd2a09c41a2",
        Greater,
    );
    check(3, "-1.0e30", 10, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-1.0e30", 10, Ceiling, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-1.0e30", 10, Down, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-1.0e30", 10, Up, "-1.0", "-0x1.0", Less);
    check(3, "-1.0e30", 10, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-11.0", 9, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-11.0", 9, Ceiling, "-0.9980", "-0x0.ff8", Greater);
    check(3, "-11.0", 9, Down, "-0.9980", "-0x0.ff8", Greater);
    check(3, "-11.0", 9, Up, "-1.0", "-0x1.0", Less);
    check(3, "-11.0", 9, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-11.0", 10, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-11.0", 10, Ceiling, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-11.0", 10, Down, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-11.0", 10, Up, "-1.0", "-0x1.0", Less);
    check(3, "-11.0", 10, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 9, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 9, Ceiling, "-0.9980", "-0x0.ff8", Greater);
    check(3, "-12.0", 9, Down, "-0.9980", "-0x0.ff8", Greater);
    check(3, "-12.0", 9, Up, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 9, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 10, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 10, Ceiling, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-12.0", 10, Down, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-12.0", 10, Up, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 10, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 11, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 11, Ceiling, "-0.99951", "-0x0.ffe", Greater);
    check(3, "-12.0", 11, Down, "-0.99951", "-0x0.ffe", Greater);
    check(3, "-12.0", 11, Up, "-1.0", "-0x1.0", Less);
    check(3, "-12.0", 11, Nearest, "-1.0", "-0x1.0", Less);
    // - the base is a power of a smaller number, and the result is exact
    check(4, "0.5", 1, Exact, "1.0", "0x1.0", Equal);
    check(4, "1.5", 3, Exact, "7.0", "0x7.0", Equal);
    check(4, "-0.5", 1, Exact, "-0.50", "-0x0.8", Equal);
    check(4, "-1.5", 3, Exact, "-0.88", "-0x0.e", Equal);
    check(9, "0.5", 1, Exact, "2.0", "0x2.0", Equal);
    check(9, "1.5", 4, Exact, "26.0", "0x1a.0", Equal);
    check(8, "3.0", 9, Exact, "511.0", "0x1ff.0", Equal);
    check(4294967296, "0.03125", 1, Exact, "1.0", "0x1.0", Equal);
    check(10000, "0.25", 4, Exact, "9.00", "0x9.0", Equal);
    // - the base is a power of a smaller number, and the result is inexact
    check(4, "0.25", 1, Floor, "0.25", "0x0.4", Less);
    check(4, "0.25", 1, Ceiling, "0.50", "0x0.8", Greater);
    check(4, "0.25", 1, Nearest, "0.50", "0x0.8", Greater);
    check(4, "0.25", 10, Floor, "0.414", "0x0.6a", Less);
    check(4, "0.25", 10, Ceiling, "0.41455", "0x0.6a2", Greater);
    check(4, "0.25", 10, Nearest, "0.414", "0x0.6a", Less);
    check(
        4,
        "0.25",
        53,
        Floor,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8",
        Less,
    );
    check(
        4,
        "0.25",
        53,
        Ceiling,
        "0.41421356237309509",
        "0x0.6a09e667f3bccc",
        Greater,
    );
    check(
        4,
        "0.25",
        53,
        Nearest,
        "0.41421356237309503",
        "0x0.6a09e667f3bcc8",
        Less,
    );
    check(8, "-1.25", 1, Floor, "-1.0", "-0x1.0", Less);
    check(8, "-1.25", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(8, "-1.25", 1, Nearest, "-1.0", "-0x1.0", Less);
    check(8, "-1.25", 10, Floor, "-0.9258", "-0x0.ed", Less);
    check(8, "-1.25", 10, Ceiling, "-0.92480", "-0x0.ecc", Greater);
    check(8, "-1.25", 10, Nearest, "-0.9258", "-0x0.ed", Less);
    check(
        8,
        "-1.25",
        53,
        Floor,
        "-0.92567455531233001",
        "-0x0.ecf901f5ce48f",
        Less,
    );
    check(
        8,
        "-1.25",
        53,
        Ceiling,
        "-0.92567455531232989",
        "-0x0.ecf901f5ce48e8",
        Greater,
    );
    check(
        8,
        "-1.25",
        53,
        Nearest,
        "-0.92567455531232989",
        "-0x0.ecf901f5ce48e8",
        Greater,
    );
    check(9, "-0.5", 1, Floor, "-1.0", "-0x1.0", Less);
    check(9, "-0.5", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(9, "-0.5", 1, Nearest, "-0.50", "-0x0.8", Greater);
    check(9, "-0.5", 10, Floor, "-0.66699", "-0x0.aac", Less);
    check(9, "-0.5", 10, Ceiling, "-0.6660", "-0x0.aa8", Greater);
    check(9, "-0.5", 10, Nearest, "-0.66699", "-0x0.aac", Less);
    check(
        9,
        "-0.5",
        53,
        Floor,
        "-0.66666666666666674",
        "-0x0.aaaaaaaaaaaab",
        Less,
    );
    check(
        9,
        "-0.5",
        53,
        Ceiling,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8",
        Greater,
    );
    check(
        9,
        "-0.5",
        53,
        Nearest,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8",
        Greater,
    );
    check(9, "0.33333", 1, Floor, "1.0", "0x1.0", Less);
    check(9, "0.33333", 1, Ceiling, "2.0", "0x2.0", Greater);
    check(9, "0.33333", 1, Nearest, "1.0", "0x1.0", Less);
    check(9, "0.33333", 10, Floor, "1.078", "0x1.14", Less);
    check(9, "0.33333", 10, Ceiling, "1.0801", "0x1.148", Greater);
    check(9, "0.33333", 10, Nearest, "1.0801", "0x1.148", Greater);
    check(
        9,
        "0.33333",
        53,
        Floor,
        "1.0800605768678202",
        "0x1.147ed997589f6",
        Less,
    );
    check(
        9,
        "0.33333",
        53,
        Ceiling,
        "1.0800605768678204",
        "0x1.147ed997589f7",
        Greater,
    );
    check(
        9,
        "0.33333",
        53,
        Nearest,
        "1.0800605768678204",
        "0x1.147ed997589f7",
        Greater,
    );
    check(
        9223372036854775808,
        "0.5",
        1,
        Floor,
        "2.1e9",
        "0x8.0E+7",
        Less,
    );
    check(
        9223372036854775808,
        "0.5",
        1,
        Ceiling,
        "4.3e9",
        "0x1.0E+8",
        Greater,
    );
    check(
        9223372036854775808,
        "0.5",
        1,
        Nearest,
        "2.1e9",
        "0x8.0E+7",
        Less,
    );
    check(
        9223372036854775808,
        "0.5",
        10,
        Floor,
        "3.037e9",
        "0xb.5E+7",
        Less,
    );
    check(
        9223372036854775808,
        "0.5",
        10,
        Ceiling,
        "3.0409e9",
        "0xb.54E+7",
        Greater,
    );
    check(
        9223372036854775808,
        "0.5",
        10,
        Nearest,
        "3.037e9",
        "0xb.5E+7",
        Less,
    );
    check(
        9223372036854775808,
        "0.5",
        53,
        Floor,
        "3037000498.9760494",
        "0xb504f332.f9de6",
        Less,
    );
    check(
        9223372036854775808,
        "0.5",
        53,
        Ceiling,
        "3037000498.9760499",
        "0xb504f332.f9de68",
        Greater,
    );
    check(
        9223372036854775808,
        "0.5",
        53,
        Nearest,
        "3037000498.9760499",
        "0xb504f332.f9de68",
        Greater,
    );
    check(100, "0.25", 1, Floor, "2.0", "0x2.0", Less);
    check(100, "0.25", 1, Ceiling, "4.0", "0x4.0", Greater);
    check(100, "0.25", 1, Nearest, "2.0", "0x2.0", Less);
    check(100, "0.25", 10, Floor, "2.1602", "0x2.29", Less);
    check(100, "0.25", 10, Ceiling, "2.164", "0x2.2a", Greater);
    check(100, "0.25", 10, Nearest, "2.164", "0x2.2a", Greater);
    check(
        100,
        "0.25",
        53,
        Floor,
        "2.1622776601683791",
        "0x2.298b075b4b6a4",
        Less,
    );
    check(
        100,
        "0.25",
        53,
        Ceiling,
        "2.1622776601683795",
        "0x2.298b075b4b6a6",
        Greater,
    );
    check(
        100,
        "0.25",
        53,
        Nearest,
        "2.1622776601683795",
        "0x2.298b075b4b6a6",
        Greater,
    );
}

#[test]
fn test_unsigned_pow_x_minus_1_extreme() {
    let test = |base: u64, x_hex: &str, prec: u64, rm, out_hex: &str, o_out| {
        let x = float_to_big_exponent_float(&parse_hex_string(x_hex));
        let (y, o) = unsigned_pow_x_minus_1_prec_round_all(base, &x, prec, rm);
        assert_eq!(format!("{y:#x}"), out_hex);
        assert_eq!(o, o_out);
    };
    // - the exponent is extremely large
    test(3, "0x1.0E+10#1", 10, Floor, "0xe.4cE+435671174782", Less);
    test(
        3,
        "0x1.0E+10#1",
        10,
        Ceiling,
        "0xe.5E+435671174782",
        Greater,
    );
    test(3, "0x1.0E+10#1", 10, Down, "0xe.4cE+435671174782", Less);
    test(3, "0x1.0E+10#1", 10, Up, "0xe.5E+435671174782", Greater);
    test(3, "0x1.0E+10#1", 10, Nearest, "0xe.4cE+435671174782", Less);
    test(3, "-0x1.0E+10#1", 10, Floor, "-0x1.0", Less);
    test(3, "-0x1.0E+10#1", 10, Ceiling, "-0x0.ffc", Greater);
    test(3, "-0x1.0E+10#1", 10, Down, "-0x0.ffc", Greater);
    test(3, "-0x1.0E+10#1", 10, Up, "-0x1.0", Less);
    test(3, "-0x1.0E+10#1", 10, Nearest, "-0x1.0", Less);
    test(4, "0x1.0E+10#1", 10, Floor, "0xf.fcE+549755813887", Less);
    test(
        4,
        "0x1.0E+10#1",
        10,
        Ceiling,
        "0x1.0E+549755813888",
        Greater,
    );
    test(
        4,
        "0x1.0E+10#1",
        10,
        Nearest,
        "0x1.0E+549755813888",
        Greater,
    );
    // - the result almost overflows, or just overflows
    test(3, "0x28612210.0#30", 10, Floor, "0xe.9cE+268434935", Less);
    test(
        3,
        "0x28612210.0#30",
        10,
        Ceiling,
        "0xe.aE+268434935",
        Greater,
    );
    test(
        3,
        "0x28612210.0#30",
        10,
        Nearest,
        "0xe.aE+268434935",
        Greater,
    );
    // - the exponent is extremely close to 0
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Floor,
        "0x1.19E-200000000",
        Less,
    );
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Ceiling,
        "0x1.198E-200000000",
        Greater,
    );
    test(3, "0x1.0E-200000000#1", 10, Down, "0x1.19E-200000000", Less);
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Up,
        "0x1.198E-200000000",
        Greater,
    );
    test(
        3,
        "0x1.0E-200000000#1",
        10,
        Nearest,
        "0x1.19E-200000000",
        Less,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Floor,
        "-0x1.198E-200000000",
        Less,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Ceiling,
        "-0x1.19E-200000000",
        Greater,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Down,
        "-0x1.19E-200000000",
        Greater,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Up,
        "-0x1.198E-200000000",
        Less,
    );
    test(
        3,
        "-0x1.0E-200000000#1",
        10,
        Nearest,
        "-0x1.19E-200000000",
        Greater,
    );
    test(
        18446744073709551615,
        "0x1.0E-200000000#1",
        10,
        Floor,
        "0x2.c5E-199999999",
        Less,
    );
    test(
        18446744073709551615,
        "0x1.0E-200000000#1",
        10,
        Ceiling,
        "0x2.c6E-199999999",
        Greater,
    );
    test(
        18446744073709551615,
        "0x1.0E-200000000#1",
        10,
        Nearest,
        "0x2.c6E-199999999",
        Greater,
    );
    // - the result underflows
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Floor,
        "0xb.14E-268435457",
        Less,
    );
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Ceiling,
        "0xb.18E-268435457",
        Greater,
    );
    test(2, "0x1.0E-268435456#1", 10, Down, "0xb.14E-268435457", Less);
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Up,
        "0xb.18E-268435457",
        Greater,
    );
    test(
        2,
        "0x1.0E-268435456#1",
        10,
        Nearest,
        "0xb.18E-268435457",
        Greater,
    );
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Floor,
        "-0xb.18E-268435457",
        Less,
    );
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Ceiling,
        "-0xb.14E-268435457",
        Greater,
    );
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Down,
        "-0xb.14E-268435457",
        Greater,
    );
    test(2, "-0x1.0E-268435456#1", 10, Up, "-0xb.18E-268435457", Less);
    test(
        2,
        "-0x1.0E-268435456#1",
        10,
        Nearest,
        "-0xb.18E-268435457",
        Less,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_1() {
    BigExponentFloat::unsigned_pow_x_minus_1_prec_round(
        3,
        BigExponentFloat::from_str("0.5").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_2() {
    BigExponentFloat::unsigned_pow_x_minus_1_prec_round(
        3,
        BigExponentFloat::from_str("0.5").unwrap(),
        10,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_3() {
    BigExponentFloat::unsigned_pow_x_minus_1_prec_round(
        9,
        BigExponentFloat::from_str("0.5").unwrap(),
        0,
        Nearest,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_round_fail_4() {
    BigExponentFloat::unsigned_pow_x_minus_1_prec_round(
        0,
        BigExponentFloat::from_str("0.5").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_prec_fail() {
    BigExponentFloat::unsigned_pow_x_minus_1_prec(3, BigExponentFloat::from_str("0.5").unwrap(), 0);
}

#[test]
fn unsigned_pow_x_minus_1_prec_round_properties() {
    float_unsigned_unsigned_rounding_mode_quadruple_gen_var_34().test_properties(
        |(x, base, prec, rm)| {
            let xf = x;
            let x = float_to_big_exponent_float(&xf);
            if !big_exponent_float_pow_exponent_is_moderate(&x) {
                return;
            }
            let (y, o) = unsigned_pow_x_minus_1_prec_round_all(base, &x, prec, rm);
            if y.is_finite() && y != 0u32 {
                assert!(y.get_prec().unwrap() <= prec);
            } else {
                assert_eq!(o, Equal);
            }
            // The `Float` function is checked against MPFR. If base is 0, it only differs for
            // negative odd integers.
            if base != 0 || !y.is_nan() {
                let (f, fo) = Float::unsigned_pow_x_minus_1_prec_round_ref(base, &xf, prec, rm);
                if float_result_comparable(&f, fo) {
                    assert_eq!(
                        ComparableBigExponentFloatRef(&float_to_big_exponent_float(&f)),
                        ComparableBigExponentFloatRef(&y)
                    );
                    assert_eq!(fo, o);
                }
            }
        },
    );
}

fn unsigned_pow_x_minus_1_rational_prec_round_all(
    base: u64,
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) =
        BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(base, x.clone(), prec, rm);
    assert!(y.is_valid());
    let same = |(y_alt, o_alt): (BigExponentFloat, Ordering)| {
        assert!(y_alt.is_valid());
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    };
    same(BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round_ref(base, x, prec, rm));
    if rm == Nearest {
        same(BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(
            base,
            x.clone(),
            prec,
        ));
        same(BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_ref(
            base, x, prec,
        ));
    }
    (y, o)
}

#[test]
fn test_unsigned_pow_x_minus_1_rational() {
    let check = |base: u64, x: &str, prec: u64, rm, out: &str, out_hex: &str, o_out| {
        let x = Rational::from_str(x).unwrap();
        let (y, o) = unsigned_pow_x_minus_1_rational_prec_round_all(base, &x, prec, rm);
        assert_eq!(y.to_string(), out);
        assert_eq!(format!("{y:#x}"), out_hex);
        assert_eq!(o, o_out);
    };
    // - the exponent is 0, or the base is 0 or 1
    check(0, "0", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "0", 10, Exact, "0.0", "0x0.0", Equal);
    check(2, "0", 10, Exact, "0.0", "0x0.0", Equal);
    check(3, "0", 10, Exact, "0.0", "0x0.0", Equal);
    check(0, "1/3", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(0, "2", 10, Exact, "-1.0", "-0x1.0", Equal);
    check(0, "-1/3", 10, Exact, "Infinity", "Infinity", Equal);
    check(0, "-2", 10, Exact, "Infinity", "Infinity", Equal);
    check(0, "-1", 10, Exact, "NaN", "NaN", Equal);
    check(1, "1/3", 10, Exact, "0.0", "0x0.0", Equal);
    check(1, "-3", 10, Exact, "0.0", "0x0.0", Equal);
    // - the base is 2 or 10
    check(2, "1/3", 10, Floor, "0.2598", "0x0.428", Less);
    check(2, "1/3", 10, Ceiling, "0.26025", "0x0.42a", Greater);
    check(2, "1/3", 10, Nearest, "0.2598", "0x0.428", Less);
    check(
        2,
        "1/3",
        53,
        Floor,
        "0.25992104989487314",
        "0x0.428a2f98d728ac",
        Less,
    );
    check(
        2,
        "1/3",
        53,
        Ceiling,
        "0.25992104989487319",
        "0x0.428a2f98d728b",
        Greater,
    );
    check(
        2,
        "1/3",
        53,
        Nearest,
        "0.25992104989487319",
        "0x0.428a2f98d728b",
        Greater,
    );
    check(2, "-2/3", 10, Floor, "-0.3701", "-0x0.5ec", Less);
    check(2, "-2/3", 10, Ceiling, "-0.36963", "-0x0.5ea", Greater);
    check(2, "-2/3", 10, Nearest, "-0.3701", "-0x0.5ec", Less);
    check(
        2,
        "-2/3",
        53,
        Floor,
        "-0.37003947505256346",
        "-0x0.5ebae833946bac",
        Less,
    );
    check(
        2,
        "-2/3",
        53,
        Ceiling,
        "-0.37003947505256340",
        "-0x0.5ebae833946ba8",
        Greater,
    );
    check(
        2,
        "-2/3",
        53,
        Nearest,
        "-0.37003947505256340",
        "-0x0.5ebae833946ba8",
        Greater,
    );
    check(10, "1/3", 10, Floor, "1.1543", "0x1.278", Less);
    check(10, "1/3", 10, Ceiling, "1.16", "0x1.28", Greater);
    check(10, "1/3", 10, Nearest, "1.1543", "0x1.278", Less);
    check(
        10,
        "1/3",
        53,
        Floor,
        "1.1544346900318836",
        "0x1.278908270e09d",
        Less,
    );
    check(
        10,
        "1/3",
        53,
        Ceiling,
        "1.1544346900318838",
        "0x1.278908270e09e",
        Greater,
    );
    check(
        10,
        "1/3",
        53,
        Nearest,
        "1.1544346900318838",
        "0x1.278908270e09e",
        Greater,
    );
    check(10, "-2/3", 10, Floor, "-0.7852", "-0x0.c9", Less);
    check(10, "-2/3", 10, Ceiling, "-0.78418", "-0x0.c8c", Greater);
    check(10, "-2/3", 10, Nearest, "-0.78418", "-0x0.c8c", Greater);
    check(
        10,
        "-2/3",
        53,
        Floor,
        "-0.78455653099681166",
        "-0x0.c8d8b2627e98a",
        Less,
    );
    check(
        10,
        "-2/3",
        53,
        Ceiling,
        "-0.78455653099681155",
        "-0x0.c8d8b2627e9898",
        Greater,
    );
    check(
        10,
        "-2/3",
        53,
        Nearest,
        "-0.78455653099681166",
        "-0x0.c8d8b2627e98a",
        Less,
    );
    // - the exponent is an integer
    check(3, "1", 1, Exact, "2.0", "0x2.0", Equal);
    check(3, "2", 1, Exact, "8.0", "0x8.0", Equal);
    check(3, "5", 7, Exact, "242.0", "0xf2.0", Equal);
    check(
        18446744073709551615,
        "2",
        128,
        Exact,
        "3.4028236692093846343e38",
        "0xf.ffffffffffffffeE+31",
        Equal,
    );
    check(3, "5", 1, Floor, "1.3e2", "0x8.0E+1", Less);
    check(3, "5", 1, Ceiling, "2.6e2", "0x1.0E+2", Greater);
    check(3, "5", 1, Down, "1.3e2", "0x8.0E+1", Less);
    check(3, "5", 1, Up, "2.6e2", "0x1.0E+2", Greater);
    check(3, "5", 1, Nearest, "2.6e2", "0x1.0E+2", Greater);
    check(3, "5", 5, Floor, "240.0", "0xf.0E+1", Less);
    check(3, "5", 5, Ceiling, "248.0", "0xf8.0", Greater);
    check(3, "5", 5, Down, "240.0", "0xf.0E+1", Less);
    check(3, "5", 5, Up, "248.0", "0xf8.0", Greater);
    check(3, "5", 5, Nearest, "240.0", "0xf.0E+1", Less);
    check(3, "77", 10, Floor, "5.4727e36", "0x4.1eE+30", Less);
    check(3, "77", 10, Ceiling, "5.48e36", "0x4.2E+30", Greater);
    check(3, "77", 10, Nearest, "5.4727e36", "0x4.1eE+30", Less);
    check(3, "-5", 1, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-5", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(3, "-5", 1, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-5", 10, Floor, "-0.9961", "-0x0.ff", Less);
    check(3, "-5", 10, Ceiling, "-0.99512", "-0x0.fec", Greater);
    check(3, "-5", 10, Nearest, "-0.9961", "-0x0.ff", Less);
    check(
        3,
        "-5",
        53,
        Floor,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98",
        Less,
    );
    check(
        3,
        "-5",
        53,
        Ceiling,
        "-0.99588477366255135",
        "-0x0.fef24df5770b9",
        Greater,
    );
    check(
        3,
        "-5",
        53,
        Nearest,
        "-0.99588477366255146",
        "-0x0.fef24df5770b98",
        Less,
    );
    check(
        3,
        "1000",
        53,
        Floor,
        "1.3220708194808065e477",
        "0x1.f2dd011353698E+396",
        Less,
    );
    check(
        3,
        "1000",
        53,
        Ceiling,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396",
        Greater,
    );
    check(
        3,
        "1000",
        53,
        Nearest,
        "1.3220708194808067e477",
        "0x1.f2dd011353699E+396",
        Greater,
    );
    // - the exponent is not an integer
    check(3, "1/3", 1, Floor, "0.25", "0x0.4", Less);
    check(3, "1/3", 1, Ceiling, "0.50", "0x0.8", Greater);
    check(3, "1/3", 1, Nearest, "0.50", "0x0.8", Greater);
    check(3, "1/3", 10, Floor, "0.44189", "0x0.712", Less);
    check(3, "1/3", 10, Ceiling, "0.4424", "0x0.714", Greater);
    check(3, "1/3", 10, Nearest, "0.4424", "0x0.714", Greater);
    check(
        3,
        "1/3",
        53,
        Floor,
        "0.44224957030740836",
        "0x0.7137449123ef64",
        Less,
    );
    check(
        3,
        "1/3",
        53,
        Ceiling,
        "0.44224957030740841",
        "0x0.7137449123ef68",
        Greater,
    );
    check(
        3,
        "1/3",
        53,
        Nearest,
        "0.44224957030740836",
        "0x0.7137449123ef64",
        Less,
    );
    check(
        3,
        "1/3",
        100,
        Floor,
        "0.44224957030740838232163831077980",
        "0x0.7137449123ef65cdde7f16c568",
        Less,
    );
    check(
        3,
        "1/3",
        100,
        Ceiling,
        "0.4422495703074083823216383107802",
        "0x0.7137449123ef65cdde7f16c57",
        Greater,
    );
    check(
        3,
        "1/3",
        100,
        Nearest,
        "0.4422495703074083823216383107802",
        "0x0.7137449123ef65cdde7f16c57",
        Greater,
    );
    check(3, "22/7", 1, Floor, "16.0", "0x1.0E+1", Less);
    check(3, "22/7", 1, Ceiling, "32.0", "0x2.0E+1", Greater);
    check(3, "22/7", 1, Nearest, "32.0", "0x2.0E+1", Greater);
    check(3, "22/7", 10, Floor, "30.56", "0x1e.9", Less);
    check(3, "22/7", 10, Ceiling, "30.594", "0x1e.98", Greater);
    check(3, "22/7", 10, Nearest, "30.594", "0x1e.98", Greater);
    check(
        3,
        "22/7",
        53,
        Floor,
        "30.588131944484545",
        "0x1e.968fd0ab4b44",
        Less,
    );
    check(
        3,
        "22/7",
        53,
        Ceiling,
        "30.588131944484548",
        "0x1e.968fd0ab4b45",
        Greater,
    );
    check(
        3,
        "22/7",
        53,
        Nearest,
        "30.588131944484545",
        "0x1e.968fd0ab4b44",
        Less,
    );
    check(
        3,
        "22/7",
        100,
        Floor,
        "30.588131944484545934500344588860",
        "0x1e.968fd0ab4b4464f8f8806ce6",
        Less,
    );
    check(
        3,
        "22/7",
        100,
        Ceiling,
        "30.58813194448454593450034458888",
        "0x1e.968fd0ab4b4464f8f8806ce8",
        Greater,
    );
    check(
        3,
        "22/7",
        100,
        Nearest,
        "30.588131944484545934500344588860",
        "0x1e.968fd0ab4b4464f8f8806ce6",
        Less,
    );
    check(3, "-22/7", 1, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-22/7", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(3, "-22/7", 1, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-22/7", 10, Floor, "-0.969", "-0x0.f8", Less);
    check(3, "-22/7", 10, Ceiling, "-0.96777", "-0x0.f7c", Greater);
    check(3, "-22/7", 10, Nearest, "-0.969", "-0x0.f8", Less);
    check(
        3,
        "-22/7",
        53,
        Floor,
        "-0.96834254074417958",
        "-0x0.f7e54bf7d26168",
        Less,
    );
    check(
        3,
        "-22/7",
        53,
        Ceiling,
        "-0.96834254074417947",
        "-0x0.f7e54bf7d2616",
        Greater,
    );
    check(
        3,
        "-22/7",
        53,
        Nearest,
        "-0.96834254074417958",
        "-0x0.f7e54bf7d26168",
        Less,
    );
    check(
        3,
        "-22/7",
        100,
        Floor,
        "-0.96834254074417954739625226204502",
        "-0x0.f7e54bf7d2616599ce6444189",
        Less,
    );
    check(
        3,
        "-22/7",
        100,
        Ceiling,
        "-0.9683425407441795473962522620442",
        "-0x0.f7e54bf7d2616599ce6444188",
        Greater,
    );
    check(
        3,
        "-22/7",
        100,
        Nearest,
        "-0.96834254074417954739625226204502",
        "-0x0.f7e54bf7d2616599ce6444189",
        Less,
    );
    check(6, "1/2", 1, Floor, "1.0", "0x1.0", Less);
    check(6, "1/2", 1, Ceiling, "2.0", "0x2.0", Greater);
    check(6, "1/2", 1, Nearest, "1.0", "0x1.0", Less);
    check(6, "1/2", 10, Floor, "1.449", "0x1.73", Less);
    check(6, "1/2", 10, Ceiling, "1.4512", "0x1.738", Greater);
    check(6, "1/2", 10, Nearest, "1.449", "0x1.73", Less);
    check(
        6,
        "1/2",
        53,
        Floor,
        "1.4494897427831779",
        "0x1.7311c2812425c",
        Less,
    );
    check(
        6,
        "1/2",
        53,
        Ceiling,
        "1.4494897427831781",
        "0x1.7311c2812425d",
        Greater,
    );
    check(
        6,
        "1/2",
        53,
        Nearest,
        "1.4494897427831781",
        "0x1.7311c2812425d",
        Greater,
    );
    check(
        6,
        "1/2",
        100,
        Floor,
        "1.4494897427831780981972840747049",
        "0x1.7311c2812425cfa0643228642",
        Less,
    );
    check(
        6,
        "1/2",
        100,
        Ceiling,
        "1.449489742783178098197284074706",
        "0x1.7311c2812425cfa0643228644",
        Greater,
    );
    check(
        6,
        "1/2",
        100,
        Nearest,
        "1.449489742783178098197284074706",
        "0x1.7311c2812425cfa0643228644",
        Greater,
    );
    check(
        18446744073709551615,
        "1/3",
        1,
        Floor,
        "2.1e6",
        "0x2.0E+5",
        Less,
    );
    check(
        18446744073709551615,
        "1/3",
        1,
        Ceiling,
        "4.2e6",
        "0x4.0E+5",
        Greater,
    );
    check(
        18446744073709551615,
        "1/3",
        1,
        Nearest,
        "2.1e6",
        "0x2.0E+5",
        Less,
    );
    check(
        18446744073709551615,
        "1/3",
        10,
        Floor,
        "2.6419e6",
        "0x2.85E+5",
        Less,
    );
    check(
        18446744073709551615,
        "1/3",
        10,
        Ceiling,
        "2.646e6",
        "0x2.86E+5",
        Greater,
    );
    check(
        18446744073709551615,
        "1/3",
        10,
        Nearest,
        "2.6419e6",
        "0x2.85E+5",
        Less,
    );
    check(
        18446744073709551615,
        "1/3",
        53,
        Floor,
        "2642244.9496291326",
        "0x285144.f31ae514",
        Less,
    );
    check(
        18446744073709551615,
        "1/3",
        53,
        Ceiling,
        "2642244.9496291331",
        "0x285144.f31ae516",
        Greater,
    );
    check(
        18446744073709551615,
        "1/3",
        53,
        Nearest,
        "2642244.9496291331",
        "0x285144.f31ae516",
        Greater,
    );
    check(
        18446744073709551615,
        "1/3",
        100,
        Floor,
        "2642244.949629133047190139779493",
        "0x285144.f31ae515c43a4aea3c58",
        Less,
    );
    check(
        18446744073709551615,
        "1/3",
        100,
        Ceiling,
        "2642244.9496291330471901397794964",
        "0x285144.f31ae515c43a4aea3c5c",
        Greater,
    );
    check(
        18446744073709551615,
        "1/3",
        100,
        Nearest,
        "2642244.949629133047190139779493",
        "0x285144.f31ae515c43a4aea3c58",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        1,
        Floor,
        "-0.50",
        "-0x0.8",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        1,
        Ceiling,
        "-0.25",
        "-0x0.4",
        Greater,
    );
    check(
        18446744073709551615,
        "-1/100",
        1,
        Nearest,
        "-0.25",
        "-0x0.4",
        Greater,
    );
    check(
        18446744073709551615,
        "-1/100",
        10,
        Floor,
        "-0.3584",
        "-0x0.5bc",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        10,
        Ceiling,
        "-0.35791",
        "-0x0.5ba",
        Greater,
    );
    check(
        18446744073709551615,
        "-1/100",
        10,
        Nearest,
        "-0.3584",
        "-0x0.5bc",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        53,
        Floor,
        "-0.35828705121854793",
        "-0x0.5bb8b33f905e64",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        53,
        Ceiling,
        "-0.35828705121854787",
        "-0x0.5bb8b33f905e6",
        Greater,
    );
    check(
        18446744073709551615,
        "-1/100",
        53,
        Nearest,
        "-0.35828705121854793",
        "-0x0.5bb8b33f905e64",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        100,
        Floor,
        "-0.35828705121854790096173503693228",
        "-0x0.5bb8b33f905e6243ea9dec7878",
        Less,
    );
    check(
        18446744073709551615,
        "-1/100",
        100,
        Ceiling,
        "-0.3582870512185479009617350369319",
        "-0x0.5bb8b33f905e6243ea9dec787",
        Greater,
    );
    check(
        18446744073709551615,
        "-1/100",
        100,
        Nearest,
        "-0.3582870512185479009617350369319",
        "-0x0.5bb8b33f905e6243ea9dec787",
        Greater,
    );
    // - the exponent is close to 0
    check(
        3,
        "1/1000000000000000000000000000000",
        1,
        Floor,
        "7.9e-31",
        "0x1.0E-25",
        Less,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        1,
        Ceiling,
        "1.6e-30",
        "0x2.0E-25",
        Greater,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        1,
        Down,
        "7.9e-31",
        "0x1.0E-25",
        Less,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        1,
        Up,
        "1.6e-30",
        "0x2.0E-25",
        Greater,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        1,
        Nearest,
        "7.9e-31",
        "0x1.0E-25",
        Less,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        53,
        Floor,
        "1.0986122886681097e-30",
        "0x1.6485235ea9a16E-25",
        Less,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        53,
        Ceiling,
        "1.0986122886681099e-30",
        "0x1.6485235ea9a17E-25",
        Greater,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        53,
        Down,
        "1.0986122886681097e-30",
        "0x1.6485235ea9a16E-25",
        Less,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        53,
        Up,
        "1.0986122886681099e-30",
        "0x1.6485235ea9a17E-25",
        Greater,
    );
    check(
        3,
        "1/1000000000000000000000000000000",
        53,
        Nearest,
        "1.0986122886681097e-30",
        "0x1.6485235ea9a16E-25",
        Less,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Floor,
        "-1.6e-30",
        "-0x2.0E-25",
        Less,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Ceiling,
        "-7.9e-31",
        "-0x1.0E-25",
        Greater,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Down,
        "-7.9e-31",
        "-0x1.0E-25",
        Greater,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Up,
        "-1.6e-30",
        "-0x2.0E-25",
        Less,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        1,
        Nearest,
        "-7.9e-31",
        "-0x1.0E-25",
        Greater,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Floor,
        "-1.0986122886681099e-30",
        "-0x1.6485235ea9a17E-25",
        Less,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Ceiling,
        "-1.0986122886681097e-30",
        "-0x1.6485235ea9a16E-25",
        Greater,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Down,
        "-1.0986122886681097e-30",
        "-0x1.6485235ea9a16E-25",
        Greater,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Up,
        "-1.0986122886681099e-30",
        "-0x1.6485235ea9a17E-25",
        Less,
    );
    check(
        3,
        "-1/1000000000000000000000000000000",
        53,
        Nearest,
        "-1.0986122886681097e-30",
        "-0x1.6485235ea9a16E-25",
        Greater,
    );
    // - the result is close to -1
    check(3, "-301/3", 10, Floor, "-1.0", "-0x1.0", Less);
    check(3, "-301/3", 10, Ceiling, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-301/3", 10, Down, "-0.99902", "-0x0.ffc", Greater);
    check(3, "-301/3", 10, Up, "-1.0", "-0x1.0", Less);
    check(3, "-301/3", 10, Nearest, "-1.0", "-0x1.0", Less);
    check(3, "-301/3", 53, Floor, "-1.0", "-0x1.0", Less);
    check(
        3,
        "-301/3",
        53,
        Ceiling,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8",
        Greater,
    );
    check(
        3,
        "-301/3",
        53,
        Down,
        "-0.99999999999999989",
        "-0x0.fffffffffffff8",
        Greater,
    );
    check(3, "-301/3", 53, Up, "-1.0", "-0x1.0", Less);
    check(3, "-301/3", 53, Nearest, "-1.0", "-0x1.0", Less);
    check(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Floor,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Ceiling,
        "-0.99902",
        "-0x0.ffc",
        Greater,
    );
    check(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Down,
        "-0.99902",
        "-0x0.ffc",
        Greater,
    );
    check(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Up,
        "-1.0",
        "-0x1.0",
        Less,
    );
    check(
        3,
        "-1000000000000000000000000000000/3",
        10,
        Nearest,
        "-1.0",
        "-0x1.0",
        Less,
    );
    // - the base is a power of a smaller number
    check(8, "1/3", 1, Exact, "1.0", "0x1.0", Equal);
    check(8, "-1/3", 1, Exact, "-0.50", "-0x0.8", Equal);
    check(8, "5/3", 5, Exact, "31.0", "0x1f.0", Equal);
    check(27, "2/3", 1, Exact, "8.0", "0x8.0", Equal);
    check(9223372036854775808, "1/63", 1, Exact, "1.0", "0x1.0", Equal);
    check(10000, "3/4", 10, Exact, "999.00", "0x3e7.0", Equal);
    check(8, "1/2", 1, Floor, "1.0", "0x1.0", Less);
    check(8, "1/2", 1, Ceiling, "2.0", "0x2.0", Greater);
    check(8, "1/2", 1, Nearest, "2.0", "0x2.0", Greater);
    check(8, "1/2", 10, Floor, "1.828", "0x1.d4", Less);
    check(8, "1/2", 10, Ceiling, "1.8301", "0x1.d48", Greater);
    check(8, "1/2", 10, Nearest, "1.828", "0x1.d4", Less);
    check(
        8,
        "1/2",
        53,
        Floor,
        "1.8284271247461901",
        "0x1.d413cccfe7799",
        Less,
    );
    check(
        8,
        "1/2",
        53,
        Ceiling,
        "1.8284271247461903",
        "0x1.d413cccfe779a",
        Greater,
    );
    check(
        8,
        "1/2",
        53,
        Nearest,
        "1.8284271247461901",
        "0x1.d413cccfe7799",
        Less,
    );
    check(27, "-1/3", 1, Floor, "-1.0", "-0x1.0", Less);
    check(27, "-1/3", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    check(27, "-1/3", 1, Nearest, "-0.50", "-0x0.8", Greater);
    check(27, "-1/3", 10, Floor, "-0.66699", "-0x0.aac", Less);
    check(27, "-1/3", 10, Ceiling, "-0.6660", "-0x0.aa8", Greater);
    check(27, "-1/3", 10, Nearest, "-0.66699", "-0x0.aac", Less);
    check(
        27,
        "-1/3",
        53,
        Floor,
        "-0.66666666666666674",
        "-0x0.aaaaaaaaaaaab",
        Less,
    );
    check(
        27,
        "-1/3",
        53,
        Ceiling,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8",
        Greater,
    );
    check(
        27,
        "-1/3",
        53,
        Nearest,
        "-0.66666666666666663",
        "-0x0.aaaaaaaaaaaaa8",
        Greater,
    );
    check(27, "1/2", 1, Floor, "4.0", "0x4.0", Less);
    check(27, "1/2", 1, Ceiling, "8.0", "0x8.0", Greater);
    check(27, "1/2", 1, Nearest, "4.0", "0x4.0", Less);
    check(27, "1/2", 10, Floor, "4.1953", "0x4.32", Less);
    check(27, "1/2", 10, Ceiling, "4.203", "0x4.34", Greater);
    check(27, "1/2", 10, Nearest, "4.1953", "0x4.32", Less);
    check(
        27,
        "1/2",
        53,
        Floor,
        "4.1961524227066311",
        "0x4.32370b908e5fc",
        Less,
    );
    check(
        27,
        "1/2",
        53,
        Ceiling,
        "4.19615242270663",
        "0x4.32370b908e6",
        Greater,
    );
    check(
        27,
        "1/2",
        53,
        Nearest,
        "4.19615242270663",
        "0x4.32370b908e6",
        Greater,
    );
    check(100, "1/3", 1, Floor, "2.0", "0x2.0", Less);
    check(100, "1/3", 1, Ceiling, "4.0", "0x4.0", Greater);
    check(100, "1/3", 1, Nearest, "4.0", "0x4.0", Greater);
    check(100, "1/3", 10, Floor, "3.641", "0x3.a4", Less);
    check(100, "1/3", 10, Ceiling, "3.6445", "0x3.a5", Greater);
    check(100, "1/3", 10, Nearest, "3.641", "0x3.a4", Less);
    check(
        100,
        "1/3",
        53,
        Floor,
        "3.6415888336127789",
        "0x3.a43f2a71d87de",
        Less,
    );
    check(
        100,
        "1/3",
        53,
        Ceiling,
        "3.641588833612779",
        "0x3.a43f2a71d87e",
        Greater,
    );
    check(
        100,
        "1/3",
        53,
        Nearest,
        "3.6415888336127789",
        "0x3.a43f2a71d87de",
        Less,
    );
}

#[test]
fn test_unsigned_pow_x_minus_1_rational_extreme() {
    let test = |base: u64, exponent: i64, neg: bool, prec: u64, rm, out_hex: &str, o_out| {
        let x = Rational::power_of_2(exponent);
        let x = if neg { -x } else { x };
        let (y, o) = unsigned_pow_x_minus_1_rational_prec_round_all(base, &x, prec, rm);
        assert_eq!(format!("{y:#x}"), out_hex);
        assert_eq!(o, o_out);
    };
    // - the exponent is negative and extremely large
    test(3, 1000000, true, 10, Floor, "-0x1.0", Less);
    test(3, 1000000, true, 10, Ceiling, "-0x0.ffc", Greater);
    test(3, 1000000, true, 10, Down, "-0x0.ffc", Greater);
    test(3, 1000000, true, 10, Up, "-0x1.0", Less);
    test(3, 1000000, true, 10, Nearest, "-0x1.0", Less);
    // - the exponent is extremely close to 0
    test(3, -1000000, false, 10, Floor, "0x1.19E-250000", Less);
    test(3, -1000000, false, 10, Ceiling, "0x1.198E-250000", Greater);
    test(3, -1000000, false, 10, Down, "0x1.19E-250000", Less);
    test(3, -1000000, false, 10, Up, "0x1.198E-250000", Greater);
    test(3, -1000000, false, 10, Nearest, "0x1.19E-250000", Less);
    test(3, -1000000, true, 10, Floor, "-0x1.198E-250000", Less);
    test(3, -1000000, true, 10, Ceiling, "-0x1.19E-250000", Greater);
    test(3, -1000000, true, 10, Down, "-0x1.19E-250000", Greater);
    test(3, -1000000, true, 10, Up, "-0x1.198E-250000", Less);
    test(3, -1000000, true, 10, Nearest, "-0x1.19E-250000", Greater);
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_1() {
    BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(
        3,
        Rational::from_str("1/3").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_2() {
    BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(
        3,
        Rational::from_str("1/3").unwrap(),
        10,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_3() {
    BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(
        27,
        Rational::from_str("1/3").unwrap(),
        0,
        Nearest,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_round_fail_4() {
    BigExponentFloat::unsigned_pow_x_minus_1_rational_prec_round(
        0,
        Rational::from_str("1/3").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_x_minus_1_rational_prec_fail() {
    BigExponentFloat::unsigned_pow_x_minus_1_rational_prec(
        3,
        Rational::from_str("1/3").unwrap(),
        0,
    );
}

#[test]
fn unsigned_pow_x_minus_1_rational_prec_round_properties() {
    rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_17().test_properties(
        |(x, base, prec, rm)| {
            let (y, o) = unsigned_pow_x_minus_1_rational_prec_round_all(base, &x, prec, rm);
            if y.is_finite() && y != 0u32 {
                assert!(y.get_prec().unwrap() <= prec);
            } else {
                assert_eq!(o, Equal);
            }
            // The `Float` function is checked against MPFR. If base is 0, it only differs for
            // negative odd integers.
            if base != 0 || !y.is_nan() {
                let (f, fo) =
                    Float::unsigned_pow_x_minus_1_rational_prec_round_ref(base, &x, prec, rm);
                if float_result_comparable(&f, fo) {
                    assert_eq!(
                        ComparableBigExponentFloatRef(&float_to_big_exponent_float(&f)),
                        ComparableBigExponentFloatRef(&y)
                    );
                    assert_eq!(fo, o);
                }
            }
        },
    );
}

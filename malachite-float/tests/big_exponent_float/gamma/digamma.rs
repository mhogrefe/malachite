// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeOne, One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, FromStringBase, IsInteger};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::test_util::generators::common::GenConfig;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::digamma::{
    digamma_bracket, digamma_rational_bracket,
};
use malachite_float::test_util::big_exponent_float::float_to_big_exponent_float;
use malachite_float::test_util::generators::{
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9, float_unsigned_pair_gen_var_1,
    rational_unsigned_rounding_mode_triple_gen_var_10,
};
use malachite_float::{BigExponentFloat, Float};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

fn same(x: &BigExponentFloat, y: &BigExponentFloat) -> bool {
    ComparableBigExponentFloatRef(x) == ComparableBigExponentFloatRef(y)
}

fn same_pair(x: &(BigExponentFloat, Ordering), y: &(BigExponentFloat, Ordering)) -> bool {
    same(&x.0, &y.0) && x.1 == y.1
}

fn float_result_comparable(x: &Float, o: Ordering) -> bool {
    x.get_exponent().map_or_else(
        || !x.is_infinite() && (!x.is_zero() || o == Equal),
        |e| e > Float::MIN_EXPONENT + 1 && e < Float::MAX_EXPONENT - 1,
    )
}

fn hex(s: &str) -> BigExponentFloat {
    BigExponentFloat::from_string_base(16, s).unwrap()
}

fn exponent_is_moderate(x: &BigExponentFloat) -> bool {
    x.get_exponent()
        .is_none_or(|e| e.unsigned_abs_ref() <= &256u32)
}

fn digamma_prec_round_all(
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let r = x.clone().digamma_prec_round(prec, rm);
    assert!(r.0.is_valid());
    assert!(same_pair(&x.digamma_prec_round_ref(prec, rm), &r));
    let mut z = x.clone();
    let o = z.digamma_prec_round_assign(prec, rm);
    assert!(same_pair(&(z, o), &r));
    if rm == Nearest {
        assert!(same_pair(&x.clone().digamma_prec(prec), &r));
        assert!(same_pair(&x.digamma_prec_ref(prec), &r));
        let mut z = x.clone();
        let o = z.digamma_prec_assign(prec);
        assert!(same_pair(&(z, o), &r));
    }
    r
}

fn digamma_rational_prec_round_all(
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let r = BigExponentFloat::digamma_rational_prec_round(x.clone(), prec, rm);
    assert!(r.0.is_valid());
    assert!(same_pair(
        &BigExponentFloat::digamma_rational_prec_round_ref(x, prec, rm),
        &r
    ));
    if rm == Nearest {
        assert!(same_pair(
            &BigExponentFloat::digamma_rational_prec(x.clone(), prec),
            &r
        ));
        assert!(same_pair(
            &BigExponentFloat::digamma_rational_prec_ref(x, prec),
            &r
        ));
    }
    r
}

#[test]
fn test_digamma_prec_round() {
    let nan = BigExponentFloat::NAN;
    let inf = BigExponentFloat::INFINITY;
    let ninf = BigExponentFloat::NEGATIVE_INFINITY;
    let zero = BigExponentFloat::ZERO;
    for rm in exhaustive_rounding_modes() {
        assert!(same_pair(
            &digamma_prec_round_all(&nan, 10, rm),
            &(nan.clone(), Equal)
        ));
        assert!(same_pair(
            &digamma_prec_round_all(&inf, 10, rm),
            &(inf.clone(), Equal)
        ));
        assert!(same_pair(
            &digamma_prec_round_all(&ninf, 10, rm),
            &(nan.clone(), Equal)
        ));
        // The digamma function has poles at 0 and at the negative integers.
        assert!(same_pair(
            &digamma_prec_round_all(&zero, 10, rm),
            &(nan.clone(), Equal)
        ));
        assert!(same_pair(
            &digamma_rational_prec_round_all(&Rational::ZERO, 10, rm),
            &(nan.clone(), Equal)
        ));
        assert!(same_pair(
            &digamma_prec_round_all(&BigExponentFloat::NEGATIVE_ONE, 10, rm),
            &(nan.clone(), Equal)
        ));
        assert!(same_pair(
            &digamma_rational_prec_round_all(&Rational::NEGATIVE_ONE, 10, rm),
            &(nan.clone(), Equal)
        ));
    }
    // The expected values agree with Azurite's digamma function.
    let test = |x: &str,
                x_hex: &str,
                prec: u64,
                rm: RoundingMode,
                out: &str,
                out_hex: &str,
                o: Ordering| {
        oracle_row!(
            "flint",
            "arf_gamma",
            "({x_hex}).digamma_prec_round({prec}, {rm}) = ({out_hex}, {o:?})"
        );
        oracle_row!(
            "azurite",
            "az_big_exponent_float_digamma",
            "({x_hex}).digamma_prec_round({prec}, {rm}) = ({out_hex}, {o:?})"
        );

        assert_eq!(hex(x_hex).to_string(), x);
        let r = digamma_prec_round_all(&hex(x_hex), prec, rm);
        assert_eq!(format!("{:?}", r.0), out_hex, "{x} {prec} {rm}");
        assert_eq!(r.0.to_string(), out);
        assert_eq!(r.1, o, "{x} {prec} {rm}");
    };
    test("1.0", "0x1.0", 10, Floor, "-0.578", "-0x0.94", Less);
    test("1.0", "0x1.0", 10, Ceiling, "-0.57715", "-0x0.93c", Greater);
    test("1.0", "0x1.0", 10, Down, "-0.57715", "-0x0.93c", Greater);
    test("1.0", "0x1.0", 10, Up, "-0.578", "-0x0.94", Less);
    test("1.0", "0x1.0", 10, Nearest, "-0.57715", "-0x0.93c", Greater);
    test("2.0", "0x2.0", 10, Floor, "0.42236", "0x0.6c2", Less);
    test("2.0", "0x2.0", 10, Ceiling, "0.4229", "0x0.6c4", Greater);
    test("2.0", "0x2.0", 10, Down, "0.42236", "0x0.6c2", Less);
    test("2.0", "0x2.0", 10, Up, "0.4229", "0x0.6c4", Greater);
    test("2.0", "0x2.0", 10, Nearest, "0.4229", "0x0.6c4", Greater);
    test("3.0", "0x3.0", 10, Floor, "0.922", "0x0.ec", Less);
    test("3.0", "0x3.0", 10, Ceiling, "0.92285", "0x0.ec4", Greater);
    test("3.0", "0x3.0", 10, Down, "0.922", "0x0.ec", Less);
    test("3.0", "0x3.0", 10, Up, "0.92285", "0x0.ec4", Greater);
    test("3.0", "0x3.0", 10, Nearest, "0.92285", "0x0.ec4", Greater);
    test("4.0", "0x4.0", 10, Floor, "1.2559", "0x1.418", Less);
    test("4.0", "0x4.0", 10, Ceiling, "1.258", "0x1.42", Greater);
    test("4.0", "0x4.0", 10, Down, "1.2559", "0x1.418", Less);
    test("4.0", "0x4.0", 10, Up, "1.258", "0x1.42", Greater);
    test("4.0", "0x4.0", 10, Nearest, "1.2559", "0x1.418", Less);
    test("5.0", "0x5.0", 10, Floor, "1.5059", "0x1.818", Less);
    test("5.0", "0x5.0", 10, Ceiling, "1.508", "0x1.82", Greater);
    test("5.0", "0x5.0", 10, Down, "1.5059", "0x1.818", Less);
    test("5.0", "0x5.0", 10, Up, "1.508", "0x1.82", Greater);
    test("5.0", "0x5.0", 10, Nearest, "1.5059", "0x1.818", Less);
    test("10.0", "0xa.0", 10, Floor, "2.25", "0x2.4", Less);
    test("10.0", "0xa.0", 10, Ceiling, "2.2539", "0x2.41", Greater);
    test("10.0", "0xa.0", 10, Down, "2.25", "0x2.4", Less);
    test("10.0", "0xa.0", 10, Up, "2.2539", "0x2.41", Greater);
    test("10.0", "0xa.0", 10, Nearest, "2.25", "0x2.4", Less);
    test("25.0", "0x19.0", 10, Floor, "3.195", "0x3.32", Less);
    test("25.0", "0x19.0", 10, Ceiling, "3.1992", "0x3.33", Greater);
    test("25.0", "0x19.0", 10, Down, "3.195", "0x3.32", Less);
    test("25.0", "0x19.0", 10, Up, "3.1992", "0x3.33", Greater);
    test("25.0", "0x19.0", 10, Nearest, "3.1992", "0x3.33", Greater);
    test("171.0", "0xab.0", 10, Floor, "5.1328", "0x5.22", Less);
    test("171.0", "0xab.0", 10, Ceiling, "5.141", "0x5.24", Greater);
    test("171.0", "0xab.0", 10, Down, "5.1328", "0x5.22", Less);
    test("171.0", "0xab.0", 10, Up, "5.141", "0x5.24", Greater);
    test("171.0", "0xab.0", 10, Nearest, "5.141", "0x5.24", Greater);
    test("0.50", "0x0.8", 10, Floor, "-1.965", "-0x1.f7", Less);
    test("0.50", "0x0.8", 10, Ceiling, "-1.9629", "-0x1.f68", Greater);
    test("0.50", "0x0.8", 10, Down, "-1.9629", "-0x1.f68", Greater);
    test("0.50", "0x0.8", 10, Up, "-1.965", "-0x1.f7", Less);
    test("0.50", "0x0.8", 10, Nearest, "-1.9629", "-0x1.f68", Greater);
    test("1.5", "0x1.8", 10, Floor, "0.036438", "0x0.0954", Less);
    test("1.5", "0x1.8", 10, Ceiling, "0.03650", "0x0.0958", Greater);
    test("1.5", "0x1.8", 10, Down, "0.036438", "0x0.0954", Less);
    test("1.5", "0x1.8", 10, Up, "0.03650", "0x0.0958", Greater);
    test("1.5", "0x1.8", 10, Nearest, "0.03650", "0x0.0958", Greater);
    test("0.25", "0x0.4", 10, Floor, "-4.234", "-0x4.3c", Less);
    test("0.25", "0x0.4", 10, Ceiling, "-4.2266", "-0x4.3a", Greater);
    test("0.25", "0x0.4", 10, Down, "-4.2266", "-0x4.3a", Greater);
    test("0.25", "0x0.4", 10, Up, "-4.234", "-0x4.3c", Less);
    test("0.25", "0x0.4", 10, Nearest, "-4.2266", "-0x4.3a", Greater);
    test("0.75", "0x0.c", 10, Floor, "-1.086", "-0x1.16", Less);
    test("0.75", "0x0.c", 10, Ceiling, "-1.0840", "-0x1.158", Greater);
    test("0.75", "0x0.c", 10, Down, "-1.0840", "-0x1.158", Greater);
    test("0.75", "0x0.c", 10, Up, "-1.086", "-0x1.16", Less);
    test("0.75", "0x0.c", 10, Nearest, "-1.086", "-0x1.16", Less);
    test(
        "0.10000000000000001",
        "0x0.1999999999999a",
        10,
        Floor,
        "-10.44",
        "-0xa.7",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a",
        10,
        Ceiling,
        "-10.422",
        "-0xa.6c",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a",
        10,
        Down,
        "-10.422",
        "-0xa.6c",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a",
        10,
        Up,
        "-10.44",
        "-0xa.7",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a",
        10,
        Nearest,
        "-10.422",
        "-0xa.6c",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc",
        10,
        Floor,
        "1.0332",
        "0x1.088",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc",
        10,
        Ceiling,
        "1.035",
        "0x1.09",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc",
        10,
        Down,
        "1.0332",
        "0x1.088",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc",
        10,
        Up,
        "1.035",
        "0x1.09",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc",
        10,
        Nearest,
        "1.035",
        "0x1.09",
        Greater,
    );
    test("-0.50", "-0x0.8", 10, Floor, "0.036438", "0x0.0954", Less);
    test(
        "-0.50", "-0x0.8", 10, Ceiling, "0.03650", "0x0.0958", Greater,
    );
    test("-0.50", "-0x0.8", 10, Down, "0.036438", "0x0.0954", Less);
    test("-0.50", "-0x0.8", 10, Up, "0.03650", "0x0.0958", Greater);
    test(
        "-0.50", "-0x0.8", 10, Nearest, "0.03650", "0x0.0958", Greater,
    );
    test("-1.5", "-0x1.8", 10, Floor, "0.703", "0x0.b4", Less);
    test("-1.5", "-0x1.8", 10, Ceiling, "0.70410", "0x0.b44", Greater);
    test("-1.5", "-0x1.8", 10, Down, "0.703", "0x0.b4", Less);
    test("-1.5", "-0x1.8", 10, Up, "0.70410", "0x0.b44", Greater);
    test("-1.5", "-0x1.8", 10, Nearest, "0.703", "0x0.b4", Less);
    test("-2.5", "-0x2.8", 10, Floor, "1.102", "0x1.1a", Less);
    test("-2.5", "-0x2.8", 10, Ceiling, "1.1035", "0x1.1a8", Greater);
    test("-2.5", "-0x2.8", 10, Down, "1.102", "0x1.1a", Less);
    test("-2.5", "-0x2.8", 10, Up, "1.1035", "0x1.1a8", Greater);
    test("-2.5", "-0x2.8", 10, Nearest, "1.1035", "0x1.1a8", Greater);
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a",
        10,
        Floor,
        "9.2344",
        "0x9.3c",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a",
        10,
        Ceiling,
        "9.25",
        "0x9.4",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a",
        10,
        Down,
        "9.2344",
        "0x9.3c",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a",
        10,
        Up,
        "9.25",
        "0x9.4",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a",
        10,
        Nearest,
        "9.25",
        "0x9.4",
        Greater,
    );
    test("-1.0", "-0x1.0", 10, Floor, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0", 10, Ceiling, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0", 10, Down, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0", 10, Up, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0", 10, Nearest, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0", 10, Exact, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0", 10, Floor, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0", 10, Ceiling, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0", 10, Down, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0", 10, Up, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0", 10, Nearest, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0", 10, Exact, "NaN", "NaN", Equal);
    test("-100.5", "-0x64.8", 10, Floor, "4.609", "0x4.9c", Less);
    test(
        "-100.5", "-0x64.8", 10, Ceiling, "4.6172", "0x4.9e", Greater,
    );
    test("-100.5", "-0x64.8", 10, Down, "4.609", "0x4.9c", Less);
    test("-100.5", "-0x64.8", 10, Up, "4.6172", "0x4.9e", Greater);
    test(
        "-100.5", "-0x64.8", 10, Nearest, "4.6172", "0x4.9e", Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b",
        10,
        Floor,
        "-0.578",
        "-0x0.94",
        Less,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b",
        10,
        Ceiling,
        "-0.57715",
        "-0x0.93c",
        Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b",
        10,
        Down,
        "-0.57715",
        "-0x0.93c",
        Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b",
        10,
        Up,
        "-0.578",
        "-0x0.94",
        Less,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b",
        10,
        Nearest,
        "-0.57715",
        "-0x0.93c",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65",
        10,
        Floor,
        "0.42236",
        "0x0.6c2",
        Less,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65",
        10,
        Ceiling,
        "0.4229",
        "0x0.6c4",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65",
        10,
        Down,
        "0.42236",
        "0x0.6c2",
        Less,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65",
        10,
        Up,
        "0.4229",
        "0x0.6c4",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65",
        10,
        Nearest,
        "0.4229",
        "0x0.6c4",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a",
        10,
        Floor,
        "9.994e6",
        "0x9.88E+5",
        Less,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a",
        10,
        Ceiling,
        "1.0011e7",
        "0x9.8cE+5",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a",
        10,
        Down,
        "9.994e6",
        "0x9.88E+5",
        Less,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a",
        10,
        Up,
        "1.0011e7",
        "0x9.8cE+5",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a",
        10,
        Nearest,
        "9.994e6",
        "0x9.88E+5",
        Less,
    );
    test(
        "3.141592653589793238462643383279",
        "0x3.243f6a8885a308d313198a2e",
        10,
        Floor,
        "0.9766",
        "0x0.fa",
        Less,
    );
    test(
        "3.141592653589793238462643383279",
        "0x3.243f6a8885a308d313198a2e",
        10,
        Ceiling,
        "0.97754",
        "0x0.fa4",
        Greater,
    );
    test(
        "3.141592653589793238462643383279",
        "0x3.243f6a8885a308d313198a2e",
        10,
        Down,
        "0.9766",
        "0x0.fa",
        Less,
    );
    test(
        "3.141592653589793238462643383279",
        "0x3.243f6a8885a308d313198a2e",
        10,
        Up,
        "0.97754",
        "0x0.fa4",
        Greater,
    );
    test(
        "3.141592653589793238462643383279",
        "0x3.243f6a8885a308d313198a2e",
        10,
        Nearest,
        "0.97754",
        "0x0.fa4",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558",
        10,
        Floor,
        "-3.133",
        "-0x3.22",
        Less,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558",
        10,
        Ceiling,
        "-3.1289",
        "-0x3.21",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558",
        10,
        Down,
        "-3.1289",
        "-0x3.21",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558",
        10,
        Up,
        "-3.133",
        "-0x3.22",
        Less,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558",
        10,
        Nearest,
        "-3.133",
        "-0x3.22",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554",
        10,
        Floor,
        "2.859",
        "0x2.dc",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554",
        10,
        Ceiling,
        "2.8633",
        "0x2.dd",
        Greater,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554",
        10,
        Down,
        "2.859",
        "0x2.dc",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554",
        10,
        Up,
        "2.8633",
        "0x2.dd",
        Greater,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554",
        10,
        Nearest,
        "2.859",
        "0x2.dc",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9",
        10,
        Floor,
        "-1.0016e10",
        "-0x2.55E+8",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9",
        10,
        Ceiling,
        "-9.999e9",
        "-0x2.54E+8",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9",
        10,
        Down,
        "-9.999e9",
        "-0x2.54E+8",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9",
        10,
        Up,
        "-1.0016e10",
        "-0x2.55E+8",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9",
        10,
        Nearest,
        "-9.999e9",
        "-0x2.54E+8",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9",
        10,
        Floor,
        "9.999e9",
        "0x2.54E+8",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9",
        10,
        Ceiling,
        "1.0016e10",
        "0x2.55E+8",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9",
        10,
        Down,
        "9.999e9",
        "0x2.54E+8",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9",
        10,
        Up,
        "1.0016e10",
        "0x2.55E+8",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9",
        10,
        Nearest,
        "9.999e9",
        "0x2.54E+8",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250",
        10,
        Floor,
        "-1.0006e300",
        "-0x1.7e8E+249",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250",
        10,
        Ceiling,
        "-9.993e299",
        "-0x1.7eE+249",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250",
        10,
        Down,
        "-9.993e299",
        "-0x1.7eE+249",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250",
        10,
        Up,
        "-1.0006e300",
        "-0x1.7e8E+249",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250",
        10,
        Nearest,
        "-1.0006e300",
        "-0x1.7e8E+249",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250",
        10,
        Floor,
        "9.993e299",
        "0x1.7eE+249",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250",
        10,
        Ceiling,
        "1.0006e300",
        "0x1.7e8E+249",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250",
        10,
        Down,
        "9.993e299",
        "0x1.7eE+249",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250",
        10,
        Up,
        "1.0006e300",
        "0x1.7e8E+249",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250",
        10,
        Nearest,
        "1.0006e300",
        "0x1.7e8E+249",
        Greater,
    );
    test("1000.5", "0x3e8.8", 10, Floor, "6.906", "0x6.e8", Less);
    test(
        "1000.5", "0x3e8.8", 10, Ceiling, "6.9141", "0x6.ea", Greater,
    );
    test("1000.5", "0x3e8.8", 10, Down, "6.906", "0x6.e8", Less);
    test("1000.5", "0x3e8.8", 10, Up, "6.9141", "0x6.ea", Greater);
    test("1000.5", "0x3e8.8", 10, Nearest, "6.906", "0x6.e8", Less);
    test("1.0000e5", "0x1.86aE+4", 10, Floor, "11.5", "0xb.8", Less);
    test(
        "1.0000e5",
        "0x1.86aE+4",
        10,
        Ceiling,
        "11.516",
        "0xb.84",
        Greater,
    );
    test("1.0000e5", "0x1.86aE+4", 10, Down, "11.5", "0xb.8", Less);
    test(
        "1.0000e5",
        "0x1.86aE+4",
        10,
        Up,
        "11.516",
        "0xb.84",
        Greater,
    );
    test(
        "1.0000e5",
        "0x1.86aE+4",
        10,
        Nearest,
        "11.516",
        "0xb.84",
        Greater,
    );
    test("1000000.5", "0xf4240.8", 10, Floor, "13.81", "0xd.d", Less);
    test(
        "1000000.5",
        "0xf4240.8",
        10,
        Ceiling,
        "13.828",
        "0xd.d4",
        Greater,
    );
    test("1000000.5", "0xf4240.8", 10, Down, "13.81", "0xd.d", Less);
    test(
        "1000000.5",
        "0xf4240.8",
        10,
        Up,
        "13.828",
        "0xd.d4",
        Greater,
    );
    test(
        "1000000.5",
        "0xf4240.8",
        10,
        Nearest,
        "13.81",
        "0xd.d",
        Less,
    );
    test(
        "-1000000.5",
        "-0xf4240.8",
        10,
        Floor,
        "13.81",
        "0xd.d",
        Less,
    );
    test(
        "-1000000.5",
        "-0xf4240.8",
        10,
        Ceiling,
        "13.828",
        "0xd.d4",
        Greater,
    );
    test("-1000000.5", "-0xf4240.8", 10, Down, "13.81", "0xd.d", Less);
    test(
        "-1000000.5",
        "-0xf4240.8",
        10,
        Up,
        "13.828",
        "0xd.d4",
        Greater,
    );
    test(
        "-1000000.5",
        "-0xf4240.8",
        10,
        Nearest,
        "13.81",
        "0xd.d",
        Less,
    );
    test("6.7e7", "0x4.0E+6", 10, Floor, "18.0", "0x12.0", Less);
    test(
        "6.7e7", "0x4.0E+6", 10, Ceiling, "18.031", "0x12.08", Greater,
    );
    test("6.7e7", "0x4.0E+6", 10, Down, "18.0", "0x12.0", Less);
    test("6.7e7", "0x4.0E+6", 10, Up, "18.031", "0x12.08", Greater);
    test(
        "6.7e7", "0x4.0E+6", 10, Nearest, "18.031", "0x12.08", Greater,
    );
    test(
        "67108864.50",
        "0x4000000.8",
        10,
        Floor,
        "18.0",
        "0x12.0",
        Less,
    );
    test(
        "67108864.50",
        "0x4000000.8",
        10,
        Ceiling,
        "18.031",
        "0x12.08",
        Greater,
    );
    test(
        "67108864.50",
        "0x4000000.8",
        10,
        Down,
        "18.0",
        "0x12.0",
        Less,
    );
    test(
        "67108864.50",
        "0x4000000.8",
        10,
        Up,
        "18.031",
        "0x12.08",
        Greater,
    );
    test(
        "67108864.50",
        "0x4000000.8",
        10,
        Nearest,
        "18.031",
        "0x12.08",
        Greater,
    );
    test(
        "1.2e-330985980542",
        "0x1.0E-274877906944",
        10,
        Floor,
        "-8.0730e330985980541",
        "-0x1.008E+274877906944",
        Less,
    );
    test(
        "1.2e-330985980542",
        "0x1.0E-274877906944",
        10,
        Ceiling,
        "-8.1e330985980541",
        "-0x1.0E+274877906944",
        Greater,
    );
    test(
        "1.2e-330985980542",
        "0x1.0E-274877906944",
        10,
        Down,
        "-8.1e330985980541",
        "-0x1.0E+274877906944",
        Greater,
    );
    test(
        "1.2e-330985980542",
        "0x1.0E-274877906944",
        10,
        Up,
        "-8.0730e330985980541",
        "-0x1.008E+274877906944",
        Less,
    );
    test(
        "1.2e-330985980542",
        "0x1.0E-274877906944",
        10,
        Nearest,
        "-8.1e330985980541",
        "-0x1.0E+274877906944",
        Greater,
    );
    test(
        "-1.2e-330985980542",
        "-0x1.0E-274877906944",
        10,
        Floor,
        "8.0494e330985980541",
        "0xf.fcE+274877906943",
        Less,
    );
    test(
        "-1.2e-330985980542",
        "-0x1.0E-274877906944",
        10,
        Ceiling,
        "8.1e330985980541",
        "0x1.0E+274877906944",
        Greater,
    );
    test(
        "-1.2e-330985980542",
        "-0x1.0E-274877906944",
        10,
        Down,
        "8.0494e330985980541",
        "0xf.fcE+274877906943",
        Less,
    );
    test(
        "-1.2e-330985980542",
        "-0x1.0E-274877906944",
        10,
        Up,
        "8.1e330985980541",
        "0x1.0E+274877906944",
        Greater,
    );
    test(
        "-1.2e-330985980542",
        "-0x1.0E-274877906944",
        10,
        Nearest,
        "8.1e330985980541",
        "0x1.0E+274877906944",
        Greater,
    );
    test("1.3e30", "0x1.0E+25", 10, Floor, "69.25", "0x45.4", Less);
    test(
        "1.3e30",
        "0x1.0E+25",
        10,
        Ceiling,
        "69.375",
        "0x45.6",
        Greater,
    );
    test("1.3e30", "0x1.0E+25", 10, Down, "69.25", "0x45.4", Less);
    test("1.3e30", "0x1.0E+25", 10, Up, "69.375", "0x45.6", Greater);
    test(
        "1.3e30",
        "0x1.0E+25",
        10,
        Nearest,
        "69.375",
        "0x45.6",
        Greater,
    );
    test(
        "1267650600228229401496703205376.5",
        "0x10000000000000000000000000.8",
        10,
        Floor,
        "69.25",
        "0x45.4",
        Less,
    );
    test(
        "1267650600228229401496703205376.5",
        "0x10000000000000000000000000.8",
        10,
        Ceiling,
        "69.375",
        "0x45.6",
        Greater,
    );
    test(
        "1267650600228229401496703205376.5",
        "0x10000000000000000000000000.8",
        10,
        Down,
        "69.25",
        "0x45.4",
        Less,
    );
    test(
        "1267650600228229401496703205376.5",
        "0x10000000000000000000000000.8",
        10,
        Up,
        "69.375",
        "0x45.6",
        Greater,
    );
    test(
        "1267650600228229401496703205376.5",
        "0x10000000000000000000000000.8",
        10,
        Nearest,
        "69.375",
        "0x45.6",
        Greater,
    );
    test(
        "-1267650600228229401496703205376.5",
        "-0x10000000000000000000000000.8",
        10,
        Floor,
        "69.25",
        "0x45.4",
        Less,
    );
    test(
        "-1267650600228229401496703205376.5",
        "-0x10000000000000000000000000.8",
        10,
        Ceiling,
        "69.375",
        "0x45.6",
        Greater,
    );
    test(
        "-1267650600228229401496703205376.5",
        "-0x10000000000000000000000000.8",
        10,
        Down,
        "69.25",
        "0x45.4",
        Less,
    );
    test(
        "-1267650600228229401496703205376.5",
        "-0x10000000000000000000000000.8",
        10,
        Up,
        "69.375",
        "0x45.6",
        Greater,
    );
    test(
        "-1267650600228229401496703205376.5",
        "-0x10000000000000000000000000.8",
        10,
        Nearest,
        "69.375",
        "0x45.6",
        Greater,
    );
    test("1.0", "0x1.0", 1, Floor, "-1.0", "-0x1.0", Less);
    test(
        "1.0",
        "0x1.0",
        100,
        Floor,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811",
        Less,
    );
    test("1.0", "0x1.0", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    test(
        "1.0",
        "0x1.0",
        100,
        Ceiling,
        "-0.577215664901532860606512090082",
        "-0x0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test("1.0", "0x1.0", 1, Down, "-0.50", "-0x0.8", Greater);
    test(
        "1.0",
        "0x1.0",
        100,
        Down,
        "-0.577215664901532860606512090082",
        "-0x0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test("1.0", "0x1.0", 1, Up, "-1.0", "-0x1.0", Less);
    test(
        "1.0",
        "0x1.0",
        100,
        Up,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811",
        Less,
    );
    test("1.0", "0x1.0", 1, Nearest, "-0.50", "-0x0.8", Greater);
    test(
        "1.0",
        "0x1.0",
        100,
        Nearest,
        "-0.577215664901532860606512090082",
        "-0x0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test("2.0", "0x2.0", 1, Floor, "0.25", "0x0.4", Less);
    test(
        "2.0",
        "0x2.0",
        100,
        Floor,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8",
        Less,
    );
    test("2.0", "0x2.0", 1, Ceiling, "0.50", "0x0.8", Greater);
    test(
        "2.0",
        "0x2.0",
        100,
        Ceiling,
        "0.422784335098467139393487909918",
        "0x0.6c3b981c824f385b2e41c07f",
        Greater,
    );
    test("2.0", "0x2.0", 1, Down, "0.25", "0x0.4", Less);
    test(
        "2.0",
        "0x2.0",
        100,
        Down,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8",
        Less,
    );
    test("2.0", "0x2.0", 1, Up, "0.50", "0x0.8", Greater);
    test(
        "2.0",
        "0x2.0",
        100,
        Up,
        "0.422784335098467139393487909918",
        "0x0.6c3b981c824f385b2e41c07f",
        Greater,
    );
    test("2.0", "0x2.0", 1, Nearest, "0.50", "0x0.8", Greater);
    test(
        "2.0",
        "0x2.0",
        100,
        Nearest,
        "0.422784335098467139393487909918",
        "0x0.6c3b981c824f385b2e41c07f",
        Greater,
    );
    test("3.0", "0x3.0", 1, Floor, "0.50", "0x0.8", Less);
    test(
        "3.0",
        "0x3.0",
        100,
        Floor,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef",
        Less,
    );
    test("3.0", "0x3.0", 1, Ceiling, "1.0", "0x1.0", Greater);
    test(
        "3.0",
        "0x3.0",
        100,
        Ceiling,
        "0.922784335098467139393487909918",
        "0x0.ec3b981c824f385b2e41c07f",
        Greater,
    );
    test("3.0", "0x3.0", 1, Down, "0.50", "0x0.8", Less);
    test(
        "3.0",
        "0x3.0",
        100,
        Down,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef",
        Less,
    );
    test("3.0", "0x3.0", 1, Up, "1.0", "0x1.0", Greater);
    test(
        "3.0",
        "0x3.0",
        100,
        Up,
        "0.922784335098467139393487909918",
        "0x0.ec3b981c824f385b2e41c07f",
        Greater,
    );
    test("3.0", "0x3.0", 1, Nearest, "1.0", "0x1.0", Greater);
    test(
        "3.0",
        "0x3.0",
        100,
        Nearest,
        "0.922784335098467139393487909918",
        "0x0.ec3b981c824f385b2e41c07f",
        Greater,
    );
    test("4.0", "0x4.0", 1, Floor, "1.0", "0x1.0", Less);
    test(
        "4.0",
        "0x4.0",
        100,
        Floor,
        "1.256117668431800472726821243250",
        "0x1.4190ed71d7a48db0839715d44",
        Less,
    );
    test("4.0", "0x4.0", 1, Ceiling, "2.0", "0x2.0", Greater);
    test(
        "4.0",
        "0x4.0",
        100,
        Ceiling,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46",
        Greater,
    );
    test("4.0", "0x4.0", 1, Down, "1.0", "0x1.0", Less);
    test(
        "4.0",
        "0x4.0",
        100,
        Down,
        "1.256117668431800472726821243250",
        "0x1.4190ed71d7a48db0839715d44",
        Less,
    );
    test("4.0", "0x4.0", 1, Up, "2.0", "0x2.0", Greater);
    test(
        "4.0",
        "0x4.0",
        100,
        Up,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46",
        Greater,
    );
    test("4.0", "0x4.0", 1, Nearest, "1.0", "0x1.0", Less);
    test(
        "4.0",
        "0x4.0",
        100,
        Nearest,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46",
        Greater,
    );
    test("5.0", "0x5.0", 1, Floor, "1.0", "0x1.0", Less);
    test(
        "5.0",
        "0x5.0",
        100,
        Floor,
        "1.506117668431800472726821243250",
        "0x1.8190ed71d7a48db0839715d44",
        Less,
    );
    test("5.0", "0x5.0", 1, Ceiling, "2.0", "0x2.0", Greater);
    test(
        "5.0",
        "0x5.0",
        100,
        Ceiling,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46",
        Greater,
    );
    test("5.0", "0x5.0", 1, Down, "1.0", "0x1.0", Less);
    test(
        "5.0",
        "0x5.0",
        100,
        Down,
        "1.506117668431800472726821243250",
        "0x1.8190ed71d7a48db0839715d44",
        Less,
    );
    test("5.0", "0x5.0", 1, Up, "2.0", "0x2.0", Greater);
    test(
        "5.0",
        "0x5.0",
        100,
        Up,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46",
        Greater,
    );
    test("5.0", "0x5.0", 1, Nearest, "2.0", "0x2.0", Greater);
    test(
        "5.0",
        "0x5.0",
        100,
        Nearest,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46",
        Greater,
    );
    test("10.0", "0xa.0", 1, Floor, "2.0", "0x2.0", Less);
    test(
        "10.0",
        "0xa.0",
        100,
        Floor,
        "2.2517525890667211076474561638833",
        "0x2.4072db90b992ac9271b5f7c24",
        Less,
    );
    test("10.0", "0xa.0", 1, Ceiling, "4.0", "0x4.0", Greater);
    test(
        "10.0",
        "0xa.0",
        100,
        Ceiling,
        "2.251752589066721107647456163886",
        "0x2.4072db90b992ac9271b5f7c28",
        Greater,
    );
    test("10.0", "0xa.0", 1, Down, "2.0", "0x2.0", Less);
    test(
        "10.0",
        "0xa.0",
        100,
        Down,
        "2.2517525890667211076474561638833",
        "0x2.4072db90b992ac9271b5f7c24",
        Less,
    );
    test("10.0", "0xa.0", 1, Up, "4.0", "0x4.0", Greater);
    test(
        "10.0",
        "0xa.0",
        100,
        Up,
        "2.251752589066721107647456163886",
        "0x2.4072db90b992ac9271b5f7c28",
        Greater,
    );
    test("10.0", "0xa.0", 1, Nearest, "2.0", "0x2.0", Less);
    test(
        "10.0",
        "0xa.0",
        100,
        Nearest,
        "2.251752589066721107647456163886",
        "0x2.4072db90b992ac9271b5f7c28",
        Greater,
    );
    test("25.0", "0x19.0", 1, Floor, "2.0", "0x2.0", Less);
    test(
        "25.0",
        "0x19.0",
        100,
        Floor,
        "3.1987425128519740085283015863898",
        "0x3.32e0ca11062aa28354de57864",
        Less,
    );
    test("25.0", "0x19.0", 1, Ceiling, "4.0", "0x4.0", Greater);
    test(
        "25.0",
        "0x19.0",
        100,
        Ceiling,
        "3.198742512851974008528301586393",
        "0x3.32e0ca11062aa28354de57868",
        Greater,
    );
    test("25.0", "0x19.0", 1, Down, "2.0", "0x2.0", Less);
    test(
        "25.0",
        "0x19.0",
        100,
        Down,
        "3.1987425128519740085283015863898",
        "0x3.32e0ca11062aa28354de57864",
        Less,
    );
    test("25.0", "0x19.0", 1, Up, "4.0", "0x4.0", Greater);
    test(
        "25.0",
        "0x19.0",
        100,
        Up,
        "3.198742512851974008528301586393",
        "0x3.32e0ca11062aa28354de57868",
        Greater,
    );
    test("25.0", "0x19.0", 1, Nearest, "4.0", "0x4.0", Greater);
    test(
        "25.0",
        "0x19.0",
        100,
        Nearest,
        "3.198742512851974008528301586393",
        "0x3.32e0ca11062aa28354de57868",
        Greater,
    );
    test("171.0", "0xab.0", 1, Floor, "4.0", "0x4.0", Less);
    test(
        "171.0",
        "0xab.0",
        100,
        Floor,
        "5.1387367300244836518109733017934",
        "0x5.23844016358a1adbeab9aaf58",
        Less,
    );
    test("171.0", "0xab.0", 1, Ceiling, "8.0", "0x8.0", Greater);
    test(
        "171.0",
        "0xab.0",
        100,
        Ceiling,
        "5.138736730024483651810973301800",
        "0x5.23844016358a1adbeab9aaf6",
        Greater,
    );
    test("171.0", "0xab.0", 1, Down, "4.0", "0x4.0", Less);
    test(
        "171.0",
        "0xab.0",
        100,
        Down,
        "5.1387367300244836518109733017934",
        "0x5.23844016358a1adbeab9aaf58",
        Less,
    );
    test("171.0", "0xab.0", 1, Up, "8.0", "0x8.0", Greater);
    test(
        "171.0",
        "0xab.0",
        100,
        Up,
        "5.138736730024483651810973301800",
        "0x5.23844016358a1adbeab9aaf6",
        Greater,
    );
    test("171.0", "0xab.0", 1, Nearest, "4.0", "0x4.0", Less);
    test(
        "171.0",
        "0xab.0",
        100,
        Nearest,
        "5.1387367300244836518109733017934",
        "0x5.23844016358a1adbeab9aaf58",
        Less,
    );
    test("0.50", "0x0.8", 1, Floor, "-2.0", "-0x2.0", Less);
    test(
        "0.50",
        "0x0.8",
        100,
        Floor,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12",
        Less,
    );
    test("0.50", "0x0.8", 1, Ceiling, "-1.0", "-0x1.0", Greater);
    test(
        "0.50",
        "0x0.8",
        100,
        Ceiling,
        "-1.963510026021423479440976332998",
        "-0x1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test("0.50", "0x0.8", 1, Down, "-1.0", "-0x1.0", Greater);
    test(
        "0.50",
        "0x0.8",
        100,
        Down,
        "-1.963510026021423479440976332998",
        "-0x1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test("0.50", "0x0.8", 1, Up, "-2.0", "-0x2.0", Less);
    test(
        "0.50",
        "0x0.8",
        100,
        Up,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12",
        Less,
    );
    test("0.50", "0x0.8", 1, Nearest, "-2.0", "-0x2.0", Less);
    test(
        "0.50",
        "0x0.8",
        100,
        Nearest,
        "-1.963510026021423479440976332998",
        "-0x1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test("1.5", "0x1.8", 1, Floor, "0.031", "0x0.08", Less);
    test(
        "1.5",
        "0x1.8",
        100,
        Floor,
        "0.03648997397857652055902366700121",
        "0x0.0957682cdeb045039a7a594ef6",
        Less,
    );
    test("1.5", "0x1.8", 1, Ceiling, "0.062", "0x0.1", Greater);
    test(
        "1.5",
        "0x1.8",
        100,
        Ceiling,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test("1.5", "0x1.8", 1, Down, "0.031", "0x0.08", Less);
    test(
        "1.5",
        "0x1.8",
        100,
        Down,
        "0.03648997397857652055902366700121",
        "0x0.0957682cdeb045039a7a594ef6",
        Less,
    );
    test("1.5", "0x1.8", 1, Up, "0.062", "0x0.1", Greater);
    test(
        "1.5",
        "0x1.8",
        100,
        Up,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test("1.5", "0x1.8", 1, Nearest, "0.031", "0x0.08", Less);
    test(
        "1.5",
        "0x1.8",
        100,
        Nearest,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test("0.25", "0x0.4", 1, Floor, "-8.0", "-0x8.0", Less);
    test(
        "0.25",
        "0x0.4",
        100,
        Floor,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608",
        Less,
    );
    test("0.25", "0x0.4", 1, Ceiling, "-4.0", "-0x4.0", Greater);
    test(
        "0.25",
        "0x0.4",
        100,
        Ceiling,
        "-4.22745353337626540808953014610",
        "-0x4.3a3a650f35f0b911b8f61f6",
        Greater,
    );
    test("0.25", "0x0.4", 1, Down, "-4.0", "-0x4.0", Greater);
    test(
        "0.25",
        "0x0.4",
        100,
        Down,
        "-4.22745353337626540808953014610",
        "-0x4.3a3a650f35f0b911b8f61f6",
        Greater,
    );
    test("0.25", "0x0.4", 1, Up, "-8.0", "-0x8.0", Less);
    test(
        "0.25",
        "0x0.4",
        100,
        Up,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608",
        Less,
    );
    test("0.25", "0x0.4", 1, Nearest, "-4.0", "-0x4.0", Greater);
    test(
        "0.25",
        "0x0.4",
        100,
        Nearest,
        "-4.22745353337626540808953014610",
        "-0x4.3a3a650f35f0b911b8f61f6",
        Greater,
    );
    test("0.75", "0x0.c", 1, Floor, "-2.0", "-0x2.0", Less);
    test(
        "0.75",
        "0x0.c",
        100,
        Floor,
        "-1.0858608797864721696268867628182",
        "-0x1.15fafa86b04db03ea5dc95322",
        Less,
    );
    test("0.75", "0x0.c", 1, Ceiling, "-1.0", "-0x1.0", Greater);
    test(
        "0.75",
        "0x0.c",
        100,
        Ceiling,
        "-1.08586087978647216962688676282",
        "-0x1.15fafa86b04db03ea5dc9532",
        Greater,
    );
    test("0.75", "0x0.c", 1, Down, "-1.0", "-0x1.0", Greater);
    test(
        "0.75",
        "0x0.c",
        100,
        Down,
        "-1.08586087978647216962688676282",
        "-0x1.15fafa86b04db03ea5dc9532",
        Greater,
    );
    test("0.75", "0x0.c", 1, Up, "-2.0", "-0x2.0", Less);
    test(
        "0.75",
        "0x0.c",
        100,
        Up,
        "-1.0858608797864721696268867628182",
        "-0x1.15fafa86b04db03ea5dc95322",
        Less,
    );
    test("0.75", "0x0.c", 1, Nearest, "-1.0", "-0x1.0", Greater);
    test(
        "0.75",
        "0x0.c",
        100,
        Nearest,
        "-1.08586087978647216962688676282",
        "-0x1.15fafa86b04db03ea5dc9532",
        Greater,
    );
    test(
        "-291.25",
        "-0x123.4",
        1390,
        Floor,
        "8.8174904142716070703935285644087214951693004367630654278002468613203749315741535377535412\
        3843555403978955740573442927713803824520866952200579988430097350977513103543777955327615852\
        3357684859340970699461031811836360286934628954819883377346331741386690538355857298753695256\
        3813260144202249576785760043778980032762256228329792781489519708460112578848545850620120026\
        30690892380218397442735137800729894567066973380565394435",
        "0x8.d1470d42170d201e7a46f2b99fee492aee3652ba927eb882325e5cb906c3782cbc07b6a418bfc54e77f451\
        84346475bc032a1527fe288dd2ad8c390f80330700eb3e5c5b1bed6a82920d478728a26dee0c5c048af40e30a16\
        f3b4c30964e6d0a7cc0dacf82a7e8cf35d4405bc25df5698b66cd6a9c727322debe1aa58beeb8321ae27bc42660\
        220d2f87fc9f45ce44941231ebdcf91262c69df6db8ede696fe4d9955e22968413ac00ebf95088",
        Less,
    );
    test(
        "-1.033975765691284593589260866745e-25",
        "-0x2.0000000000000000000000feE-21",
        1,
        Up,
        "9.7e24",
        "0x8.0E+20",
        Greater,
    );
    test(
        "3.454467422037777850154540745120159828446400145756e-77",
        "0x3.ffffffffffffffffffffffffffffffffffffffeE-64",
        162,
        Floor,
        "-2.8948022309329048855892746252171976963317496166579e76",
        "-0x4.0000000000000000000000000000000000000022E+63",
        Less,
    );
    test("-1.0", "-0x1.0", 1, Up, "NaN", "NaN", Equal);
    test("3348.0", "0xd14.0", 1, Up, "16.0", "0x1.0E+1", Greater);
    test("3.2e-27", "0x1.0E-22", 1, Up, "-6.2e26", "-0x2.0E+22", Less);
    test(
        "1.5",
        "0x1.8",
        1300,
        Nearest,
        "0.0364899739785765205590236670012444328068403953395658929528727461283450292829458978513262\
        8271541587540136559070905154605166845551399719604971048449908492453988504452460031979188171\
        1979959621394810658383760535800141356088196421485073524341067751030212963440354008280069317\
        3453599056448276547657704910000804534631287802594626439952900605659241073192209831394725029\
        93320494447154101039363080667663",
        "0x0.0957682cdeb045039a7a594ef6c7474adc4aad782471d38bdfe1f214780f0beaa243b9c5207eb5e08470bd\
        3e07fb720d154bf5034b7c636ecd16433a05e0dfcb29f3b35aeee35741ee808ca587bc58330193f72224f994dba\
        916e95e5c9858f947c1067edf057605d578f0140d26244cd6d5fa00e45c7173b58f8dd213446a163ac684cda561\
        383fae2317b5f82ff515a654df15208025fcab27e3daa62fc0b1ce0e98",
        Greater,
    );
}

#[test]
fn test_digamma_rational_prec_round() {
    let test = |x: &str, prec: u64, rm: RoundingMode, out: &str, out_hex: &str, o: Ordering| {
        oracle_row!(
            "flint",
            "arf_gamma",
            "BigExponentFloat::digamma_rational_prec_round({x}, {prec}, {rm}) = ({out_hex}, {o:?})"
        );
        oracle_row!(
            "azurite",
            "az_big_exponent_float_digamma_rational",
            "BigExponentFloat::digamma_rational_prec_round({x}, {prec}, {rm}) = ({out_hex}, {o:?})"
        );

        let r = digamma_rational_prec_round_all(&Rational::from_str(x).unwrap(), prec, rm);
        assert_eq!(format!("{:?}", r.0), out_hex, "{x} {prec} {rm}");
        assert_eq!(r.0.to_string(), out);
        assert_eq!(r.1, o, "{x} {prec} {rm}");
    };
    test("0", 10, Floor, "NaN", "NaN", Equal);
    test("0", 10, Ceiling, "NaN", "NaN", Equal);
    test("0", 10, Down, "NaN", "NaN", Equal);
    test("0", 10, Up, "NaN", "NaN", Equal);
    test("0", 10, Nearest, "NaN", "NaN", Equal);
    test("0", 10, Exact, "NaN", "NaN", Equal);
    test("1", 10, Floor, "-0.578", "-0x0.94", Less);
    test("1", 10, Ceiling, "-0.57715", "-0x0.93c", Greater);
    test("1", 10, Down, "-0.57715", "-0x0.93c", Greater);
    test("1", 10, Up, "-0.578", "-0x0.94", Less);
    test("1", 10, Nearest, "-0.57715", "-0x0.93c", Greater);
    test("2", 10, Floor, "0.42236", "0x0.6c2", Less);
    test("2", 10, Ceiling, "0.4229", "0x0.6c4", Greater);
    test("2", 10, Down, "0.42236", "0x0.6c2", Less);
    test("2", 10, Up, "0.4229", "0x0.6c4", Greater);
    test("2", 10, Nearest, "0.4229", "0x0.6c4", Greater);
    test("3", 10, Floor, "0.922", "0x0.ec", Less);
    test("3", 10, Ceiling, "0.92285", "0x0.ec4", Greater);
    test("3", 10, Down, "0.922", "0x0.ec", Less);
    test("3", 10, Up, "0.92285", "0x0.ec4", Greater);
    test("3", 10, Nearest, "0.92285", "0x0.ec4", Greater);
    test("5", 10, Floor, "1.5059", "0x1.818", Less);
    test("5", 10, Ceiling, "1.508", "0x1.82", Greater);
    test("5", 10, Down, "1.5059", "0x1.818", Less);
    test("5", 10, Up, "1.508", "0x1.82", Greater);
    test("5", 10, Nearest, "1.5059", "0x1.818", Less);
    test("25", 10, Floor, "3.195", "0x3.32", Less);
    test("25", 10, Ceiling, "3.1992", "0x3.33", Greater);
    test("25", 10, Down, "3.195", "0x3.32", Less);
    test("25", 10, Up, "3.1992", "0x3.33", Greater);
    test("25", 10, Nearest, "3.1992", "0x3.33", Greater);
    test("1/2", 10, Floor, "-1.965", "-0x1.f7", Less);
    test("1/2", 10, Ceiling, "-1.9629", "-0x1.f68", Greater);
    test("1/2", 10, Down, "-1.9629", "-0x1.f68", Greater);
    test("1/2", 10, Up, "-1.965", "-0x1.f7", Less);
    test("1/2", 10, Nearest, "-1.9629", "-0x1.f68", Greater);
    test("1/3", 10, Floor, "-3.133", "-0x3.22", Less);
    test("1/3", 10, Ceiling, "-3.1289", "-0x3.21", Greater);
    test("1/3", 10, Down, "-3.1289", "-0x3.21", Greater);
    test("1/3", 10, Up, "-3.133", "-0x3.22", Less);
    test("1/3", 10, Nearest, "-3.133", "-0x3.22", Less);
    test("1/4", 10, Floor, "-4.234", "-0x4.3c", Less);
    test("1/4", 10, Ceiling, "-4.2266", "-0x4.3a", Greater);
    test("1/4", 10, Down, "-4.2266", "-0x4.3a", Greater);
    test("1/4", 10, Up, "-4.234", "-0x4.3c", Less);
    test("1/4", 10, Nearest, "-4.2266", "-0x4.3a", Greater);
    test("1/6", 10, Floor, "-6.3359", "-0x6.56", Less);
    test("1/6", 10, Ceiling, "-6.328", "-0x6.54", Greater);
    test("1/6", 10, Down, "-6.328", "-0x6.54", Greater);
    test("1/6", 10, Up, "-6.3359", "-0x6.56", Less);
    test("1/6", 10, Nearest, "-6.3359", "-0x6.56", Less);
    test("2/3", 10, Floor, "-1.3184", "-0x1.518", Less);
    test("2/3", 10, Ceiling, "-1.316", "-0x1.51", Greater);
    test("2/3", 10, Down, "-1.316", "-0x1.51", Greater);
    test("2/3", 10, Up, "-1.3184", "-0x1.518", Less);
    test("2/3", 10, Nearest, "-1.3184", "-0x1.518", Less);
    test("-1/2", 10, Floor, "0.036438", "0x0.0954", Less);
    test("-1/2", 10, Ceiling, "0.03650", "0x0.0958", Greater);
    test("-1/2", 10, Down, "0.036438", "0x0.0954", Less);
    test("-1/2", 10, Up, "0.03650", "0x0.0958", Greater);
    test("-1/2", 10, Nearest, "0.03650", "0x0.0958", Greater);
    test("-1", 10, Floor, "NaN", "NaN", Equal);
    test("-1", 10, Ceiling, "NaN", "NaN", Equal);
    test("-1", 10, Down, "NaN", "NaN", Equal);
    test("-1", 10, Up, "NaN", "NaN", Equal);
    test("-1", 10, Nearest, "NaN", "NaN", Equal);
    test("-1", 10, Exact, "NaN", "NaN", Equal);
    test("-2", 10, Floor, "NaN", "NaN", Equal);
    test("-2", 10, Ceiling, "NaN", "NaN", Equal);
    test("-2", 10, Down, "NaN", "NaN", Equal);
    test("-2", 10, Up, "NaN", "NaN", Equal);
    test("-2", 10, Nearest, "NaN", "NaN", Equal);
    test("-2", 10, Exact, "NaN", "NaN", Equal);
    test("-5/2", 10, Floor, "1.102", "0x1.1a", Less);
    test("-5/2", 10, Ceiling, "1.1035", "0x1.1a8", Greater);
    test("-5/2", 10, Down, "1.102", "0x1.1a", Less);
    test("-5/2", 10, Up, "1.1035", "0x1.1a8", Greater);
    test("-5/2", 10, Nearest, "1.1035", "0x1.1a8", Greater);
    test("-7/3", 10, Floor, "2.859", "0x2.dc", Less);
    test("-7/3", 10, Ceiling, "2.8633", "0x2.dd", Greater);
    test("-7/3", 10, Down, "2.859", "0x2.dc", Less);
    test("-7/3", 10, Up, "2.8633", "0x2.dd", Greater);
    test("-7/3", 10, Nearest, "2.859", "0x2.dc", Less);
    test("22/7", 10, Floor, "0.97754", "0x0.fa4", Less);
    test("22/7", 10, Ceiling, "0.9785", "0x0.fa8", Greater);
    test("22/7", 10, Down, "0.97754", "0x0.fa4", Less);
    test("22/7", 10, Up, "0.9785", "0x0.fa8", Greater);
    test("22/7", 10, Nearest, "0.97754", "0x0.fa4", Less);
    test("1000001/1000", 10, Floor, "6.906", "0x6.e8", Less);
    test("1000001/1000", 10, Ceiling, "6.9141", "0x6.ea", Greater);
    test("1000001/1000", 10, Down, "6.906", "0x6.e8", Less);
    test("1000001/1000", 10, Up, "6.9141", "0x6.ea", Greater);
    test("1000001/1000", 10, Nearest, "6.906", "0x6.e8", Less);
    test("-1000001/1000", 10, Floor, "1006.0", "0x3ee.0", Less);
    test("-1000001/1000", 10, Ceiling, "1007.0", "0x3ef.0", Greater);
    test("-1000001/1000", 10, Down, "1006.0", "0x3ee.0", Less);
    test("-1000001/1000", 10, Up, "1007.0", "0x3ef.0", Greater);
    test("-1000001/1000", 10, Nearest, "1007.0", "0x3ef.0", Greater);
    test(
        "1/1267650600228229401496703205376",
        10,
        Floor,
        "-1.2701e30",
        "-0x1.008E+25",
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Ceiling,
        "-1.3e30",
        "-0x1.0E+25",
        Greater,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Down,
        "-1.3e30",
        "-0x1.0E+25",
        Greater,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Up,
        "-1.2701e30",
        "-0x1.008E+25",
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Nearest,
        "-1.3e30",
        "-0x1.0E+25",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Floor,
        "1.2664e30",
        "0xf.fcE+24",
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Ceiling,
        "1.3e30",
        "0x1.0E+25",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Down,
        "1.2664e30",
        "0xf.fcE+24",
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Up,
        "1.3e30",
        "0x1.0E+25",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Nearest,
        "1.3e30",
        "0x1.0E+25",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Floor,
        "-0.578",
        "-0x0.94",
        Less,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Ceiling,
        "-0.57715",
        "-0x0.93c",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Down,
        "-0.57715",
        "-0x0.93c",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Up,
        "-0.578",
        "-0x0.94",
        Less,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Nearest,
        "-0.57715",
        "-0x0.93c",
        Greater,
    );
    test("100000000", 10, Floor, "18.406", "0x12.68", Less);
    test("100000000", 10, Ceiling, "18.44", "0x12.7", Greater);
    test("100000000", 10, Down, "18.406", "0x12.68", Less);
    test("100000000", 10, Up, "18.44", "0x12.7", Greater);
    test("100000000", 10, Nearest, "18.406", "0x12.68", Less);
    test("200000001/2", 10, Floor, "18.406", "0x12.68", Less);
    test("200000001/2", 10, Ceiling, "18.44", "0x12.7", Greater);
    test("200000001/2", 10, Down, "18.406", "0x12.68", Less);
    test("200000001/2", 10, Up, "18.44", "0x12.7", Greater);
    test("200000001/2", 10, Nearest, "18.406", "0x12.68", Less);
    test("-200000001/2", 10, Floor, "18.406", "0x12.68", Less);
    test("-200000001/2", 10, Ceiling, "18.44", "0x12.7", Greater);
    test("-200000001/2", 10, Down, "18.406", "0x12.68", Less);
    test("-200000001/2", 10, Up, "18.44", "0x12.7", Greater);
    test("-200000001/2", 10, Nearest, "18.406", "0x12.68", Less);
    test("-200000003/2", 10, Floor, "18.406", "0x12.68", Less);
    test("-200000003/2", 10, Ceiling, "18.44", "0x12.7", Greater);
    test("-200000003/2", 10, Down, "18.406", "0x12.68", Less);
    test("-200000003/2", 10, Up, "18.44", "0x12.7", Greater);
    test("-200000003/2", 10, Nearest, "18.406", "0x12.68", Less);
    test("0", 100, Floor, "NaN", "NaN", Equal);
    test("0", 100, Ceiling, "NaN", "NaN", Equal);
    test("0", 100, Down, "NaN", "NaN", Equal);
    test("0", 100, Up, "NaN", "NaN", Equal);
    test("0", 100, Nearest, "NaN", "NaN", Equal);
    test(
        "1",
        100,
        Floor,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811",
        Less,
    );
    test(
        "1",
        100,
        Ceiling,
        "-0.577215664901532860606512090082",
        "-0x0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test(
        "1",
        100,
        Down,
        "-0.577215664901532860606512090082",
        "-0x0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test(
        "1",
        100,
        Up,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811",
        Less,
    );
    test(
        "1",
        100,
        Nearest,
        "-0.577215664901532860606512090082",
        "-0x0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test(
        "2",
        100,
        Floor,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8",
        Less,
    );
    test(
        "2",
        100,
        Ceiling,
        "0.422784335098467139393487909918",
        "0x0.6c3b981c824f385b2e41c07f",
        Greater,
    );
    test(
        "2",
        100,
        Down,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8",
        Less,
    );
    test(
        "2",
        100,
        Up,
        "0.422784335098467139393487909918",
        "0x0.6c3b981c824f385b2e41c07f",
        Greater,
    );
    test(
        "2",
        100,
        Nearest,
        "0.422784335098467139393487909918",
        "0x0.6c3b981c824f385b2e41c07f",
        Greater,
    );
    test(
        "3",
        100,
        Floor,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef",
        Less,
    );
    test(
        "3",
        100,
        Ceiling,
        "0.922784335098467139393487909918",
        "0x0.ec3b981c824f385b2e41c07f",
        Greater,
    );
    test(
        "3",
        100,
        Down,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef",
        Less,
    );
    test(
        "3",
        100,
        Up,
        "0.922784335098467139393487909918",
        "0x0.ec3b981c824f385b2e41c07f",
        Greater,
    );
    test(
        "3",
        100,
        Nearest,
        "0.922784335098467139393487909918",
        "0x0.ec3b981c824f385b2e41c07f",
        Greater,
    );
    test(
        "5",
        100,
        Floor,
        "1.506117668431800472726821243250",
        "0x1.8190ed71d7a48db0839715d44",
        Less,
    );
    test(
        "5",
        100,
        Ceiling,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46",
        Greater,
    );
    test(
        "5",
        100,
        Down,
        "1.506117668431800472726821243250",
        "0x1.8190ed71d7a48db0839715d44",
        Less,
    );
    test(
        "5",
        100,
        Up,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46",
        Greater,
    );
    test(
        "5",
        100,
        Nearest,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46",
        Greater,
    );
    test(
        "25",
        100,
        Floor,
        "3.1987425128519740085283015863898",
        "0x3.32e0ca11062aa28354de57864",
        Less,
    );
    test(
        "25",
        100,
        Ceiling,
        "3.198742512851974008528301586393",
        "0x3.32e0ca11062aa28354de57868",
        Greater,
    );
    test(
        "25",
        100,
        Down,
        "3.1987425128519740085283015863898",
        "0x3.32e0ca11062aa28354de57864",
        Less,
    );
    test(
        "25",
        100,
        Up,
        "3.198742512851974008528301586393",
        "0x3.32e0ca11062aa28354de57868",
        Greater,
    );
    test(
        "25",
        100,
        Nearest,
        "3.198742512851974008528301586393",
        "0x3.32e0ca11062aa28354de57868",
        Greater,
    );
    test(
        "1/2",
        100,
        Floor,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12",
        Less,
    );
    test(
        "1/2",
        100,
        Ceiling,
        "-1.963510026021423479440976332998",
        "-0x1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test(
        "1/2",
        100,
        Down,
        "-1.963510026021423479440976332998",
        "-0x1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test(
        "1/2",
        100,
        Up,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12",
        Less,
    );
    test(
        "1/2",
        100,
        Nearest,
        "-1.963510026021423479440976332998",
        "-0x1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test(
        "1/3",
        100,
        Floor,
        "-3.1320337800208063229964190742901",
        "-0x3.21ccf73f28185655653d71764",
        Less,
    );
    test(
        "1/3",
        100,
        Ceiling,
        "-3.132033780020806322996419074287",
        "-0x3.21ccf73f28185655653d7176",
        Greater,
    );
    test(
        "1/3",
        100,
        Down,
        "-3.132033780020806322996419074287",
        "-0x3.21ccf73f28185655653d7176",
        Greater,
    );
    test(
        "1/3",
        100,
        Up,
        "-3.1320337800208063229964190742901",
        "-0x3.21ccf73f28185655653d71764",
        Less,
    );
    test(
        "1/3",
        100,
        Nearest,
        "-3.132033780020806322996419074287",
        "-0x3.21ccf73f28185655653d7176",
        Greater,
    );
    test(
        "1/4",
        100,
        Floor,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608",
        Less,
    );
    test(
        "1/4",
        100,
        Ceiling,
        "-4.22745353337626540808953014610",
        "-0x4.3a3a650f35f0b911b8f61f6",
        Greater,
    );
    test(
        "1/4",
        100,
        Down,
        "-4.22745353337626540808953014610",
        "-0x4.3a3a650f35f0b911b8f61f6",
        Greater,
    );
    test(
        "1/4",
        100,
        Up,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608",
        Less,
    );
    test(
        "1/4",
        100,
        Nearest,
        "-4.22745353337626540808953014610",
        "-0x4.3a3a650f35f0b911b8f61f6",
        Greater,
    );
    test(
        "1/6",
        100,
        Floor,
        "-6.3321275053749147924249615748516",
        "-0x6.55064ee5aff46aaa33b694918",
        Less,
    );
    test(
        "1/6",
        100,
        Ceiling,
        "-6.332127505374914792424961574845",
        "-0x6.55064ee5aff46aaa33b69491",
        Greater,
    );
    test(
        "1/6",
        100,
        Down,
        "-6.332127505374914792424961574845",
        "-0x6.55064ee5aff46aaa33b69491",
        Greater,
    );
    test(
        "1/6",
        100,
        Up,
        "-6.3321275053749147924249615748516",
        "-0x6.55064ee5aff46aaa33b694918",
        Less,
    );
    test(
        "1/6",
        100,
        Nearest,
        "-6.332127505374914792424961574845",
        "-0x6.55064ee5aff46aaa33b69491",
        Greater,
    );
    test(
        "2/3",
        100,
        Floor,
        "-1.3182344157865884724023408166461",
        "-0x1.5177cf8843db35582a8bb58b2",
        Less,
    );
    test(
        "2/3",
        100,
        Ceiling,
        "-1.318234415786588472402340816645",
        "-0x1.5177cf8843db35582a8bb58b",
        Greater,
    );
    test(
        "2/3",
        100,
        Down,
        "-1.318234415786588472402340816645",
        "-0x1.5177cf8843db35582a8bb58b",
        Greater,
    );
    test(
        "2/3",
        100,
        Up,
        "-1.3182344157865884724023408166461",
        "-0x1.5177cf8843db35582a8bb58b2",
        Less,
    );
    test(
        "2/3",
        100,
        Nearest,
        "-1.318234415786588472402340816645",
        "-0x1.5177cf8843db35582a8bb58b",
        Greater,
    );
    test(
        "-1/2",
        100,
        Floor,
        "0.03648997397857652055902366700121",
        "0x0.0957682cdeb045039a7a594ef6",
        Less,
    );
    test(
        "-1/2",
        100,
        Ceiling,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test(
        "-1/2",
        100,
        Down,
        "0.03648997397857652055902366700121",
        "0x0.0957682cdeb045039a7a594ef6",
        Less,
    );
    test(
        "-1/2",
        100,
        Up,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test(
        "-1/2",
        100,
        Nearest,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test(
        "-8589934591/16777216",
        3139,
        Floor,
        "-16777209.76069893437668999374423310243598480863371591192950773338083986136384341466194087\
        6114464799254159351726199022224386222378603893944781990472653865816610557082515349029116405\
        3558247838479980872635056015144209592928801586533007171922161955385805603211719899516441946\
        3572007660188441079255651959546002166828439881674234891553639738035692420627595582465658640\
        0910254483372925774060336733888702642824473507427019027869973664988977130402561303324675801\
        3031039829592415883550658330389129238778675865180402912766068707404432733883512419946757526\
        8078571193854376711431805174686173186436730348857770270204520203873697914665577043185933835\
        1056756089447257101135887925442781965088635816629529439028022156206461174012013534321395484\
        0282574680906757161798763893534776253478051431852328519423959778800884625116378602849560765\
        4546959001185774158835442448090802463949037128181482139224183785852738951693057988825086130\
        411055890680325326440720544290826155385",
        "-0xfffff9.c2bd2a553ffba721a2e462e34c97d5996e35cf4c0cc8d49527140753242fd03caca68e8d25e076d2\
        26fa2a9054f4e0a4c23e12109bfe391ea45b829429d8c4599e62a78f4fe2cffc54d3325010cdda6a4e90a068778\
        c13f70c8fe31595d40867729f6b1dd4dfa25b63d6dd6c3bc60cb0923b700ea5b52042dbccb2cc8bff5f2ce13554\
        081524d1a264f2190588ed4f832daa8a5393ddfd0ef45ba93ae42c04b48ce7ff0cbef748aa23754eca9d25905bf\
        09ad45fa5ce550ebdcef71d651814013d77819deb5485890df3b0e8a8f878aa2c84307a5d712ec6a57d01616452\
        02d71b7d7e03812bf6e01ff4e37e2dee7471b0333069f31d3f34fe435fc551642ce7a307ecbcab1dc3c3c8e1aa3\
        d8d58c63abb5817e4c0d92c76bb62c7614b90b4639734eefa88dae2d8222987a517504a688f1884ce1815c2e4e3\
        4193ffaffdfb84cd15260740a44acf3c66deb486660427d687dfee6b4caf2de14663c4d3fc6f9867bab9d721341\
        3a41e24f4bfed58007fcac54aace736150c0f468608ccd2acf738a889ff984",
        Less,
    );
    test("511/9007199254741056", 2, Up, "-2.6e13", "-0x1.8E+11", Less);
    test(
        "-32/116056878683004400771792895",
        2,
        Nearest,
        "3.6e24",
        "0x3.0E+20",
        Greater,
    );
    test("1", 1, Up, "-1.0", "-0x1.0", Less);
    test("1/2", 1, Up, "-2.0", "-0x2.0", Less);
    test("3348", 1, Up, "16.0", "0x1.0E+1", Greater);
    test(
        "1/75557863725914324467712",
        2,
        Up,
        "-1.1e23",
        "-0x1.8E+19",
        Less,
    );
    test(
        "1/3",
        1300,
        Nearest,
        "-3.132033780020806322996419074287268854155428296720418064192751203035170757168755063089433\
        1896183749671246976980892771438799105366003995266427025028195273705879673161910203962575042\
        8140174684386644471541936694279585028387783334697760043648058554289158588259528675594517234\
        9464595574900606041971899175378592334200224992124676832520702030981145686453689171276980255\
        46958586681842900786024807060647",
        "-0x3.21ccf73f28185655653d717606e2bb4d0eb94eb54dc00d131766fb7e7e414aff3f5a4225c1a1d6ff7e893\
        f660670039381730d044396aaaedcc0e53052705f0cf11b6481f97303e65e4336cb0f507ee664df1fafbe0fc718\
        22bc604adcdf8980449741641b0e274394536d5dce66078aafab71485f1ac7466acb9f1552a5dc824afc622588a\
        ebd266ad2c54a0d61e7375941ed414b5f5c9e66d9b6fb897e2c419862c",
        Greater,
    );
    test(
        "-1/3",
        1300,
        Floor,
        "1.6817655842134115275976591833548868781286379513723225113771337323529524239575988205946917\
        9859368520173152471639178938169088551589363488150709574921193569128365082721598437748049081\
        2419628570470239297876399084653390515760373628660006048602842817147903303497037743841010219\
        3023214856786135686542962124447414360287153649497733521388009131613956978635730074164171077\
        4111909926887744570512429896242",
        "0x1.ae883077bc24caa7d5744a74f48aae7e90deedb23964e31046977056a92faade22fd05bb93fa2c30ec6a20\
        36377fa77139b170cc8378c0b7a6a2cd75736aac0aaaec34ea0506e38eced56ca4ef05b165f28fef97a3566f068\
        e246b3152b4eb722d8aaadae0dd069166ada78f5f877bfb1591fa2dd8256ec1e153d13502a1b2dde46ec6d63e17\
        77ccc388335cf991880661ba969a22c10095aa93ba9b9386a19dcf8da",
        Less,
    );
}

// Arguments with huge or tiny exponents, or close to a zero of the digamma function
#[test]
fn test_digamma_prec_round_extreme() {
    let test = |s, rm, out: &str, o_out: Ordering| {
        let x = hex(s);
        let (y, o) = digamma_prec_round_all(&x, 10, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_digamma",
            "({x:?}).digamma_prec_round(10, {rm}) = ({out}, {o:?})"
        );
        oracle_row!(
            "flint",
            "arf_gamma",
            "({x:?}).digamma_prec_round(10, {rm}) = ({out}, {o:?})"
        );
        assert_eq!(format!("{y:?}"), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        "-0x1.008E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        "-0x1.008E+10000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        "-0x1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Floor,
        "0xf.fcE+9999999999999999999999",
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        Up,
        "0x1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        Nearest,
        "0x1.0E+10000000000000000000000",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        Floor,
        "-0x5.56E+9999999999999999999999",
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Up,
        "-0x5.56E+9999999999999999999999",
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        Nearest,
        "-0x5.56E+9999999999999999999999",
        Less,
    );
    test(
        "-7.0E-10000000000000000000000",
        Floor,
        "0x2.49E+9999999999999999999999",
        Less,
    );
    test(
        "-7.0E-10000000000000000000000",
        Up,
        "0x2.4aE+9999999999999999999999",
        Greater,
    );
    test(
        "-7.0E-10000000000000000000000",
        Nearest,
        "0x2.49E+9999999999999999999999",
        Less,
    );
    test("1.0E+10000000000000000000000", Floor, "0x5.deE+18", Less);
    test("1.0E+10000000000000000000000", Up, "0x5.eE+18", Greater);
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        "0x5.eE+18",
        Greater,
    );
    test("1.8E+10000000000000000000000", Floor, "0x5.deE+18", Less);
    test("1.8E+10000000000000000000000", Up, "0x5.eE+18", Greater);
    test(
        "1.8E+10000000000000000000000",
        Nearest,
        "0x5.eE+18",
        Greater,
    );
    test("1.0E+4611686018427387904", Floor, "0xb.14E+15", Less);
    test("1.0E+4611686018427387904", Up, "0xb.18E+15", Greater);
    test("1.0E+4611686018427387904", Nearest, "0xb.18E+15", Greater);
    test(
        "1.0E-4611686018427387904",
        Floor,
        "-0x1.008E+4611686018427387904",
        Less,
    );
    test(
        "1.0E-4611686018427387904",
        Up,
        "-0x1.008E+4611686018427387904",
        Less,
    );
    test(
        "1.0E-4611686018427387904",
        Nearest,
        "-0x1.0E+4611686018427387904",
        Greater,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18",
        Floor,
        "-0x3.a4E-52",
        Less,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18",
        Up,
        "-0x3.a4E-52",
        Less,
    );
    test(
        "1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f18",
        Nearest,
        "-0x3.a3E-52",
        Greater,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8",
        Floor,
        "-0x7.2E-51",
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8",
        Up,
        "-0x7.2E-51",
        Less,
    );
    test(
        "-0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c8",
        Nearest,
        "-0x7.1eE-51",
        Greater,
    );
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_1() {
    BigExponentFloat::ONE.digamma_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_2() {
    BigExponentFloat::from(0.5).digamma_prec_round(10, Exact);
}

#[test]
#[should_panic]
fn digamma_rational_prec_round_fail_1() {
    BigExponentFloat::digamma_rational_prec_round(Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn digamma_rational_prec_round_fail_2() {
    BigExponentFloat::digamma_rational_prec_round(Rational::from_unsigneds(1u32, 3), 10, Exact);
}

fn digamma_prec_round_properties_helper(x: &BigExponentFloat, prec: u64, rm: RoundingMode) {
    let r = digamma_prec_round_all(x, prec, rm);
    if !r.0.is_finite() || r.0.is_zero() {
        assert_eq!(r.1, Equal);
    } else {
        assert!(r.0.get_prec().unwrap() <= prec);
    }
    if *x >= 1.5 {
        assert!(r.0 > 0u32);
    } else if *x > 0u32 && *x <= 1.4375 {
        assert!(r.0 < 0u32);
    }
    if rm == Exact {
        assert_eq!(r.1, Equal);
    } else {
        // The result lies between the results rounded down and up.
        let floor = digamma_prec_round_all(x, prec, Floor);
        let ceiling = digamma_prec_round_all(x, prec, Ceiling);
        assert!(floor.0 <= r.0 && r.0 <= ceiling.0 || r.0.is_nan());
        assert_ne!(floor.1, Greater);
        assert_ne!(ceiling.1, Less);
        if r.1 == Equal {
            assert!(same_pair(&digamma_prec_round_all(x, prec, Exact), &r));
        }
        // Rounding in one direction twice is rounding once.
        if rm != Nearest {
            let (y, o) = digamma_prec_round_all(x, prec + 16, rm);
            let (z, oz) = y.round_to_prec_round(prec, rm);
            assert!(same(&z, &r.0));
            assert_eq!(if o == Equal { oz } else { o }, r.1);
        }
    }
    // A `BigExponentFloat` that is not too large or too small gives the same result as the equal
    // `Rational`.
    if x.is_finite() && exponent_is_moderate(x) {
        let q = Rational::exact_from(x);
        assert!(same_pair(
            &digamma_rational_prec_round_all(&q, prec, rm),
            &r
        ));
    }
}

#[test]
fn digamma_prec_round_properties() {
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9().test_properties(
        |(x, prec, rm)| {
            digamma_prec_round_properties_helper(&x, prec, rm);
        },
    );

    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 512);
    config.insert("mean_stripe_n", 128);
    config.insert("mean_small_n", 512);
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9().test_properties_with_config(
        &config,
        |(x, prec, rm)| {
            digamma_prec_round_properties_helper(&x, prec, rm);
        },
    );
}

#[test]
fn digamma_prec_round_float_agreement_properties() {
    float_unsigned_pair_gen_var_1().test_properties(|(x, prec)| {
        for rm in exhaustive_rounding_modes() {
            if rm == Exact {
                continue;
            }
            let x = &x;
            let (f, fo) = x.digamma_prec_round_ref(prec, rm);
            if float_result_comparable(&f, fo) {
                let r = digamma_prec_round_all(&float_to_big_exponent_float(x), prec, rm);
                assert!(same(&r.0, &float_to_big_exponent_float(&f)));
                assert_eq!(r.1, fo);
            }
        }
    });
}

#[test]
fn digamma_rational_prec_round_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        let r = digamma_rational_prec_round_all(&x, prec, rm);
        if !r.0.is_finite() || r.0.is_zero() {
            assert_eq!(r.1, Equal);
        } else {
            assert!(r.0.get_prec().unwrap() <= prec);
        }
        if x >= 1.5 {
            assert!(r.0 > 0u32);
        } else if x > 0u32 && x <= 1.4375 {
            assert!(r.0 < 0u32);
        }
        if rm == Exact {
            assert_eq!(r.1, Equal);
        } else {
            if rm != Nearest {
                let (y, o) = digamma_rational_prec_round_all(&x, prec + 16, rm);
                let (z, oz) = y.round_to_prec_round(prec, rm);
                assert!(same(&z, &r.0));
                assert_eq!(if o == Equal { oz } else { o }, r.1);
            }
        }
    });
}

#[test]
fn digamma_rational_prec_round_float_agreement_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        if rm == Exact {
            return;
        }
        let x = &x;
        let (f, fo) = Float::digamma_rational_prec_round_ref(x, prec, rm);
        if float_result_comparable(&f, fo) {
            let r = digamma_rational_prec_round_all(x, prec, rm);
            assert!(same(&r.0, &float_to_big_exponent_float(&f)));
            assert_eq!(r.1, fo);
        }
    });
}

// Checks that an enclosure contains the value, given the value rounded down and up at a much higher
// precision, and that it is narrow.
fn check_bracket(
    (lo, hi): &(BigExponentFloat, BigExponentFloat),
    floor: &BigExponentFloat,
    ceiling: &BigExponentFloat,
    w: u64,
) {
    assert!(lo <= floor);
    assert!(ceiling <= hi);
    // The error is small relative to 1 or to the value.
    let size = floor.abs() + BigExponentFloat::ONE;
    assert!(hi - lo <= size >> (w - 8));
}

#[test]
fn digamma_bracket_properties() {
    let mut config = GenConfig::new();
    config.insert("mean_exponent_bits_n", 3);
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9().test_properties_with_config(
        &config,
        |(x, prec, _)| {
            if x.is_finite() && !x.is_zero() && (x > 0u32 || !x.is_integer()) {
                let w = prec + 32;
                let floor = x.digamma_prec_round_ref(w + 200, Floor).0;
                let ceiling = x.digamma_prec_round_ref(w + 200, Ceiling).0;
                check_bracket(&digamma_bracket(&x, w).unwrap(), &floor, &ceiling, w);
            }
        },
    );

    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, _)| {
        if x > 0u32 || !x.is_integer() {
            let w = prec + 32;
            let floor = BigExponentFloat::digamma_rational_prec_round_ref(&x, w + 200, Floor).0;
            let ceiling = BigExponentFloat::digamma_rational_prec_round_ref(&x, w + 200, Ceiling).0;
            check_bracket(
                &digamma_rational_bracket(&x, w).unwrap(),
                &floor,
                &ceiling,
                w,
            );
        }
    });
}

#[test]
fn test_digamma_bracket() {
    // Many Ziv levels, so that the series ends after an even and an odd number of terms, and the
    // harmonic sum has an even and an odd number of terms
    for s in ["1", "1/3", "2/7", "5/2", "10/3", "100/3", "-1/3", "-1/2", "-22/7", "-1000001/3"] {
        let x = Rational::from_str(s).unwrap();
        let floor = BigExponentFloat::digamma_rational_prec_round_ref(&x, 1500, Floor).0;
        let ceiling = BigExponentFloat::digamma_rational_prec_round_ref(&x, 1500, Ceiling).0;
        for w in (32..200).chain(1000..1100) {
            check_bracket(
                &digamma_rational_bracket(&x, w).unwrap(),
                &floor,
                &ceiling,
                w,
            );
        }
    }
}

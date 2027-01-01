// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::cmp::Ordering::{self, *};
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{
    Infinity, NaN, NegativeInfinity, NegativeOne, NegativeZero, One, Zero,
};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{Digamma, DigammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_base::test_util::generators::common::GenConfig;
use malachite_base::test_util::generators::{
    primitive_float_gen, unsigned_gen_var_11, unsigned_rounding_mode_pair_gen_var_3,
};
use malachite_float::float::gamma::digamma::{
    primitive_float_digamma, primitive_float_digamma_rational,
};
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, exponent_in_gate, parse_hex_string,
    rug_round_try_from_rounding_mode, to_hex_string,
};
use malachite_float::test_util::float::gamma::digamma::{
    rug_digamma_prec_round, rug_digamma_rational_prec_round,
};
use malachite_float::test_util::generators::{
    float_gen, float_gen_var_12, float_rounding_mode_pair_gen_var_47,
    float_unsigned_pair_gen_var_1, float_unsigned_pair_gen_var_4,
    float_unsigned_rounding_mode_triple_gen_var_36,
    rational_unsigned_rounding_mode_triple_gen_var_10,
};
use malachite_float::{ComparableFloat, ComparableFloatRef, Float};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::Rational;
use malachite_q::test_util::generators::{rational_gen, rational_unsigned_pair_gen_var_3};
use std::panic::catch_unwind;

#[test]
fn test_digamma() {
    let test = |s, s_hex, out: &str, out_hex: &str| {
        let x = parse_hex_string(s_hex);
        assert_eq!(x.to_string(), s);

        let digamma = x.clone().digamma();
        assert!(digamma.is_valid());

        assert_eq!(digamma.to_string(), out);
        assert_eq!(to_hex_string(&digamma), out_hex);

        let digamma_alt = (&x).digamma();
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );

        let mut digamma_alt = x.clone();
        digamma_alt.digamma_assign();
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
    };
    test("NaN", "NaN", "NaN", "NaN");
    test("Infinity", "Infinity", "Infinity", "Infinity");
    test("-Infinity", "-Infinity", "NaN", "NaN");
    test("0.0", "0x0.0", "-Infinity", "-Infinity");
    test("-0.0", "-0x0.0", "Infinity", "Infinity");
    test("1.0", "0x1.0#1", "-0.50", "-0x0.8#1");
    test("2.0", "0x2.0#1", "0.50", "0x0.8#1");
    test("3.0", "0x3.0#2", "1.0", "0x1.0#2");
    test("4.0", "0x4.0#1", "1.0", "0x1.0#1");
    test("5.0", "0x5.0#3", "1.5", "0x1.8#3");
    test("10.0", "0xa.0#3", "2.5", "0x2.8#3");
    test("25.0", "0x19.0#5", "3.25", "0x3.4#5");
    test("171.0", "0xab.0#8", "5.125", "0x5.20#8");
    test("0.50", "0x0.8#1", "-2.0", "-0x2.0#1");
    test("1.5", "0x1.8#2", "0.031", "0x0.08#2");
    test("0.25", "0x0.4#1", "-4.0", "-0x4.0#1");
    test("0.75", "0x0.c#2", "-1.0", "-0x1.0#2");
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        "-10.423754940411076",
        "-0xa.6c7b342a9581#52",
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        "1.0348224890596218",
        "0x1.08ea206bad282#52",
    );
    test("-0.50", "-0x0.8#1", "0.031", "0x0.08#1");
    test("-1.5", "-0x1.8#2", "0.75", "0x0.c#2");
    test("-2.5", "-0x2.8#3", "1.0", "0x1.0#3");
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        "9.2450730500529481",
        "0x9.3ebd1b7f1bbf#52",
    );
    test("-1.0", "-0x1.0#1", "NaN", "NaN");
    test("-2.0", "-0x2.0#1", "NaN", "NaN");
    test("-100.5", "-0x64.8#8", "4.625", "0x4.a0#8");
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        "-0.57721550040813807",
        "-0x0.93c46520ff4a50#53",
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        "0.42278427060505841",
        "0x0.6c3b9707830e80#53",
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        "10000000.939149834",
        "0x989680.f06c1fa0#53",
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        "0.97721330794200673329206948640651",
        "0x0.fa2aa6bed3af7488e8957e4f1#100",
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        "-3.1320337800208063229964190742869",
        "-0x3.21ccf73f28185655653d71760#100",
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        "2.86033701278484009996",
        "0x2.dc3f0be573003870#64",
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        "-10000000000.577215",
        "-0x2540be400.93c46#53",
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        "9999999999.4227848",
        "0x2540be3ff.6c3ba#53",
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        "-9.9999999999999990e299",
        "-0x1.7e43c8800759bE+249#53",
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        "9.9999999999999990e299",
        "0x1.7e43c8800759bE+249#53",
    );
    test("1000.5", "0x3e8.8#11", "6.9062", "0x6.e8#11");
    test("1.0000e5", "0x1.86aE+4#12", "11.512", "0xb.83#12");
    test("1000000.5", "0xf4240.8#21", "13.815514", "0xd.d0c58#21");
    test("-1000000.5", "-0xf4240.8#21", "13.815514", "0xd.d0c58#21");
    test("6.7e7", "0x4.0E+6#1", "16.0", "0x1.0E+1#1");
    test(
        "67108864.50",
        "0x4000000.8#28",
        "18.02182674",
        "0x12.059670#28",
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        "18.02182674",
        "0x12.059670#28",
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        "18.02182674",
        "0x12.059670#28",
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        "690.77552789821357",
        "0x2b2.c688ff0ff68#51",
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        "NaN",
        "NaN",
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        "-9.9e301029",
        "-0x1.0E+250000#1",
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        "9.9e301029",
        "0x1.0E+250000#1",
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        "-Infinity",
        "-Infinity",
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        "Infinity",
        "Infinity",
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        "7.4449e8",
        "0x2.c6E+7#10",
    );
}

#[test]
fn test_digamma_prec() {
    let test = |s, s_hex, prec: u64, out: &str, out_hex: &str, o_out| {
        let x = parse_hex_string(s_hex);
        assert_eq!(x.to_string(), s);

        let (digamma, o) = x.clone().digamma_prec(prec);
        assert!(digamma.is_valid());

        assert_eq!(digamma.to_string(), out);
        assert_eq!(to_hex_string(&digamma), out_hex);
        assert_eq!(o, o_out);

        let (digamma_alt, o_alt) = x.digamma_prec_ref(prec);
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
        assert_eq!(o_alt, o_out);

        let mut digamma_alt = x.clone();
        let o_alt = digamma_alt.digamma_prec_assign(prec);
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
        assert_eq!(o_alt, o_out);
    };
    test("NaN", "NaN", 1, "NaN", "NaN", Equal);
    test("NaN", "NaN", 10, "NaN", "NaN", Equal);
    test("Infinity", "Infinity", 1, "Infinity", "Infinity", Equal);
    test("Infinity", "Infinity", 10, "Infinity", "Infinity", Equal);
    test("-Infinity", "-Infinity", 1, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", 10, "NaN", "NaN", Equal);
    test("0.0", "0x0.0", 1, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", 10, "-Infinity", "-Infinity", Equal);
    test("-0.0", "-0x0.0", 1, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", 10, "Infinity", "Infinity", Equal);
    test("1.0", "0x1.0#1", 1, "-0.50", "-0x0.8#1", Greater);
    test("1.0", "0x1.0#1", 10, "-0.57715", "-0x0.93c#10", Greater);
    test(
        "1.0",
        "0x1.0#1",
        100,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test("2.0", "0x2.0#1", 1, "0.50", "0x0.8#1", Greater);
    test("2.0", "0x2.0#1", 10, "0.42285", "0x0.6c4#10", Greater);
    test(
        "2.0",
        "0x2.0#1",
        100,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test("3.0", "0x3.0#2", 1, "1.0", "0x1.0#1", Greater);
    test("3.0", "0x3.0#2", 10, "0.92285", "0x0.ec4#10", Greater);
    test(
        "3.0",
        "0x3.0#2",
        100,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test("4.0", "0x4.0#1", 1, "1.0", "0x1.0#1", Less);
    test("4.0", "0x4.0#1", 10, "1.2559", "0x1.418#10", Less);
    test(
        "4.0",
        "0x4.0#1",
        100,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("5.0", "0x5.0#3", 1, "2.0", "0x2.0#1", Greater);
    test("5.0", "0x5.0#3", 10, "1.5059", "0x1.818#10", Less);
    test(
        "5.0",
        "0x5.0#3",
        100,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("10.0", "0xa.0#3", 1, "2.0", "0x2.0#1", Less);
    test("10.0", "0xa.0#3", 10, "2.2500", "0x2.40#10", Less);
    test(
        "10.0",
        "0xa.0#3",
        100,
        "2.2517525890667211076474561638865",
        "0x2.4072db90b992ac9271b5f7c28#100",
        Greater,
    );
    test("25.0", "0x19.0#5", 1, "4.0", "0x4.0#1", Greater);
    test("25.0", "0x19.0#5", 10, "3.1992", "0x3.33#10", Greater);
    test(
        "25.0",
        "0x19.0#5",
        100,
        "3.1987425128519740085283015863929",
        "0x3.32e0ca11062aa28354de57868#100",
        Greater,
    );
    test("171.0", "0xab.0#8", 1, "4.0", "0x4.0#1", Less);
    test("171.0", "0xab.0#8", 10, "5.1406", "0x5.24#10", Greater);
    test(
        "171.0",
        "0xab.0#8",
        100,
        "5.1387367300244836518109733017934",
        "0x5.23844016358a1adbeab9aaf58#100",
        Less,
    );
    test("0.50", "0x0.8#1", 1, "-2.0", "-0x2.0#1", Less);
    test("0.50", "0x0.8#1", 10, "-1.9629", "-0x1.f68#10", Greater);
    test(
        "0.50",
        "0x0.8#1",
        100,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test("1.5", "0x1.8#2", 1, "0.031", "0x0.08#1", Less);
    test("1.5", "0x1.8#2", 10, "0.036499", "0x0.0958#10", Greater);
    test(
        "1.5",
        "0x1.8#2",
        100,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("0.25", "0x0.4#1", 1, "-4.0", "-0x4.0#1", Greater);
    test("0.25", "0x0.4#1", 10, "-4.2266", "-0x4.3a#10", Greater);
    test(
        "0.25",
        "0x0.4#1",
        100,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test("0.75", "0x0.c#2", 1, "-1.0", "-0x1.0#1", Greater);
    test("0.75", "0x0.c#2", 10, "-1.0859", "-0x1.160#10", Less);
    test(
        "0.75",
        "0x0.c#2",
        100,
        "-1.0858608797864721696268867628166",
        "-0x1.15fafa86b04db03ea5dc95320#100",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        1,
        "-8.0",
        "-0x8.0#1",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        10,
        "-10.422",
        "-0xa.6c#10",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        100,
        "-10.423754940411076232100295314506",
        "-0xa.6c7b342a95811a7ecdd02d51#100",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        1,
        "1.0",
        "0x1.0#1",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        10,
        "1.0352",
        "0x1.090#10",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        100,
        "1.0348224890596216862566249146634",
        "0x1.08ea206bad281665f649705ec#100",
        Greater,
    );
    test("-0.50", "-0x0.8#1", 1, "0.031", "0x0.08#1", Less);
    test("-0.50", "-0x0.8#1", 10, "0.036499", "0x0.0958#10", Greater);
    test(
        "-0.50",
        "-0x0.8#1",
        100,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("-1.5", "-0x1.8#2", 1, "0.50", "0x0.8#1", Less);
    test("-1.5", "-0x1.8#2", 10, "0.70312", "0x0.b40#10", Less);
    test(
        "-1.5",
        "-0x1.8#2",
        100,
        "0.70315664064524318722569033366784",
        "0x0.b40212d7895aefae452503f9a#100",
        Less,
    );
    test("-2.5", "-0x2.8#3", 1, "1.0", "0x1.0#1", Less);
    test("-2.5", "-0x2.8#3", 10, "1.1035", "0x1.1a8#10", Greater);
    test(
        "-2.5",
        "-0x2.8#3",
        100,
        "1.1031566406452431872256903336675",
        "0x1.1a68793defc15614ab8b6a600#100",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        1,
        "8.0",
        "0x8.0#1",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        10,
        "9.2500",
        "0x9.40#10",
        Greater,
    );
    test("-1.0", "-0x1.0#1", 1, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", 10, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 1, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, "NaN", "NaN", Equal);
    test("-100.5", "-0x64.8#8", 1, "4.0", "0x4.0#1", Less);
    test("-100.5", "-0x64.8#8", 10, "4.6172", "0x4.9e#10", Greater);
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        1,
        "-0.50",
        "-0x0.8#1",
        Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        10,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        1,
        "0.50",
        "0x0.8#1",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        10,
        "0.42285",
        "0x0.6c4#10",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        1,
        "8.4e6",
        "0x8.0E+5#1",
        Less,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        10,
        "9.9942e6",
        "0x9.88E+5#10",
        Less,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        1,
        "1.0",
        "0x1.0#1",
        Greater,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        10,
        "0.97754",
        "0x0.fa4#10",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        1,
        "-4.0",
        "-0x4.0#1",
        Less,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        10,
        "-3.1328",
        "-0x3.22#10",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        1,
        "2.0",
        "0x2.0#1",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        10,
        "2.8594",
        "0x2.dc#10",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        1,
        "-8.6e9",
        "-0x2.0E+8#1",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        10,
        "-9.9992e9",
        "-0x2.54E+8#10",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        1,
        "8.6e9",
        "0x2.0E+8#1",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        10,
        "9.9992e9",
        "0x2.54E+8#10",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        1,
        "-6.7e299",
        "-0x1.0E+249#1",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        10,
        "-1.0006e300",
        "-0x1.7e8E+249#10",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        1,
        "6.7e299",
        "0x1.0E+249#1",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        10,
        "1.0006e300",
        "0x1.7e8E+249#10",
        Greater,
    );
    test("1000.5", "0x3e8.8#11", 1, "8.0", "0x8.0#1", Greater);
    test("1000.5", "0x3e8.8#11", 10, "6.9062", "0x6.e8#10", Less);
    test("1.0000e5", "0x1.86aE+4#12", 1, "8.0", "0x8.0#1", Less);
    test(
        "1.0000e5",
        "0x1.86aE+4#12",
        10,
        "11.516",
        "0xb.84#10",
        Greater,
    );
    test(
        "1000000.5",
        "0xf4240.8#21",
        1,
        "16.0",
        "0x1.0E+1#1",
        Greater,
    );
    test("1000000.5", "0xf4240.8#21", 10, "13.812", "0xd.d0#10", Less);
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        1,
        "16.0",
        "0x1.0E+1#1",
        Greater,
    );
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        10,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test("6.7e7", "0x4.0E+6#1", 1, "16.0", "0x1.0E+1#1", Less);
    test("6.7e7", "0x4.0E+6#1", 10, "18.031", "0x12.08#10", Greater);
    test(
        "67108864.50",
        "0x4000000.8#28",
        1,
        "16.0",
        "0x1.0E+1#1",
        Less,
    );
    test(
        "67108864.50",
        "0x4000000.8#28",
        10,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        1,
        "16.0",
        "0x1.0E+1#1",
        Less,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        10,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        1,
        "16.0",
        "0x1.0E+1#1",
        Less,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        10,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        1,
        "5.1e2",
        "0x2.0E+2#1",
        Less,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        10,
        "691.00",
        "0x2b3.0#10",
        Greater,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        1,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        1,
        "-9.9e301029",
        "-0x1.0E+250000#1",
        Greater,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        10,
        "-9.9007e301029",
        "-0x1.000E+250000#10",
        Greater,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        1,
        "9.9e301029",
        "0x1.0E+250000#1",
        Greater,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        10,
        "9.9007e301029",
        "0x1.000E+250000#10",
        Greater,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        1,
        "-Infinity",
        "-Infinity",
        Less,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        10,
        "-Infinity",
        "-Infinity",
        Less,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        1,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        10,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        1,
        "5.4e8",
        "0x2.0E+7#1",
        Less,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        10,
        "7.4449e8",
        "0x2.c6E+7#10",
        Greater,
    );
}

#[test]
#[should_panic]
fn digamma_prec_fail() {
    Float::NAN.digamma_prec(0);
}

#[test]
fn test_digamma_round() {
    let test = |s, s_hex, rm, out: &str, out_hex: &str, o_out| {
        let x = parse_hex_string(s_hex);
        assert_eq!(x.to_string(), s);

        let (digamma, o) = x.clone().digamma_round(rm);
        assert!(digamma.is_valid());

        assert_eq!(digamma.to_string(), out);
        assert_eq!(to_hex_string(&digamma), out_hex);
        assert_eq!(o, o_out);

        let (digamma_alt, o_alt) = x.digamma_round_ref(rm);
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
        assert_eq!(o_alt, o_out);

        let mut digamma_alt = x.clone();
        let o_alt = digamma_alt.digamma_round_assign(rm);
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
        assert_eq!(o_alt, o_out);
    };
    test("NaN", "NaN", Floor, "NaN", "NaN", Equal);
    test("NaN", "NaN", Ceiling, "NaN", "NaN", Equal);
    test("NaN", "NaN", Down, "NaN", "NaN", Equal);
    test("NaN", "NaN", Up, "NaN", "NaN", Equal);
    test("NaN", "NaN", Nearest, "NaN", "NaN", Equal);
    test("NaN", "NaN", Exact, "NaN", "NaN", Equal);
    test("Infinity", "Infinity", Floor, "Infinity", "Infinity", Equal);
    test(
        "Infinity", "Infinity", Ceiling, "Infinity", "Infinity", Equal,
    );
    test("Infinity", "Infinity", Down, "Infinity", "Infinity", Equal);
    test("Infinity", "Infinity", Up, "Infinity", "Infinity", Equal);
    test(
        "Infinity", "Infinity", Nearest, "Infinity", "Infinity", Equal,
    );
    test("Infinity", "Infinity", Exact, "Infinity", "Infinity", Equal);
    test("-Infinity", "-Infinity", Floor, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", Ceiling, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", Down, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", Up, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", Nearest, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", Exact, "NaN", "NaN", Equal);
    test("0.0", "0x0.0", Floor, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", Ceiling, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", Down, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", Up, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", Nearest, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", Exact, "-Infinity", "-Infinity", Equal);
    test("-0.0", "-0x0.0", Floor, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", Ceiling, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", Down, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", Up, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", Nearest, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", Exact, "Infinity", "Infinity", Equal);
    test("1.0", "0x1.0#1", Floor, "-1.0", "-0x1.0#1", Less);
    test("1.0", "0x1.0#1", Ceiling, "-0.50", "-0x0.8#1", Greater);
    test("1.0", "0x1.0#1", Down, "-0.50", "-0x0.8#1", Greater);
    test("1.0", "0x1.0#1", Up, "-1.0", "-0x1.0#1", Less);
    test("1.0", "0x1.0#1", Nearest, "-0.50", "-0x0.8#1", Greater);
    test("2.0", "0x2.0#1", Floor, "0.25", "0x0.4#1", Less);
    test("2.0", "0x2.0#1", Ceiling, "0.50", "0x0.8#1", Greater);
    test("2.0", "0x2.0#1", Down, "0.25", "0x0.4#1", Less);
    test("2.0", "0x2.0#1", Up, "0.50", "0x0.8#1", Greater);
    test("2.0", "0x2.0#1", Nearest, "0.50", "0x0.8#1", Greater);
    test("3.0", "0x3.0#2", Floor, "0.75", "0x0.c#2", Less);
    test("3.0", "0x3.0#2", Ceiling, "1.0", "0x1.0#2", Greater);
    test("3.0", "0x3.0#2", Down, "0.75", "0x0.c#2", Less);
    test("3.0", "0x3.0#2", Up, "1.0", "0x1.0#2", Greater);
    test("3.0", "0x3.0#2", Nearest, "1.0", "0x1.0#2", Greater);
    test("4.0", "0x4.0#1", Floor, "1.0", "0x1.0#1", Less);
    test("4.0", "0x4.0#1", Ceiling, "2.0", "0x2.0#1", Greater);
    test("4.0", "0x4.0#1", Down, "1.0", "0x1.0#1", Less);
    test("4.0", "0x4.0#1", Up, "2.0", "0x2.0#1", Greater);
    test("4.0", "0x4.0#1", Nearest, "1.0", "0x1.0#1", Less);
    test("5.0", "0x5.0#3", Floor, "1.5", "0x1.8#3", Less);
    test("5.0", "0x5.0#3", Ceiling, "1.8", "0x1.c#3", Greater);
    test("5.0", "0x5.0#3", Down, "1.5", "0x1.8#3", Less);
    test("5.0", "0x5.0#3", Up, "1.8", "0x1.c#3", Greater);
    test("5.0", "0x5.0#3", Nearest, "1.5", "0x1.8#3", Less);
    test("10.0", "0xa.0#3", Floor, "2.0", "0x2.0#3", Less);
    test("10.0", "0xa.0#3", Ceiling, "2.5", "0x2.8#3", Greater);
    test("10.0", "0xa.0#3", Down, "2.0", "0x2.0#3", Less);
    test("10.0", "0xa.0#3", Up, "2.5", "0x2.8#3", Greater);
    test("10.0", "0xa.0#3", Nearest, "2.5", "0x2.8#3", Greater);
    test("25.0", "0x19.0#5", Floor, "3.12", "0x3.2#5", Less);
    test("25.0", "0x19.0#5", Ceiling, "3.25", "0x3.4#5", Greater);
    test("25.0", "0x19.0#5", Down, "3.12", "0x3.2#5", Less);
    test("25.0", "0x19.0#5", Up, "3.25", "0x3.4#5", Greater);
    test("25.0", "0x19.0#5", Nearest, "3.25", "0x3.4#5", Greater);
    test("171.0", "0xab.0#8", Floor, "5.125", "0x5.20#8", Less);
    test("171.0", "0xab.0#8", Ceiling, "5.156", "0x5.28#8", Greater);
    test("171.0", "0xab.0#8", Down, "5.125", "0x5.20#8", Less);
    test("171.0", "0xab.0#8", Up, "5.156", "0x5.28#8", Greater);
    test("171.0", "0xab.0#8", Nearest, "5.125", "0x5.20#8", Less);
    test("0.50", "0x0.8#1", Floor, "-2.0", "-0x2.0#1", Less);
    test("0.50", "0x0.8#1", Ceiling, "-1.0", "-0x1.0#1", Greater);
    test("0.50", "0x0.8#1", Down, "-1.0", "-0x1.0#1", Greater);
    test("0.50", "0x0.8#1", Up, "-2.0", "-0x2.0#1", Less);
    test("0.50", "0x0.8#1", Nearest, "-2.0", "-0x2.0#1", Less);
    test("1.5", "0x1.8#2", Floor, "0.031", "0x0.08#2", Less);
    test("1.5", "0x1.8#2", Ceiling, "0.047", "0x0.0c#2", Greater);
    test("1.5", "0x1.8#2", Down, "0.031", "0x0.08#2", Less);
    test("1.5", "0x1.8#2", Up, "0.047", "0x0.0c#2", Greater);
    test("1.5", "0x1.8#2", Nearest, "0.031", "0x0.08#2", Less);
    test("0.25", "0x0.4#1", Floor, "-8.0", "-0x8.0#1", Less);
    test("0.25", "0x0.4#1", Ceiling, "-4.0", "-0x4.0#1", Greater);
    test("0.25", "0x0.4#1", Down, "-4.0", "-0x4.0#1", Greater);
    test("0.25", "0x0.4#1", Up, "-8.0", "-0x8.0#1", Less);
    test("0.25", "0x0.4#1", Nearest, "-4.0", "-0x4.0#1", Greater);
    test("0.75", "0x0.c#2", Floor, "-1.5", "-0x1.8#2", Less);
    test("0.75", "0x0.c#2", Ceiling, "-1.0", "-0x1.0#2", Greater);
    test("0.75", "0x0.c#2", Down, "-1.0", "-0x1.0#2", Greater);
    test("0.75", "0x0.c#2", Up, "-1.5", "-0x1.8#2", Less);
    test("0.75", "0x0.c#2", Nearest, "-1.0", "-0x1.0#2", Greater);
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        Floor,
        "-10.423754940411079",
        "-0xa.6c7b342a9582#52",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        Ceiling,
        "-10.423754940411076",
        "-0xa.6c7b342a9581#52",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        Down,
        "-10.423754940411076",
        "-0xa.6c7b342a9581#52",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        Up,
        "-10.423754940411079",
        "-0xa.6c7b342a9582#52",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        Nearest,
        "-10.423754940411076",
        "-0xa.6c7b342a9581#52",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        Floor,
        "1.0348224890596214",
        "0x1.08ea206bad280#52",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        Ceiling,
        "1.0348224890596218",
        "0x1.08ea206bad282#52",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        Down,
        "1.0348224890596214",
        "0x1.08ea206bad280#52",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        Up,
        "1.0348224890596218",
        "0x1.08ea206bad282#52",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        Nearest,
        "1.0348224890596218",
        "0x1.08ea206bad282#52",
        Greater,
    );
    test("-0.50", "-0x0.8#1", Floor, "0.031", "0x0.08#1", Less);
    test("-0.50", "-0x0.8#1", Ceiling, "0.062", "0x0.1#1", Greater);
    test("-0.50", "-0x0.8#1", Down, "0.031", "0x0.08#1", Less);
    test("-0.50", "-0x0.8#1", Up, "0.062", "0x0.1#1", Greater);
    test("-0.50", "-0x0.8#1", Nearest, "0.031", "0x0.08#1", Less);
    test("-1.5", "-0x1.8#2", Floor, "0.50", "0x0.8#2", Less);
    test("-1.5", "-0x1.8#2", Ceiling, "0.75", "0x0.c#2", Greater);
    test("-1.5", "-0x1.8#2", Down, "0.50", "0x0.8#2", Less);
    test("-1.5", "-0x1.8#2", Up, "0.75", "0x0.c#2", Greater);
    test("-1.5", "-0x1.8#2", Nearest, "0.75", "0x0.c#2", Greater);
    test("-2.5", "-0x2.8#3", Floor, "1.0", "0x1.0#3", Less);
    test("-2.5", "-0x2.8#3", Ceiling, "1.2", "0x1.4#3", Greater);
    test("-2.5", "-0x2.8#3", Down, "1.0", "0x1.0#3", Less);
    test("-2.5", "-0x2.8#3", Up, "1.2", "0x1.4#3", Greater);
    test("-2.5", "-0x2.8#3", Nearest, "1.0", "0x1.0#3", Less);
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        Floor,
        "9.2450730500529446",
        "0x9.3ebd1b7f1bbe#52",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        Ceiling,
        "9.2450730500529481",
        "0x9.3ebd1b7f1bbf#52",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        Down,
        "9.2450730500529446",
        "0x9.3ebd1b7f1bbe#52",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        Up,
        "9.2450730500529481",
        "0x9.3ebd1b7f1bbf#52",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        Nearest,
        "9.2450730500529481",
        "0x9.3ebd1b7f1bbf#52",
        Greater,
    );
    test("-1.0", "-0x1.0#1", Floor, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", Ceiling, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", Down, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", Up, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", Nearest, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", Exact, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", Floor, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", Ceiling, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", Down, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", Up, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", Nearest, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", Exact, "NaN", "NaN", Equal);
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        Floor,
        "-10000000000.577217",
        "-0x2540be400.93c48#53",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        Ceiling,
        "-10000000000.577215",
        "-0x2540be400.93c46#53",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        Down,
        "-10000000000.577215",
        "-0x2540be400.93c46#53",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        Up,
        "-10000000000.577217",
        "-0x2540be400.93c48#53",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        Nearest,
        "-10000000000.577215",
        "-0x2540be400.93c46#53",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        Floor,
        "9999999999.4227829",
        "0x2540be3ff.6c3b8#53",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        Ceiling,
        "9999999999.4227848",
        "0x2540be3ff.6c3ba#53",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        Down,
        "9999999999.4227829",
        "0x2540be3ff.6c3b8#53",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        Up,
        "9999999999.4227848",
        "0x2540be3ff.6c3ba#53",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        Nearest,
        "9999999999.4227848",
        "0x2540be3ff.6c3ba#53",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        Floor,
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#53",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        Ceiling,
        "-9.9999999999999990e299",
        "-0x1.7e43c8800759bE+249#53",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        Down,
        "-9.9999999999999990e299",
        "-0x1.7e43c8800759bE+249#53",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        Up,
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#53",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        Nearest,
        "-9.9999999999999990e299",
        "-0x1.7e43c8800759bE+249#53",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        Floor,
        "9.9999999999999990e299",
        "0x1.7e43c8800759bE+249#53",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        Ceiling,
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#53",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        Down,
        "9.9999999999999990e299",
        "0x1.7e43c8800759bE+249#53",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        Up,
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#53",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        Nearest,
        "9.9999999999999990e299",
        "0x1.7e43c8800759bE+249#53",
        Less,
    );
}

#[test]
#[should_panic]
fn digamma_round_fail() {
    Float::from(0.5).digamma_round(Exact);
}

#[test]
fn test_digamma_prec_round() {
    let test = |s, s_hex, prec: u64, rm, out: &str, out_hex: &str, o_out| {
        let x = parse_hex_string(s_hex);
        assert_eq!(x.to_string(), s);

        let (digamma, o) = x.clone().digamma_prec_round(prec, rm);
        assert!(digamma.is_valid());

        assert_eq!(digamma.to_string(), out);
        assert_eq!(to_hex_string(&digamma), out_hex);
        assert_eq!(o, o_out);

        let (digamma_alt, o_alt) = x.digamma_prec_round_ref(prec, rm);
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
        assert_eq!(o_alt, o_out);

        let mut digamma_alt = x.clone();
        let o_alt = digamma_alt.digamma_prec_round_assign(prec, rm);
        assert!(digamma_alt.is_valid());
        assert_eq!(
            ComparableFloatRef(&digamma),
            ComparableFloatRef(&digamma_alt)
        );
        assert_eq!(o_alt, o_out);
    };
    test("NaN", "NaN", 10, Floor, "NaN", "NaN", Equal);
    test("NaN", "NaN", 10, Ceiling, "NaN", "NaN", Equal);
    test("NaN", "NaN", 10, Down, "NaN", "NaN", Equal);
    test("NaN", "NaN", 10, Up, "NaN", "NaN", Equal);
    test("NaN", "NaN", 10, Nearest, "NaN", "NaN", Equal);
    test("NaN", "NaN", 10, Exact, "NaN", "NaN", Equal);
    test(
        "Infinity", "Infinity", 10, Floor, "Infinity", "Infinity", Equal,
    );
    test(
        "Infinity", "Infinity", 10, Ceiling, "Infinity", "Infinity", Equal,
    );
    test(
        "Infinity", "Infinity", 10, Down, "Infinity", "Infinity", Equal,
    );
    test(
        "Infinity", "Infinity", 10, Up, "Infinity", "Infinity", Equal,
    );
    test(
        "Infinity", "Infinity", 10, Nearest, "Infinity", "Infinity", Equal,
    );
    test(
        "Infinity", "Infinity", 10, Exact, "Infinity", "Infinity", Equal,
    );
    test("-Infinity", "-Infinity", 10, Floor, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", 10, Ceiling, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", 10, Down, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", 10, Up, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", 10, Nearest, "NaN", "NaN", Equal);
    test("-Infinity", "-Infinity", 10, Exact, "NaN", "NaN", Equal);
    test("0.0", "0x0.0", 10, Floor, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", 10, Ceiling, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", 10, Down, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", 10, Up, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", 10, Nearest, "-Infinity", "-Infinity", Equal);
    test("0.0", "0x0.0", 10, Exact, "-Infinity", "-Infinity", Equal);
    test("-0.0", "-0x0.0", 10, Floor, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", 10, Ceiling, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", 10, Down, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", 10, Up, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", 10, Nearest, "Infinity", "Infinity", Equal);
    test("-0.0", "-0x0.0", 10, Exact, "Infinity", "Infinity", Equal);
    test("1.0", "0x1.0#1", 10, Floor, "-0.57812", "-0x0.940#10", Less);
    test(
        "1.0",
        "0x1.0#1",
        10,
        Ceiling,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1.0",
        "0x1.0#1",
        10,
        Down,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test("1.0", "0x1.0#1", 10, Up, "-0.57812", "-0x0.940#10", Less);
    test(
        "1.0",
        "0x1.0#1",
        10,
        Nearest,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test("2.0", "0x2.0#1", 10, Floor, "0.42236", "0x0.6c2#10", Less);
    test(
        "2.0",
        "0x2.0#1",
        10,
        Ceiling,
        "0.42285",
        "0x0.6c4#10",
        Greater,
    );
    test("2.0", "0x2.0#1", 10, Down, "0.42236", "0x0.6c2#10", Less);
    test("2.0", "0x2.0#1", 10, Up, "0.42285", "0x0.6c4#10", Greater);
    test(
        "2.0",
        "0x2.0#1",
        10,
        Nearest,
        "0.42285",
        "0x0.6c4#10",
        Greater,
    );
    test("3.0", "0x3.0#2", 10, Floor, "0.92188", "0x0.ec0#10", Less);
    test(
        "3.0",
        "0x3.0#2",
        10,
        Ceiling,
        "0.92285",
        "0x0.ec4#10",
        Greater,
    );
    test("3.0", "0x3.0#2", 10, Down, "0.92188", "0x0.ec0#10", Less);
    test("3.0", "0x3.0#2", 10, Up, "0.92285", "0x0.ec4#10", Greater);
    test(
        "3.0",
        "0x3.0#2",
        10,
        Nearest,
        "0.92285",
        "0x0.ec4#10",
        Greater,
    );
    test("4.0", "0x4.0#1", 10, Floor, "1.2559", "0x1.418#10", Less);
    test(
        "4.0",
        "0x4.0#1",
        10,
        Ceiling,
        "1.2578",
        "0x1.420#10",
        Greater,
    );
    test("4.0", "0x4.0#1", 10, Down, "1.2559", "0x1.418#10", Less);
    test("4.0", "0x4.0#1", 10, Up, "1.2578", "0x1.420#10", Greater);
    test("4.0", "0x4.0#1", 10, Nearest, "1.2559", "0x1.418#10", Less);
    test("5.0", "0x5.0#3", 10, Floor, "1.5059", "0x1.818#10", Less);
    test(
        "5.0",
        "0x5.0#3",
        10,
        Ceiling,
        "1.5078",
        "0x1.820#10",
        Greater,
    );
    test("5.0", "0x5.0#3", 10, Down, "1.5059", "0x1.818#10", Less);
    test("5.0", "0x5.0#3", 10, Up, "1.5078", "0x1.820#10", Greater);
    test("5.0", "0x5.0#3", 10, Nearest, "1.5059", "0x1.818#10", Less);
    test("10.0", "0xa.0#3", 10, Floor, "2.2500", "0x2.40#10", Less);
    test(
        "10.0",
        "0xa.0#3",
        10,
        Ceiling,
        "2.2539",
        "0x2.41#10",
        Greater,
    );
    test("10.0", "0xa.0#3", 10, Down, "2.2500", "0x2.40#10", Less);
    test("10.0", "0xa.0#3", 10, Up, "2.2539", "0x2.41#10", Greater);
    test("10.0", "0xa.0#3", 10, Nearest, "2.2500", "0x2.40#10", Less);
    test("25.0", "0x19.0#5", 10, Floor, "3.1953", "0x3.32#10", Less);
    test(
        "25.0",
        "0x19.0#5",
        10,
        Ceiling,
        "3.1992",
        "0x3.33#10",
        Greater,
    );
    test("25.0", "0x19.0#5", 10, Down, "3.1953", "0x3.32#10", Less);
    test("25.0", "0x19.0#5", 10, Up, "3.1992", "0x3.33#10", Greater);
    test(
        "25.0",
        "0x19.0#5",
        10,
        Nearest,
        "3.1992",
        "0x3.33#10",
        Greater,
    );
    test("171.0", "0xab.0#8", 10, Floor, "5.1328", "0x5.22#10", Less);
    test(
        "171.0",
        "0xab.0#8",
        10,
        Ceiling,
        "5.1406",
        "0x5.24#10",
        Greater,
    );
    test("171.0", "0xab.0#8", 10, Down, "5.1328", "0x5.22#10", Less);
    test("171.0", "0xab.0#8", 10, Up, "5.1406", "0x5.24#10", Greater);
    test(
        "171.0",
        "0xab.0#8",
        10,
        Nearest,
        "5.1406",
        "0x5.24#10",
        Greater,
    );
    test("0.50", "0x0.8#1", 10, Floor, "-1.9648", "-0x1.f70#10", Less);
    test(
        "0.50",
        "0x0.8#1",
        10,
        Ceiling,
        "-1.9629",
        "-0x1.f68#10",
        Greater,
    );
    test(
        "0.50",
        "0x0.8#1",
        10,
        Down,
        "-1.9629",
        "-0x1.f68#10",
        Greater,
    );
    test("0.50", "0x0.8#1", 10, Up, "-1.9648", "-0x1.f70#10", Less);
    test(
        "0.50",
        "0x0.8#1",
        10,
        Nearest,
        "-1.9629",
        "-0x1.f68#10",
        Greater,
    );
    test("1.5", "0x1.8#2", 10, Floor, "0.036438", "0x0.0954#10", Less);
    test(
        "1.5",
        "0x1.8#2",
        10,
        Ceiling,
        "0.036499",
        "0x0.0958#10",
        Greater,
    );
    test("1.5", "0x1.8#2", 10, Down, "0.036438", "0x0.0954#10", Less);
    test("1.5", "0x1.8#2", 10, Up, "0.036499", "0x0.0958#10", Greater);
    test(
        "1.5",
        "0x1.8#2",
        10,
        Nearest,
        "0.036499",
        "0x0.0958#10",
        Greater,
    );
    test("0.25", "0x0.4#1", 10, Floor, "-4.2344", "-0x4.3c#10", Less);
    test(
        "0.25",
        "0x0.4#1",
        10,
        Ceiling,
        "-4.2266",
        "-0x4.3a#10",
        Greater,
    );
    test(
        "0.25",
        "0x0.4#1",
        10,
        Down,
        "-4.2266",
        "-0x4.3a#10",
        Greater,
    );
    test("0.25", "0x0.4#1", 10, Up, "-4.2344", "-0x4.3c#10", Less);
    test(
        "0.25",
        "0x0.4#1",
        10,
        Nearest,
        "-4.2266",
        "-0x4.3a#10",
        Greater,
    );
    test("0.75", "0x0.c#2", 10, Floor, "-1.0859", "-0x1.160#10", Less);
    test(
        "0.75",
        "0x0.c#2",
        10,
        Ceiling,
        "-1.0840",
        "-0x1.158#10",
        Greater,
    );
    test(
        "0.75",
        "0x0.c#2",
        10,
        Down,
        "-1.0840",
        "-0x1.158#10",
        Greater,
    );
    test("0.75", "0x0.c#2", 10, Up, "-1.0859", "-0x1.160#10", Less);
    test(
        "0.75",
        "0x0.c#2",
        10,
        Nearest,
        "-1.0859",
        "-0x1.160#10",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        10,
        Floor,
        "-10.438",
        "-0xa.70#10",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        10,
        Ceiling,
        "-10.422",
        "-0xa.6c#10",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        10,
        Down,
        "-10.422",
        "-0xa.6c#10",
        Greater,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        10,
        Up,
        "-10.438",
        "-0xa.70#10",
        Less,
    );
    test(
        "0.10000000000000001",
        "0x0.1999999999999a#52",
        10,
        Nearest,
        "-10.422",
        "-0xa.6c#10",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        10,
        Floor,
        "1.0332",
        "0x1.088#10",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        10,
        Ceiling,
        "1.0352",
        "0x1.090#10",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        10,
        Down,
        "1.0332",
        "0x1.088#10",
        Less,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        10,
        Up,
        "1.0352",
        "0x1.090#10",
        Greater,
    );
    test(
        "3.2999999999999998",
        "0x3.4cccccccccccc#52",
        10,
        Nearest,
        "1.0352",
        "0x1.090#10",
        Greater,
    );
    test(
        "-0.50",
        "-0x0.8#1",
        10,
        Floor,
        "0.036438",
        "0x0.0954#10",
        Less,
    );
    test(
        "-0.50",
        "-0x0.8#1",
        10,
        Ceiling,
        "0.036499",
        "0x0.0958#10",
        Greater,
    );
    test(
        "-0.50",
        "-0x0.8#1",
        10,
        Down,
        "0.036438",
        "0x0.0954#10",
        Less,
    );
    test(
        "-0.50",
        "-0x0.8#1",
        10,
        Up,
        "0.036499",
        "0x0.0958#10",
        Greater,
    );
    test(
        "-0.50",
        "-0x0.8#1",
        10,
        Nearest,
        "0.036499",
        "0x0.0958#10",
        Greater,
    );
    test("-1.5", "-0x1.8#2", 10, Floor, "0.70312", "0x0.b40#10", Less);
    test(
        "-1.5",
        "-0x1.8#2",
        10,
        Ceiling,
        "0.70410",
        "0x0.b44#10",
        Greater,
    );
    test("-1.5", "-0x1.8#2", 10, Down, "0.70312", "0x0.b40#10", Less);
    test("-1.5", "-0x1.8#2", 10, Up, "0.70410", "0x0.b44#10", Greater);
    test(
        "-1.5",
        "-0x1.8#2",
        10,
        Nearest,
        "0.70312",
        "0x0.b40#10",
        Less,
    );
    test("-2.5", "-0x2.8#3", 10, Floor, "1.1016", "0x1.1a0#10", Less);
    test(
        "-2.5",
        "-0x2.8#3",
        10,
        Ceiling,
        "1.1035",
        "0x1.1a8#10",
        Greater,
    );
    test("-2.5", "-0x2.8#3", 10, Down, "1.1016", "0x1.1a0#10", Less);
    test("-2.5", "-0x2.8#3", 10, Up, "1.1035", "0x1.1a8#10", Greater);
    test(
        "-2.5",
        "-0x2.8#3",
        10,
        Nearest,
        "1.1035",
        "0x1.1a8#10",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        10,
        Floor,
        "9.2344",
        "0x9.3c#10",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        10,
        Ceiling,
        "9.2500",
        "0x9.40#10",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        10,
        Down,
        "9.2344",
        "0x9.3c#10",
        Less,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        10,
        Up,
        "9.2500",
        "0x9.40#10",
        Greater,
    );
    test(
        "-0.10000000000000001",
        "-0x0.1999999999999a#52",
        10,
        Nearest,
        "9.2500",
        "0x9.40#10",
        Greater,
    );
    test("-1.0", "-0x1.0#1", 10, Floor, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", 10, Ceiling, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", 10, Down, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", 10, Up, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", 10, Nearest, "NaN", "NaN", Equal);
    test("-1.0", "-0x1.0#1", 10, Exact, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, Floor, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, Ceiling, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, Down, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, Up, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, Nearest, "NaN", "NaN", Equal);
    test("-2.0", "-0x2.0#1", 10, Exact, "NaN", "NaN", Equal);
    test(
        "-100.5",
        "-0x64.8#8",
        10,
        Floor,
        "4.6094",
        "0x4.9c#10",
        Less,
    );
    test(
        "-100.5",
        "-0x64.8#8",
        10,
        Ceiling,
        "4.6172",
        "0x4.9e#10",
        Greater,
    );
    test("-100.5", "-0x64.8#8", 10, Down, "4.6094", "0x4.9c#10", Less);
    test(
        "-100.5",
        "-0x64.8#8",
        10,
        Up,
        "4.6172",
        "0x4.9e#10",
        Greater,
    );
    test(
        "-100.5",
        "-0x64.8#8",
        10,
        Nearest,
        "4.6172",
        "0x4.9e#10",
        Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        10,
        Floor,
        "-0.57812",
        "-0x0.940#10",
        Less,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        10,
        Ceiling,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        10,
        Down,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        10,
        Up,
        "-0.57812",
        "-0x0.940#10",
        Less,
    );
    test(
        "1.0000001000000001",
        "0x1.000001ad7f29b#53",
        10,
        Nearest,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        10,
        Floor,
        "0.42236",
        "0x0.6c2#10",
        Less,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        10,
        Ceiling,
        "0.42285",
        "0x0.6c4#10",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        10,
        Down,
        "0.42236",
        "0x0.6c2#10",
        Less,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        10,
        Up,
        "0.42285",
        "0x0.6c4#10",
        Greater,
    );
    test(
        "1.9999998999999999",
        "0x1.fffffe5280d65#53",
        10,
        Nearest,
        "0.42285",
        "0x0.6c4#10",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        10,
        Floor,
        "9.9942e6",
        "0x9.88E+5#10",
        Less,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        10,
        Ceiling,
        "1.0011e7",
        "0x9.8cE+5#10",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        10,
        Down,
        "9.9942e6",
        "0x9.88E+5#10",
        Less,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        10,
        Up,
        "1.0011e7",
        "0x9.8cE+5#10",
        Greater,
    );
    test(
        "-2.0000000999999998",
        "-0x2.000001ad7f29a#53",
        10,
        Nearest,
        "9.9942e6",
        "0x9.88E+5#10",
        Less,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        10,
        Floor,
        "0.97656",
        "0x0.fa0#10",
        Less,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        10,
        Ceiling,
        "0.97754",
        "0x0.fa4#10",
        Greater,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        10,
        Down,
        "0.97656",
        "0x0.fa0#10",
        Less,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        10,
        Up,
        "0.97754",
        "0x0.fa4#10",
        Greater,
    );
    test(
        "3.1415926535897932384626433832793",
        "0x3.243f6a8885a308d313198a2e0#100",
        10,
        Nearest,
        "0.97754",
        "0x0.fa4#10",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        10,
        Floor,
        "-3.1328",
        "-0x3.22#10",
        Less,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        10,
        Ceiling,
        "-3.1289",
        "-0x3.21#10",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        10,
        Down,
        "-3.1289",
        "-0x3.21#10",
        Greater,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        10,
        Up,
        "-3.1328",
        "-0x3.22#10",
        Less,
    );
    test(
        "0.33333333333333333333333333333346",
        "0x0.55555555555555555555555558#100",
        10,
        Nearest,
        "-3.1328",
        "-0x3.22#10",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        10,
        Floor,
        "2.8594",
        "0x2.dc#10",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        10,
        Ceiling,
        "2.8633",
        "0x2.dd#10",
        Greater,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        10,
        Down,
        "2.8594",
        "0x2.dc#10",
        Less,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        10,
        Up,
        "2.8633",
        "0x2.dd#10",
        Greater,
    );
    test(
        "-2.33333333333333333326",
        "-0x2.5555555555555554#64",
        10,
        Nearest,
        "2.8594",
        "0x2.dc#10",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        10,
        Floor,
        "-1.0016e10",
        "-0x2.55E+8#10",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        10,
        Ceiling,
        "-9.9992e9",
        "-0x2.54E+8#10",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        10,
        Down,
        "-9.9992e9",
        "-0x2.54E+8#10",
        Greater,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        10,
        Up,
        "-1.0016e10",
        "-0x2.55E+8#10",
        Less,
    );
    test(
        "1.0000000000000000e-10",
        "0x6.df37f675ef6ecE-9#53",
        10,
        Nearest,
        "-9.9992e9",
        "-0x2.54E+8#10",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        10,
        Floor,
        "9.9992e9",
        "0x2.54E+8#10",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        10,
        Ceiling,
        "1.0016e10",
        "0x2.55E+8#10",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        10,
        Down,
        "9.9992e9",
        "0x2.54E+8#10",
        Less,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        10,
        Up,
        "1.0016e10",
        "0x2.55E+8#10",
        Greater,
    );
    test(
        "-1.0000000000000000e-10",
        "-0x6.df37f675ef6ecE-9#53",
        10,
        Nearest,
        "9.9992e9",
        "0x2.54E+8#10",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        10,
        Floor,
        "-1.0006e300",
        "-0x1.7e8E+249#10",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        10,
        Ceiling,
        "-9.9931e299",
        "-0x1.7e0E+249#10",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        10,
        Down,
        "-9.9931e299",
        "-0x1.7e0E+249#10",
        Greater,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        10,
        Up,
        "-1.0006e300",
        "-0x1.7e8E+249#10",
        Less,
    );
    test(
        "1.0000000000000000e-300",
        "0xa.b70fe17c79ac8E-250#53",
        10,
        Nearest,
        "-1.0006e300",
        "-0x1.7e8E+249#10",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        10,
        Floor,
        "9.9931e299",
        "0x1.7e0E+249#10",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        10,
        Ceiling,
        "1.0006e300",
        "0x1.7e8E+249#10",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        10,
        Down,
        "9.9931e299",
        "0x1.7e0E+249#10",
        Less,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        10,
        Up,
        "1.0006e300",
        "0x1.7e8E+249#10",
        Greater,
    );
    test(
        "-1.0000000000000000e-300",
        "-0xa.b70fe17c79ac8E-250#53",
        10,
        Nearest,
        "1.0006e300",
        "0x1.7e8E+249#10",
        Greater,
    );
    test(
        "1000.5",
        "0x3e8.8#11",
        10,
        Floor,
        "6.9062",
        "0x6.e8#10",
        Less,
    );
    test(
        "1000.5",
        "0x3e8.8#11",
        10,
        Ceiling,
        "6.9141",
        "0x6.ea#10",
        Greater,
    );
    test(
        "1000.5",
        "0x3e8.8#11",
        10,
        Down,
        "6.9062",
        "0x6.e8#10",
        Less,
    );
    test(
        "1000.5",
        "0x3e8.8#11",
        10,
        Up,
        "6.9141",
        "0x6.ea#10",
        Greater,
    );
    test(
        "1000.5",
        "0x3e8.8#11",
        10,
        Nearest,
        "6.9062",
        "0x6.e8#10",
        Less,
    );
    test(
        "1.0000e5",
        "0x1.86aE+4#12",
        10,
        Floor,
        "11.500",
        "0xb.80#10",
        Less,
    );
    test(
        "1.0000e5",
        "0x1.86aE+4#12",
        10,
        Ceiling,
        "11.516",
        "0xb.84#10",
        Greater,
    );
    test(
        "1.0000e5",
        "0x1.86aE+4#12",
        10,
        Down,
        "11.500",
        "0xb.80#10",
        Less,
    );
    test(
        "1.0000e5",
        "0x1.86aE+4#12",
        10,
        Up,
        "11.516",
        "0xb.84#10",
        Greater,
    );
    test(
        "1.0000e5",
        "0x1.86aE+4#12",
        10,
        Nearest,
        "11.516",
        "0xb.84#10",
        Greater,
    );
    test(
        "1000000.5",
        "0xf4240.8#21",
        10,
        Floor,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test(
        "1000000.5",
        "0xf4240.8#21",
        10,
        Ceiling,
        "13.828",
        "0xd.d4#10",
        Greater,
    );
    test(
        "1000000.5",
        "0xf4240.8#21",
        10,
        Down,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test(
        "1000000.5",
        "0xf4240.8#21",
        10,
        Up,
        "13.828",
        "0xd.d4#10",
        Greater,
    );
    test(
        "1000000.5",
        "0xf4240.8#21",
        10,
        Nearest,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        10,
        Floor,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        10,
        Ceiling,
        "13.828",
        "0xd.d4#10",
        Greater,
    );
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        10,
        Down,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        10,
        Up,
        "13.828",
        "0xd.d4#10",
        Greater,
    );
    test(
        "-1000000.5",
        "-0xf4240.8#21",
        10,
        Nearest,
        "13.812",
        "0xd.d0#10",
        Less,
    );
    test(
        "6.7e7",
        "0x4.0E+6#1",
        10,
        Floor,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "6.7e7",
        "0x4.0E+6#1",
        10,
        Ceiling,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "6.7e7",
        "0x4.0E+6#1",
        10,
        Down,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "6.7e7",
        "0x4.0E+6#1",
        10,
        Up,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "6.7e7",
        "0x4.0E+6#1",
        10,
        Nearest,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "67108864.50",
        "0x4000000.8#28",
        10,
        Floor,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "67108864.50",
        "0x4000000.8#28",
        10,
        Ceiling,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "67108864.50",
        "0x4000000.8#28",
        10,
        Down,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "67108864.50",
        "0x4000000.8#28",
        10,
        Up,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "67108864.50",
        "0x4000000.8#28",
        10,
        Nearest,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        10,
        Floor,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        10,
        Ceiling,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        10,
        Down,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        10,
        Up,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108864.50",
        "-0x4000000.8#28",
        10,
        Nearest,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        10,
        Floor,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        10,
        Ceiling,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        10,
        Down,
        "18.000",
        "0x12.00#10",
        Less,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        10,
        Up,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "-67108865.50",
        "-0x4000001.8#28",
        10,
        Nearest,
        "18.031",
        "0x12.08#10",
        Greater,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        10,
        Floor,
        "690.00",
        "0x2b2.0#10",
        Less,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        10,
        Ceiling,
        "691.00",
        "0x2b3.0#10",
        Greater,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        10,
        Down,
        "690.00",
        "0x2b2.0#10",
        Less,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        10,
        Up,
        "691.00",
        "0x2b3.0#10",
        Greater,
    );
    test(
        "1.0000000000000001e300",
        "0x1.7e43c8800759cE+249#51",
        10,
        Nearest,
        "691.00",
        "0x2b3.0#10",
        Greater,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        Floor,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        Ceiling,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        Down,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        Up,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        Nearest,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "-1.0000000000000001e300",
        "-0x1.7e43c8800759cE+249#51",
        10,
        Exact,
        "NaN",
        "NaN",
        Equal,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        10,
        Floor,
        "-9.9200e301029",
        "-0x1.008E+250000#10",
        Less,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        10,
        Ceiling,
        "-9.9007e301029",
        "-0x1.000E+250000#10",
        Greater,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        10,
        Down,
        "-9.9007e301029",
        "-0x1.000E+250000#10",
        Greater,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        10,
        Up,
        "-9.9200e301029",
        "-0x1.008E+250000#10",
        Less,
    );
    test(
        "1.0e-301030",
        "0x1.0E-250000#1",
        10,
        Nearest,
        "-9.9007e301029",
        "-0x1.000E+250000#10",
        Greater,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        10,
        Floor,
        "9.8910e301029",
        "0xf.fcE+249999#10",
        Less,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        10,
        Ceiling,
        "9.9007e301029",
        "0x1.000E+250000#10",
        Greater,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        10,
        Down,
        "9.8910e301029",
        "0xf.fcE+249999#10",
        Less,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        10,
        Up,
        "9.9007e301029",
        "0x1.000E+250000#10",
        Greater,
    );
    test(
        "-1.0e-301030",
        "-0x1.0E-250000#1",
        10,
        Nearest,
        "9.9007e301029",
        "0x1.000E+250000#10",
        Greater,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        10,
        Floor,
        "-Infinity",
        "-Infinity",
        Less,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        10,
        Ceiling,
        "-2.0965e323228496",
        "-0x7.feE+268435455#10",
        Greater,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        10,
        Down,
        "-2.0965e323228496",
        "-0x7.feE+268435455#10",
        Greater,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        10,
        Up,
        "-Infinity",
        "-Infinity",
        Less,
    );
    test(
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        10,
        Nearest,
        "-Infinity",
        "-Infinity",
        Less,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        10,
        Floor,
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        Less,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        10,
        Ceiling,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        10,
        Down,
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        Less,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        10,
        Up,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        10,
        Nearest,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        10,
        Floor,
        "7.4344e8",
        "0x2.c5E+7#10",
        Less,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        10,
        Ceiling,
        "7.4449e8",
        "0x2.c6E+7#10",
        Greater,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        10,
        Down,
        "7.4344e8",
        "0x2.c5E+7#10",
        Less,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        10,
        Up,
        "7.4449e8",
        "0x2.c6E+7#10",
        Greater,
    );
    test(
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        10,
        Nearest,
        "7.4449e8",
        "0x2.c6E+7#10",
        Greater,
    );
    test("1.0", "0x1.0#1", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(
        "1.0",
        "0x1.0#1",
        100,
        Floor,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811#100",
        Less,
    );
    test("1.0", "0x1.0#1", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(
        "1.0",
        "0x1.0#1",
        100,
        Ceiling,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test("1.0", "0x1.0#1", 1, Down, "-0.50", "-0x0.8#1", Greater);
    test(
        "1.0",
        "0x1.0#1",
        100,
        Down,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test("1.0", "0x1.0#1", 1, Up, "-1.0", "-0x1.0#1", Less);
    test(
        "1.0",
        "0x1.0#1",
        100,
        Up,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811#100",
        Less,
    );
    test("1.0", "0x1.0#1", 1, Nearest, "-0.50", "-0x0.8#1", Greater);
    test(
        "1.0",
        "0x1.0#1",
        100,
        Nearest,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test("2.0", "0x2.0#1", 1, Floor, "0.25", "0x0.4#1", Less);
    test(
        "2.0",
        "0x2.0#1",
        100,
        Floor,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8#100",
        Less,
    );
    test("2.0", "0x2.0#1", 1, Ceiling, "0.50", "0x0.8#1", Greater);
    test(
        "2.0",
        "0x2.0#1",
        100,
        Ceiling,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test("2.0", "0x2.0#1", 1, Down, "0.25", "0x0.4#1", Less);
    test(
        "2.0",
        "0x2.0#1",
        100,
        Down,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8#100",
        Less,
    );
    test("2.0", "0x2.0#1", 1, Up, "0.50", "0x0.8#1", Greater);
    test(
        "2.0",
        "0x2.0#1",
        100,
        Up,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test("2.0", "0x2.0#1", 1, Nearest, "0.50", "0x0.8#1", Greater);
    test(
        "2.0",
        "0x2.0#1",
        100,
        Nearest,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test("3.0", "0x3.0#2", 1, Floor, "0.50", "0x0.8#1", Less);
    test(
        "3.0",
        "0x3.0#2",
        100,
        Floor,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef#100",
        Less,
    );
    test("3.0", "0x3.0#2", 1, Ceiling, "1.0", "0x1.0#1", Greater);
    test(
        "3.0",
        "0x3.0#2",
        100,
        Ceiling,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test("3.0", "0x3.0#2", 1, Down, "0.50", "0x0.8#1", Less);
    test(
        "3.0",
        "0x3.0#2",
        100,
        Down,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef#100",
        Less,
    );
    test("3.0", "0x3.0#2", 1, Up, "1.0", "0x1.0#1", Greater);
    test(
        "3.0",
        "0x3.0#2",
        100,
        Up,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test("3.0", "0x3.0#2", 1, Nearest, "1.0", "0x1.0#1", Greater);
    test(
        "3.0",
        "0x3.0#2",
        100,
        Nearest,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test("4.0", "0x4.0#1", 1, Floor, "1.0", "0x1.0#1", Less);
    test(
        "4.0",
        "0x4.0#1",
        100,
        Floor,
        "1.2561176684318004727268212432499",
        "0x1.4190ed71d7a48db0839715d44#100",
        Less,
    );
    test("4.0", "0x4.0#1", 1, Ceiling, "2.0", "0x2.0#1", Greater);
    test(
        "4.0",
        "0x4.0#1",
        100,
        Ceiling,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("4.0", "0x4.0#1", 1, Down, "1.0", "0x1.0#1", Less);
    test(
        "4.0",
        "0x4.0#1",
        100,
        Down,
        "1.2561176684318004727268212432499",
        "0x1.4190ed71d7a48db0839715d44#100",
        Less,
    );
    test("4.0", "0x4.0#1", 1, Up, "2.0", "0x2.0#1", Greater);
    test(
        "4.0",
        "0x4.0#1",
        100,
        Up,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("4.0", "0x4.0#1", 1, Nearest, "1.0", "0x1.0#1", Less);
    test(
        "4.0",
        "0x4.0#1",
        100,
        Nearest,
        "1.2561176684318004727268212432515",
        "0x1.4190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("5.0", "0x5.0#3", 1, Floor, "1.0", "0x1.0#1", Less);
    test(
        "5.0",
        "0x5.0#3",
        100,
        Floor,
        "1.5061176684318004727268212432499",
        "0x1.8190ed71d7a48db0839715d44#100",
        Less,
    );
    test("5.0", "0x5.0#3", 1, Ceiling, "2.0", "0x2.0#1", Greater);
    test(
        "5.0",
        "0x5.0#3",
        100,
        Ceiling,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("5.0", "0x5.0#3", 1, Down, "1.0", "0x1.0#1", Less);
    test(
        "5.0",
        "0x5.0#3",
        100,
        Down,
        "1.5061176684318004727268212432499",
        "0x1.8190ed71d7a48db0839715d44#100",
        Less,
    );
    test("5.0", "0x5.0#3", 1, Up, "2.0", "0x2.0#1", Greater);
    test(
        "5.0",
        "0x5.0#3",
        100,
        Up,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("5.0", "0x5.0#3", 1, Nearest, "2.0", "0x2.0#1", Greater);
    test(
        "5.0",
        "0x5.0#3",
        100,
        Nearest,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("10.0", "0xa.0#3", 1, Floor, "2.0", "0x2.0#1", Less);
    test(
        "10.0",
        "0xa.0#3",
        100,
        Floor,
        "2.2517525890667211076474561638833",
        "0x2.4072db90b992ac9271b5f7c24#100",
        Less,
    );
    test("10.0", "0xa.0#3", 1, Ceiling, "4.0", "0x4.0#1", Greater);
    test(
        "10.0",
        "0xa.0#3",
        100,
        Ceiling,
        "2.2517525890667211076474561638865",
        "0x2.4072db90b992ac9271b5f7c28#100",
        Greater,
    );
    test("10.0", "0xa.0#3", 1, Down, "2.0", "0x2.0#1", Less);
    test(
        "10.0",
        "0xa.0#3",
        100,
        Down,
        "2.2517525890667211076474561638833",
        "0x2.4072db90b992ac9271b5f7c24#100",
        Less,
    );
    test("10.0", "0xa.0#3", 1, Up, "4.0", "0x4.0#1", Greater);
    test(
        "10.0",
        "0xa.0#3",
        100,
        Up,
        "2.2517525890667211076474561638865",
        "0x2.4072db90b992ac9271b5f7c28#100",
        Greater,
    );
    test("10.0", "0xa.0#3", 1, Nearest, "2.0", "0x2.0#1", Less);
    test(
        "10.0",
        "0xa.0#3",
        100,
        Nearest,
        "2.2517525890667211076474561638865",
        "0x2.4072db90b992ac9271b5f7c28#100",
        Greater,
    );
    test("0.50", "0x0.8#1", 1, Floor, "-2.0", "-0x2.0#1", Less);
    test(
        "0.50",
        "0x0.8#1",
        100,
        Floor,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12#100",
        Less,
    );
    test("0.50", "0x0.8#1", 1, Ceiling, "-1.0", "-0x1.0#1", Greater);
    test(
        "0.50",
        "0x0.8#1",
        100,
        Ceiling,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test("0.50", "0x0.8#1", 1, Down, "-1.0", "-0x1.0#1", Greater);
    test(
        "0.50",
        "0x0.8#1",
        100,
        Down,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test("0.50", "0x0.8#1", 1, Up, "-2.0", "-0x2.0#1", Less);
    test(
        "0.50",
        "0x0.8#1",
        100,
        Up,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12#100",
        Less,
    );
    test("0.50", "0x0.8#1", 1, Nearest, "-2.0", "-0x2.0#1", Less);
    test(
        "0.50",
        "0x0.8#1",
        100,
        Nearest,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test("1.5", "0x1.8#2", 1, Floor, "0.031", "0x0.08#1", Less);
    test(
        "1.5",
        "0x1.8#2",
        100,
        Floor,
        "0.036489973978576520559023667001206",
        "0x0.0957682cdeb045039a7a594ef6#100",
        Less,
    );
    test("1.5", "0x1.8#2", 1, Ceiling, "0.062", "0x0.1#1", Greater);
    test(
        "1.5",
        "0x1.8#2",
        100,
        Ceiling,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("1.5", "0x1.8#2", 1, Down, "0.031", "0x0.08#1", Less);
    test(
        "1.5",
        "0x1.8#2",
        100,
        Down,
        "0.036489973978576520559023667001206",
        "0x0.0957682cdeb045039a7a594ef6#100",
        Less,
    );
    test("1.5", "0x1.8#2", 1, Up, "0.062", "0x0.1#1", Greater);
    test(
        "1.5",
        "0x1.8#2",
        100,
        Up,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("1.5", "0x1.8#2", 1, Nearest, "0.031", "0x0.08#1", Less);
    test(
        "1.5",
        "0x1.8#2",
        100,
        Nearest,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("0.25", "0x0.4#1", 1, Floor, "-8.0", "-0x8.0#1", Less);
    test(
        "0.25",
        "0x0.4#1",
        100,
        Floor,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608#100",
        Less,
    );
    test("0.25", "0x0.4#1", 1, Ceiling, "-4.0", "-0x4.0#1", Greater);
    test(
        "0.25",
        "0x0.4#1",
        100,
        Ceiling,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test("0.25", "0x0.4#1", 1, Down, "-4.0", "-0x4.0#1", Greater);
    test(
        "0.25",
        "0x0.4#1",
        100,
        Down,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test("0.25", "0x0.4#1", 1, Up, "-8.0", "-0x8.0#1", Less);
    test(
        "0.25",
        "0x0.4#1",
        100,
        Up,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608#100",
        Less,
    );
    test("0.25", "0x0.4#1", 1, Nearest, "-4.0", "-0x4.0#1", Greater);
    test(
        "0.25",
        "0x0.4#1",
        100,
        Nearest,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test("0.75", "0x0.c#2", 1, Floor, "-2.0", "-0x2.0#1", Less);
    test(
        "0.75",
        "0x0.c#2",
        100,
        Floor,
        "-1.0858608797864721696268867628182",
        "-0x1.15fafa86b04db03ea5dc95322#100",
        Less,
    );
    test("0.75", "0x0.c#2", 1, Ceiling, "-1.0", "-0x1.0#1", Greater);
    test(
        "0.75",
        "0x0.c#2",
        100,
        Ceiling,
        "-1.0858608797864721696268867628166",
        "-0x1.15fafa86b04db03ea5dc95320#100",
        Greater,
    );
    test("0.75", "0x0.c#2", 1, Down, "-1.0", "-0x1.0#1", Greater);
    test(
        "0.75",
        "0x0.c#2",
        100,
        Down,
        "-1.0858608797864721696268867628166",
        "-0x1.15fafa86b04db03ea5dc95320#100",
        Greater,
    );
    test("0.75", "0x0.c#2", 1, Up, "-2.0", "-0x2.0#1", Less);
    test(
        "0.75",
        "0x0.c#2",
        100,
        Up,
        "-1.0858608797864721696268867628182",
        "-0x1.15fafa86b04db03ea5dc95322#100",
        Less,
    );
    test("0.75", "0x0.c#2", 1, Nearest, "-1.0", "-0x1.0#1", Greater);
    test(
        "0.75",
        "0x0.c#2",
        100,
        Nearest,
        "-1.0858608797864721696268867628166",
        "-0x1.15fafa86b04db03ea5dc95320#100",
        Greater,
    );
    test("1.34e8", "0x8.0E+6#5", 7, Up, "18.75", "0x12.c#7", Greater);
    test("-8.6e9", "-0x2.0E+8#1", 4, Up, "NaN", "NaN", Equal);
    test(
        "-134283263.94",
        "-0x800ffff.f#32",
        9,
        Up,
        "2.922",
        "0x2.ec#9",
        Greater,
    );
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_1() {
    Float::ONE.digamma_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_2() {
    Float::from(0.5).digamma_prec_round(10, Exact);
}

// Whether MPFR's digamma function, which is slow for a large argument, is run on `x`.
fn reference_is_cheap(x: &Float) -> bool {
    x.get_exponent().is_none_or(|e| e <= 16)
}

// Checks a result against MPFR's digamma function.
fn check_rounding(x: &Float, digamma: &Float, o: Ordering, prec: u64, rm: RoundingMode) {
    if let Ok(rug_rm) = rug_round_try_from_rounding_mode(rm)
        && reference_is_cheap(x)
    {
        let (rug_digamma, rug_o) = rug_digamma_prec_round(&rug::Float::exact_from(x), prec, rug_rm);
        assert_eq!(
            ComparableFloatRef(&Float::from(&rug_digamma)),
            ComparableFloatRef(digamma)
        );
        assert_eq!(rug_o, o);
    }
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_prec_round_properties_helper(x: Float, prec: u64, rm: RoundingMode) {
    let (digamma, o) = x.clone().digamma_prec_round(prec, rm);
    assert!(digamma.is_valid());
    assert_rounding_ordering_consistent(&digamma, rm, o);

    let (digamma_alt, o_alt) = x.digamma_prec_round_ref(prec, rm);
    assert!(digamma_alt.is_valid());
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    let mut x_alt = x.clone();
    let o_alt = x_alt.digamma_prec_round_assign(prec, rm);
    assert!(x_alt.is_valid());
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&digamma));
    assert_eq!(o_alt, o);

    check_rounding(&x, &digamma, o, prec, rm);

    if digamma.is_normal() {
        assert_eq!(digamma.get_prec(), Some(prec));
    }
    // The only positive zero is close to 1.46, and the function is increasing on the positive
    // reals.
    if x >= 1.5 {
        assert!(digamma > 0u32);
    } else if x > 0u32 && x <= 1.4375 {
        assert!(digamma < 0u32);
    }

    if o == Equal {
        for rm in exhaustive_rounding_modes() {
            let (s, oo) = x.digamma_prec_round_ref(prec, rm);
            assert_eq!(ComparableFloat(s), ComparableFloat(digamma.clone()));
            assert_eq!(oo, Equal);
        }
    } else {
        assert_panic!(x.digamma_prec_round_ref(prec, Exact));
    }

    // A `Float` that is not too large or too small gives the same result as the equal `Rational`.
    if x.is_normal() && exponent_in_gate(&x) {
        let (r, ro) = Float::digamma_rational_prec_round(Rational::exact_from(&x), prec, rm);
        assert_eq!(ComparableFloatRef(&r), ComparableFloatRef(&digamma));
        assert_eq!(ro, o);
    }
}

#[test]
fn digamma_prec_round_properties() {
    float_unsigned_rounding_mode_triple_gen_var_36().test_properties(|(x, prec, rm)| {
        digamma_prec_round_properties_helper(x, prec, rm);
    });

    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 512);
    config.insert("mean_stripe_n", 2 << Limb::LOG_WIDTH);
    config.insert("mean_small_n", 512);
    float_unsigned_rounding_mode_triple_gen_var_36().test_properties_with_config(
        &config,
        |(x, prec, rm)| {
            digamma_prec_round_properties_helper(x, prec, rm);
        },
    );

    unsigned_rounding_mode_pair_gen_var_3().test_properties(|(prec, rm)| {
        let (s, o) = Float::NAN.digamma_prec_round(prec, rm);
        assert!(s.is_nan());
        assert_eq!(o, Equal);

        let (s, o) = Float::INFINITY.digamma_prec_round(prec, rm);
        assert_eq!(ComparableFloat(s), ComparableFloat(Float::INFINITY));
        assert_eq!(o, Equal);

        let (s, o) = Float::NEGATIVE_INFINITY.digamma_prec_round(prec, rm);
        assert!(s.is_nan());
        assert_eq!(o, Equal);

        let (s, o) = Float::ZERO.digamma_prec_round(prec, rm);
        assert_eq!(
            ComparableFloat(s),
            ComparableFloat(Float::NEGATIVE_INFINITY)
        );
        assert_eq!(o, Equal);

        let (s, o) = Float::NEGATIVE_ZERO.digamma_prec_round(prec, rm);
        assert_eq!(ComparableFloat(s), ComparableFloat(Float::INFINITY));
        assert_eq!(o, Equal);

        // The digamma function has poles at the negative integers.
        let (s, o) = Float::NEGATIVE_ONE.digamma_prec_round(prec, rm);
        assert!(s.is_nan());
        assert_eq!(o, Equal);

        if rm != Exact {
            // psi(1) is the negative of Euler's constant.
            let (s, o) = Float::ONE.digamma_prec_round(prec, rm);
            let (gamma, gamma_o) = Float::eulers_constant_prec_round(prec, -rm);
            assert_eq!(ComparableFloat(s), ComparableFloat(-gamma));
            assert_eq!(o, gamma_o.reverse());
        }
    });
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_prec_properties_helper(x: Float, prec: u64) {
    let (digamma, o) = x.clone().digamma_prec(prec);
    assert!(digamma.is_valid());

    let (digamma_alt, o_alt) = x.digamma_prec_ref(prec);
    assert!(digamma_alt.is_valid());
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    let mut x_alt = x.clone();
    let o_alt = x_alt.digamma_prec_assign(prec);
    assert!(x_alt.is_valid());
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&digamma));
    assert_eq!(o_alt, o);

    let (digamma_alt, o_alt) = x.digamma_prec_round_ref(prec, Nearest);
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    check_rounding(&x, &digamma, o, prec, Nearest);

    if digamma.is_normal() {
        assert_eq!(digamma.get_prec(), Some(prec));
    }
    // The only positive zero is close to 1.46, and the function is increasing on the positive
    // reals.
    if x >= 1.5 {
        assert!(digamma > 0u32);
    } else if x > 0u32 && x <= 1.4375 {
        assert!(digamma < 0u32);
    }
}

#[test]
fn digamma_prec_properties() {
    float_unsigned_pair_gen_var_1().test_properties(|(x, prec)| {
        digamma_prec_properties_helper(x, prec);
    });

    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 512);
    config.insert("mean_stripe_n", 2 << Limb::LOG_WIDTH);
    config.insert("mean_small_n", 512);
    float_unsigned_pair_gen_var_1().test_properties_with_config(&config, |(x, prec)| {
        digamma_prec_properties_helper(x, prec);
    });

    float_unsigned_pair_gen_var_4().test_properties(|(x, prec)| {
        digamma_prec_properties_helper(x, prec);
    });

    unsigned_gen_var_11().test_properties(|prec| {
        let (s, o) = Float::NAN.digamma_prec(prec);
        assert!(s.is_nan());
        assert_eq!(o, Equal);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_round_properties_helper(x: Float, rm: RoundingMode) {
    let (digamma, o) = x.clone().digamma_round(rm);
    assert!(digamma.is_valid());
    assert_rounding_ordering_consistent(&digamma, rm, o);

    let (digamma_alt, o_alt) = x.digamma_round_ref(rm);
    assert!(digamma_alt.is_valid());
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    let mut x_alt = x.clone();
    let o_alt = x_alt.digamma_round_assign(rm);
    assert!(x_alt.is_valid());
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&digamma));
    assert_eq!(o_alt, o);

    let (digamma_alt, o_alt) = x.digamma_prec_round_ref(x.significant_bits(), rm);
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    check_rounding(&x, &digamma, o, x.significant_bits(), rm);

    if o == Equal {
        for rm in exhaustive_rounding_modes() {
            let (s, oo) = x.digamma_round_ref(rm);
            assert_eq!(ComparableFloat(s), ComparableFloat(digamma.clone()));
            assert_eq!(oo, Equal);
        }
    } else {
        assert_panic!(x.digamma_round_ref(Exact));
    }
}

#[test]
fn digamma_round_properties() {
    float_rounding_mode_pair_gen_var_47().test_properties(|(x, rm)| {
        digamma_round_properties_helper(x, rm);
    });

    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 512);
    config.insert("mean_stripe_n", 2 << Limb::LOG_WIDTH);
    float_rounding_mode_pair_gen_var_47().test_properties_with_config(&config, |(x, rm)| {
        digamma_round_properties_helper(x, rm);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_properties_helper(x: Float) {
    let digamma = x.clone().digamma();
    assert!(digamma.is_valid());

    let digamma_alt = (&x).digamma();
    assert!(digamma_alt.is_valid());
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );

    let mut x_alt = x.clone();
    x_alt.digamma_assign();
    assert!(x_alt.is_valid());
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&digamma));

    let digamma_alt = x.digamma_prec_round_ref(x.significant_bits(), Nearest).0;
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    let digamma_alt = x.digamma_prec_ref(x.significant_bits()).0;
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    let digamma_alt = x.digamma_round_ref(Nearest).0;
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    // The only positive zero is close to 1.46, and the function is increasing on the positive
    // reals.
    if x >= 1.5 {
        assert!(digamma > 0u32);
    } else if x > 0u32 && x <= 1.4375 {
        assert!(digamma < 0u32);
    }
}

#[test]
fn digamma_properties() {
    float_gen().test_properties(|x| {
        digamma_properties_helper(x);
    });

    let mut config = GenConfig::new();
    config.insert("mean_precision_n", 512);
    config.insert("mean_stripe_n", 2 << Limb::LOG_WIDTH);
    float_gen().test_properties_with_config(&config, |x| {
        digamma_properties_helper(x);
    });

    float_gen_var_12().test_properties(|x| {
        digamma_properties_helper(x);
    });
}

#[test]
#[allow(clippy::approx_constant)]
fn test_primitive_float_digamma() {
    #[allow(clippy::type_repetition_in_bounds)]
    fn test<T: PrimitiveFloat>(x: T, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(NiceFloat(primitive_float_digamma(x)), NiceFloat(out));
    }
    test::<f32>(f32::NAN, f32::NAN);
    test::<f32>(f32::INFINITY, f32::INFINITY);
    test::<f32>(f32::NEGATIVE_INFINITY, f32::NAN);
    test::<f32>(0.0, f32::NEGATIVE_INFINITY);
    test::<f32>(-0.0, f32::INFINITY);
    test::<f32>(1.0, -0.5772157);
    test::<f32>(2.0, 0.42278433);
    test::<f32>(5.0, 1.5061177);
    test::<f32>(0.5, -1.96351);
    test::<f32>(-0.5, 0.036489975);
    test::<f32>(-1.0, f32::NAN);
    test::<f32>(1.5, 0.036489975);
    test::<f32>(3.3, 1.0348225);
    test::<f32>(-3.3, 3.6203542);
    test::<f32>(35.0, 3.5409944);
    test::<f32>(36.0, 3.5695658);
    test::<f32>(171.0, 5.1387367);
    test::<f32>(172.0, 5.1445847);
    test::<f32>(1.0e-30, -1.0e30);
    test::<f32>(-1.0e-30, 1.0e30);
    test::<f32>(1.0e-40, f32::NEGATIVE_INFINITY);
    test::<f64>(f64::NAN, f64::NAN);
    test::<f64>(f64::INFINITY, f64::INFINITY);
    test::<f64>(f64::NEGATIVE_INFINITY, f64::NAN);
    test::<f64>(0.0, f64::NEGATIVE_INFINITY);
    test::<f64>(-0.0, f64::INFINITY);
    test::<f64>(1.0, -0.5772156649015329);
    test::<f64>(2.0, 0.42278433509846713);
    test::<f64>(5.0, 1.5061176684318005);
    test::<f64>(0.5, -1.9635100260214235);
    test::<f64>(-0.5, 0.03648997397857652);
    test::<f64>(-1.0, f64::NAN);
    test::<f64>(1.5, 0.03648997397857652);
    test::<f64>(3.3, 1.0348224890596216);
    test::<f64>(-3.3, 3.620353460592126);
    test::<f64>(35.0, 3.5409943255439);
    test::<f64>(36.0, 3.5695657541153283);
    test::<f64>(171.0, 5.138736730024483);
    test::<f64>(172.0, 5.144584683240858);
    test::<f64>(1.0e-30, -9.999999999999999e29);
    test::<f64>(-1.0e-30, 9.999999999999999e29);
    test::<f64>(1.0e-40, -1.0e40);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_digamma_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_gen::<T>().test_properties(|x| {
        primitive_float_digamma(x);
    });
}

#[test]
fn primitive_float_digamma_properties() {
    apply_fn_to_primitive_floats!(primitive_float_digamma_properties_helper);
}

#[test]
fn test_digamma_rational_prec() {
    let test = |s, prec, out: &str, out_hex: &str, out_o| {
        let x = Rational::from_str(s).unwrap();

        let (f, o) = Float::digamma_rational_prec(x.clone(), prec);
        assert!(f.is_valid());
        assert_eq!(f.to_string(), out);
        assert_eq!(to_hex_string(&f), out_hex);
        assert_eq!(o, out_o);

        let (f, o) = Float::digamma_rational_prec_ref(&x, prec);
        assert!(f.is_valid());
        assert_eq!(f.to_string(), out);
        assert_eq!(to_hex_string(&f), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", 1, "-Infinity", "-Infinity", Equal);
    test("0", 10, "-Infinity", "-Infinity", Equal);
    test("0", 100, "-Infinity", "-Infinity", Equal);
    test("1", 1, "-0.50", "-0x0.8#1", Greater);
    test("1", 10, "-0.57715", "-0x0.93c#10", Greater);
    test(
        "1",
        100,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test("2", 1, "0.50", "0x0.8#1", Greater);
    test("2", 10, "0.42285", "0x0.6c4#10", Greater);
    test(
        "2",
        100,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test("3", 1, "1.0", "0x1.0#1", Greater);
    test("3", 10, "0.92285", "0x0.ec4#10", Greater);
    test(
        "3",
        100,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test("5", 1, "2.0", "0x2.0#1", Greater);
    test("5", 10, "1.5059", "0x1.818#10", Less);
    test(
        "5",
        100,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test("25", 1, "4.0", "0x4.0#1", Greater);
    test("25", 10, "3.1992", "0x3.33#10", Greater);
    test(
        "25",
        100,
        "3.1987425128519740085283015863929",
        "0x3.32e0ca11062aa28354de57868#100",
        Greater,
    );
    test("1/2", 1, "-2.0", "-0x2.0#1", Less);
    test("1/2", 10, "-1.9629", "-0x1.f68#10", Greater);
    test(
        "1/2",
        100,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test("1/3", 1, "-4.0", "-0x4.0#1", Less);
    test("1/3", 10, "-3.1328", "-0x3.22#10", Less);
    test(
        "1/3",
        100,
        "-3.1320337800208063229964190742869",
        "-0x3.21ccf73f28185655653d71760#100",
        Greater,
    );
    test("1/4", 1, "-4.0", "-0x4.0#1", Greater);
    test("1/4", 10, "-4.2266", "-0x4.3a#10", Greater);
    test(
        "1/4",
        100,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test("1/6", 1, "-8.0", "-0x8.0#1", Less);
    test("1/6", 10, "-6.3359", "-0x6.56#10", Less);
    test(
        "1/6",
        100,
        "-6.3321275053749147924249615748453",
        "-0x6.55064ee5aff46aaa33b694910#100",
        Greater,
    );
    test("2/3", 1, "-1.0", "-0x1.0#1", Greater);
    test("2/3", 10, "-1.3184", "-0x1.518#10", Less);
    test(
        "2/3",
        100,
        "-1.3182344157865884724023408166445",
        "-0x1.5177cf8843db35582a8bb58b0#100",
        Greater,
    );
    test("-1/2", 1, "0.031", "0x0.08#1", Less);
    test("-1/2", 10, "0.036499", "0x0.0958#10", Greater);
    test(
        "-1/2",
        100,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("-1", 1, "NaN", "NaN", Equal);
    test("-1", 10, "NaN", "NaN", Equal);
    test("-2", 1, "NaN", "NaN", Equal);
    test("-2", 10, "NaN", "NaN", Equal);
    test("-5/2", 1, "1.0", "0x1.0#1", Less);
    test("-5/2", 10, "1.1035", "0x1.1a8#10", Greater);
    test("-7/3", 1, "2.0", "0x2.0#1", Less);
    test("-7/3", 10, "2.8594", "0x2.dc#10", Less);
    test("22/7", 1, "1.0", "0x1.0#1", Greater);
    test("22/7", 10, "0.97754", "0x0.fa4#10", Less);
    test("1000001/1000", 1, "8.0", "0x8.0#1", Greater);
    test("1000001/1000", 10, "6.9062", "0x6.e8#10", Less);
    test("-1000001/1000", 1, "1.0e3", "0x4.0E+2#1", Greater);
    test("-1000001/1000", 10, "1007.0", "0x3ef.0#10", Greater);
    test(
        "1/1267650600228229401496703205376",
        1,
        "-1.3e30",
        "-0x1.0E+25#1",
        Greater,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        "-1.2677e30",
        "-0x1.000E+25#10",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        1,
        "1.3e30",
        "0x1.0E+25#1",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        "1.2677e30",
        "0x1.000E+25#10",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        1,
        "-0.50",
        "-0x0.8#1",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test("100000000", 1, "16.0", "0x1.0E+1#1", Less);
    test("100000000", 10, "18.406", "0x12.68#10", Less);
    test("200000001/2", 1, "16.0", "0x1.0E+1#1", Less);
    test("200000001/2", 10, "18.406", "0x12.68#10", Less);
    test("-200000001/2", 1, "16.0", "0x1.0E+1#1", Less);
    test("-200000001/2", 10, "18.406", "0x12.68#10", Less);
    test("-200000003/2", 1, "16.0", "0x1.0E+1#1", Less);
    test("-200000003/2", 10, "18.406", "0x12.68#10", Less);
}

#[test]
#[should_panic]
fn digamma_rational_prec_fail() {
    Float::digamma_rational_prec(Rational::ONE, 0);
}

#[test]
#[should_panic]
fn digamma_rational_prec_ref_fail() {
    Float::digamma_rational_prec_ref(&Rational::ONE, 0);
}

#[test]
fn test_digamma_rational_prec_round() {
    let test = |s, prec, rm, out: &str, out_hex: &str, out_o| {
        let x = Rational::from_str(s).unwrap();

        let (f, o) = Float::digamma_rational_prec_round(x.clone(), prec, rm);
        assert!(f.is_valid());
        assert_eq!(f.to_string(), out);
        assert_eq!(to_hex_string(&f), out_hex);
        assert_eq!(o, out_o);

        let (f, o) = Float::digamma_rational_prec_round_ref(&x, prec, rm);
        assert!(f.is_valid());
        assert_eq!(f.to_string(), out);
        assert_eq!(to_hex_string(&f), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", 10, Floor, "-Infinity", "-Infinity", Equal);
    test("0", 10, Ceiling, "-Infinity", "-Infinity", Equal);
    test("0", 10, Down, "-Infinity", "-Infinity", Equal);
    test("0", 10, Up, "-Infinity", "-Infinity", Equal);
    test("0", 10, Nearest, "-Infinity", "-Infinity", Equal);
    test("0", 10, Exact, "-Infinity", "-Infinity", Equal);
    test("1", 10, Floor, "-0.57812", "-0x0.940#10", Less);
    test("1", 10, Ceiling, "-0.57715", "-0x0.93c#10", Greater);
    test("1", 10, Down, "-0.57715", "-0x0.93c#10", Greater);
    test("1", 10, Up, "-0.57812", "-0x0.940#10", Less);
    test("1", 10, Nearest, "-0.57715", "-0x0.93c#10", Greater);
    test("2", 10, Floor, "0.42236", "0x0.6c2#10", Less);
    test("2", 10, Ceiling, "0.42285", "0x0.6c4#10", Greater);
    test("2", 10, Down, "0.42236", "0x0.6c2#10", Less);
    test("2", 10, Up, "0.42285", "0x0.6c4#10", Greater);
    test("2", 10, Nearest, "0.42285", "0x0.6c4#10", Greater);
    test("3", 10, Floor, "0.92188", "0x0.ec0#10", Less);
    test("3", 10, Ceiling, "0.92285", "0x0.ec4#10", Greater);
    test("3", 10, Down, "0.92188", "0x0.ec0#10", Less);
    test("3", 10, Up, "0.92285", "0x0.ec4#10", Greater);
    test("3", 10, Nearest, "0.92285", "0x0.ec4#10", Greater);
    test("5", 10, Floor, "1.5059", "0x1.818#10", Less);
    test("5", 10, Ceiling, "1.5078", "0x1.820#10", Greater);
    test("5", 10, Down, "1.5059", "0x1.818#10", Less);
    test("5", 10, Up, "1.5078", "0x1.820#10", Greater);
    test("5", 10, Nearest, "1.5059", "0x1.818#10", Less);
    test("25", 10, Floor, "3.1953", "0x3.32#10", Less);
    test("25", 10, Ceiling, "3.1992", "0x3.33#10", Greater);
    test("25", 10, Down, "3.1953", "0x3.32#10", Less);
    test("25", 10, Up, "3.1992", "0x3.33#10", Greater);
    test("25", 10, Nearest, "3.1992", "0x3.33#10", Greater);
    test("1/2", 10, Floor, "-1.9648", "-0x1.f70#10", Less);
    test("1/2", 10, Ceiling, "-1.9629", "-0x1.f68#10", Greater);
    test("1/2", 10, Down, "-1.9629", "-0x1.f68#10", Greater);
    test("1/2", 10, Up, "-1.9648", "-0x1.f70#10", Less);
    test("1/2", 10, Nearest, "-1.9629", "-0x1.f68#10", Greater);
    test("1/3", 10, Floor, "-3.1328", "-0x3.22#10", Less);
    test("1/3", 10, Ceiling, "-3.1289", "-0x3.21#10", Greater);
    test("1/3", 10, Down, "-3.1289", "-0x3.21#10", Greater);
    test("1/3", 10, Up, "-3.1328", "-0x3.22#10", Less);
    test("1/3", 10, Nearest, "-3.1328", "-0x3.22#10", Less);
    test("1/4", 10, Floor, "-4.2344", "-0x4.3c#10", Less);
    test("1/4", 10, Ceiling, "-4.2266", "-0x4.3a#10", Greater);
    test("1/4", 10, Down, "-4.2266", "-0x4.3a#10", Greater);
    test("1/4", 10, Up, "-4.2344", "-0x4.3c#10", Less);
    test("1/4", 10, Nearest, "-4.2266", "-0x4.3a#10", Greater);
    test("1/6", 10, Floor, "-6.3359", "-0x6.56#10", Less);
    test("1/6", 10, Ceiling, "-6.3281", "-0x6.54#10", Greater);
    test("1/6", 10, Down, "-6.3281", "-0x6.54#10", Greater);
    test("1/6", 10, Up, "-6.3359", "-0x6.56#10", Less);
    test("1/6", 10, Nearest, "-6.3359", "-0x6.56#10", Less);
    test("2/3", 10, Floor, "-1.3184", "-0x1.518#10", Less);
    test("2/3", 10, Ceiling, "-1.3164", "-0x1.510#10", Greater);
    test("2/3", 10, Down, "-1.3164", "-0x1.510#10", Greater);
    test("2/3", 10, Up, "-1.3184", "-0x1.518#10", Less);
    test("2/3", 10, Nearest, "-1.3184", "-0x1.518#10", Less);
    test("-1/2", 10, Floor, "0.036438", "0x0.0954#10", Less);
    test("-1/2", 10, Ceiling, "0.036499", "0x0.0958#10", Greater);
    test("-1/2", 10, Down, "0.036438", "0x0.0954#10", Less);
    test("-1/2", 10, Up, "0.036499", "0x0.0958#10", Greater);
    test("-1/2", 10, Nearest, "0.036499", "0x0.0958#10", Greater);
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
    test("-5/2", 10, Floor, "1.1016", "0x1.1a0#10", Less);
    test("-5/2", 10, Ceiling, "1.1035", "0x1.1a8#10", Greater);
    test("-5/2", 10, Down, "1.1016", "0x1.1a0#10", Less);
    test("-5/2", 10, Up, "1.1035", "0x1.1a8#10", Greater);
    test("-5/2", 10, Nearest, "1.1035", "0x1.1a8#10", Greater);
    test("-7/3", 10, Floor, "2.8594", "0x2.dc#10", Less);
    test("-7/3", 10, Ceiling, "2.8633", "0x2.dd#10", Greater);
    test("-7/3", 10, Down, "2.8594", "0x2.dc#10", Less);
    test("-7/3", 10, Up, "2.8633", "0x2.dd#10", Greater);
    test("-7/3", 10, Nearest, "2.8594", "0x2.dc#10", Less);
    test("22/7", 10, Floor, "0.97754", "0x0.fa4#10", Less);
    test("22/7", 10, Ceiling, "0.97852", "0x0.fa8#10", Greater);
    test("22/7", 10, Down, "0.97754", "0x0.fa4#10", Less);
    test("22/7", 10, Up, "0.97852", "0x0.fa8#10", Greater);
    test("22/7", 10, Nearest, "0.97754", "0x0.fa4#10", Less);
    test("1000001/1000", 10, Floor, "6.9062", "0x6.e8#10", Less);
    test("1000001/1000", 10, Ceiling, "6.9141", "0x6.ea#10", Greater);
    test("1000001/1000", 10, Down, "6.9062", "0x6.e8#10", Less);
    test("1000001/1000", 10, Up, "6.9141", "0x6.ea#10", Greater);
    test("1000001/1000", 10, Nearest, "6.9062", "0x6.e8#10", Less);
    test("-1000001/1000", 10, Floor, "1006.0", "0x3ee.0#10", Less);
    test(
        "-1000001/1000",
        10,
        Ceiling,
        "1007.0",
        "0x3ef.0#10",
        Greater,
    );
    test("-1000001/1000", 10, Down, "1006.0", "0x3ee.0#10", Less);
    test("-1000001/1000", 10, Up, "1007.0", "0x3ef.0#10", Greater);
    test(
        "-1000001/1000",
        10,
        Nearest,
        "1007.0",
        "0x3ef.0#10",
        Greater,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Floor,
        "-1.2701e30",
        "-0x1.008E+25#10",
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Ceiling,
        "-1.2677e30",
        "-0x1.000E+25#10",
        Greater,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Down,
        "-1.2677e30",
        "-0x1.000E+25#10",
        Greater,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Up,
        "-1.2701e30",
        "-0x1.008E+25#10",
        Less,
    );
    test(
        "1/1267650600228229401496703205376",
        10,
        Nearest,
        "-1.2677e30",
        "-0x1.000E+25#10",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Floor,
        "1.2664e30",
        "0xf.fcE+24#10",
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Ceiling,
        "1.2677e30",
        "0x1.000E+25#10",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Down,
        "1.2664e30",
        "0xf.fcE+24#10",
        Less,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Up,
        "1.2677e30",
        "0x1.000E+25#10",
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        Nearest,
        "1.2677e30",
        "0x1.000E+25#10",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Floor,
        "-0.57812",
        "-0x0.940#10",
        Less,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Ceiling,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Down,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Up,
        "-0.57812",
        "-0x0.940#10",
        Less,
    );
    test(
        "1267650600228229401496703205377/1267650600228229401496703205376",
        10,
        Nearest,
        "-0.57715",
        "-0x0.93c#10",
        Greater,
    );
    test("100000000", 10, Floor, "18.406", "0x12.68#10", Less);
    test("100000000", 10, Ceiling, "18.438", "0x12.70#10", Greater);
    test("100000000", 10, Down, "18.406", "0x12.68#10", Less);
    test("100000000", 10, Up, "18.438", "0x12.70#10", Greater);
    test("100000000", 10, Nearest, "18.406", "0x12.68#10", Less);
    test("200000001/2", 10, Floor, "18.406", "0x12.68#10", Less);
    test("200000001/2", 10, Ceiling, "18.438", "0x12.70#10", Greater);
    test("200000001/2", 10, Down, "18.406", "0x12.68#10", Less);
    test("200000001/2", 10, Up, "18.438", "0x12.70#10", Greater);
    test("200000001/2", 10, Nearest, "18.406", "0x12.68#10", Less);
    test("-200000001/2", 10, Floor, "18.406", "0x12.68#10", Less);
    test("-200000001/2", 10, Ceiling, "18.438", "0x12.70#10", Greater);
    test("-200000001/2", 10, Down, "18.406", "0x12.68#10", Less);
    test("-200000001/2", 10, Up, "18.438", "0x12.70#10", Greater);
    test("-200000001/2", 10, Nearest, "18.406", "0x12.68#10", Less);
    test("-200000003/2", 10, Floor, "18.406", "0x12.68#10", Less);
    test("-200000003/2", 10, Ceiling, "18.438", "0x12.70#10", Greater);
    test("-200000003/2", 10, Down, "18.406", "0x12.68#10", Less);
    test("-200000003/2", 10, Up, "18.438", "0x12.70#10", Greater);
    test("-200000003/2", 10, Nearest, "18.406", "0x12.68#10", Less);
    test("0", 100, Floor, "-Infinity", "-Infinity", Equal);
    test("0", 100, Ceiling, "-Infinity", "-Infinity", Equal);
    test("0", 100, Down, "-Infinity", "-Infinity", Equal);
    test("0", 100, Up, "-Infinity", "-Infinity", Equal);
    test("0", 100, Nearest, "-Infinity", "-Infinity", Equal);
    test("0", 100, Exact, "-Infinity", "-Infinity", Equal);
    test(
        "1",
        100,
        Floor,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811#100",
        Less,
    );
    test(
        "1",
        100,
        Ceiling,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test(
        "1",
        100,
        Down,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test(
        "1",
        100,
        Up,
        "-0.57721566490153286060651209008313",
        "-0x0.93c467e37db0c7a4d1be3f811#100",
        Less,
    );
    test(
        "1",
        100,
        Nearest,
        "-0.57721566490153286060651209008234",
        "-0x0.93c467e37db0c7a4d1be3f810#100",
        Greater,
    );
    test(
        "2",
        100,
        Floor,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8#100",
        Less,
    );
    test(
        "2",
        100,
        Ceiling,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test(
        "2",
        100,
        Down,
        "0.42278433509846713939348790991727",
        "0x0.6c3b981c824f385b2e41c07ef8#100",
        Less,
    );
    test(
        "2",
        100,
        Up,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test(
        "2",
        100,
        Nearest,
        "0.42278433509846713939348790991766",
        "0x0.6c3b981c824f385b2e41c07f00#100",
        Greater,
    );
    test(
        "3",
        100,
        Floor,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef#100",
        Less,
    );
    test(
        "3",
        100,
        Ceiling,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test(
        "3",
        100,
        Down,
        "0.92278433509846713939348790991687",
        "0x0.ec3b981c824f385b2e41c07ef#100",
        Less,
    );
    test(
        "3",
        100,
        Up,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test(
        "3",
        100,
        Nearest,
        "0.92278433509846713939348790991766",
        "0x0.ec3b981c824f385b2e41c07f0#100",
        Greater,
    );
    test(
        "5",
        100,
        Floor,
        "1.5061176684318004727268212432499",
        "0x1.8190ed71d7a48db0839715d44#100",
        Less,
    );
    test(
        "5",
        100,
        Ceiling,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test(
        "5",
        100,
        Down,
        "1.5061176684318004727268212432499",
        "0x1.8190ed71d7a48db0839715d44#100",
        Less,
    );
    test(
        "5",
        100,
        Up,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test(
        "5",
        100,
        Nearest,
        "1.5061176684318004727268212432515",
        "0x1.8190ed71d7a48db0839715d46#100",
        Greater,
    );
    test(
        "25",
        100,
        Floor,
        "3.1987425128519740085283015863898",
        "0x3.32e0ca11062aa28354de57864#100",
        Less,
    );
    test(
        "25",
        100,
        Ceiling,
        "3.1987425128519740085283015863929",
        "0x3.32e0ca11062aa28354de57868#100",
        Greater,
    );
    test(
        "25",
        100,
        Down,
        "3.1987425128519740085283015863898",
        "0x3.32e0ca11062aa28354de57864#100",
        Less,
    );
    test(
        "25",
        100,
        Up,
        "3.1987425128519740085283015863929",
        "0x3.32e0ca11062aa28354de57868#100",
        Greater,
    );
    test(
        "25",
        100,
        Nearest,
        "3.1987425128519740085283015863929",
        "0x3.32e0ca11062aa28354de57868#100",
        Greater,
    );
    test(
        "1/2",
        100,
        Floor,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12#100",
        Less,
    );
    test(
        "1/2",
        100,
        Ceiling,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test(
        "1/2",
        100,
        Down,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test(
        "1/2",
        100,
        Up,
        "-1.9635100260214234794409763329999",
        "-0x1.f6a897d3214fbafc6585a6b12#100",
        Less,
    );
    test(
        "1/2",
        100,
        Nearest,
        "-1.9635100260214234794409763329983",
        "-0x1.f6a897d3214fbafc6585a6b10#100",
        Greater,
    );
    test(
        "1/3",
        100,
        Floor,
        "-3.1320337800208063229964190742901",
        "-0x3.21ccf73f28185655653d71764#100",
        Less,
    );
    test(
        "1/3",
        100,
        Ceiling,
        "-3.1320337800208063229964190742869",
        "-0x3.21ccf73f28185655653d71760#100",
        Greater,
    );
    test(
        "1/3",
        100,
        Down,
        "-3.1320337800208063229964190742869",
        "-0x3.21ccf73f28185655653d71760#100",
        Greater,
    );
    test(
        "1/3",
        100,
        Up,
        "-3.1320337800208063229964190742901",
        "-0x3.21ccf73f28185655653d71764#100",
        Less,
    );
    test(
        "1/3",
        100,
        Nearest,
        "-3.1320337800208063229964190742869",
        "-0x3.21ccf73f28185655653d71760#100",
        Greater,
    );
    test(
        "1/4",
        100,
        Floor,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608#100",
        Less,
    );
    test(
        "1/4",
        100,
        Ceiling,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test(
        "1/4",
        100,
        Down,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test(
        "1/4",
        100,
        Up,
        "-4.2274535333762654080895301461023",
        "-0x4.3a3a650f35f0b911b8f61f608#100",
        Less,
    );
    test(
        "1/4",
        100,
        Nearest,
        "-4.2274535333762654080895301460959",
        "-0x4.3a3a650f35f0b911b8f61f600#100",
        Greater,
    );
    test(
        "1/6",
        100,
        Floor,
        "-6.3321275053749147924249615748516",
        "-0x6.55064ee5aff46aaa33b694918#100",
        Less,
    );
    test(
        "1/6",
        100,
        Ceiling,
        "-6.3321275053749147924249615748453",
        "-0x6.55064ee5aff46aaa33b694910#100",
        Greater,
    );
    test(
        "1/6",
        100,
        Down,
        "-6.3321275053749147924249615748453",
        "-0x6.55064ee5aff46aaa33b694910#100",
        Greater,
    );
    test(
        "1/6",
        100,
        Up,
        "-6.3321275053749147924249615748516",
        "-0x6.55064ee5aff46aaa33b694918#100",
        Less,
    );
    test(
        "1/6",
        100,
        Nearest,
        "-6.3321275053749147924249615748453",
        "-0x6.55064ee5aff46aaa33b694910#100",
        Greater,
    );
    test(
        "2/3",
        100,
        Floor,
        "-1.3182344157865884724023408166461",
        "-0x1.5177cf8843db35582a8bb58b2#100",
        Less,
    );
    test(
        "2/3",
        100,
        Ceiling,
        "-1.3182344157865884724023408166445",
        "-0x1.5177cf8843db35582a8bb58b0#100",
        Greater,
    );
    test(
        "2/3",
        100,
        Down,
        "-1.3182344157865884724023408166445",
        "-0x1.5177cf8843db35582a8bb58b0#100",
        Greater,
    );
    test(
        "2/3",
        100,
        Up,
        "-1.3182344157865884724023408166461",
        "-0x1.5177cf8843db35582a8bb58b2#100",
        Less,
    );
    test(
        "2/3",
        100,
        Nearest,
        "-1.3182344157865884724023408166445",
        "-0x1.5177cf8843db35582a8bb58b0#100",
        Greater,
    );
    test(
        "-1/2",
        100,
        Floor,
        "0.036489973978576520559023667001206",
        "0x0.0957682cdeb045039a7a594ef6#100",
        Less,
    );
    test(
        "-1/2",
        100,
        Ceiling,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test(
        "-1/2",
        100,
        Down,
        "0.036489973978576520559023667001206",
        "0x0.0957682cdeb045039a7a594ef6#100",
        Less,
    );
    test(
        "-1/2",
        100,
        Up,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test(
        "-1/2",
        100,
        Nearest,
        "0.036489973978576520559023667001255",
        "0x0.0957682cdeb045039a7a594ef7#100",
        Greater,
    );
    test("-67108864", 3, Up, "NaN", "NaN", Equal);
    test("100663295", 2, Up, "24.0", "0x18.0#2", Greater);
}

#[test]
#[should_panic]
fn digamma_rational_prec_round_fail_1() {
    Float::digamma_rational_prec_round(Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn digamma_rational_prec_round_fail_2() {
    Float::digamma_rational_prec_round(Rational::from_unsigneds(1u32, 3), 10, Exact);
}

#[test]
#[should_panic]
fn digamma_rational_prec_round_ref_fail() {
    Float::digamma_rational_prec_round_ref(&Rational::from_unsigneds(1u32, 3), 10, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_rational_prec_round_properties_helper(x: Rational, prec: u64, rm: RoundingMode) {
    let (digamma, o) = Float::digamma_rational_prec_round(x.clone(), prec, rm);
    assert!(digamma.is_valid());
    assert_rounding_ordering_consistent(&digamma, rm, o);

    let (digamma_alt, o_alt) = Float::digamma_rational_prec_round_ref(&x, prec, rm);
    assert!(digamma_alt.is_valid());
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    // MPFR's digamma function at a `Float` near x; see `rug_digamma_rational_prec_round`. The
    // rounding error of that `Float` matters less than the extra precision when x is not large and
    // not within 2^-64 of an integer.
    if let Ok(rug_rm) = rug_round_try_from_rounding_mode(rm)
        && x.lt_abs(&0x10000u32)
        && (&x - Rational::from(Integer::rounding_from(&x, Nearest).0))
            .ge_abs(&Rational::power_of_2(-64i64))
    {
        let (rug_digamma, rug_o) = rug_digamma_rational_prec_round(&x, prec, rug_rm);
        assert_eq!(
            ComparableFloatRef(&Float::from(&rug_digamma)),
            ComparableFloatRef(&digamma)
        );
        assert_eq!(rug_o, o);
    }

    if digamma.is_normal() {
        assert_eq!(digamma.get_prec(), Some(prec));
    }
    // The only positive zero is close to 1.46, and the function is increasing on the positive
    // reals.
    if x >= 1.5 {
        assert!(digamma > 0u32);
    } else if x > 0u32 && x <= 1.4375 {
        assert!(digamma < 0u32);
    }

    if o == Equal {
        for rm in exhaustive_rounding_modes() {
            let (s, oo) = Float::digamma_rational_prec_round_ref(&x, prec, rm);
            assert_eq!(ComparableFloat(s), ComparableFloat(digamma.clone()));
            assert_eq!(oo, Equal);
        }
    } else {
        assert_panic!(Float::digamma_rational_prec_round_ref(&x, prec, Exact));
    }
}

#[test]
fn digamma_rational_prec_round_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        digamma_rational_prec_round_properties_helper(x, prec, rm);
    });
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_rational_prec_properties_helper(x: Rational, prec: u64) {
    let (digamma, o) = Float::digamma_rational_prec(x.clone(), prec);
    assert!(digamma.is_valid());

    let (digamma_alt, o_alt) = Float::digamma_rational_prec_ref(&x, prec);
    assert!(digamma_alt.is_valid());
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);

    let (digamma_alt, o_alt) = Float::digamma_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(
        ComparableFloatRef(&digamma_alt),
        ComparableFloatRef(&digamma)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn digamma_rational_prec_properties() {
    rational_unsigned_pair_gen_var_3().test_properties(|(x, prec)| {
        digamma_rational_prec_properties_helper(x, prec);
    });
}

#[test]
#[allow(clippy::approx_constant)]
fn test_primitive_float_digamma_rational() {
    #[allow(clippy::type_repetition_in_bounds)]
    fn test<T: PrimitiveFloat>(s: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(
            NiceFloat(primitive_float_digamma_rational::<T>(
                &Rational::from_str(s).unwrap()
            )),
            NiceFloat(out)
        );
    }
    test::<f32>("0", f32::NEGATIVE_INFINITY);
    test::<f32>("1", -0.5772157);
    test::<f32>("2", 0.42278433);
    test::<f32>("3", 0.9227843);
    test::<f32>("5", 1.5061177);
    test::<f32>("25", 3.1987426);
    test::<f32>("1/2", -1.96351);
    test::<f32>("1/3", -3.1320338);
    test::<f32>("1/4", -4.2274537);
    test::<f32>("1/6", -6.3321276);
    test::<f32>("2/3", -1.3182344);
    test::<f32>("-1/2", 0.036489975);
    test::<f32>("-1", f32::NAN);
    test::<f32>("-2", f32::NAN);
    test::<f32>("-5/2", 1.1031567);
    test::<f32>("-7/3", 2.860337);
    test::<f32>("22/7", 0.9776864);
    test::<f32>("1000001/1000", 6.907256);
    test::<f32>("-1000001/1000", 1006.90497);
    test::<f32>("1/1267650600228229401496703205376", -1.2676506e30);
    test::<f32>("-1/1267650600228229401496703205376", 1.2676506e30);
    test::<f32>("35", 3.5409944);
    test::<f32>("36", 3.5695658);
    test::<f32>("171", 5.1387367);
    test::<f32>("172", 5.1445847);
    test::<f64>("0", f64::NEGATIVE_INFINITY);
    test::<f64>("1", -0.5772156649015329);
    test::<f64>("2", 0.42278433509846713);
    test::<f64>("3", 0.9227843350984671);
    test::<f64>("5", 1.5061176684318005);
    test::<f64>("25", 3.198742512851974);
    test::<f64>("1/2", -1.9635100260214235);
    test::<f64>("1/3", -3.1320337800208065);
    test::<f64>("1/4", -4.2274535333762655);
    test::<f64>("1/6", -6.332127505374915);
    test::<f64>("2/3", -1.3182344157865884);
    test::<f64>("-1/2", 0.03648997397857652);
    test::<f64>("-1", f64::NAN);
    test::<f64>("-2", f64::NAN);
    test::<f64>("-5/2", 1.103156640645243);
    test::<f64>("-7/3", 2.86033701278484);
    test::<f64>("22/7", 0.9776864244423235);
    test::<f64>("1000001/1000", 6.907256196148478);
    test::<f64>("-1000001/1000", 1006.9049663248501);
    test::<f64>("1/1267650600228229401496703205376", -1.2676506002282294e30);
    test::<f64>("-1/1267650600228229401496703205376", 1.2676506002282294e30);
    test::<f64>("35", 3.5409943255439);
    test::<f64>("36", 3.5695657541153283);
    test::<f64>("171", 5.138736730024483);
    test::<f64>("172", 5.144584683240858);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_digamma_rational_properties_helper<T: PrimitiveFloat>()
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    rational_gen().test_properties(|x| {
        primitive_float_digamma_rational::<T>(&x);
    });
}

#[test]
fn primitive_float_digamma_rational_properties() {
    apply_fn_to_primitive_floats!(primitive_float_digamma_rational_properties_helper);
}

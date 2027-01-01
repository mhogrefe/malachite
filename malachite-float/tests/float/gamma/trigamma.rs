// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{
    ExactFrom, FromStringBase, RoundingFrom, ToStringBase,
};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::gamma::traits::{Trigamma, TrigammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::primitive_float_gen;
use malachite_float::float::gamma::trigamma::{
    primitive_float_trigamma, primitive_float_trigamma_rational,
};
use malachite_float::test_util::generators::{
    float_gen, float_gen_var_12, float_rounding_mode_pair_gen_var_47,
    float_unsigned_pair_gen_var_1, float_unsigned_rounding_mode_triple_gen_var_36,
    rational_unsigned_rounding_mode_triple_gen_var_10,
};
use malachite_float::{ComparableFloatRef, Float};
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_gen;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result, which is that of the polygamma function with
// n = 1.
fn trigamma_prec_round_all(x: &Float, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    let (y, o) = x.trigamma_prec_round_ref(prec, rm);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.trigamma_prec_round_assign(prec, rm);
    let mut results = vec![
        x.clone().trigamma_prec_round(prec, rm),
        (y_1, o_1),
        x.polygamma_prec_round_ref_val(Natural::ONE, prec, rm),
    ];
    if rm == Nearest {
        let mut y_2 = x.clone();
        let o_2 = y_2.trigamma_prec_assign(prec);
        results.extend([x.clone().trigamma_prec(prec), x.trigamma_prec_ref(prec), (y_2, o_2)]);
    }
    if prec == x.significant_bits() {
        let mut y_3 = x.clone();
        let o_3 = y_3.trigamma_round_assign(rm);
        results.extend([x.clone().trigamma_round(rm), x.trigamma_round_ref(rm), (y_3, o_3)]);
    }
    for (y_alt, o_alt) in results {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

fn trigamma_rational_prec_round_all(
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = Float::trigamma_rational_prec_round_ref(x, prec, rm);
    assert!(y.is_valid());
    let mut results = vec![
        Float::trigamma_rational_prec_round(x.clone(), prec, rm),
        Float::polygamma_rational_prec_round_ref_val(x, Natural::ONE, prec, rm),
    ];
    if rm == Nearest {
        results.extend([
            Float::trigamma_rational_prec(x.clone(), prec),
            Float::trigamma_rational_prec_ref(x, prec),
        ]);
    }
    for (y_alt, o_alt) in results {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

#[test]
fn test_trigamma_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let (y, o) = trigamma_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_trigamma",
            "({:#x}).trigamma_prec_round({prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0", 1, Nearest, "2.0", Greater);
    test("1.0", 20, Floor, "1.a51a6", Less);
    test("1.0", 20, Ceiling, "1.a51a8", Greater);
    test("1.0", 20, Down, "1.a51a6", Less);
    test("1.0", 20, Up, "1.a51a8", Greater);
    test("1.0", 20, Nearest, "1.a51a6", Less);
    test("1.0", 53, Nearest, "1.a51a6625307d3", Less);
    test(
        "1.0",
        200,
        Nearest,
        "1.a51a6625307d3230e7b1224401759cbd6b911b55022c5b1666",
        Less,
    );
    test("0.8", 1, Nearest, "4.0", Less);
    test("0.8", 20, Floor, "4.ef4f0", Less);
    test("0.8", 20, Ceiling, "4.ef4f8", Greater);
    test("0.8", 20, Down, "4.ef4f0", Less);
    test("0.8", 20, Up, "4.ef4f8", Greater);
    test("0.8", 20, Nearest, "4.ef4f0", Less);
    test("0.8", 53, Nearest, "4.ef4f326f91778", Less);
    test(
        "0.8",
        200,
        Nearest,
        "4.ef4f326f91779692b71366cc0460d63842b351ff0685114338",
        Greater,
    );
    test("3.243f6a8885a30", 1, Nearest, "0.4", Less);
    test("3.243f6a8885a30", 20, Floor, "0.5fce70", Less);
    test("3.243f6a8885a30", 20, Ceiling, "0.5fce78", Greater);
    test("3.243f6a8885a30", 20, Down, "0.5fce70", Less);
    test("3.243f6a8885a30", 20, Up, "0.5fce78", Greater);
    test("3.243f6a8885a30", 20, Nearest, "0.5fce70", Less);
    test("3.243f6a8885a30", 53, Nearest, "0.5fce708f658434", Greater);
    test(
        "3.243f6a8885a30",
        200,
        Nearest,
        "0.5fce708f65843205e3fc555aa401cf29fe3c653c2c3582623d8",
        Less,
    );
    test("64.0", 1, Nearest, "0.02", Less);
    test("64.0", 20, Floor, "0.0292a5c", Less);
    test("64.0", 20, Ceiling, "0.0292a60", Greater);
    test("64.0", 20, Down, "0.0292a5c", Less);
    test("64.0", 20, Up, "0.0292a60", Greater);
    test("64.0", 20, Nearest, "0.0292a5c", Less);
    test("64.0", 53, Nearest, "0.0292a5d1236c074", Less);
    test(
        "64.0",
        200,
        Nearest,
        "0.0292a5d1236c07408de093f94ea7b55670c97f0b3718a6ad7e48",
        Less,
    );
    test("-0.8", 1, Nearest, "8.0", Less);
    test("-0.8", 20, Floor, "8.ef4f", Less);
    test("-0.8", 20, Ceiling, "8.ef50", Greater);
    test("-0.8", 20, Down, "8.ef4f", Less);
    test("-0.8", 20, Up, "8.ef50", Greater);
    test("-0.8", 20, Nearest, "8.ef4f", Less);
    test("-0.8", 53, Nearest, "8.ef4f326f91778", Less);
    test(
        "-0.8",
        200,
        Nearest,
        "8.ef4f326f91779692b71366cc0460d63842b351ff068511433",
        Less,
    );
    test("-2.8", 1, Nearest, "8.0", Less);
    test("-2.8", 20, Floor, "9.8a0c", Less);
    test("-2.8", 20, Ceiling, "9.8a0d", Greater);
    test("-2.8", 20, Down, "9.8a0c", Less);
    test("-2.8", 20, Up, "9.8a0d", Greater);
    test("-2.8", 20, Nearest, "9.8a0c", Less);
    test("-2.8", 53, Nearest, "9.8a0c1170b4bd0", Greater);
    test(
        "-2.8",
        200,
        Nearest,
        "9.8a0c1170b4bcfe1c62e156de38b74ed2ff9253224bec9aef0",
        Less,
    );
    test("-3.4", 1, Nearest, "1.0E+1", Less);
    test("-3.4", 20, Floor, "13.795c", Less);
    test("-3.4", 20, Ceiling, "13.795e", Greater);
    test("-3.4", 20, Down, "13.795c", Less);
    test("-3.4", 20, Up, "13.795e", Greater);
    test("-3.4", 20, Nearest, "13.795e", Greater);
    test("-3.4", 53, Nearest, "13.795da396ef4e", Less);
    test(
        "-3.4",
        200,
        Nearest,
        "13.795da396ef4e5ff9cc9de0181a80f4fd11463510333700e8c",
        Less,
    );
    test("-64.8", 1, Nearest, "8.0", Less);
    test("-64.8", 20, Floor, "9.dc15", Less);
    test("-64.8", 20, Ceiling, "9.dc16", Greater);
    test("-64.8", 20, Down, "9.dc15", Less);
    test("-64.8", 20, Up, "9.dc16", Greater);
    test("-64.8", 20, Nearest, "9.dc16", Greater);
    test("-64.8", 53, Nearest, "9.dc15872dd6ca0", Less);
    test(
        "-64.8",
        200,
        Nearest,
        "9.dc15872dd6ca23b44f3bcba4a8c403ffc38657080b2c4ba0c",
        Less,
    );
    test("-3.243f6a8885a30", 1, Nearest, "4.0E+1", Greater);
    test("-3.243f6a8885a30", 20, Floor, "35.07c8", Less);
    test("-3.243f6a8885a30", 20, Ceiling, "35.07cc", Greater);
    test("-3.243f6a8885a30", 20, Down, "35.07c8", Less);
    test("-3.243f6a8885a30", 20, Up, "35.07cc", Greater);
    test("-3.243f6a8885a30", 20, Nearest, "35.07cc", Greater);
    test("-3.243f6a8885a30", 53, Nearest, "35.07cad55132d4", Greater);
    test(
        "-3.243f6a8885a30",
        200,
        Nearest,
        "35.07cad55132d39a60cef8faa8d1576e26c11e6129c27fa73f4",
        Less,
    );
    test("-f4240.5", 1, Nearest, "1.0E+1", Greater);
    test("-f4240.5", 20, Floor, "e.46a8", Less);
    test("-f4240.5", 20, Ceiling, "e.46a9", Greater);
    test("-f4240.5", 20, Down, "e.46a8", Less);
    test("-f4240.5", 20, Up, "e.46a9", Greater);
    test("-f4240.5", 20, Nearest, "e.46a9", Greater);
    test("-f4240.5", 53, Nearest, "e.46a8d2fdf8850", Greater);
    test(
        "-f4240.5",
        200,
        Nearest,
        "e.46a8d2fdf884c2993098237d195ba510afb1ffb7cc31fb191",
        Less,
    );
    test("NaN", 1, Nearest, "NaN", Equal);
    test("NaN", 20, Floor, "NaN", Equal);
    test("NaN", 20, Ceiling, "NaN", Equal);
    test("NaN", 20, Down, "NaN", Equal);
    test("NaN", 20, Up, "NaN", Equal);
    test("NaN", 20, Nearest, "NaN", Equal);
    test("NaN", 53, Nearest, "NaN", Equal);
    test("NaN", 200, Nearest, "NaN", Equal);
    test("Infinity", 1, Nearest, "0.0", Equal);
    test("Infinity", 20, Floor, "0.0", Equal);
    test("Infinity", 20, Ceiling, "0.0", Equal);
    test("Infinity", 20, Down, "0.0", Equal);
    test("Infinity", 20, Up, "0.0", Equal);
    test("Infinity", 20, Nearest, "0.0", Equal);
    test("Infinity", 53, Nearest, "0.0", Equal);
    test("Infinity", 200, Nearest, "0.0", Equal);
    test("-Infinity", 1, Nearest, "NaN", Equal);
    test("-Infinity", 20, Floor, "NaN", Equal);
    test("-Infinity", 20, Ceiling, "NaN", Equal);
    test("-Infinity", 20, Down, "NaN", Equal);
    test("-Infinity", 20, Up, "NaN", Equal);
    test("-Infinity", 20, Nearest, "NaN", Equal);
    test("-Infinity", 53, Nearest, "NaN", Equal);
    test("-Infinity", 200, Nearest, "NaN", Equal);
    test("0.0", 1, Nearest, "Infinity", Equal);
    test("0.0", 20, Floor, "Infinity", Equal);
    test("0.0", 20, Ceiling, "Infinity", Equal);
    test("0.0", 20, Down, "Infinity", Equal);
    test("0.0", 20, Up, "Infinity", Equal);
    test("0.0", 20, Nearest, "Infinity", Equal);
    test("0.0", 53, Nearest, "Infinity", Equal);
    test("0.0", 200, Nearest, "Infinity", Equal);
    test("-0.0", 1, Nearest, "Infinity", Equal);
    test("-0.0", 20, Floor, "Infinity", Equal);
    test("-0.0", 20, Ceiling, "Infinity", Equal);
    test("-0.0", 20, Down, "Infinity", Equal);
    test("-0.0", 20, Up, "Infinity", Equal);
    test("-0.0", 20, Nearest, "Infinity", Equal);
    test("-0.0", 53, Nearest, "Infinity", Equal);
    test("-0.0", 200, Nearest, "Infinity", Equal);
    test("-2.0", 1, Nearest, "Infinity", Equal);
    test("-2.0", 20, Floor, "Infinity", Equal);
    test("-2.0", 20, Ceiling, "Infinity", Equal);
    test("-2.0", 20, Down, "Infinity", Equal);
    test("-2.0", 20, Up, "Infinity", Equal);
    test("-2.0", 20, Nearest, "Infinity", Equal);
    test("-2.0", 53, Nearest, "Infinity", Equal);
    test("-2.0", 200, Nearest, "Infinity", Equal);
    test("2.0", 1, Nearest, "0.8", Less);
    test("2.0", 20, Floor, "0.a51a6", Less);
    test("2.0", 20, Ceiling, "0.a51a7", Greater);
    test("2.0", 20, Down, "0.a51a6", Less);
    test("2.0", 20, Up, "0.a51a7", Greater);
    test("2.0", 20, Nearest, "0.a51a6", Less);
    test("2.0", 53, Nearest, "0.a51a6625307d30", Less);
    test(
        "2.0",
        200,
        Nearest,
        "0.a51a6625307d3230e7b1224401759cbd6b911b55022c5b1667",
        Greater,
    );
    test("3.8", 1, Nearest, "0.4", Less);
    test("3.8", 20, Floor, "0.549250", Less);
    test("3.8", 20, Ceiling, "0.549258", Greater);
    test("3.8", 20, Down, "0.549250", Less);
    test("3.8", 20, Up, "0.549258", Greater);
    test("3.8", 20, Nearest, "0.549250", Less);
    test("3.8", 53, Nearest, "0.5492536e6e3230", Greater);
    test(
        "3.8",
        200,
        Nearest,
        "0.5492536e6e322f090b4576b9d00a5d9d85d450dbc11d8797660",
        Less,
    );
    test("1.0E-100", 1, Nearest, "1.0E+200", Less);
    test("1.0E-100", 20, Floor, "1.00000E+200", Less);
    test("1.0E-100", 20, Ceiling, "1.00002E+200", Greater);
    test("1.0E-100", 20, Down, "1.00000E+200", Less);
    test("1.0E-100", 20, Up, "1.00002E+200", Greater);
    test("1.0E-100", 20, Nearest, "1.00000E+200", Less);
    test("1.0E-100", 53, Nearest, "1.0000000000000E+200", Less);
    test(
        "1.0E-100",
        200,
        Nearest,
        "1.00000000000000000000000000000000000000000000000000E+200",
        Less,
    );
    test("-1.0E-100", 1, Nearest, "1.0E+200", Less);
    test("-1.0E-100", 20, Floor, "1.00000E+200", Less);
    test("-1.0E-100", 20, Ceiling, "1.00002E+200", Greater);
    test("-1.0E-100", 20, Down, "1.00000E+200", Less);
    test("-1.0E-100", 20, Up, "1.00002E+200", Greater);
    test("-1.0E-100", 20, Nearest, "1.00000E+200", Less);
    test("-1.0E-100", 53, Nearest, "1.0000000000000E+200", Less);
    test(
        "-1.0E-100",
        200,
        Nearest,
        "1.00000000000000000000000000000000000000000000000000E+200",
        Less,
    );
    test("3.0E-100", 1, Nearest, "2.0E+199", Greater);
    test("3.0E-100", 20, Floor, "1.c71c6E+199", Less);
    test("3.0E-100", 20, Ceiling, "1.c71c8E+199", Greater);
    test("3.0E-100", 20, Down, "1.c71c6E+199", Less);
    test("3.0E-100", 20, Up, "1.c71c8E+199", Greater);
    test("3.0E-100", 20, Nearest, "1.c71c8E+199", Greater);
    test("3.0E-100", 53, Nearest, "1.c71c71c71c71cE+199", Less);
    test(
        "3.0E-100",
        200,
        Nearest,
        "1.c71c71c71c71c71c71c71c71c71c71c71c71c71c71c71c71c8E+199",
        Greater,
    );
    test("1.0E+100", 1, Nearest, "1.0E-100", Less);
    test("1.0E+100", 20, Floor, "1.00000E-100", Less);
    test("1.0E+100", 20, Ceiling, "1.00002E-100", Greater);
    test("1.0E+100", 20, Down, "1.00000E-100", Less);
    test("1.0E+100", 20, Up, "1.00002E-100", Greater);
    test("1.0E+100", 20, Nearest, "1.00000E-100", Less);
    test("1.0E+100", 53, Nearest, "1.0000000000000E-100", Less);
    test(
        "1.0E+100",
        200,
        Nearest,
        "1.00000000000000000000000000000000000000000000000000E-100",
        Less,
    );
    test("3.0E+100", 1, Nearest, "4.0E-101", Less);
    test("3.0E+100", 20, Floor, "5.55550E-101", Less);
    test("3.0E+100", 20, Ceiling, "5.55558E-101", Greater);
    test("3.0E+100", 20, Down, "5.55550E-101", Less);
    test("3.0E+100", 20, Up, "5.55558E-101", Greater);
    test("3.0E+100", 20, Nearest, "5.55558E-101", Greater);
    test("3.0E+100", 53, Nearest, "5.5555555555554E-101", Less);
    test(
        "3.0E+100",
        200,
        Nearest,
        "5.55555555555555555555555555555555555555555555555558E-101",
        Greater,
    );
}

#[test]
fn test_trigamma_rational_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        let (y, o) = trigamma_rational_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_trigamma_rational",
            "Float::trigamma_rational_prec_round({s}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("0", 1, Nearest, "Infinity", Equal);
    test("0", 20, Floor, "Infinity", Equal);
    test("0", 20, Ceiling, "Infinity", Equal);
    test("0", 20, Down, "Infinity", Equal);
    test("0", 20, Up, "Infinity", Equal);
    test("0", 20, Nearest, "Infinity", Equal);
    test("0", 100, Nearest, "Infinity", Equal);
    test("1", 1, Nearest, "2.0", Greater);
    test("1", 20, Floor, "1.a51a6", Less);
    test("1", 20, Ceiling, "1.a51a8", Greater);
    test("1", 20, Down, "1.a51a6", Less);
    test("1", 20, Up, "1.a51a8", Greater);
    test("1", 20, Nearest, "1.a51a6", Less);
    test("1", 100, Nearest, "1.a51a6625307d3230e7b122440", Less);
    test("-3", 1, Nearest, "Infinity", Equal);
    test("-3", 20, Floor, "Infinity", Equal);
    test("-3", 20, Ceiling, "Infinity", Equal);
    test("-3", 20, Down, "Infinity", Equal);
    test("-3", 20, Up, "Infinity", Equal);
    test("-3", 20, Nearest, "Infinity", Equal);
    test("-3", 100, Nearest, "Infinity", Equal);
    test("1/3", 1, Nearest, "8.0", Less);
    test("1/3", 20, Floor, "a.1879", Less);
    test("1/3", 20, Ceiling, "a.187a", Greater);
    test("1/3", 20, Down, "a.1879", Less);
    test("1/3", 20, Up, "a.187a", Greater);
    test("1/3", 20, Nearest, "a.1879", Less);
    test("1/3", 100, Nearest, "a.18790d9f4d0cf799bde52c27", Less);
    test("-1/3", 1, Nearest, "1.0E+1", Greater);
    test("-1/3", 20, Floor, "c.105a", Less);
    test("-1/3", 20, Ceiling, "c.105b", Greater);
    test("-1/3", 20, Down, "c.105a", Less);
    test("-1/3", 20, Up, "c.105b", Greater);
    test("-1/3", 20, Nearest, "c.105a", Less);
    test("-1/3", 100, Nearest, "c.105a238a36dc99ed7fa3e5f9", Greater);
    test("22/7", 1, Nearest, "0.4", Less);
    test("22/7", 20, Floor, "0.5fc2f0", Less);
    test("22/7", 20, Ceiling, "0.5fc2f8", Greater);
    test("22/7", 20, Down, "0.5fc2f0", Less);
    test("22/7", 20, Up, "0.5fc2f8", Greater);
    test("22/7", 20, Nearest, "0.5fc2f8", Greater);
    test(
        "22/7",
        100,
        Nearest,
        "0.5fc2f6b17051284177b9d31120",
        Greater,
    );
    test("-22/7", 1, Nearest, "4.0E+1", Greater);
    test("-22/7", 20, Floor, "34.2764", Less);
    test("-22/7", 20, Ceiling, "34.2768", Greater);
    test("-22/7", 20, Down, "34.2764", Less);
    test("-22/7", 20, Up, "34.2768", Greater);
    test("-22/7", 20, Nearest, "34.2768", Greater);
    test("-22/7", 100, Nearest, "34.2767d98bda24d97c414f0434", Less);
    test("-5/2", 1, Nearest, "8.0", Less);
    test("-5/2", 20, Floor, "9.8a0c", Less);
    test("-5/2", 20, Ceiling, "9.8a0d", Greater);
    test("-5/2", 20, Down, "9.8a0c", Less);
    test("-5/2", 20, Up, "9.8a0d", Greater);
    test("-5/2", 20, Nearest, "9.8a0c", Less);
    test("-5/2", 100, Nearest, "9.8a0c1170b4bcfe1c62e156de", Less);
    test("1000001/3", 1, Nearest, "0.00004", Greater);
    test("1000001/3", 20, Floor, "0.00003254e8", Less);
    test("1000001/3", 20, Ceiling, "0.00003254ec", Greater);
    test("1000001/3", 20, Down, "0.00003254e8", Less);
    test("1000001/3", 20, Up, "0.00003254ec", Greater);
    test("1000001/3", 20, Nearest, "0.00003254e8", Less);
    test(
        "1000001/3",
        100,
        Nearest,
        "0.00003254e88858111861b4c2aa9064",
        Less,
    );
    test("-1000001/3", 1, Nearest, "1.0E+1", Greater);
    test("-1000001/3", 20, Floor, "d.28d2", Less);
    test("-1000001/3", 20, Ceiling, "d.28d3", Greater);
    test("-1000001/3", 20, Down, "d.28d2", Less);
    test("-1000001/3", 20, Up, "d.28d3", Greater);
    test("-1000001/3", 20, Nearest, "d.28d3", Greater);
    test(
        "-1000001/3",
        100,
        Nearest,
        "d.28d2fed4a5467e82c482ea48",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        1,
        Nearest,
        "1.0E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        20,
        Floor,
        "1.00000E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        20,
        Ceiling,
        "1.00002E+50",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        20,
        Down,
        "1.00000E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        20,
        Up,
        "1.00002E+50",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        20,
        Nearest,
        "1.00000E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        100,
        Nearest,
        "1.0000000000000000000000002E+50",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        1,
        Nearest,
        "2.0E-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        20,
        Floor,
        "2.6078cE-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        20,
        Ceiling,
        "2.60790E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        20,
        Down,
        "2.6078cE-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        20,
        Up,
        "2.60790E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        20,
        Nearest,
        "2.60790E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        100,
        Nearest,
        "2.6078e7dfa0ceb1ba1c4cad0b0E-24",
        Less,
    );
}

#[test]
#[should_panic]
fn trigamma_prec_round_fail_1() {
    Float::ONE.trigamma_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn trigamma_prec_round_fail_2() {
    Float::ONE.trigamma_prec_round(10, Exact);
}

#[test]
#[should_panic]
fn trigamma_prec_round_ref_fail_1() {
    Float::ONE.trigamma_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn trigamma_prec_round_ref_fail_2() {
    Float::ONE.trigamma_prec_round_ref(10, Exact);
}

#[test]
#[should_panic]
fn trigamma_prec_round_assign_fail_1() {
    let mut x = Float::ONE;
    x.trigamma_prec_round_assign(0, Floor);
}

#[test]
#[should_panic]
fn trigamma_prec_round_assign_fail_2() {
    let mut x = Float::ONE;
    x.trigamma_prec_round_assign(10, Exact);
}

#[test]
#[should_panic]
fn trigamma_prec_fail() {
    Float::ONE.trigamma_prec(0);
}

#[test]
#[should_panic]
fn trigamma_prec_ref_fail() {
    Float::ONE.trigamma_prec_ref(0);
}

#[test]
#[should_panic]
fn trigamma_prec_assign_fail() {
    let mut x = Float::ONE;
    x.trigamma_prec_assign(0);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_fail_1() {
    Float::trigamma_rational_prec_round(Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_fail_2() {
    Float::trigamma_rational_prec_round(Rational::ONE, 10, Exact);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_ref_fail_1() {
    Float::trigamma_rational_prec_round_ref(&Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_ref_fail_2() {
    Float::trigamma_rational_prec_round_ref(&Rational::ONE, 10, Exact);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_fail() {
    Float::trigamma_rational_prec(Rational::ONE, 0);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_ref_fail() {
    Float::trigamma_rational_prec_ref(&Rational::ONE, 0);
}

#[test]
#[should_panic]
fn trigamma_round_fail() {
    Float::ONE.trigamma_round(Exact);
}

#[test]
#[should_panic]
fn trigamma_round_ref_fail() {
    Float::ONE.trigamma_round_ref(Exact);
}

#[test]
#[should_panic]
fn trigamma_round_assign_fail() {
    let mut x = Float::ONE;
    x.trigamma_round_assign(Exact);
}

#[test]
fn trigamma_prec_round_properties() {
    float_unsigned_rounding_mode_triple_gen_var_36().test_properties(|(x, prec, rm)| {
        let y = trigamma_prec_round_all(&x, prec, rm).0;
        if y.is_normal() {
            assert_eq!(y.get_prec(), Some(prec));
        }
        assert!(y.is_nan() || y >= 0u32);
    });
    float_unsigned_pair_gen_var_1().test_properties(|(x, prec)| {
        trigamma_prec_round_all(&x, prec, Nearest);
    });
}

#[test]
fn trigamma_round_properties() {
    float_rounding_mode_pair_gen_var_47().test_properties(|(x, rm)| {
        trigamma_prec_round_all(&x, x.significant_bits(), rm);
    });
}

#[test]
fn trigamma_properties() {
    for g in [float_gen(), float_gen_var_12()] {
        g.test_properties(|x| {
            let y = x.trigamma_round_ref(Nearest).0;
            let mut y_1 = x.clone();
            y_1.trigamma_assign();
            for y_alt in [(&x).trigamma(), x.trigamma(), y_1] {
                assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            }
        });
    }
}

#[test]
fn trigamma_rational_prec_round_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        let (y, o) = trigamma_rational_prec_round_all(&x, prec, rm);
        if let Ok(x) = Float::try_from(&x) {
            let (y_alt, o_alt) = x.trigamma_prec_round(prec, rm);
            assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            assert_eq!(o_alt, o);
        }
    });
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_trigamma() {
    fn test<T: PrimitiveFloat>(x: T, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(NiceFloat(primitive_float_trigamma(x)), NiceFloat(out));
    }
    test::<f32>(0.5, 4.934802);
    test::<f32>(0.1, 101.4333);
    test::<f32>(1.0, 1.644934);
    test::<f32>(-2.5, 9.539247);
    test::<f32>(-0.3, 13.94516);
    test::<f32>(3.25, 0.35979828);
    test::<f32>(1.0e30, 1.0e-30);
    test::<f32>(1.0e-30, f32::INFINITY);
    test::<f32>(-2.0, f32::INFINITY);
    test::<f32>(0.0, f32::INFINITY);
    test::<f32>(-0.0, f32::INFINITY);
    test::<f32>(f32::NAN, f32::NAN);
    test::<f32>(f32::INFINITY, 0.0);
    test::<f32>(f32::NEG_INFINITY, f32::NAN);
    test::<f64>(0.5, 4.934802200544679);
    test::<f64>(0.1, 101.43329915079275);
    test::<f64>(1.0, 1.6449340668482264);
    test::<f64>(-2.5, 9.539246644989124);
    test::<f64>(-0.3, 13.945160267805722);
    test::<f64>(3.25, 0.3597982903095799);
    test::<f64>(1.0e30, 9.999999999999999e-31);
    test::<f64>(1.0e-30, 9.999999999999998e59);
    test::<f64>(-2.0, f64::INFINITY);
    test::<f64>(0.0, f64::INFINITY);
    test::<f64>(-0.0, f64::INFINITY);
    test::<f64>(f64::NAN, f64::NAN);
    test::<f64>(f64::INFINITY, 0.0);
    test::<f64>(f64::NEG_INFINITY, f64::NAN);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_trigamma_rational() {
    fn test<T: PrimitiveFloat>(s: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let x = Rational::from_str(s).unwrap();
        assert_eq!(
            NiceFloat(primitive_float_trigamma_rational::<T>(&x)),
            NiceFloat(out)
        );
    }
    test::<f32>("0", f32::INFINITY);
    test::<f32>("1/3", 10.095597);
    test::<f32>("-10/3", 12.900049);
    test::<f32>("-3", f32::INFINITY);
    test::<f32>("22/7", 0.37406865);
    test::<f32>("1000000/3", 0.0000030000044);
    test::<f64>("0", f64::INFINITY);
    test::<f64>("1/3", 10.095597125427094);
    test::<f64>("-10/3", 12.900048878746473);
    test::<f64>("-3", f64::INFINITY);
    test::<f64>("22/7", 0.3740686591339154);
    test::<f64>("1000000/3", 3.0000045000045e-6);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_trigamma_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_gen::<T>().test_properties(|x| {
        let y = primitive_float_trigamma(x);
        if y.is_normal() {
            let y_alt = Float::from(x).trigamma_prec(T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&y_alt)), NiceFloat(y));
        }
    });
    rational_gen().test_properties(|x| {
        let y = primitive_float_trigamma_rational::<T>(&x);
        if y.is_normal() {
            let y_alt = Float::trigamma_rational_prec(x, T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&y_alt)), NiceFloat(y));
        }
    });
}

#[test]
fn primitive_float_trigamma_properties() {
    primitive_float_trigamma_properties_helper::<f32>();
    primitive_float_trigamma_properties_helper::<f64>();
}

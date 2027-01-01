// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, Square};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, IsInteger, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::generators::{
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9,
    rational_unsigned_rounding_mode_triple_gen_var_10,
};
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result, which is that of the polygamma function with
// n = 1.
fn trigamma_prec_round_all(
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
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
    for (y_alt, o_alt) in results {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

fn trigamma_rational_prec_round_all(
    x: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::trigamma_rational_prec_round_ref(x, prec, rm);
    assert!(y.is_valid());
    let mut results = vec![
        BigExponentFloat::trigamma_rational_prec_round(x.clone(), prec, rm),
        BigExponentFloat::polygamma_rational_prec_round_ref_val(x, Natural::ONE, prec, rm),
    ];
    if rm == Nearest {
        results.extend([
            BigExponentFloat::trigamma_rational_prec(x.clone(), prec),
            BigExponentFloat::trigamma_rational_prec_ref(x, prec),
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
fn test_trigamma_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let (y, o) = trigamma_prec_round_all(&x, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_trigamma",
            "({x:#x}).trigamma_prec_round({prec}, {rm}) = ({y:#x}, {o:?})"
        );
        assert_eq!(y.to_string_base(16), out);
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
    test("0.8", 20, Floor, "4.ef4f", Less);
    test("0.8", 20, Ceiling, "4.ef4f8", Greater);
    test("0.8", 20, Down, "4.ef4f", Less);
    test("0.8", 20, Up, "4.ef4f8", Greater);
    test("0.8", 20, Nearest, "4.ef4f", Less);
    test("0.8", 53, Nearest, "4.ef4f326f91778", Less);
    test(
        "0.8",
        200,
        Nearest,
        "4.ef4f326f91779692b71366cc0460d63842b351ff0685114338",
        Greater,
    );
    test("3.243f6a8885a30", 1, Nearest, "0.4", Less);
    test("3.243f6a8885a30", 20, Floor, "0.5fce7", Less);
    test("3.243f6a8885a30", 20, Ceiling, "0.5fce78", Greater);
    test("3.243f6a8885a30", 20, Down, "0.5fce7", Less);
    test("3.243f6a8885a30", 20, Up, "0.5fce78", Greater);
    test("3.243f6a8885a30", 20, Nearest, "0.5fce7", Less);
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
    test("64.0", 20, Ceiling, "0.0292a6", Greater);
    test("64.0", 20, Down, "0.0292a5c", Less);
    test("64.0", 20, Up, "0.0292a6", Greater);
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
    test("-0.8", 20, Ceiling, "8.ef5", Greater);
    test("-0.8", 20, Down, "8.ef4f", Less);
    test("-0.8", 20, Up, "8.ef5", Greater);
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
    test("-2.8", 53, Nearest, "9.8a0c1170b4bd", Greater);
    test(
        "-2.8",
        200,
        Nearest,
        "9.8a0c1170b4bcfe1c62e156de38b74ed2ff9253224bec9aef",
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
    test("-64.8", 53, Nearest, "9.dc15872dd6ca", Less);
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
    test("-f4240.5", 53, Nearest, "e.46a8d2fdf885", Greater);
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
    test("2.0", 53, Nearest, "0.a51a6625307d3", Less);
    test(
        "2.0",
        200,
        Nearest,
        "0.a51a6625307d3230e7b1224401759cbd6b911b55022c5b1667",
        Greater,
    );
    test("3.8", 1, Nearest, "0.4", Less);
    test("3.8", 20, Floor, "0.54925", Less);
    test("3.8", 20, Ceiling, "0.549258", Greater);
    test("3.8", 20, Down, "0.54925", Less);
    test("3.8", 20, Up, "0.549258", Greater);
    test("3.8", 20, Nearest, "0.54925", Less);
    test("3.8", 53, Nearest, "0.5492536e6e323", Greater);
    test(
        "3.8",
        200,
        Nearest,
        "0.5492536e6e322f090b4576b9d00a5d9d85d450dbc11d879766",
        Less,
    );
    test("1.0E-100", 1, Nearest, "1.0E+200", Less);
    test("1.0E-100", 20, Floor, "1.0E+200", Less);
    test("1.0E-100", 20, Ceiling, "1.00002E+200", Greater);
    test("1.0E-100", 20, Down, "1.0E+200", Less);
    test("1.0E-100", 20, Up, "1.00002E+200", Greater);
    test("1.0E-100", 20, Nearest, "1.0E+200", Less);
    test("1.0E-100", 53, Nearest, "1.0E+200", Less);
    test("1.0E-100", 200, Nearest, "1.0E+200", Less);
    test("-1.0E-100", 1, Nearest, "1.0E+200", Less);
    test("-1.0E-100", 20, Floor, "1.0E+200", Less);
    test("-1.0E-100", 20, Ceiling, "1.00002E+200", Greater);
    test("-1.0E-100", 20, Down, "1.0E+200", Less);
    test("-1.0E-100", 20, Up, "1.00002E+200", Greater);
    test("-1.0E-100", 20, Nearest, "1.0E+200", Less);
    test("-1.0E-100", 53, Nearest, "1.0E+200", Less);
    test("-1.0E-100", 200, Nearest, "1.0E+200", Less);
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
    test("1.0E+100", 20, Floor, "1.0E-100", Less);
    test("1.0E+100", 20, Ceiling, "1.00002E-100", Greater);
    test("1.0E+100", 20, Down, "1.0E-100", Less);
    test("1.0E+100", 20, Up, "1.00002E-100", Greater);
    test("1.0E+100", 20, Nearest, "1.0E-100", Less);
    test("1.0E+100", 53, Nearest, "1.0E-100", Less);
    test("1.0E+100", 200, Nearest, "1.0E-100", Less);
    test("3.0E+100", 1, Nearest, "4.0E-101", Less);
    test("3.0E+100", 20, Floor, "5.5555E-101", Less);
    test("3.0E+100", 20, Ceiling, "5.55558E-101", Greater);
    test("3.0E+100", 20, Down, "5.5555E-101", Less);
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
            "az_big_exponent_float_trigamma_rational",
            "BigExponentFloat::trigamma_rational_prec_round({s}, {prec}, {rm}) = ({y:#x}, {o:?})"
        );
        assert_eq!(y.to_string_base(16), out);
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
    test("1", 100, Nearest, "1.a51a6625307d3230e7b12244", Less);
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
    test("22/7", 20, Floor, "0.5fc2f", Less);
    test("22/7", 20, Ceiling, "0.5fc2f8", Greater);
    test("22/7", 20, Down, "0.5fc2f", Less);
    test("22/7", 20, Up, "0.5fc2f8", Greater);
    test("22/7", 20, Nearest, "0.5fc2f8", Greater);
    test("22/7", 100, Nearest, "0.5fc2f6b17051284177b9d3112", Greater);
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
        "1.0E+50",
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
        "1.0E+50",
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
        "1.0E+50",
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
        "2.6079E-24",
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
        "2.6079E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        20,
        Nearest,
        "2.6079E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        100,
        Nearest,
        "2.6078e7dfa0ceb1ba1c4cad0bE-24",
        Less,
    );
}

#[test]
#[should_panic]
fn trigamma_prec_round_fail_1() {
    BigExponentFloat::ONE.trigamma_prec_round(0, Floor);
}

#[test]
#[should_panic]
fn trigamma_prec_round_fail_2() {
    BigExponentFloat::ONE.trigamma_prec_round(10, Exact);
}

#[test]
#[should_panic]
fn trigamma_prec_round_ref_fail_1() {
    BigExponentFloat::ONE.trigamma_prec_round_ref(0, Floor);
}

#[test]
#[should_panic]
fn trigamma_prec_round_ref_fail_2() {
    BigExponentFloat::ONE.trigamma_prec_round_ref(10, Exact);
}

#[test]
#[should_panic]
fn trigamma_prec_round_assign_fail_1() {
    let mut x = BigExponentFloat::ONE;
    x.trigamma_prec_round_assign(0, Floor);
}

#[test]
#[should_panic]
fn trigamma_prec_round_assign_fail_2() {
    let mut x = BigExponentFloat::ONE;
    x.trigamma_prec_round_assign(10, Exact);
}

#[test]
#[should_panic]
fn trigamma_prec_fail() {
    BigExponentFloat::ONE.trigamma_prec(0);
}

#[test]
#[should_panic]
fn trigamma_prec_ref_fail() {
    BigExponentFloat::ONE.trigamma_prec_ref(0);
}

#[test]
#[should_panic]
fn trigamma_prec_assign_fail() {
    let mut x = BigExponentFloat::ONE;
    x.trigamma_prec_assign(0);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_fail_1() {
    BigExponentFloat::trigamma_rational_prec_round(Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_fail_2() {
    BigExponentFloat::trigamma_rational_prec_round(Rational::ONE, 10, Exact);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_ref_fail_1() {
    BigExponentFloat::trigamma_rational_prec_round_ref(&Rational::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_round_ref_fail_2() {
    BigExponentFloat::trigamma_rational_prec_round_ref(&Rational::ONE, 10, Exact);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_fail() {
    BigExponentFloat::trigamma_rational_prec(Rational::ONE, 0);
}

#[test]
#[should_panic]
fn trigamma_rational_prec_ref_fail() {
    BigExponentFloat::trigamma_rational_prec_ref(&Rational::ONE, 0);
}

#[test]
fn trigamma_prec_round_properties() {
    big_exponent_float_unsigned_rounding_mode_triple_gen_var_9().test_properties(
        |(x, prec, rm)| {
            let y = trigamma_prec_round_all(&x, prec, rm).0;
            assert!(y.is_nan() || y >= 0u32);
        },
    );
}

#[test]
fn trigamma_rational_prec_round_properties() {
    rational_unsigned_rounding_mode_triple_gen_var_10().test_properties(|(x, prec, rm)| {
        let (y, o) = trigamma_rational_prec_round_all(&x, prec, rm);
        if let Ok(x) = BigExponentFloat::try_from(&x) {
            let (y_alt, o_alt) = x.trigamma_prec_round(prec, rm);
            assert_eq!(
                ComparableBigExponentFloatRef(&y_alt),
                ComparableBigExponentFloatRef(&y)
            );
            assert_eq!(o_alt, o);
        }

        // psi_1(x) + psi_1(1 - x) = (pi / sin(pi * x))^2
        if !x.is_integer() {
            const PREC: u64 = 100;
            let pi_over_sin = BigExponentFloat::pi_prec(PREC)
                .0
                .div_prec(BigExponentFloat::sin_pi_rational_prec_ref(&x, PREC).0, PREC)
                .0;
            let a = BigExponentFloat::trigamma_rational_prec_ref(&x, PREC)
                .0
                .add_prec(
                    BigExponentFloat::trigamma_rational_prec(Rational::ONE - x, PREC).0,
                    PREC,
                )
                .0;
            let b = pi_over_sin.square();
            assert!((&a - b).abs() <= a >> (PREC - 5));
        }
    });
}

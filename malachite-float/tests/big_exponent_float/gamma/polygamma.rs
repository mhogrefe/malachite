// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, NegAssign, Parity, Pow};
use malachite_base::num::basic::traits::{One, OneHalf};
use malachite_base::num::conversion::traits::{FromStringBase, IsInteger, ToStringBase};
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::polygamma::{
    polygamma_bracket, polygamma_rational_bracket,
};
use malachite_float::test_util::generators::*;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn polygamma_prec_round_all(
    x: BigExponentFloat,
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = x.polygamma_prec_round_ref_ref(&n, prec, rm);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.polygamma_prec_round_assign(n.clone(), prec, rm);
    let mut y_2 = x.clone();
    let o_2 = y_2.polygamma_prec_round_assign_ref(&n, prec, rm);
    for (y_alt, o_alt) in [
        x.clone().polygamma_prec_round(n.clone(), prec, rm),
        x.clone().polygamma_prec_round_val_ref(&n, prec, rm),
        x.polygamma_prec_round_ref_val(n.clone(), prec, rm),
        (y_1, o_1),
        (y_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn polygamma_prec_all(x: BigExponentFloat, n: Natural, prec: u64) -> (BigExponentFloat, Ordering) {
    let (y, o) = x.polygamma_prec_ref_ref(&n, prec);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.polygamma_prec_assign(n.clone(), prec);
    let mut y_2 = x.clone();
    let o_2 = y_2.polygamma_prec_assign_ref(&n, prec);
    for (y_alt, o_alt) in [
        x.clone().polygamma_prec(n.clone(), prec),
        x.clone().polygamma_prec_val_ref(&n, prec),
        x.polygamma_prec_ref_val(n.clone(), prec),
        (y_1, o_1),
        (y_2, o_2),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn polygamma_rational_prec_round_all(
    x: Rational,
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::polygamma_rational_prec_round_ref_ref(&x, &n, prec, rm);
    assert!(y.is_valid());
    for (y_alt, o_alt) in [
        BigExponentFloat::polygamma_rational_prec_round(x.clone(), n.clone(), prec, rm),
        BigExponentFloat::polygamma_rational_prec_round_val_ref(x.clone(), &n, prec, rm),
        BigExponentFloat::polygamma_rational_prec_round_ref_val(&x, n.clone(), prec, rm),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn polygamma_rational_prec_all(x: Rational, n: Natural, prec: u64) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::polygamma_rational_prec_ref_ref(&x, &n, prec);
    assert!(y.is_valid());
    for (y_alt, o_alt) in [
        BigExponentFloat::polygamma_rational_prec(x.clone(), n.clone(), prec),
        BigExponentFloat::polygamma_rational_prec_val_ref(x.clone(), &n, prec),
        BigExponentFloat::polygamma_rational_prec_ref_val(&x, n.clone(), prec),
    ] {
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    }
    (y, o)
}

#[test]
fn test_polygamma_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = polygamma_prec_round_all(x.clone(), n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_polygamma",
            "({:#x}).polygamma_prec_round({t}, {prec}, {rm}) = ({:#x}, {o:?})",
            x,
            y
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0", "0", 1, Nearest, "-0.8", Greater);
    test("1.0", "0", 20, Floor, "-0.93c47", Less);
    test("1.0", "0", 20, Ceiling, "-0.93c46", Greater);
    test("1.0", "0", 20, Down, "-0.93c46", Greater);
    test("1.0", "0", 20, Up, "-0.93c47", Less);
    test("1.0", "0", 20, Nearest, "-0.93c46", Greater);
    test(
        "1.0",
        "0",
        100,
        Nearest,
        "-0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test("1.0", "1", 1, Nearest, "2.0", Greater);
    test("1.0", "1", 20, Floor, "1.a51a6", Less);
    test("1.0", "1", 20, Ceiling, "1.a51a8", Greater);
    test("1.0", "1", 20, Down, "1.a51a6", Less);
    test("1.0", "1", 20, Up, "1.a51a8", Greater);
    test("1.0", "1", 20, Nearest, "1.a51a6", Less);
    test("1.0", "1", 100, Nearest, "1.a51a6625307d3230e7b12244", Less);
    test("1.0", "2", 1, Nearest, "-2.0", Greater);
    test("1.0", "2", 20, Floor, "-2.67744", Less);
    test("1.0", "2", 20, Ceiling, "-2.6774", Greater);
    test("1.0", "2", 20, Down, "-2.6774", Greater);
    test("1.0", "2", 20, Up, "-2.67744", Less);
    test("1.0", "2", 20, Nearest, "-2.6774", Greater);
    test(
        "1.0",
        "2",
        100,
        Nearest,
        "-2.6774009e00c42706e2e2b8b3c",
        Greater,
    );
    test("1.0", "3", 1, Nearest, "8.0", Greater);
    test("1.0", "3", 20, Floor, "6.7e728", Less);
    test("1.0", "3", 20, Ceiling, "6.7e73", Greater);
    test("1.0", "3", 20, Down, "6.7e728", Less);
    test("1.0", "3", 20, Up, "6.7e73", Greater);
    test("1.0", "3", 20, Nearest, "6.7e73", Greater);
    test("1.0", "3", 100, Nearest, "6.7e72d00af11b1487acd8cd31", Less);
    test("1.0", "10", 1, Nearest, "-4.0E+5", Less);
    test("1.0", "10", 20, Floor, "-376604.0", Less);
    test("1.0", "10", 20, Ceiling, "-3.766E+5", Greater);
    test("1.0", "10", 20, Down, "-3.766E+5", Greater);
    test("1.0", "10", 20, Up, "-376604.0", Less);
    test("1.0", "10", 20, Nearest, "-3.766E+5", Greater);
    test(
        "1.0",
        "10",
        100,
        Nearest,
        "-376601.4fc573b78a0310cf3408",
        Less,
    );
    test("1.0", "31", 1, Nearest, "2.0E+28", Greater);
    test("1.0", "31", 20, Floor, "1.956acE+28", Less);
    test("1.0", "31", 20, Ceiling, "1.956aeE+28", Greater);
    test("1.0", "31", 20, Down, "1.956acE+28", Less);
    test("1.0", "31", 20, Up, "1.956aeE+28", Greater);
    test("1.0", "31", 20, Nearest, "1.956aeE+28", Greater);
    test(
        "1.0",
        "31",
        100,
        Nearest,
        "1.956ad0ac78a553a287b9af41eE+28",
        Greater,
    );
    test("0.8", "0", 1, Nearest, "-2.0", Less);
    test("0.8", "0", 20, Floor, "-1.f6a8a", Less);
    test("0.8", "0", 20, Ceiling, "-1.f6a88", Greater);
    test("0.8", "0", 20, Down, "-1.f6a88", Greater);
    test("0.8", "0", 20, Up, "-1.f6a8a", Less);
    test("0.8", "0", 20, Nearest, "-1.f6a8a", Less);
    test(
        "0.8",
        "0",
        100,
        Nearest,
        "-1.f6a897d3214fbafc6585a6b1",
        Greater,
    );
    test("0.8", "1", 1, Nearest, "4.0", Less);
    test("0.8", "1", 20, Floor, "4.ef4f", Less);
    test("0.8", "1", 20, Ceiling, "4.ef4f8", Greater);
    test("0.8", "1", 20, Down, "4.ef4f", Less);
    test("0.8", "1", 20, Up, "4.ef4f8", Greater);
    test("0.8", "1", 20, Nearest, "4.ef4f", Less);
    test("0.8", "1", 100, Nearest, "4.ef4f326f91779692b71366cc", Less);
    test("0.8", "2", 1, Nearest, "-1.0E+1", Greater);
    test("0.8", "2", 20, Floor, "-10.d42e", Less);
    test("0.8", "2", 20, Ceiling, "-10.d42c", Greater);
    test("0.8", "2", 20, Down, "-10.d42c", Greater);
    test("0.8", "2", 20, Up, "-10.d42e", Less);
    test("0.8", "2", 20, Nearest, "-10.d42c", Greater);
    test(
        "0.8",
        "2",
        100,
        Nearest,
        "-10.d42c0452055d113034330cea",
        Greater,
    );
    test("0.8", "3", 1, Nearest, "8.0E+1", Greater);
    test("0.8", "3", 20, Floor, "61.68b8", Less);
    test("0.8", "3", 20, Ceiling, "61.68c", Greater);
    test("0.8", "3", 20, Down, "61.68b8", Less);
    test("0.8", "3", 20, Up, "61.68c", Greater);
    test("0.8", "3", 20, Nearest, "61.68b8", Less);
    test("0.8", "3", 100, Nearest, "61.68ba30a4209633f320b405e", Less);
    test("0.8", "10", 1, Nearest, "-2.0E+8", Less);
    test("0.8", "10", 20, Floor, "-1.baf8cE+8", Less);
    test("0.8", "10", 20, Ceiling, "-1.baf8aE+8", Greater);
    test("0.8", "10", 20, Down, "-1.baf8aE+8", Greater);
    test("0.8", "10", 20, Up, "-1.baf8cE+8", Less);
    test("0.8", "10", 20, Nearest, "-1.baf8aE+8", Greater);
    test(
        "0.8",
        "10",
        100,
        Nearest,
        "-1baf8a47c.dbd848988e8368d1",
        Greater,
    );
    test("0.8", "31", 1, Nearest, "2.0E+36", Greater);
    test("0.8", "31", 20, Floor, "1.956acE+36", Less);
    test("0.8", "31", 20, Ceiling, "1.956aeE+36", Greater);
    test("0.8", "31", 20, Down, "1.956acE+36", Less);
    test("0.8", "31", 20, Up, "1.956aeE+36", Greater);
    test("0.8", "31", 20, Nearest, "1.956aeE+36", Greater);
    test(
        "0.8",
        "31",
        100,
        Nearest,
        "1.956ad0aae33a82f60f145b9f4E+36",
        Less,
    );
    test("3.243f6a8885a30", "0", 1, Nearest, "1.0", Greater);
    test("3.243f6a8885a30", "0", 20, Floor, "0.fa2aa", Less);
    test("3.243f6a8885a30", "0", 20, Ceiling, "0.fa2ab", Greater);
    test("3.243f6a8885a30", "0", 20, Down, "0.fa2aa", Less);
    test("3.243f6a8885a30", "0", 20, Up, "0.fa2ab", Greater);
    test("3.243f6a8885a30", "0", 20, Nearest, "0.fa2aa", Less);
    test(
        "3.243f6a8885a30",
        "0",
        100,
        Nearest,
        "0.fa2aa6bed3af713b76c45bb82",
        Greater,
    );
    test("3.243f6a8885a30", "1", 1, Nearest, "0.4", Less);
    test("3.243f6a8885a30", "1", 20, Floor, "0.5fce7", Less);
    test("3.243f6a8885a30", "1", 20, Ceiling, "0.5fce78", Greater);
    test("3.243f6a8885a30", "1", 20, Down, "0.5fce7", Less);
    test("3.243f6a8885a30", "1", 20, Up, "0.5fce78", Greater);
    test("3.243f6a8885a30", "1", 20, Nearest, "0.5fce7", Less);
    test(
        "3.243f6a8885a30",
        "1",
        100,
        Nearest,
        "0.5fce708f65843205e3fc555aa8",
        Greater,
    );
    test("3.243f6a8885a30", "2", 1, Nearest, "-0.2", Greater);
    test("3.243f6a8885a30", "2", 20, Floor, "-0.2377d8", Less);
    test("3.243f6a8885a30", "2", 20, Ceiling, "-0.2377d4", Greater);
    test("3.243f6a8885a30", "2", 20, Down, "-0.2377d4", Greater);
    test("3.243f6a8885a30", "2", 20, Up, "-0.2377d8", Less);
    test("3.243f6a8885a30", "2", 20, Nearest, "-0.2377d8", Less);
    test(
        "3.243f6a8885a30",
        "2",
        100,
        Nearest,
        "-0.2377d7287990494201b5c50214",
        Greater,
    );
    test("3.243f6a8885a30", "3", 1, Nearest, "0.2", Greater);
    test("3.243f6a8885a30", "3", 20, Floor, "0.19feae", Less);
    test("3.243f6a8885a30", "3", 20, Ceiling, "0.19feb", Greater);
    test("3.243f6a8885a30", "3", 20, Down, "0.19feae", Less);
    test("3.243f6a8885a30", "3", 20, Up, "0.19feb", Greater);
    test("3.243f6a8885a30", "3", 20, Nearest, "0.19feae", Less);
    test(
        "3.243f6a8885a30",
        "3",
        100,
        Nearest,
        "0.19feaeb363d581a31353487b0c",
        Greater,
    );
    test("3.243f6a8885a30", "10", 1, Nearest, "-1.0E+1", Less);
    test("3.243f6a8885a30", "10", 20, Floor, "-c.fd2", Less);
    test("3.243f6a8885a30", "10", 20, Ceiling, "-c.fd1f", Greater);
    test("3.243f6a8885a30", "10", 20, Down, "-c.fd1f", Greater);
    test("3.243f6a8885a30", "10", 20, Up, "-c.fd2", Less);
    test("3.243f6a8885a30", "10", 20, Nearest, "-c.fd1f", Greater);
    test(
        "3.243f6a8885a30",
        "10",
        100,
        Nearest,
        "-c.fd1f7e882982d24fa0c379c3",
        Less,
    );
    test("3.243f6a8885a30", "31", 1, Nearest, "1.0E+15", Greater);
    test("3.243f6a8885a30", "31", 20, Floor, "e.1488E+14", Less);
    test("3.243f6a8885a30", "31", 20, Ceiling, "e.1489E+14", Greater);
    test("3.243f6a8885a30", "31", 20, Down, "e.1488E+14", Less);
    test("3.243f6a8885a30", "31", 20, Up, "e.1489E+14", Greater);
    test("3.243f6a8885a30", "31", 20, Nearest, "e.1488E+14", Less);
    test(
        "3.243f6a8885a30",
        "31",
        100,
        Nearest,
        "e148803bea6d3a6.c3e34b575",
        Less,
    );
    test("64.0", "0", 1, Nearest, "4.0", Less);
    test("64.0", "0", 20, Floor, "4.99a4", Less);
    test("64.0", "0", 20, Ceiling, "4.99a48", Greater);
    test("64.0", "0", 20, Down, "4.99a4", Less);
    test("64.0", "0", 20, Up, "4.99a48", Greater);
    test("64.0", "0", 20, Nearest, "4.99a4", Less);
    test(
        "64.0",
        "0",
        100,
        Nearest,
        "4.99a43509d11d4e8f710436be8",
        Greater,
    );
    test("64.0", "1", 1, Nearest, "0.02", Less);
    test("64.0", "1", 20, Floor, "0.0292a5c", Less);
    test("64.0", "1", 20, Ceiling, "0.0292a6", Greater);
    test("64.0", "1", 20, Down, "0.0292a5c", Less);
    test("64.0", "1", 20, Up, "0.0292a6", Greater);
    test("64.0", "1", 20, Nearest, "0.0292a5c", Less);
    test(
        "64.0",
        "1",
        100,
        Nearest,
        "0.0292a5d1236c07408de093f94ec",
        Greater,
    );
    test("64.0", "2", 1, Nearest, "-0.0008", Less);
    test("64.0", "2", 20, Floor, "-0.00069e958", Less);
    test("64.0", "2", 20, Ceiling, "-0.00069e95", Greater);
    test("64.0", "2", 20, Down, "-0.00069e95", Greater);
    test("64.0", "2", 20, Up, "-0.00069e958", Less);
    test("64.0", "2", 20, Nearest, "-0.00069e95", Greater);
    test(
        "64.0",
        "2",
        100,
        Nearest,
        "-0.00069e952bc7c0834e46a620b6b58",
        Greater,
    );
    test("64.0", "3", 1, Nearest, "0.00002", Less);
    test("64.0", "3", 20, Floor, "0.0000220fa4", Less);
    test("64.0", "3", 20, Ceiling, "0.0000220fa8", Greater);
    test("64.0", "3", 20, Down, "0.0000220fa4", Less);
    test("64.0", "3", 20, Up, "0.0000220fa8", Greater);
    test("64.0", "3", 20, Nearest, "0.0000220fa4", Less);
    test(
        "64.0",
        "3",
        100,
        Nearest,
        "0.0000220fa47ee75247f4e0cafc4dfc",
        Greater,
    );
    test("64.0", "10", 1, Nearest, "-1.0E-12", Greater);
    test("64.0", "10", 20, Floor, "-1.12cbeE-12", Less);
    test("64.0", "10", 20, Ceiling, "-1.12cbcE-12", Greater);
    test("64.0", "10", 20, Down, "-1.12cbcE-12", Greater);
    test("64.0", "10", 20, Up, "-1.12cbeE-12", Less);
    test("64.0", "10", 20, Nearest, "-1.12cbeE-12", Less);
    test(
        "64.0",
        "10",
        100,
        Nearest,
        "-1.12cbde10bda5f82804bdbc954E-12",
        Less,
    );
    test("64.0", "31", 1, Nearest, "4.0E-25", Greater);
    test("64.0", "31", 20, Floor, "3.e952E-25", Less);
    test("64.0", "31", 20, Ceiling, "3.e9524E-25", Greater);
    test("64.0", "31", 20, Down, "3.e952E-25", Less);
    test("64.0", "31", 20, Up, "3.e9524E-25", Greater);
    test("64.0", "31", 20, Nearest, "3.e952E-25", Less);
    test(
        "64.0",
        "31",
        100,
        Nearest,
        "3.e9521099dbc86a3fbf5906578E-25",
        Greater,
    );
    test("-0.8", "0", 1, Nearest, "0.08", Less);
    test("-0.8", "0", 20, Floor, "0.095768", Less);
    test("-0.8", "0", 20, Ceiling, "0.095769", Greater);
    test("-0.8", "0", 20, Down, "0.095768", Less);
    test("-0.8", "0", 20, Up, "0.095769", Greater);
    test("-0.8", "0", 20, Nearest, "0.095768", Less);
    test(
        "-0.8",
        "0",
        100,
        Nearest,
        "0.0957682cdeb045039a7a594ef7",
        Greater,
    );
    test("-0.8", "1", 1, Nearest, "8.0", Less);
    test("-0.8", "1", 20, Floor, "8.ef4f", Less);
    test("-0.8", "1", 20, Ceiling, "8.ef5", Greater);
    test("-0.8", "1", 20, Down, "8.ef4f", Less);
    test("-0.8", "1", 20, Up, "8.ef5", Greater);
    test("-0.8", "1", 20, Nearest, "8.ef4f", Less);
    test(
        "-0.8",
        "1",
        100,
        Nearest,
        "8.ef4f326f91779692b71366cc",
        Less,
    );
    test("-0.8", "2", 1, Nearest, "-1.0", Less);
    test("-0.8", "2", 20, Floor, "-0.d42c1", Less);
    test("-0.8", "2", 20, Ceiling, "-0.d42c", Greater);
    test("-0.8", "2", 20, Down, "-0.d42c", Greater);
    test("-0.8", "2", 20, Up, "-0.d42c1", Less);
    test("-0.8", "2", 20, Nearest, "-0.d42c", Greater);
    test(
        "-0.8",
        "2",
        100,
        Nearest,
        "-0.d42c0452055d113034330ceaa",
        Less,
    );
    test("-0.8", "3", 1, Nearest, "1.0E+2", Greater);
    test("-0.8", "3", 20, Floor, "c1.68b", Less);
    test("-0.8", "3", 20, Ceiling, "c1.68c", Greater);
    test("-0.8", "3", 20, Down, "c1.68b", Less);
    test("-0.8", "3", 20, Up, "c1.68c", Greater);
    test("-0.8", "3", 20, Nearest, "c1.68c", Greater);
    test(
        "-0.8",
        "3",
        100,
        Nearest,
        "c1.68ba30a4209633f320b405e",
        Less,
    );
    test("-0.8", "10", 1, Nearest, "-8.0E+3", Greater);
    test("-0.8", "10", 20, Floor, "-a47c.e", Less);
    test("-0.8", "10", 20, Ceiling, "-a47c.d", Greater);
    test("-0.8", "10", 20, Down, "-a47c.d", Greater);
    test("-0.8", "10", 20, Up, "-a47c.e", Less);
    test("-0.8", "10", 20, Nearest, "-a47c.e", Less);
    test(
        "-0.8",
        "10",
        100,
        Nearest,
        "-a47c.dbd848988e8368d10265e",
        Less,
    );
    test("-0.8", "31", 1, Nearest, "4.0E+36", Greater);
    test("-0.8", "31", 20, Floor, "3.2ad58E+36", Less);
    test("-0.8", "31", 20, Ceiling, "3.2ad5cE+36", Greater);
    test("-0.8", "31", 20, Down, "3.2ad58E+36", Less);
    test("-0.8", "31", 20, Up, "3.2ad5cE+36", Greater);
    test("-0.8", "31", 20, Nearest, "3.2ad5cE+36", Greater);
    test(
        "-0.8",
        "31",
        100,
        Nearest,
        "3.2ad5a155c674c856d4e1879f4E+36",
        Less,
    );
    test("-2.8", "0", 1, Nearest, "1.0", Less);
    test("-2.8", "0", 20, Floor, "1.1a686", Less);
    test("-2.8", "0", 20, Ceiling, "1.1a688", Greater);
    test("-2.8", "0", 20, Down, "1.1a686", Less);
    test("-2.8", "0", 20, Up, "1.1a688", Greater);
    test("-2.8", "0", 20, Nearest, "1.1a688", Greater);
    test("-2.8", "0", 100, Nearest, "1.1a68793defc15614ab8b6a6", Less);
    test("-2.8", "1", 1, Nearest, "8.0", Less);
    test("-2.8", "1", 20, Floor, "9.8a0c", Less);
    test("-2.8", "1", 20, Ceiling, "9.8a0d", Greater);
    test("-2.8", "1", 20, Down, "9.8a0c", Less);
    test("-2.8", "1", 20, Up, "9.8a0d", Greater);
    test("-2.8", "1", 20, Nearest, "9.8a0c", Less);
    test(
        "-2.8",
        "1",
        100,
        Nearest,
        "9.8a0c1170b4bcfe1c62e156de",
        Less,
    );
    test("-2.8", "2", 1, Nearest, "-0.2", Less);
    test("-2.8", "2", 20, Floor, "-0.1bb344", Less);
    test("-2.8", "2", 20, Ceiling, "-0.1bb342", Greater);
    test("-2.8", "2", 20, Down, "-0.1bb342", Greater);
    test("-2.8", "2", 20, Up, "-0.1bb344", Less);
    test("-2.8", "2", 20, Nearest, "-0.1bb342", Greater);
    test(
        "-2.8",
        "2",
        100,
        Nearest,
        "-0.1bb342bf188dd7028a84d199ac",
        Greater,
    );
    test("-2.8", "3", 1, Nearest, "1.0E+2", Greater);
    test("-2.8", "3", 20, Floor, "c2.bf7", Less);
    test("-2.8", "3", 20, Ceiling, "c2.bf8", Greater);
    test("-2.8", "3", 20, Down, "c2.bf7", Less);
    test("-2.8", "3", 20, Up, "c2.bf8", Greater);
    test("-2.8", "3", 20, Nearest, "c2.bf7", Less);
    test(
        "-2.8",
        "3",
        100,
        Nearest,
        "c2.bf74d0deddf17ba8f998106",
        Less,
    );
    test("-2.8", "10", 1, Nearest, "-4.0", Greater);
    test("-2.8", "10", 20, Floor, "-4.06d58", Less);
    test("-2.8", "10", 20, Ceiling, "-4.06d5", Greater);
    test("-2.8", "10", 20, Down, "-4.06d5", Greater);
    test("-2.8", "10", 20, Up, "-4.06d58", Less);
    test("-2.8", "10", 20, Nearest, "-4.06d58", Less);
    test(
        "-2.8",
        "10",
        100,
        Nearest,
        "-4.06d55aeb2061c7bc56820f22",
        Less,
    );
    test("-2.8", "31", 1, Nearest, "4.0E+36", Greater);
    test("-2.8", "31", 20, Floor, "3.2ad58E+36", Less);
    test("-2.8", "31", 20, Ceiling, "3.2ad5cE+36", Greater);
    test("-2.8", "31", 20, Down, "3.2ad58E+36", Less);
    test("-2.8", "31", 20, Up, "3.2ad5cE+36", Greater);
    test("-2.8", "31", 20, Nearest, "3.2ad5cE+36", Greater);
    test(
        "-2.8",
        "31",
        100,
        Nearest,
        "3.2ad5a155c67505ec1e28b6cdE+36",
        Greater,
    );
    test("-3.4", "0", 1, Nearest, "4.0", Less);
    test("-3.4", "0", 20, Floor, "4.775d8", Less);
    test("-3.4", "0", 20, Ceiling, "4.775e", Greater);
    test("-3.4", "0", 20, Down, "4.775d8", Less);
    test("-3.4", "0", 20, Up, "4.775e", Greater);
    test("-3.4", "0", 20, Nearest, "4.775e", Greater);
    test(
        "-3.4",
        "0",
        100,
        Nearest,
        "4.775ddb06a887dd1a2fb0c3a38",
        Less,
    );
    test("-3.4", "1", 1, Nearest, "1.0E+1", Less);
    test("-3.4", "1", 20, Floor, "13.795c", Less);
    test("-3.4", "1", 20, Ceiling, "13.795e", Greater);
    test("-3.4", "1", 20, Down, "13.795c", Less);
    test("-3.4", "1", 20, Up, "13.795e", Greater);
    test("-3.4", "1", 20, Nearest, "13.795e", Greater);
    test(
        "-3.4",
        "1",
        100,
        Nearest,
        "13.795da396ef4e5ff9cc9de018",
        Less,
    );
    test("-3.4", "2", 1, Nearest, "8.0E+1", Greater);
    test("-3.4", "2", 20, Floor, "7b.f488", Less);
    test("-3.4", "2", 20, Ceiling, "7b.f49", Greater);
    test("-3.4", "2", 20, Down, "7b.f488", Less);
    test("-3.4", "2", 20, Up, "7b.f49", Greater);
    test("-3.4", "2", 20, Nearest, "7b.f488", Less);
    test(
        "-3.4",
        "2",
        100,
        Nearest,
        "7b.f488b5ef188356979af3bfa",
        Greater,
    );
    test("-3.4", "3", 1, Nearest, "8.0E+2", Greater);
    test("-3.4", "3", 20, Floor, "616.82", Less);
    test("-3.4", "3", 20, Ceiling, "616.828", Greater);
    test("-3.4", "3", 20, Down, "616.82", Less);
    test("-3.4", "3", 20, Up, "616.828", Greater);
    test("-3.4", "3", 20, Nearest, "616.828", Greater);
    test(
        "-3.4",
        "3",
        100,
        Nearest,
        "616.8240e6c89f1a96df154563",
        Less,
    );
    test("-3.4", "10", 1, Nearest, "1.0E+11", Greater);
    test("-3.4", "10", 20, Floor, "d.d7baE+10", Less);
    test("-3.4", "10", 20, Ceiling, "d.d7bbE+10", Greater);
    test("-3.4", "10", 20, Down, "d.d7baE+10", Less);
    test("-3.4", "10", 20, Up, "d.d7bbE+10", Greater);
    test("-3.4", "10", 20, Nearest, "d.d7bbE+10", Greater);
    test(
        "-3.4",
        "10",
        100,
        Nearest,
        "dd7bae5a03b.d871835d596d02",
        Less,
    );
    test("-3.4", "31", 1, Nearest, "2.0E+44", Greater);
    test("-3.4", "31", 20, Floor, "1.956acE+44", Less);
    test("-3.4", "31", 20, Ceiling, "1.956aeE+44", Greater);
    test("-3.4", "31", 20, Down, "1.956acE+44", Less);
    test("-3.4", "31", 20, Up, "1.956aeE+44", Greater);
    test("-3.4", "31", 20, Nearest, "1.956aeE+44", Greater);
    test(
        "-3.4",
        "31",
        100,
        Nearest,
        "1.956ad0aae33a82f60f145b9f4E+44",
        Less,
    );
    test("-64.8", "0", 1, Nearest, "4.0", Less);
    test("-64.8", "0", 20, Floor, "4.9d788", Less);
    test("-64.8", "0", 20, Ceiling, "4.9d79", Greater);
    test("-64.8", "0", 20, Down, "4.9d788", Less);
    test("-64.8", "0", 20, Up, "4.9d79", Greater);
    test("-64.8", "0", 20, Nearest, "4.9d79", Greater);
    test(
        "-64.8",
        "0",
        100,
        Nearest,
        "4.9d78ce4db647276cc7d9f096",
        Greater,
    );
    test("-64.8", "1", 1, Nearest, "8.0", Less);
    test("-64.8", "1", 20, Floor, "9.dc15", Less);
    test("-64.8", "1", 20, Ceiling, "9.dc16", Greater);
    test("-64.8", "1", 20, Down, "9.dc15", Less);
    test("-64.8", "1", 20, Up, "9.dc16", Greater);
    test("-64.8", "1", 20, Nearest, "9.dc16", Greater);
    test(
        "-64.8",
        "1",
        100,
        Nearest,
        "9.dc15872dd6ca23b44f3bcba5",
        Greater,
    );
    test("-64.8", "2", 1, Nearest, "-0.0008", Less);
    test("-64.8", "2", 20, Floor, "-0.00066ca", Less);
    test("-64.8", "2", 20, Ceiling, "-0.00066c9f8", Greater);
    test("-64.8", "2", 20, Down, "-0.00066c9f8", Greater);
    test("-64.8", "2", 20, Up, "-0.00066ca", Less);
    test("-64.8", "2", 20, Nearest, "-0.00066c9f8", Greater);
    test(
        "-64.8",
        "2",
        100,
        Nearest,
        "-0.00066c9fa120804e2ec5074cf1f1",
        Greater,
    );
    test("-64.8", "3", 1, Nearest, "1.0E+2", Greater);
    test("-64.8", "3", 20, Floor, "c2.d17", Less);
    test("-64.8", "3", 20, Ceiling, "c2.d18", Greater);
    test("-64.8", "3", 20, Down, "c2.d17", Less);
    test("-64.8", "3", 20, Up, "c2.d18", Greater);
    test("-64.8", "3", 20, Nearest, "c2.d17", Less);
    test(
        "-64.8",
        "3",
        100,
        Nearest,
        "c2.d17440b75b78eb900db2c4d",
        Less,
    );
    test("-64.8", "10", 1, Nearest, "-1.0E-12", Less);
    test("-64.8", "10", 20, Floor, "-e.c9c5E-13", Less);
    test("-64.8", "10", 20, Ceiling, "-e.c9c4E-13", Greater);
    test("-64.8", "10", 20, Down, "-e.c9c4E-13", Greater);
    test("-64.8", "10", 20, Up, "-e.c9c5E-13", Less);
    test("-64.8", "10", 20, Nearest, "-e.c9c5E-13", Less);
    test(
        "-64.8",
        "10",
        100,
        Nearest,
        "-e.c9c480901303d33f8b047874E-13",
        Less,
    );
    test("-64.8", "31", 1, Nearest, "4.0E+36", Greater);
    test("-64.8", "31", 20, Floor, "3.2ad58E+36", Less);
    test("-64.8", "31", 20, Ceiling, "3.2ad5cE+36", Greater);
    test("-64.8", "31", 20, Down, "3.2ad58E+36", Less);
    test("-64.8", "31", 20, Up, "3.2ad5cE+36", Greater);
    test("-64.8", "31", 20, Nearest, "3.2ad5cE+36", Greater);
    test(
        "-64.8",
        "31",
        100,
        Nearest,
        "3.2ad5a155c67505ec1e28b73e8E+36",
        Less,
    );
    test("-3.243f6a8885a30", "0", 1, Nearest, "8.0", Greater);
    test("-3.243f6a8885a30", "0", 20, Floor, "7.e2cd8", Less);
    test("-3.243f6a8885a30", "0", 20, Ceiling, "7.e2ce", Greater);
    test("-3.243f6a8885a30", "0", 20, Down, "7.e2cd8", Less);
    test("-3.243f6a8885a30", "0", 20, Up, "7.e2ce", Greater);
    test("-3.243f6a8885a30", "0", 20, Nearest, "7.e2ce", Greater);
    test(
        "-3.243f6a8885a30",
        "0",
        100,
        Nearest,
        "7.e2cdc6890b3cd1f68910ac4c",
        Greater,
    );
    test("-3.243f6a8885a30", "1", 1, Nearest, "4.0E+1", Greater);
    test("-3.243f6a8885a30", "1", 20, Floor, "35.07c8", Less);
    test("-3.243f6a8885a30", "1", 20, Ceiling, "35.07cc", Greater);
    test("-3.243f6a8885a30", "1", 20, Down, "35.07c8", Less);
    test("-3.243f6a8885a30", "1", 20, Up, "35.07cc", Greater);
    test("-3.243f6a8885a30", "1", 20, Nearest, "35.07cc", Greater);
    test(
        "-3.243f6a8885a30",
        "1",
        100,
        Nearest,
        "35.07cad55132d39a60cef8faa8",
        Less,
    );
    test("-3.243f6a8885a30", "2", 1, Nearest, "2.0E+2", Less);
    test("-3.243f6a8885a30", "2", 20, Floor, "2be.828", Less);
    test("-3.243f6a8885a30", "2", 20, Ceiling, "2be.82c", Greater);
    test("-3.243f6a8885a30", "2", 20, Down, "2be.828", Less);
    test("-3.243f6a8885a30", "2", 20, Up, "2be.82c", Greater);
    test("-3.243f6a8885a30", "2", 20, Nearest, "2be.828", Less);
    test(
        "-3.243f6a8885a30",
        "2",
        100,
        Nearest,
        "2be.82903064b5509cc558fa52",
        Greater,
    );
    test("-3.243f6a8885a30", "3", 1, Nearest, "4.0E+3", Greater);
    test("-3.243f6a8885a30", "3", 20, Floor, "3a5f.1c", Less);
    test("-3.243f6a8885a30", "3", 20, Ceiling, "3a5f.2", Greater);
    test("-3.243f6a8885a30", "3", 20, Down, "3a5f.1c", Less);
    test("-3.243f6a8885a30", "3", 20, Up, "3a5f.2", Greater);
    test("-3.243f6a8885a30", "3", 20, Nearest, "3a5f.2", Greater);
    test(
        "-3.243f6a8885a30",
        "3",
        100,
        Nearest,
        "3a5f.1e1f71ef05dd7d091df8a4",
        Less,
    );
    test("-3.243f6a8885a30", "10", 1, Nearest, "2.0E+13", Greater);
    test("-3.243f6a8885a30", "10", 20, Floor, "1.c1c66E+13", Less);
    test(
        "-3.243f6a8885a30",
        "10",
        20,
        Ceiling,
        "1.c1c68E+13",
        Greater,
    );
    test("-3.243f6a8885a30", "10", 20, Down, "1.c1c66E+13", Less);
    test("-3.243f6a8885a30", "10", 20, Up, "1.c1c68E+13", Greater);
    test("-3.243f6a8885a30", "10", 20, Nearest, "1.c1c66E+13", Less);
    test(
        "-3.243f6a8885a30",
        "10",
        100,
        Nearest,
        "1c1c66509f30f1.bc78041dee84",
        Less,
    );
    test("-3.243f6a8885a30", "31", 1, Nearest, "8.0E+50", Greater);
    test("-3.243f6a8885a30", "31", 20, Floor, "7.82e98E+50", Less);
    test("-3.243f6a8885a30", "31", 20, Ceiling, "7.82eaE+50", Greater);
    test("-3.243f6a8885a30", "31", 20, Down, "7.82e98E+50", Less);
    test("-3.243f6a8885a30", "31", 20, Up, "7.82eaE+50", Greater);
    test("-3.243f6a8885a30", "31", 20, Nearest, "7.82e98E+50", Less);
    test(
        "-3.243f6a8885a30",
        "31",
        100,
        Nearest,
        "7.82e99bfd331483a022a2234aE+50",
        Less,
    );
    test("-f4240.5", "0", 1, Nearest, "1.0E+1", Greater);
    test("-f4240.5", "0", 20, Floor, "f.ea26", Less);
    test("-f4240.5", "0", 20, Ceiling, "f.ea27", Greater);
    test("-f4240.5", "0", 20, Down, "f.ea26", Less);
    test("-f4240.5", "0", 20, Up, "f.ea27", Greater);
    test("-f4240.5", "0", 20, Nearest, "f.ea27", Greater);
    test(
        "-f4240.5",
        "0",
        100,
        Nearest,
        "f.ea26ed2c75d1526c574f25b1",
        Less,
    );
    test("-f4240.5", "1", 1, Nearest, "1.0E+1", Greater);
    test("-f4240.5", "1", 20, Floor, "e.46a8", Less);
    test("-f4240.5", "1", 20, Ceiling, "e.46a9", Greater);
    test("-f4240.5", "1", 20, Down, "e.46a8", Less);
    test("-f4240.5", "1", 20, Up, "e.46a9", Greater);
    test("-f4240.5", "1", 20, Nearest, "e.46a9", Greater);
    test(
        "-f4240.5",
        "1",
        100,
        Nearest,
        "e.46a8d2fdf884c2993098237d",
        Less,
    );
    test("-f4240.5", "2", 1, Nearest, "4.0E+1", Greater);
    test("-f4240.5", "2", 20, Floor, "3b.ef5", Less);
    test("-f4240.5", "2", 20, Ceiling, "3b.ef54", Greater);
    test("-f4240.5", "2", 20, Down, "3b.ef5", Less);
    test("-f4240.5", "2", 20, Up, "3b.ef54", Greater);
    test("-f4240.5", "2", 20, Nearest, "3b.ef54", Greater);
    test(
        "-f4240.5",
        "2",
        100,
        Nearest,
        "3b.ef5275df6a5d9f7f1499a14c",
        Less,
    );
    test("-f4240.5", "3", 1, Nearest, "2.0E+2", Less);
    test("-f4240.5", "3", 20, Floor, "293.3b8", Less);
    test("-f4240.5", "3", 20, Ceiling, "293.3bc", Greater);
    test("-f4240.5", "3", 20, Down, "293.3b8", Less);
    test("-f4240.5", "3", 20, Up, "293.3bc", Greater);
    test("-f4240.5", "3", 20, Nearest, "293.3bc", Greater);
    test(
        "-f4240.5",
        "3",
        100,
        Nearest,
        "293.3bab723caddf57fa1beb31c",
        Less,
    );
    test("-f4240.5", "10", 1, Nearest, "1.0E+10", Less);
    test("-f4240.5", "10", 20, Floor, "1.305a8E+10", Less);
    test("-f4240.5", "10", 20, Ceiling, "1.305aaE+10", Greater);
    test("-f4240.5", "10", 20, Down, "1.305a8E+10", Less);
    test("-f4240.5", "10", 20, Up, "1.305aaE+10", Greater);
    test("-f4240.5", "10", 20, Nearest, "1.305a8E+10", Less);
    test(
        "-f4240.5",
        "10",
        100,
        Nearest,
        "1305a8f6db0.3d58a6e0a586e12",
        Less,
    );
    test("-f4240.5", "31", 1, Nearest, "4.0E+41", Less);
    test("-f4240.5", "31", 20, Floor, "5.23a7E+41", Less);
    test("-f4240.5", "31", 20, Ceiling, "5.23a78E+41", Greater);
    test("-f4240.5", "31", 20, Down, "5.23a7E+41", Less);
    test("-f4240.5", "31", 20, Up, "5.23a78E+41", Greater);
    test("-f4240.5", "31", 20, Nearest, "5.23a78E+41", Greater);
    test(
        "-f4240.5",
        "31",
        100,
        Nearest,
        "5.23a778a5baecfe5bc05693948E+41",
        Less,
    );
}

#[test]
fn test_polygamma_special() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = polygamma_prec_round_all(x.clone(), n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_polygamma",
            "({:#x}).polygamma_prec_round({t}, {prec}, {rm}) = ({:#x}, {o:?})",
            x,
            y
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("NaN", "0", 10, Nearest, "NaN", Equal);
    test("NaN", "0", 10, Exact, "NaN", Equal);
    test("NaN", "1", 10, Nearest, "NaN", Equal);
    test("NaN", "1", 10, Exact, "NaN", Equal);
    test("NaN", "2", 10, Nearest, "NaN", Equal);
    test("NaN", "2", 10, Exact, "NaN", Equal);
    test("NaN", "3", 10, Nearest, "NaN", Equal);
    test("NaN", "3", 10, Exact, "NaN", Equal);
    test("NaN", "4", 10, Nearest, "NaN", Equal);
    test("NaN", "4", 10, Exact, "NaN", Equal);
    test("Infinity", "0", 10, Nearest, "Infinity", Equal);
    test("Infinity", "0", 10, Exact, "Infinity", Equal);
    test("Infinity", "1", 10, Nearest, "0.0", Equal);
    test("Infinity", "1", 10, Exact, "0.0", Equal);
    test("Infinity", "2", 10, Nearest, "0.0", Equal);
    test("Infinity", "2", 10, Exact, "0.0", Equal);
    test("Infinity", "3", 10, Nearest, "0.0", Equal);
    test("Infinity", "3", 10, Exact, "0.0", Equal);
    test("Infinity", "4", 10, Nearest, "0.0", Equal);
    test("Infinity", "4", 10, Exact, "0.0", Equal);
    test("-Infinity", "0", 10, Nearest, "NaN", Equal);
    test("-Infinity", "0", 10, Exact, "NaN", Equal);
    test("-Infinity", "1", 10, Nearest, "NaN", Equal);
    test("-Infinity", "1", 10, Exact, "NaN", Equal);
    test("-Infinity", "2", 10, Nearest, "NaN", Equal);
    test("-Infinity", "2", 10, Exact, "NaN", Equal);
    test("-Infinity", "3", 10, Nearest, "NaN", Equal);
    test("-Infinity", "3", 10, Exact, "NaN", Equal);
    test("-Infinity", "4", 10, Nearest, "NaN", Equal);
    test("-Infinity", "4", 10, Exact, "NaN", Equal);
    test("0.0", "0", 10, Nearest, "NaN", Equal);
    test("0.0", "0", 10, Exact, "NaN", Equal);
    test("0.0", "1", 10, Nearest, "Infinity", Equal);
    test("0.0", "1", 10, Exact, "Infinity", Equal);
    test("0.0", "2", 10, Nearest, "NaN", Equal);
    test("0.0", "2", 10, Exact, "NaN", Equal);
    test("0.0", "3", 10, Nearest, "Infinity", Equal);
    test("0.0", "3", 10, Exact, "Infinity", Equal);
    test("0.0", "4", 10, Nearest, "NaN", Equal);
    test("0.0", "4", 10, Exact, "NaN", Equal);
    test("-1.0", "0", 10, Nearest, "NaN", Equal);
    test("-1.0", "0", 10, Exact, "NaN", Equal);
    test("-1.0", "1", 10, Nearest, "Infinity", Equal);
    test("-1.0", "1", 10, Exact, "Infinity", Equal);
    test("-1.0", "2", 10, Nearest, "NaN", Equal);
    test("-1.0", "2", 10, Exact, "NaN", Equal);
    test("-1.0", "3", 10, Nearest, "Infinity", Equal);
    test("-1.0", "3", 10, Exact, "Infinity", Equal);
    test("-1.0", "4", 10, Nearest, "NaN", Equal);
    test("-1.0", "4", 10, Exact, "NaN", Equal);
    test("-2.0", "0", 10, Nearest, "NaN", Equal);
    test("-2.0", "0", 10, Exact, "NaN", Equal);
    test("-2.0", "1", 10, Nearest, "Infinity", Equal);
    test("-2.0", "1", 10, Exact, "Infinity", Equal);
    test("-2.0", "2", 10, Nearest, "NaN", Equal);
    test("-2.0", "2", 10, Exact, "NaN", Equal);
    test("-2.0", "3", 10, Nearest, "Infinity", Equal);
    test("-2.0", "3", 10, Exact, "Infinity", Equal);
    test("-2.0", "4", 10, Nearest, "NaN", Equal);
    test("-2.0", "4", 10, Exact, "NaN", Equal);
    test("-100.0", "0", 10, Nearest, "NaN", Equal);
    test("-100.0", "0", 10, Exact, "NaN", Equal);
    test("-100.0", "1", 10, Nearest, "Infinity", Equal);
    test("-100.0", "1", 10, Exact, "Infinity", Equal);
    test("-100.0", "2", 10, Nearest, "NaN", Equal);
    test("-100.0", "2", 10, Exact, "NaN", Equal);
    test("-100.0", "3", 10, Nearest, "Infinity", Equal);
    test("-100.0", "3", 10, Exact, "Infinity", Equal);
    test("-100.0", "4", 10, Nearest, "NaN", Equal);
    test("-100.0", "4", 10, Exact, "NaN", Equal);
}

// Results that are extremely close to a number with few bits, and very large or very small
// arguments
#[test]
fn test_polygamma_extreme() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = polygamma_prec_round_all(x, n, prec, rm);
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("1.0E-1000", "1", 20, Floor, "1.0E+2000", Less);
    test("1.0E-1000", "1", 20, Ceiling, "1.00002E+2000", Greater);
    test("1.0E-1000", "1", 20, Nearest, "1.0E+2000", Less);
    test("-1.0E-1000", "1", 20, Floor, "1.0E+2000", Less);
    test("-1.0E-1000", "1", 20, Ceiling, "1.00002E+2000", Greater);
    test("-1.0E-1000", "1", 20, Nearest, "1.0E+2000", Less);
    test("1.0E-1000", "2", 20, Floor, "-2.00004E+3000", Less);
    test("1.0E-1000", "2", 20, Ceiling, "-2.0E+3000", Greater);
    test("1.0E-1000", "2", 20, Nearest, "-2.0E+3000", Greater);
    test("-1.0E-1000", "2", 20, Floor, "1.ffffeE+3000", Less);
    test("-1.0E-1000", "2", 20, Ceiling, "2.0E+3000", Greater);
    test("-1.0E-1000", "2", 20, Nearest, "2.0E+3000", Greater);
    test("1.0E-1000", "3", 20, Floor, "6.0E+4000", Less);
    test("1.0E-1000", "3", 20, Ceiling, "6.00008E+4000", Greater);
    test("1.0E-1000", "3", 20, Nearest, "6.0E+4000", Less);
    test("3.0E-1000", "2", 20, Floor, "-1.2f686E+2999", Less);
    test("3.0E-1000", "2", 20, Ceiling, "-1.2f684E+2999", Greater);
    test("3.0E-1000", "2", 20, Nearest, "-1.2f684E+2999", Greater);
    test("1.0E-1000", "40", 20, Floor, "-8.eeafE+41039", Less);
    test("1.0E-1000", "40", 20, Ceiling, "-8.eeaeE+41039", Greater);
    test("1.0E-1000", "40", 20, Nearest, "-8.eeafE+41039", Less);
    test("1.0E+1000", "1", 20, Floor, "1.0E-1000", Less);
    test("1.0E+1000", "1", 20, Ceiling, "1.00002E-1000", Greater);
    test("1.0E+1000", "1", 20, Nearest, "1.0E-1000", Less);
    test("1.0E+1000", "2", 20, Floor, "-1.00002E-2000", Less);
    test("1.0E+1000", "2", 20, Ceiling, "-1.0E-2000", Greater);
    test("1.0E+1000", "2", 20, Nearest, "-1.0E-2000", Greater);
    test("1.0E+1000", "3", 20, Floor, "2.0E-3000", Less);
    test("1.0E+1000", "3", 20, Ceiling, "2.00004E-3000", Greater);
    test("1.0E+1000", "3", 20, Nearest, "2.0E-3000", Less);
    test("3.0E+1000", "3", 20, Floor, "1.2f684E-3001", Less);
    test("3.0E+1000", "3", 20, Ceiling, "1.2f686E-3001", Greater);
    test("3.0E+1000", "3", 20, Nearest, "1.2f684E-3001", Less);
    test("1.0E+1000", "40", 20, Floor, "-3.92ac4E-39962", Less);
    test("1.0E+1000", "40", 20, Ceiling, "-3.92acE-39962", Greater);
    test("1.0E+1000", "40", 20, Nearest, "-3.92ac4E-39962", Less);
    test("1.0E-1000", "1000", 20, Floor, "-2.a2a78E+1003132", Less);
    test(
        "1.0E-1000",
        "1000",
        20,
        Ceiling,
        "-2.a2a74E+1003132",
        Greater,
    );
    test("1.0E-1000", "1000", 20, Nearest, "-2.a2a78E+1003132", Less);
    test("1.0E+1000", "1000", 20, Floor, "-a.cb63E-997871", Less);
    test("1.0E+1000", "1000", 20, Ceiling, "-a.cb62E-997871", Greater);
    test("1.0E+1000", "1000", 20, Nearest, "-a.cb62E-997871", Greater);
    test(
        "3.243f6a8885a30",
        "1000000",
        20,
        Floor,
        "-8.381eE+4209346",
        Less,
    );
    test(
        "3.243f6a8885a30",
        "1000000",
        20,
        Ceiling,
        "-8.381dE+4209346",
        Greater,
    );
    test(
        "3.243f6a8885a30",
        "1000000",
        20,
        Nearest,
        "-8.381eE+4209346",
        Less,
    );
    test("0.8", "1000000", 20, Floor, "-3.87de4E+4872221", Less);
    test("0.8", "1000000", 20, Ceiling, "-3.87deE+4872221", Greater);
    test("0.8", "1000000", 20, Nearest, "-3.87deE+4872221", Greater);
    test("-0.8", "1000000", 20, Floor, "-3.53bfcE+4475980", Less);
    test("-0.8", "1000000", 20, Ceiling, "-3.53bf8E+4475980", Greater);
    test("-0.8", "1000000", 20, Nearest, "-3.53bfcE+4475980", Less);
    test("-2.8", "1000000", 20, Floor, "-1.10958E+4170382", Less);
    test("-2.8", "1000000", 20, Ceiling, "-1.10956E+4170382", Greater);
    test("-2.8", "1000000", 20, Nearest, "-1.10956E+4170382", Greater);
    test("-64.8", "1000", 20, Floor, "-2.a21bE+464", Less);
    test("-64.8", "1000", 20, Ceiling, "-2.a21acE+464", Greater);
    test("-64.8", "1000", 20, Nearest, "-2.a21bE+464", Less);
    test("f4240.0", "1000000", 20, Floor, "-1.f93b8E-360676", Less);
    test(
        "f4240.0",
        "1000000",
        20,
        Ceiling,
        "-1.f93b6E-360676",
        Greater,
    );
    test("f4240.0", "1000000", 20, Nearest, "-1.f93b8E-360676", Less);
    test("-f4240.8", "2", 20, Floor, "-1.19798E-10", Less);
    test("-f4240.8", "2", 20, Ceiling, "-1.19796E-10", Greater);
    test("-f4240.8", "2", 20, Nearest, "-1.19798E-10", Less);
    test("-f4240.8", "3", 20, Floor, "c2.d17", Less);
    test("-f4240.8", "3", 20, Ceiling, "c2.d18", Greater);
    test("-f4240.8", "3", 20, Nearest, "c2.d17", Less);
    test(
        "-f4240.80000000000001",
        "2",
        20,
        Floor,
        "-1.1a3c6E-10",
        Less,
    );
    test(
        "-f4240.80000000000001",
        "2",
        20,
        Ceiling,
        "-1.1a3c4E-10",
        Greater,
    );
    test(
        "-f4240.80000000000001",
        "2",
        20,
        Nearest,
        "-1.1a3c4E-10",
        Greater,
    );
    test("-2.7FFFFFFFFFFFF", "100", 20, Floor, "5.5d158E+145", Less);
    test(
        "-2.7FFFFFFFFFFFF",
        "100",
        20,
        Ceiling,
        "5.5d16E+145",
        Greater,
    );
    test("-2.7FFFFFFFFFFFF", "100", 20, Nearest, "5.5d158E+145", Less);
    test(
        "-1.00000000000000000000000000000000000000000000001",
        "2",
        20,
        Floor,
        "1.ffffeE+141",
        Less,
    );
    test(
        "-1.00000000000000000000000000000000000000000000001",
        "2",
        20,
        Ceiling,
        "2.0E+141",
        Greater,
    );
    test(
        "-1.00000000000000000000000000000000000000000000001",
        "2",
        20,
        Nearest,
        "2.0E+141",
        Greater,
    );
}

#[test]
fn test_polygamma_very_large_exponent() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = polygamma_prec_round_all(x, n, prec, rm);
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-10000000000000000000000",
        "1",
        20,
        Floor,
        "1.0E+20000000000000000000000",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1",
        20,
        Ceiling,
        "1.00002E+20000000000000000000000",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1",
        20,
        Nearest,
        "1.0E+20000000000000000000000",
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        "2",
        20,
        Floor,
        "1.ffffeE+30000000000000000000000",
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        "2",
        20,
        Ceiling,
        "2.0E+30000000000000000000000",
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        "2",
        20,
        Nearest,
        "2.0E+30000000000000000000000",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "2",
        20,
        Floor,
        "-1.2f686E+29999999999999999999999",
        Less,
    );
    test(
        "3.0E-10000000000000000000000",
        "2",
        20,
        Ceiling,
        "-1.2f684E+29999999999999999999999",
        Greater,
    );
    test(
        "3.0E-10000000000000000000000",
        "2",
        20,
        Nearest,
        "-1.2f684E+29999999999999999999999",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1",
        20,
        Floor,
        "1.0E-10000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1",
        20,
        Ceiling,
        "1.00002E-10000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1",
        20,
        Nearest,
        "1.0E-10000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3",
        20,
        Floor,
        "2.0E-30000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3",
        20,
        Ceiling,
        "2.00004E-30000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "3",
        20,
        Nearest,
        "2.0E-30000000000000000000000",
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "3",
        20,
        Floor,
        "1.2f684E-30000000000000000000001",
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "3",
        20,
        Ceiling,
        "1.2f686E-30000000000000000000001",
        Greater,
    );
    test(
        "3.0E+10000000000000000000000",
        "3",
        20,
        Nearest,
        "1.2f684E-30000000000000000000001",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "100000000000000000000",
        20,
        Floor,
        "-9.2296E+1000000000000000000011624896671421457088759",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "100000000000000000000",
        20,
        Ceiling,
        "-9.2295E+1000000000000000000011624896671421457088759",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "100000000000000000000",
        20,
        Nearest,
        "-9.2296E+1000000000000000000011624896671421457088759",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "100000000000000000000",
        20,
        Floor,
        "-1.af64aE-999999999999999999998375103328578542911257",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "100000000000000000000",
        20,
        Ceiling,
        "-1.af648E-999999999999999999998375103328578542911257",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "100000000000000000000",
        20,
        Nearest,
        "-1.af648E-999999999999999999998375103328578542911257",
        Greater,
    );
    test(
        "1.0",
        "100000000000000000000",
        20,
        Floor,
        "-9.2296E+1624896671421457088759",
        Less,
    );
    test(
        "1.0",
        "100000000000000000000",
        20,
        Ceiling,
        "-9.2295E+1624896671421457088759",
        Greater,
    );
    test(
        "1.0",
        "100000000000000000000",
        20,
        Nearest,
        "-9.2296E+1624896671421457088759",
        Less,
    );
    test(
        "-2.8",
        "100000000000000000000",
        20,
        Floor,
        "-2.46e98E+1579712798370016986073",
        Less,
    );
    test(
        "-2.8",
        "100000000000000000000",
        20,
        Ceiling,
        "-2.46e94E+1579712798370016986073",
        Greater,
    );
    test(
        "-2.8",
        "100000000000000000000",
        20,
        Nearest,
        "-2.46e94E+1579712798370016986073",
        Greater,
    );
    test(
        "-2.4",
        "100000000000000000000",
        20,
        Floor,
        "2.48a54E+1674896671421457088760",
        Less,
    );
    test(
        "-2.4",
        "100000000000000000000",
        20,
        Ceiling,
        "2.48a58E+1674896671421457088760",
        Greater,
    );
    test(
        "-2.4",
        "100000000000000000000",
        20,
        Nearest,
        "2.48a58E+1674896671421457088760",
        Greater,
    );
    test(
        "1.0E+20",
        "100000000000000000000000000000000",
        20,
        Floor,
        "-3.8b6bE+621475099887665793112257426566458",
        Less,
    );
    test(
        "1.0E+20",
        "100000000000000000000000000000000",
        20,
        Ceiling,
        "-3.8b6acE+621475099887665793112257426566458",
        Greater,
    );
    test(
        "1.0E+20",
        "100000000000000000000000000000000",
        20,
        Nearest,
        "-3.8b6acE+621475099887665793112257426566458",
        Greater,
    );
}

#[test]
fn test_polygamma_rational_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = polygamma_rational_prec_round_all(x, n, prec, rm);
        // Azurite takes about a minute for each of the excluded rows.
        if s != "100000000000000000000000000000/3" || t != "1000" {
            oracle_row!(
                "azurite",
                "az_big_exponent_float_polygamma_rational",
                "BigExponentFloat::polygamma_rational_prec_round({s}, {t}, {prec}, {rm}) \
                = ({:#x}, {o:?})",
                y
            );
        }
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("0", "0", 1, Nearest, "NaN", Equal);
    test("0", "0", 20, Floor, "NaN", Equal);
    test("0", "0", 20, Ceiling, "NaN", Equal);
    test("0", "0", 20, Down, "NaN", Equal);
    test("0", "0", 20, Up, "NaN", Equal);
    test("0", "0", 20, Nearest, "NaN", Equal);
    test("0", "0", 100, Nearest, "NaN", Equal);
    test("0", "1", 1, Nearest, "Infinity", Equal);
    test("0", "1", 20, Floor, "Infinity", Equal);
    test("0", "1", 20, Ceiling, "Infinity", Equal);
    test("0", "1", 20, Down, "Infinity", Equal);
    test("0", "1", 20, Up, "Infinity", Equal);
    test("0", "1", 20, Nearest, "Infinity", Equal);
    test("0", "1", 100, Nearest, "Infinity", Equal);
    test("0", "2", 1, Nearest, "NaN", Equal);
    test("0", "2", 20, Floor, "NaN", Equal);
    test("0", "2", 20, Ceiling, "NaN", Equal);
    test("0", "2", 20, Down, "NaN", Equal);
    test("0", "2", 20, Up, "NaN", Equal);
    test("0", "2", 20, Nearest, "NaN", Equal);
    test("0", "2", 100, Nearest, "NaN", Equal);
    test("0", "3", 1, Nearest, "Infinity", Equal);
    test("0", "3", 20, Floor, "Infinity", Equal);
    test("0", "3", 20, Ceiling, "Infinity", Equal);
    test("0", "3", 20, Down, "Infinity", Equal);
    test("0", "3", 20, Up, "Infinity", Equal);
    test("0", "3", 20, Nearest, "Infinity", Equal);
    test("0", "3", 100, Nearest, "Infinity", Equal);
    test("0", "10", 1, Nearest, "NaN", Equal);
    test("0", "10", 20, Floor, "NaN", Equal);
    test("0", "10", 20, Ceiling, "NaN", Equal);
    test("0", "10", 20, Down, "NaN", Equal);
    test("0", "10", 20, Up, "NaN", Equal);
    test("0", "10", 20, Nearest, "NaN", Equal);
    test("0", "10", 100, Nearest, "NaN", Equal);
    test("0", "1000", 1, Nearest, "NaN", Equal);
    test("0", "1000", 20, Floor, "NaN", Equal);
    test("0", "1000", 20, Ceiling, "NaN", Equal);
    test("0", "1000", 20, Down, "NaN", Equal);
    test("0", "1000", 20, Up, "NaN", Equal);
    test("0", "1000", 20, Nearest, "NaN", Equal);
    test("0", "1000", 100, Nearest, "NaN", Equal);
    test("1", "0", 1, Nearest, "-0.8", Greater);
    test("1", "0", 20, Floor, "-0.93c47", Less);
    test("1", "0", 20, Ceiling, "-0.93c46", Greater);
    test("1", "0", 20, Down, "-0.93c46", Greater);
    test("1", "0", 20, Up, "-0.93c47", Less);
    test("1", "0", 20, Nearest, "-0.93c46", Greater);
    test(
        "1",
        "0",
        100,
        Nearest,
        "-0.93c467e37db0c7a4d1be3f81",
        Greater,
    );
    test("1", "1", 1, Nearest, "2.0", Greater);
    test("1", "1", 20, Floor, "1.a51a6", Less);
    test("1", "1", 20, Ceiling, "1.a51a8", Greater);
    test("1", "1", 20, Down, "1.a51a6", Less);
    test("1", "1", 20, Up, "1.a51a8", Greater);
    test("1", "1", 20, Nearest, "1.a51a6", Less);
    test("1", "1", 100, Nearest, "1.a51a6625307d3230e7b12244", Less);
    test("1", "2", 1, Nearest, "-2.0", Greater);
    test("1", "2", 20, Floor, "-2.67744", Less);
    test("1", "2", 20, Ceiling, "-2.6774", Greater);
    test("1", "2", 20, Down, "-2.6774", Greater);
    test("1", "2", 20, Up, "-2.67744", Less);
    test("1", "2", 20, Nearest, "-2.6774", Greater);
    test(
        "1",
        "2",
        100,
        Nearest,
        "-2.6774009e00c42706e2e2b8b3c",
        Greater,
    );
    test("1", "3", 1, Nearest, "8.0", Greater);
    test("1", "3", 20, Floor, "6.7e728", Less);
    test("1", "3", 20, Ceiling, "6.7e73", Greater);
    test("1", "3", 20, Down, "6.7e728", Less);
    test("1", "3", 20, Up, "6.7e73", Greater);
    test("1", "3", 20, Nearest, "6.7e73", Greater);
    test("1", "3", 100, Nearest, "6.7e72d00af11b1487acd8cd31", Less);
    test("1", "10", 1, Nearest, "-4.0E+5", Less);
    test("1", "10", 20, Floor, "-376604.0", Less);
    test("1", "10", 20, Ceiling, "-3.766E+5", Greater);
    test("1", "10", 20, Down, "-3.766E+5", Greater);
    test("1", "10", 20, Up, "-376604.0", Less);
    test("1", "10", 20, Nearest, "-3.766E+5", Greater);
    test(
        "1",
        "10",
        100,
        Nearest,
        "-376601.4fc573b78a0310cf3408",
        Less,
    );
    test("1", "1000", 1, Nearest, "-2.0E+2132", Greater);
    test("1", "1000", 20, Floor, "-2.a2a78E+2132", Less);
    test("1", "1000", 20, Ceiling, "-2.a2a74E+2132", Greater);
    test("1", "1000", 20, Down, "-2.a2a74E+2132", Greater);
    test("1", "1000", 20, Up, "-2.a2a78E+2132", Less);
    test("1", "1000", 20, Nearest, "-2.a2a78E+2132", Less);
    test(
        "1",
        "1000",
        100,
        Nearest,
        "-2.a2a773338969b740de6e2b29E+2132",
        Greater,
    );
    test("-3", "0", 1, Nearest, "NaN", Equal);
    test("-3", "0", 20, Floor, "NaN", Equal);
    test("-3", "0", 20, Ceiling, "NaN", Equal);
    test("-3", "0", 20, Down, "NaN", Equal);
    test("-3", "0", 20, Up, "NaN", Equal);
    test("-3", "0", 20, Nearest, "NaN", Equal);
    test("-3", "0", 100, Nearest, "NaN", Equal);
    test("-3", "1", 1, Nearest, "Infinity", Equal);
    test("-3", "1", 20, Floor, "Infinity", Equal);
    test("-3", "1", 20, Ceiling, "Infinity", Equal);
    test("-3", "1", 20, Down, "Infinity", Equal);
    test("-3", "1", 20, Up, "Infinity", Equal);
    test("-3", "1", 20, Nearest, "Infinity", Equal);
    test("-3", "1", 100, Nearest, "Infinity", Equal);
    test("-3", "2", 1, Nearest, "NaN", Equal);
    test("-3", "2", 20, Floor, "NaN", Equal);
    test("-3", "2", 20, Ceiling, "NaN", Equal);
    test("-3", "2", 20, Down, "NaN", Equal);
    test("-3", "2", 20, Up, "NaN", Equal);
    test("-3", "2", 20, Nearest, "NaN", Equal);
    test("-3", "2", 100, Nearest, "NaN", Equal);
    test("-3", "3", 1, Nearest, "Infinity", Equal);
    test("-3", "3", 20, Floor, "Infinity", Equal);
    test("-3", "3", 20, Ceiling, "Infinity", Equal);
    test("-3", "3", 20, Down, "Infinity", Equal);
    test("-3", "3", 20, Up, "Infinity", Equal);
    test("-3", "3", 20, Nearest, "Infinity", Equal);
    test("-3", "3", 100, Nearest, "Infinity", Equal);
    test("-3", "10", 1, Nearest, "NaN", Equal);
    test("-3", "10", 20, Floor, "NaN", Equal);
    test("-3", "10", 20, Ceiling, "NaN", Equal);
    test("-3", "10", 20, Down, "NaN", Equal);
    test("-3", "10", 20, Up, "NaN", Equal);
    test("-3", "10", 20, Nearest, "NaN", Equal);
    test("-3", "10", 100, Nearest, "NaN", Equal);
    test("-3", "1000", 1, Nearest, "NaN", Equal);
    test("-3", "1000", 20, Floor, "NaN", Equal);
    test("-3", "1000", 20, Ceiling, "NaN", Equal);
    test("-3", "1000", 20, Down, "NaN", Equal);
    test("-3", "1000", 20, Up, "NaN", Equal);
    test("-3", "1000", 20, Nearest, "NaN", Equal);
    test("-3", "1000", 100, Nearest, "NaN", Equal);
    test("1/3", "0", 1, Nearest, "-4.0", Less);
    test("1/3", "0", 20, Floor, "-3.21cd", Less);
    test("1/3", "0", 20, Ceiling, "-3.21ccc", Greater);
    test("1/3", "0", 20, Down, "-3.21ccc", Greater);
    test("1/3", "0", 20, Up, "-3.21cd", Less);
    test("1/3", "0", 20, Nearest, "-3.21cd", Less);
    test(
        "1/3",
        "0",
        100,
        Nearest,
        "-3.21ccf73f28185655653d7176",
        Greater,
    );
    test("1/3", "1", 1, Nearest, "8.0", Less);
    test("1/3", "1", 20, Floor, "a.1879", Less);
    test("1/3", "1", 20, Ceiling, "a.187a", Greater);
    test("1/3", "1", 20, Down, "a.1879", Less);
    test("1/3", "1", 20, Up, "a.187a", Greater);
    test("1/3", "1", 20, Nearest, "a.1879", Less);
    test("1/3", "1", 100, Nearest, "a.18790d9f4d0cf799bde52c27", Less);
    test("1/3", "2", 1, Nearest, "-4.0E+1", Less);
    test("1/3", "2", 20, Floor, "-37.1f44", Less);
    test("1/3", "2", 20, Ceiling, "-37.1f4", Greater);
    test("1/3", "2", 20, Down, "-37.1f4", Greater);
    test("1/3", "2", 20, Up, "-37.1f44", Less);
    test("1/3", "2", 20, Nearest, "-37.1f44", Less);
    test(
        "1/3",
        "2",
        100,
        Nearest,
        "-37.1f4369df89f8ea82c7cc47dc",
        Less,
    );
    test("1/3", "3", 1, Nearest, "2.0E+2", Greater);
    test("1/3", "3", 20, Floor, "1e8.2f", Less);
    test("1/3", "3", 20, Ceiling, "1e8.2f2", Greater);
    test("1/3", "3", 20, Down, "1e8.2f", Less);
    test("1/3", "3", 20, Up, "1e8.2f2", Greater);
    test("1/3", "3", 20, Nearest, "1e8.2f", Less);
    test(
        "1/3",
        "3",
        100,
        Nearest,
        "1e8.2f0e99dc255af9f6f6dfde4",
        Greater,
    );
    test("1/3", "10", 1, Nearest, "-8.0E+9", Greater);
    test("1/3", "10", 20, Floor, "-9.5abcE+9", Less);
    test("1/3", "10", 20, Ceiling, "-9.5abbE+9", Greater);
    test("1/3", "10", 20, Down, "-9.5abbE+9", Greater);
    test("1/3", "10", 20, Up, "-9.5abcE+9", Less);
    test("1/3", "10", 20, Nearest, "-9.5abcE+9", Less);
    test(
        "1/3",
        "10",
        100,
        Nearest,
        "-95abb97cfa.cb12526d33a9baa",
        Greater,
    );
    test("1/3", "1000", 1, Nearest, "-1.0E+2529", Less);
    test("1/3", "1000", 20, Floor, "-f.6811E+2528", Less);
    test("1/3", "1000", 20, Ceiling, "-f.681E+2528", Greater);
    test("1/3", "1000", 20, Down, "-f.681E+2528", Greater);
    test("1/3", "1000", 20, Up, "-f.6811E+2528", Less);
    test("1/3", "1000", 20, Nearest, "-f.6811E+2528", Less);
    test(
        "1/3",
        "1000",
        100,
        Nearest,
        "-f.6810827adf8167646f92eb71E+2528",
        Less,
    );
    test("-1/3", "0", 1, Nearest, "2.0", Greater);
    test("-1/3", "0", 20, Floor, "1.ae882", Less);
    test("-1/3", "0", 20, Ceiling, "1.ae884", Greater);
    test("-1/3", "0", 20, Down, "1.ae882", Less);
    test("-1/3", "0", 20, Up, "1.ae884", Greater);
    test("-1/3", "0", 20, Nearest, "1.ae884", Greater);
    test(
        "-1/3",
        "0",
        100,
        Nearest,
        "1.ae883077bc24caa7d5744a75",
        Greater,
    );
    test("-1/3", "1", 1, Nearest, "1.0E+1", Greater);
    test("-1/3", "1", 20, Floor, "c.105a", Less);
    test("-1/3", "1", 20, Ceiling, "c.105b", Greater);
    test("-1/3", "1", 20, Down, "c.105a", Less);
    test("-1/3", "1", 20, Up, "c.105b", Greater);
    test("-1/3", "1", 20, Nearest, "c.105a", Less);
    test(
        "-1/3",
        "1",
        100,
        Nearest,
        "c.105a238a36dc99ed7fa3e5f9",
        Greater,
    );
    test("-1/3", "2", 1, Nearest, "2.0E+1", Less);
    test("-1/3", "2", 20, Floor, "2e.9d78", Less);
    test("-1/3", "2", 20, Ceiling, "2e.9d7c", Greater);
    test("-1/3", "2", 20, Down, "2e.9d78", Less);
    test("-1/3", "2", 20, Up, "2e.9d7c", Greater);
    test("-1/3", "2", 20, Nearest, "2e.9d7c", Greater);
    test(
        "-1/3",
        "2",
        100,
        Nearest,
        "2e.9d7b59d3760cf3cfbcc58598",
        Less,
    );
    test("-1/3", "3", 1, Nearest, "2.0E+2", Less);
    test("-1/3", "3", 20, Floor, "205.54c", Less);
    test("-1/3", "3", 20, Ceiling, "205.55", Greater);
    test("-1/3", "3", 20, Down, "205.54c", Less);
    test("-1/3", "3", 20, Up, "205.55", Greater);
    test("-1/3", "3", 20, Nearest, "205.54c", Less);
    test(
        "-1/3",
        "3",
        100,
        Nearest,
        "205.54d2698f331b706f0ce0414",
        Greater,
    );
    test("-1/3", "10", 1, Nearest, "8.0E+9", Less);
    test("-1/3", "10", 20, Floor, "9.599E+9", Less);
    test("-1/3", "10", 20, Ceiling, "9.5991E+9", Greater);
    test("-1/3", "10", 20, Down, "9.599E+9", Less);
    test("-1/3", "10", 20, Up, "9.5991E+9", Greater);
    test("-1/3", "10", 20, Nearest, "9.599E+9", Less);
    test(
        "-1/3",
        "10",
        100,
        Nearest,
        "9599017a60.ece6e7aa264c06e",
        Greater,
    );
    test("-1/3", "1000", 1, Nearest, "1.0E+2529", Greater);
    test("-1/3", "1000", 20, Floor, "f.681E+2528", Less);
    test("-1/3", "1000", 20, Ceiling, "f.6811E+2528", Greater);
    test("-1/3", "1000", 20, Down, "f.681E+2528", Less);
    test("-1/3", "1000", 20, Up, "f.6811E+2528", Greater);
    test("-1/3", "1000", 20, Nearest, "f.6811E+2528", Greater);
    test(
        "-1/3",
        "1000",
        100,
        Nearest,
        "f.6810827adf8167646f92eb71E+2528",
        Greater,
    );
    test("22/7", "0", 1, Nearest, "1.0", Greater);
    test("22/7", "0", 20, Floor, "0.fa49a", Less);
    test("22/7", "0", 20, Ceiling, "0.fa49b", Greater);
    test("22/7", "0", 20, Down, "0.fa49a", Less);
    test("22/7", "0", 20, Up, "0.fa49b", Greater);
    test("22/7", "0", 20, Nearest, "0.fa49b", Greater);
    test(
        "22/7",
        "0",
        100,
        Nearest,
        "0.fa49a852b91389043e40f8f9f",
        Less,
    );
    test("22/7", "1", 1, Nearest, "0.4", Less);
    test("22/7", "1", 20, Floor, "0.5fc2f", Less);
    test("22/7", "1", 20, Ceiling, "0.5fc2f8", Greater);
    test("22/7", "1", 20, Down, "0.5fc2f", Less);
    test("22/7", "1", 20, Up, "0.5fc2f8", Greater);
    test("22/7", "1", 20, Nearest, "0.5fc2f8", Greater);
    test(
        "22/7",
        "1",
        100,
        Nearest,
        "0.5fc2f6b17051284177b9d3112",
        Greater,
    );
    test("22/7", "2", 1, Nearest, "-0.2", Greater);
    test("22/7", "2", 20, Floor, "-0.236f7", Less);
    test("22/7", "2", 20, Ceiling, "-0.236f6c", Greater);
    test("22/7", "2", 20, Down, "-0.236f6c", Greater);
    test("22/7", "2", 20, Up, "-0.236f7", Less);
    test("22/7", "2", 20, Nearest, "-0.236f7", Less);
    test(
        "22/7",
        "2",
        100,
        Nearest,
        "-0.236f6e7543140fc9cf894ecfb",
        Greater,
    );
    test("22/7", "3", 1, Nearest, "0.2", Greater);
    test("22/7", "3", 20, Floor, "0.19f586", Less);
    test("22/7", "3", 20, Ceiling, "0.19f588", Greater);
    test("22/7", "3", 20, Down, "0.19f586", Less);
    test("22/7", "3", 20, Up, "0.19f588", Greater);
    test("22/7", "3", 20, Nearest, "0.19f588", Greater);
    test(
        "22/7",
        "3",
        100,
        Nearest,
        "0.19f587079395e2640d1e263a84",
        Greater,
    );
    test("22/7", "10", 1, Nearest, "-1.0E+1", Less);
    test("22/7", "10", 20, Floor, "-c.eea1", Less);
    test("22/7", "10", 20, Ceiling, "-c.eea", Greater);
    test("22/7", "10", 20, Down, "-c.eea", Greater);
    test("22/7", "10", 20, Up, "-c.eea1", Less);
    test("22/7", "10", 20, Nearest, "-c.eea", Greater);
    test(
        "22/7",
        "10",
        100,
        Nearest,
        "-c.eea07e0d5f1e4501303108bc",
        Greater,
    );
    test("22/7", "1000", 1, Nearest, "-1.0E+1719", Less);
    test("22/7", "1000", 20, Floor, "-c.b8c8E+1718", Less);
    test("22/7", "1000", 20, Ceiling, "-c.b8c7E+1718", Greater);
    test("22/7", "1000", 20, Down, "-c.b8c7E+1718", Greater);
    test("22/7", "1000", 20, Up, "-c.b8c8E+1718", Less);
    test("22/7", "1000", 20, Nearest, "-c.b8c8E+1718", Less);
    test(
        "22/7",
        "1000",
        100,
        Nearest,
        "-c.b8c7e5d57f0fac05f756e2d8E+1718",
        Greater,
    );
    test("-22/7", "0", 1, Nearest, "8.0", Greater);
    test("-22/7", "0", 20, Floor, "7.d1c78", Less);
    test("-22/7", "0", 20, Ceiling, "7.d1c8", Greater);
    test("-22/7", "0", 20, Down, "7.d1c78", Less);
    test("-22/7", "0", 20, Up, "7.d1c8", Greater);
    test("-22/7", "0", 20, Nearest, "7.d1c78", Less);
    test(
        "-22/7",
        "0",
        100,
        Nearest,
        "7.d1c7a5643164700ccc92c4ef",
        Greater,
    );
    test("-22/7", "1", 1, Nearest, "4.0E+1", Greater);
    test("-22/7", "1", 20, Floor, "34.2764", Less);
    test("-22/7", "1", 20, Ceiling, "34.2768", Greater);
    test("-22/7", "1", 20, Down, "34.2764", Less);
    test("-22/7", "1", 20, Up, "34.2768", Greater);
    test("-22/7", "1", 20, Nearest, "34.2768", Greater);
    test(
        "-22/7",
        "1",
        100,
        Nearest,
        "34.2767d98bda24d97c414f0434",
        Less,
    );
    test("-22/7", "2", 1, Nearest, "2.0E+2", Less);
    test("-22/7", "2", 20, Floor, "2ab.f24", Less);
    test("-22/7", "2", 20, Ceiling, "2ab.f28", Greater);
    test("-22/7", "2", 20, Down, "2ab.f24", Less);
    test("-22/7", "2", 20, Up, "2ab.f28", Greater);
    test("-22/7", "2", 20, Nearest, "2ab.f24", Less);
    test(
        "-22/7",
        "2",
        100,
        Nearest,
        "2ab.f25e8fcca4ae42687589ccc",
        Less,
    );
    test("-22/7", "3", 1, Nearest, "4.0E+3", Greater);
    test("-22/7", "3", 20, Floor, "3855.9c", Less);
    test("-22/7", "3", 20, Ceiling, "3855.a", Greater);
    test("-22/7", "3", 20, Down, "3855.9c", Less);
    test("-22/7", "3", 20, Up, "3855.a", Greater);
    test("-22/7", "3", 20, Nearest, "3855.a", Greater);
    test(
        "-22/7",
        "3",
        100,
        Nearest,
        "3855.9fbe57f6b051adb27b0988",
        Greater,
    );
    test("-22/7", "10", 1, Nearest, "2.0E+13", Greater);
    test("-22/7", "10", 20, Floor, "1.97deaE+13", Less);
    test("-22/7", "10", 20, Ceiling, "1.97decE+13", Greater);
    test("-22/7", "10", 20, Down, "1.97deaE+13", Less);
    test("-22/7", "10", 20, Up, "1.97decE+13", Greater);
    test("-22/7", "10", 20, Nearest, "1.97decE+13", Greater);
    test(
        "-22/7",
        "10",
        100,
        Nearest,
        "197deb226bf27b.26423fefdbfa",
        Less,
    );
    test("-22/7", "1000", 1, Nearest, "8.0E+2834", Less);
    test("-22/7", "1000", 20, Floor, "b.cbe4E+2834", Less);
    test("-22/7", "1000", 20, Ceiling, "b.cbe5E+2834", Greater);
    test("-22/7", "1000", 20, Down, "b.cbe4E+2834", Less);
    test("-22/7", "1000", 20, Up, "b.cbe5E+2834", Greater);
    test("-22/7", "1000", 20, Nearest, "b.cbe4E+2834", Less);
    test(
        "-22/7",
        "1000",
        100,
        Nearest,
        "b.cbe4527583ecc8ac02dfdf6E+2834",
        Greater,
    );
    test("-5/2", "0", 1, Nearest, "1.0", Less);
    test("-5/2", "0", 20, Floor, "1.1a686", Less);
    test("-5/2", "0", 20, Ceiling, "1.1a688", Greater);
    test("-5/2", "0", 20, Down, "1.1a686", Less);
    test("-5/2", "0", 20, Up, "1.1a688", Greater);
    test("-5/2", "0", 20, Nearest, "1.1a688", Greater);
    test("-5/2", "0", 100, Nearest, "1.1a68793defc15614ab8b6a6", Less);
    test("-5/2", "1", 1, Nearest, "8.0", Less);
    test("-5/2", "1", 20, Floor, "9.8a0c", Less);
    test("-5/2", "1", 20, Ceiling, "9.8a0d", Greater);
    test("-5/2", "1", 20, Down, "9.8a0c", Less);
    test("-5/2", "1", 20, Up, "9.8a0d", Greater);
    test("-5/2", "1", 20, Nearest, "9.8a0c", Less);
    test(
        "-5/2",
        "1",
        100,
        Nearest,
        "9.8a0c1170b4bcfe1c62e156de",
        Less,
    );
    test("-5/2", "2", 1, Nearest, "-0.2", Less);
    test("-5/2", "2", 20, Floor, "-0.1bb344", Less);
    test("-5/2", "2", 20, Ceiling, "-0.1bb342", Greater);
    test("-5/2", "2", 20, Down, "-0.1bb342", Greater);
    test("-5/2", "2", 20, Up, "-0.1bb344", Less);
    test("-5/2", "2", 20, Nearest, "-0.1bb342", Greater);
    test(
        "-5/2",
        "2",
        100,
        Nearest,
        "-0.1bb342bf188dd7028a84d199ac",
        Greater,
    );
    test("-5/2", "3", 1, Nearest, "1.0E+2", Greater);
    test("-5/2", "3", 20, Floor, "c2.bf7", Less);
    test("-5/2", "3", 20, Ceiling, "c2.bf8", Greater);
    test("-5/2", "3", 20, Down, "c2.bf7", Less);
    test("-5/2", "3", 20, Up, "c2.bf8", Greater);
    test("-5/2", "3", 20, Nearest, "c2.bf7", Less);
    test(
        "-5/2",
        "3",
        100,
        Nearest,
        "c2.bf74d0deddf17ba8f998106",
        Less,
    );
    test("-5/2", "10", 1, Nearest, "-4.0", Greater);
    test("-5/2", "10", 20, Floor, "-4.06d58", Less);
    test("-5/2", "10", 20, Ceiling, "-4.06d5", Greater);
    test("-5/2", "10", 20, Down, "-4.06d5", Greater);
    test("-5/2", "10", 20, Up, "-4.06d58", Less);
    test("-5/2", "10", 20, Nearest, "-4.06d58", Less);
    test(
        "-5/2",
        "10",
        100,
        Nearest,
        "-4.06d55aeb2061c7bc56820f22",
        Less,
    );
    test("-5/2", "1000", 1, Nearest, "-1.0E+1680", Greater);
    test("-5/2", "1000", 20, Floor, "-1.2d70cE+1680", Less);
    test("-5/2", "1000", 20, Ceiling, "-1.2d70aE+1680", Greater);
    test("-5/2", "1000", 20, Down, "-1.2d70aE+1680", Greater);
    test("-5/2", "1000", 20, Up, "-1.2d70cE+1680", Less);
    test("-5/2", "1000", 20, Nearest, "-1.2d70aE+1680", Greater);
    test(
        "-5/2",
        "1000",
        100,
        Nearest,
        "-1.2d70a61a670186ba6f409daf2E+1680",
        Greater,
    );
    test("1000001/3", "0", 1, Nearest, "1.0E+1", Greater);
    test("1000001/3", "0", 20, Floor, "c.b786", Less);
    test("1000001/3", "0", 20, Ceiling, "c.b787", Greater);
    test("1000001/3", "0", 20, Down, "c.b786", Less);
    test("1000001/3", "0", 20, Up, "c.b787", Greater);
    test("1000001/3", "0", 20, Nearest, "c.b787", Greater);
    test(
        "1000001/3",
        "0",
        100,
        Nearest,
        "c.b7869cb9b4157c24b845b5fb",
        Less,
    );
    test("1000001/3", "1", 1, Nearest, "0.00004", Greater);
    test("1000001/3", "1", 20, Floor, "0.00003254e8", Less);
    test("1000001/3", "1", 20, Ceiling, "0.00003254ec", Greater);
    test("1000001/3", "1", 20, Down, "0.00003254e8", Less);
    test("1000001/3", "1", 20, Up, "0.00003254ec", Greater);
    test("1000001/3", "1", 20, Nearest, "0.00003254e8", Less);
    test(
        "1000001/3",
        "1",
        100,
        Nearest,
        "0.00003254e88858111861b4c2aa9064",
        Less,
    );
    test("1000001/3", "2", 1, Nearest, "-8.0E-10", Greater);
    test("1000001/3", "2", 20, Floor, "-9.e547E-10", Less);
    test("1000001/3", "2", 20, Ceiling, "-9.e546E-10", Greater);
    test("1000001/3", "2", 20, Down, "-9.e546E-10", Greater);
    test("1000001/3", "2", 20, Up, "-9.e547E-10", Less);
    test("1000001/3", "2", 20, Nearest, "-9.e547E-10", Less);
    test(
        "1000001/3",
        "2",
        100,
        Nearest,
        "-9.e546feaf0fb7f3acbe853975E-10",
        Greater,
    );
    test("1000001/3", "3", 1, Nearest, "4.0E-14", Greater);
    test("1000001/3", "3", 20, Floor, "3.e42E-14", Less);
    test("1000001/3", "3", 20, Ceiling, "3.e4204E-14", Greater);
    test("1000001/3", "3", 20, Down, "3.e42E-14", Less);
    test("1000001/3", "3", 20, Up, "3.e4204E-14", Greater);
    test("1000001/3", "3", 20, Nearest, "3.e4204E-14", Greater);
    test(
        "1000001/3",
        "3",
        100,
        Nearest,
        "3.e4202c2e969a565de4751dc58E-14",
        Less,
    );
    test("1000001/3", "10", 1, Nearest, "-8.0E-42", Greater);
    test("1000001/3", "10", 20, Floor, "-8.0461E-42", Less);
    test("1000001/3", "10", 20, Ceiling, "-8.046E-42", Greater);
    test("1000001/3", "10", 20, Down, "-8.046E-42", Greater);
    test("1000001/3", "10", 20, Up, "-8.0461E-42", Less);
    test("1000001/3", "10", 20, Nearest, "-8.046E-42", Greater);
    test(
        "1000001/3",
        "10",
        100,
        Nearest,
        "-8.04605466bb932c7b85c58ee3E-42",
        Less,
    );
    test("1000001/3", "1000", 1, Nearest, "-2.0E-2457", Less);
    test("1000001/3", "1000", 20, Floor, "-1.c61a2E-2457", Less);
    test("1000001/3", "1000", 20, Ceiling, "-1.c61aE-2457", Greater);
    test("1000001/3", "1000", 20, Down, "-1.c61aE-2457", Greater);
    test("1000001/3", "1000", 20, Up, "-1.c61a2E-2457", Less);
    test("1000001/3", "1000", 20, Nearest, "-1.c61a2E-2457", Less);
    test(
        "1000001/3",
        "1000",
        100,
        Nearest,
        "-1.c61a133cc78f71e46bc102ec2E-2457",
        Greater,
    );
    test("-1000001/3", "0", 1, Nearest, "8.0", Less);
    test("-1000001/3", "0", 20, Floor, "a.e731", Less);
    test("-1000001/3", "0", 20, Ceiling, "a.e732", Greater);
    test("-1000001/3", "0", 20, Down, "a.e731", Less);
    test("-1000001/3", "0", 20, Up, "a.e732", Greater);
    test("-1000001/3", "0", 20, Nearest, "a.e732", Greater);
    test(
        "-1000001/3",
        "0",
        100,
        Nearest,
        "a.e731a757b36e105f43b20a36",
        Greater,
    );
    test("-1000001/3", "1", 1, Nearest, "1.0E+1", Greater);
    test("-1000001/3", "1", 20, Floor, "d.28d2", Less);
    test("-1000001/3", "1", 20, Ceiling, "d.28d3", Greater);
    test("-1000001/3", "1", 20, Down, "d.28d2", Less);
    test("-1000001/3", "1", 20, Up, "d.28d3", Greater);
    test("-1000001/3", "1", 20, Nearest, "d.28d3", Greater);
    test(
        "-1000001/3",
        "1",
        100,
        Nearest,
        "d.28d2fed4a5467e82c482ea48",
        Less,
    );
    test("-1000001/3", "2", 1, Nearest, "-2.0E+1", Greater);
    test("-1000001/3", "2", 20, Floor, "-2f.bcc", Less);
    test("-1000001/3", "2", 20, Ceiling, "-2f.bcbc", Greater);
    test("-1000001/3", "2", 20, Down, "-2f.bcbc", Greater);
    test("-1000001/3", "2", 20, Up, "-2f.bcc", Less);
    test("-1000001/3", "2", 20, Nearest, "-2f.bcc", Less);
    test(
        "-1000001/3",
        "2",
        100,
        Nearest,
        "-2f.bcbec3b309eb216d149b1b88",
        Less,
    );
    test("-1000001/3", "3", 1, Nearest, "2.0E+2", Less);
    test("-1000001/3", "3", 20, Floor, "207.83c", Less);
    test("-1000001/3", "3", 20, Ceiling, "207.84", Greater);
    test("-1000001/3", "3", 20, Down, "207.83c", Less);
    test("-1000001/3", "3", 20, Up, "207.84", Greater);
    test("-1000001/3", "3", 20, Nearest, "207.84", Greater);
    test(
        "-1000001/3",
        "3",
        100,
        Nearest,
        "207.83e1036b58766681e5df7a",
        Greater,
    );
    test("-1000001/3", "10", 1, Nearest, "-8.0E+9", Greater);
    test("-1000001/3", "10", 20, Floor, "-9.5991E+9", Less);
    test("-1000001/3", "10", 20, Ceiling, "-9.599E+9", Greater);
    test("-1000001/3", "10", 20, Down, "-9.599E+9", Greater);
    test("-1000001/3", "10", 20, Up, "-9.5991E+9", Less);
    test("-1000001/3", "10", 20, Nearest, "-9.599E+9", Greater);
    test(
        "-1000001/3",
        "10",
        100,
        Nearest,
        "-959903d25b.b7f93a1759f5c18",
        Less,
    );
    test("-1000001/3", "1000", 1, Nearest, "-1.0E+2529", Less);
    test("-1000001/3", "1000", 20, Floor, "-f.6811E+2528", Less);
    test("-1000001/3", "1000", 20, Ceiling, "-f.681E+2528", Greater);
    test("-1000001/3", "1000", 20, Down, "-f.681E+2528", Greater);
    test("-1000001/3", "1000", 20, Up, "-f.6811E+2528", Less);
    test("-1000001/3", "1000", 20, Nearest, "-f.6811E+2528", Less);
    test(
        "-1000001/3",
        "1000",
        100,
        Nearest,
        "-f.6810827adf8167646f92eb71E+2528",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        1,
        Nearest,
        "-1.0E+25",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        20,
        Floor,
        "-1.00002E+25",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        20,
        Ceiling,
        "-1.0E+25",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        20,
        Down,
        "-1.0E+25",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        20,
        Up,
        "-1.00002E+25",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        20,
        Nearest,
        "-1.0E+25",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "0",
        100,
        Nearest,
        "-10000000000000000000000002.0",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        1,
        Nearest,
        "1.0E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        20,
        Floor,
        "1.0E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        20,
        Ceiling,
        "1.00002E+50",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        20,
        Down,
        "1.0E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        20,
        Up,
        "1.00002E+50",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        20,
        Nearest,
        "1.0E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1",
        100,
        Nearest,
        "1.0000000000000000000000002E+50",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        1,
        Nearest,
        "-2.0E+75",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        20,
        Floor,
        "-2.00004E+75",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        20,
        Ceiling,
        "-2.0E+75",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        20,
        Down,
        "-2.0E+75",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        20,
        Up,
        "-2.00004E+75",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        20,
        Nearest,
        "-2.0E+75",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "2",
        100,
        Nearest,
        "-2.0000000000000000000000008E+75",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        1,
        Nearest,
        "8.0E+100",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        20,
        Floor,
        "6.0E+100",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        20,
        Ceiling,
        "6.00008E+100",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        20,
        Down,
        "6.0E+100",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        20,
        Up,
        "6.00008E+100",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        20,
        Nearest,
        "6.0E+100",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "3",
        100,
        Nearest,
        "6.0000000000000000000000018E+100",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        1,
        Nearest,
        "-4.0E+280",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        20,
        Floor,
        "-3.75f04E+280",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        20,
        Ceiling,
        "-3.75fE+280",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        20,
        Down,
        "-3.75fE+280",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        20,
        Up,
        "-3.75f04E+280",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        20,
        Nearest,
        "-3.75fE+280",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "10",
        100,
        Nearest,
        "-3.75f0000000000000000000028E+280",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        1,
        Nearest,
        "-2.0E+27157",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        20,
        Floor,
        "-2.a2a78E+27157",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        20,
        Ceiling,
        "-2.a2a74E+27157",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        20,
        Down,
        "-2.a2a74E+27157",
        Greater,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        20,
        Up,
        "-2.a2a78E+27157",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        20,
        Nearest,
        "-2.a2a78E+27157",
        Less,
    );
    test(
        "1/1267650600228229401496703205377",
        "1000",
        100,
        Nearest,
        "-2.a2a773338969b740de6e2bceE+27157",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        1,
        Nearest,
        "4.0E+1",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        20,
        Floor,
        "41.ad2",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        20,
        Ceiling,
        "41.ad28",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        20,
        Down,
        "41.ad2",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        20,
        Up,
        "41.ad28",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        20,
        Nearest,
        "41.ad28",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "0",
        100,
        Nearest,
        "41.ad25a0c6843d50eb8b3f7e6",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        1,
        Nearest,
        "2.0E-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        20,
        Floor,
        "2.6078cE-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        20,
        Ceiling,
        "2.6079E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        20,
        Down,
        "2.6078cE-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        20,
        Up,
        "2.6079E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        20,
        Nearest,
        "2.6079E-24",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "1",
        100,
        Nearest,
        "2.6078e7dfa0ceb1ba1c4cad0bE-24",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        1,
        Nearest,
        "-4.0E-48",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        20,
        Floor,
        "-5.a63fE-48",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        20,
        Ceiling,
        "-5.a63e8E-48",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        20,
        Down,
        "-5.a63e8E-48",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        20,
        Up,
        "-5.a63fE-48",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        20,
        Nearest,
        "-5.a63e8E-48",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "2",
        100,
        Nearest,
        "-5.a63e86806f81e58936c144318E-48",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        1,
        Nearest,
        "2.0E-71",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        20,
        Floor,
        "1.adafeE-71",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        20,
        Ceiling,
        "1.adbE-71",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        20,
        Down,
        "1.adafeE-71",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        20,
        Up,
        "1.adbE-71",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        20,
        Nearest,
        "1.adbE-71",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "3",
        100,
        Nearest,
        "1.adaff1563baa935ebeff3c58E-71",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        1,
        Nearest,
        "-8.0E-233",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        20,
        Floor,
        "-7.c776E-233",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        20,
        Ceiling,
        "-7.c7758E-233",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        20,
        Down,
        "-7.c7758E-233",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        20,
        Up,
        "-7.c776E-233",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        20,
        Nearest,
        "-7.c7758E-233",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10",
        100,
        Nearest,
        "-7.c775a97917a708c2a98c09b48E-233",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        1,
        Nearest,
        "-1.0E-21558",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        20,
        Floor,
        "-1.650cE-21558",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        20,
        Ceiling,
        "-1.650beE-21558",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        20,
        Down,
        "-1.650beE-21558",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        20,
        Up,
        "-1.650cE-21558",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        20,
        Nearest,
        "-1.650cE-21558",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "1000",
        100,
        Nearest,
        "-1.650bf37509273e00c6297b9ecE-21558",
        Greater,
    );
}

// The arguments of the tests that panic
fn x() -> BigExponentFloat {
    BigExponentFloat::from_str("1.5").unwrap()
}

fn q() -> Rational {
    Rational::from_signeds(1, 3)
}

fn n() -> Natural {
    Natural::from(3u32)
}

#[test]
#[should_panic]
fn polygamma_prec_round_fail_1() {
    x().polygamma_prec_round(n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_prec_round_fail_2() {
    x().polygamma_prec_round(n(), 2, Exact);
}

#[test]
#[should_panic]
fn polygamma_prec_round_val_ref_fail_1() {
    x().polygamma_prec_round_val_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_prec_round_val_ref_fail_2() {
    x().polygamma_prec_round_val_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn polygamma_prec_round_ref_val_fail_1() {
    x().polygamma_prec_round_ref_val(n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_prec_round_ref_val_fail_2() {
    x().polygamma_prec_round_ref_val(n(), 2, Exact);
}

#[test]
#[should_panic]
fn polygamma_prec_round_ref_ref_fail_1() {
    x().polygamma_prec_round_ref_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_prec_round_ref_ref_fail_2() {
    x().polygamma_prec_round_ref_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn polygamma_prec_round_assign_fail_1() {
    let mut x = x();
    x.polygamma_prec_round_assign(n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_prec_round_assign_fail_2() {
    let mut x = x();
    x.polygamma_prec_round_assign(n(), 2, Exact);
}

#[test]
#[should_panic]
fn polygamma_prec_round_assign_ref_fail_1() {
    let mut x = x();
    x.polygamma_prec_round_assign_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_prec_round_assign_ref_fail_2() {
    let mut x = x();
    x.polygamma_prec_round_assign_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn polygamma_prec_fail_1() {
    x().polygamma_prec(n(), 0);
}

#[test]
#[should_panic]
fn polygamma_prec_val_ref_fail_1() {
    x().polygamma_prec_val_ref(&n(), 0);
}

#[test]
#[should_panic]
fn polygamma_prec_ref_val_fail_1() {
    x().polygamma_prec_ref_val(n(), 0);
}

#[test]
#[should_panic]
fn polygamma_prec_ref_ref_fail_1() {
    x().polygamma_prec_ref_ref(&n(), 0);
}

#[test]
#[should_panic]
fn polygamma_prec_assign_fail_1() {
    let mut x = x();
    x.polygamma_prec_assign(n(), 0);
}

#[test]
#[should_panic]
fn polygamma_prec_assign_ref_fail_1() {
    let mut x = x();
    x.polygamma_prec_assign_ref(&n(), 0);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_fail_1() {
    BigExponentFloat::polygamma_rational_prec_round(q(), n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_fail_2() {
    BigExponentFloat::polygamma_rational_prec_round(q(), n(), 20, Exact);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_val_ref_fail_1() {
    BigExponentFloat::polygamma_rational_prec_round_val_ref(q(), &n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_val_ref_fail_2() {
    BigExponentFloat::polygamma_rational_prec_round_val_ref(q(), &n(), 20, Exact);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_ref_val_fail_1() {
    BigExponentFloat::polygamma_rational_prec_round_ref_val(&q(), n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_ref_val_fail_2() {
    BigExponentFloat::polygamma_rational_prec_round_ref_val(&q(), n(), 20, Exact);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_ref_ref_fail_1() {
    BigExponentFloat::polygamma_rational_prec_round_ref_ref(&q(), &n(), 0, Floor);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_round_ref_ref_fail_2() {
    BigExponentFloat::polygamma_rational_prec_round_ref_ref(&q(), &n(), 20, Exact);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_fail_1() {
    BigExponentFloat::polygamma_rational_prec(q(), n(), 0);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_val_ref_fail_1() {
    BigExponentFloat::polygamma_rational_prec_val_ref(q(), &n(), 0);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_ref_val_fail_1() {
    BigExponentFloat::polygamma_rational_prec_ref_val(&q(), n(), 0);
}

#[test]
#[should_panic]
fn polygamma_rational_prec_ref_ref_fail_1() {
    BigExponentFloat::polygamma_rational_prec_ref_ref(&q(), &n(), 0);
}

#[test]
fn polygamma_prec_properties() {
    big_exponent_float_natural_pochhammer_prec_gen().test_properties(|(x, n, prec)| {
        let (y, o) = polygamma_prec_all(x.clone(), n.clone(), prec);
        let (y_alt, o_alt) = x.polygamma_prec_round(n, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn polygamma_rational_prec_properties() {
    rational_natural_pochhammer_prec_gen().test_properties(|(x, n, prec)| {
        let (y, o) = polygamma_rational_prec_all(x.clone(), n.clone(), prec);
        let (y_alt, o_alt) = BigExponentFloat::polygamma_rational_prec_round(x, n, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn polygamma_prec_round_properties() {
    big_exponent_float_natural_polygamma_prec_and_rm_gen().test_properties(|(x, n, prec, rm)| {
        let (y, o) = polygamma_prec_round_all(x.clone(), n.clone(), prec, rm);
        if rm != Exact && o != Equal {
            // Rounding in one direction twice is rounding once.
            if rm != Nearest {
                let (z, o_z) = polygamma_prec_round_all(x.clone(), n.clone(), prec + 16, rm);
                assert_eq!(z.round_to_prec_round(prec, rm).0, y);
                assert_eq!(o_z, o);
            }
        }
        if x.is_finite() && x.get_exponent().is_none_or(|e| (-500..=500).contains(e)) {
            let (y_alt, o_alt) = BigExponentFloat::polygamma_rational_prec_round(
                Rational::try_from(&x).unwrap(),
                n,
                prec,
                rm,
            );
            assert_eq!(
                ComparableBigExponentFloatRef(&y_alt),
                ComparableBigExponentFloatRef(&y)
            );
            assert_eq!(o_alt, o);
        }
    });
}

// |a - b| is at most 2^-(prec - 10) times `size`.
fn assert_close(a: &BigExponentFloat, b: &BigExponentFloat, size: &BigExponentFloat, prec: u64) {
    assert!(a.sub_prec_ref_ref(b, 20).0.abs() <= size.abs() >> (prec - 10));
}

// The recurrence and the duplication formula determine the functions, and they aren't used to
// compute them.
fn check_identities(x: &Rational, n: u64, prec: u64) {
    let n_natural = Natural::from(n);
    let is_pole = |x: &Rational| *x <= 0u32 && x.is_integer();
    let polygamma =
        |x: &Rational| BigExponentFloat::polygamma_rational_prec_ref_ref(x, &n_natural, prec).0;
    let [x_plus_1, x_plus_half] =
        [Rational::ONE, Rational::ONE_HALF].map(|increment| x + increment);
    if is_pole(x) || is_pole(&x_plus_1) || is_pole(&x_plus_half) {
        return;
    }
    let y = polygamma(x);

    // - psi_n(x + 1) - psi_n(x) = (-1)^n * n! / x^(n + 1)
    let z = polygamma(&x_plus_1);
    let mut term = Rational::from(Natural::factorial(n)) / x.pow(n + 1);
    if n.odd() {
        term.neg_assign();
    }
    let size = (&y).abs() + (&z).abs();
    assert_close(
        &(z - &y),
        &BigExponentFloat::from_rational_prec(term, prec).0,
        &size,
        prec,
    );

    // - 2^(n + 1) * psi_n(2x) = psi_n(x) + psi_n(x + 1/2)
    let z = polygamma(&x_plus_half);
    let size = (&y).abs() + (&z).abs();
    assert_close(&(y + z), &(polygamma(&(x << 1u32)) << (n + 1)), &size, prec);
}

#[test]
fn polygamma_rational_prec_round_properties() {
    rational_natural_polygamma_prec_and_rm_gen().test_properties(|(x, n, prec, rm)| {
        let (y, o) = polygamma_rational_prec_round_all(x.clone(), n.clone(), prec, rm);
        if let Ok(x) = BigExponentFloat::try_from(&x) {
            let (y_alt, o_alt) = x.polygamma_prec_round_ref_ref(&n, prec, rm);
            assert_eq!(
                ComparableBigExponentFloatRef(&y_alt),
                ComparableBigExponentFloatRef(&y)
            );
            assert_eq!(o_alt, o);
        }
        if let Ok(n) = u64::try_from(&n)
            && n > 0
            && n <= 200
        {
            check_identities(&x, n, prec + 50);
        }
    });
}

// The enclosure contains the value. It is narrow if nothing cancels.
fn check_bracket(x: &Rational, n: &Natural, w: u64) {
    let (lo, hi) = polygamma_rational_bracket(x, n, w).unwrap();
    let floor = BigExponentFloat::polygamma_rational_prec_round_ref_ref(x, n, w + 200, Floor).0;
    let ceiling = BigExponentFloat::polygamma_rational_prec_round_ref_ref(x, n, w + 200, Ceiling).0;
    assert!(lo <= floor);
    assert!(hi >= ceiling);
    if *x > 0u32 || n.odd() {
        assert!(hi.sub_prec_ref_ref(&lo, 10).0 <= (&floor).abs() >> (w - 10));
    }
    if let Ok(x) = BigExponentFloat::try_from(x) {
        let (lo, hi) = polygamma_bracket(&x, n, w).unwrap();
        assert!(lo <= floor);
        assert!(hi >= ceiling);
    }
}

#[test]
fn test_polygamma_bracket() {
    for x in [
        "1",
        "1/3",
        "7/2",
        "100/3",
        "1000000/3",
        "-1/3",
        "-22/7",
        "-5/2",
        "-1000001/3",
        "1/100000000000000000000",
    ] {
        let x = Rational::from_str(x).unwrap();
        for n in ["1", "2", "3", "10", "31", "100", "1001", "1000000", "100000000000000000000"] {
            let n = Natural::from_str(n).unwrap();
            // At a negative half-integer, `polygamma_prec_round` avoids the cancellation if n is
            // even.
            if n.even() && x < 0u32 && (&x << 1u32).is_integer() {
                continue;
            }
            for w in (64..150).step_by(7).chain([600]) {
                check_bracket(&x, &n, w);
            }
        }
    }
}

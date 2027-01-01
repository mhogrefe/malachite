// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::pochhammer::pochhammer_bracket;
use malachite_float::test_util::generators::*;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn pochhammer_prec_round_all(
    x: BigExponentFloat,
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = x.pochhammer_prec_round_ref_ref(&n, prec, rm);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.pochhammer_prec_round_assign(n.clone(), prec, rm);
    let mut y_2 = x.clone();
    let o_2 = y_2.pochhammer_prec_round_assign_ref(&n, prec, rm);
    for (y_alt, o_alt) in [
        x.clone().pochhammer_prec_round(n.clone(), prec, rm),
        x.clone().pochhammer_prec_round_val_ref(&n, prec, rm),
        x.pochhammer_prec_round_ref_val(n.clone(), prec, rm),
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
fn pochhammer_prec_all(x: BigExponentFloat, n: Natural, prec: u64) -> (BigExponentFloat, Ordering) {
    let (y, o) = x.pochhammer_prec_ref_ref(&n, prec);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.pochhammer_prec_assign(n.clone(), prec);
    let mut y_2 = x.clone();
    let o_2 = y_2.pochhammer_prec_assign_ref(&n, prec);
    for (y_alt, o_alt) in [
        x.clone().pochhammer_prec(n.clone(), prec),
        x.clone().pochhammer_prec_val_ref(&n, prec),
        x.pochhammer_prec_ref_val(n.clone(), prec),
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
fn pochhammer_rational_prec_round_all(
    x: Rational,
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::pochhammer_rational_prec_round_ref_ref(&x, &n, prec, rm);
    assert!(y.is_valid());
    for (y_alt, o_alt) in [
        BigExponentFloat::pochhammer_rational_prec_round(x.clone(), n.clone(), prec, rm),
        BigExponentFloat::pochhammer_rational_prec_round_val_ref(x.clone(), &n, prec, rm),
        BigExponentFloat::pochhammer_rational_prec_round_ref_val(&x, n.clone(), prec, rm),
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
fn pochhammer_rational_prec_all(
    x: Rational,
    n: Natural,
    prec: u64,
) -> (BigExponentFloat, Ordering) {
    let (y, o) = BigExponentFloat::pochhammer_rational_prec_ref_ref(&x, &n, prec);
    assert!(y.is_valid());
    for (y_alt, o_alt) in [
        BigExponentFloat::pochhammer_rational_prec(x.clone(), n.clone(), prec),
        BigExponentFloat::pochhammer_rational_prec_val_ref(x.clone(), &n, prec),
        BigExponentFloat::pochhammer_rational_prec_ref_val(&x, n.clone(), prec),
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
fn test_pochhammer_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = pochhammer_prec_round_all(x.clone(), n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_pochhammer",
            "({:#x}).pochhammer_prec_round({t}, {prec}, {rm}) = ({:#x}, {o:?})",
            x,
            y
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - the exact product is computed
    test("1.0", "1", 1, Nearest, "1.0", Equal);
    test("1.0", "1", 20, Floor, "1.0", Equal);
    test("1.0", "1", 20, Ceiling, "1.0", Equal);
    test("1.0", "1", 20, Down, "1.0", Equal);
    test("1.0", "1", 20, Up, "1.0", Equal);
    test("1.0", "1", 20, Nearest, "1.0", Equal);
    test("1.0", "1", 100, Nearest, "1.0", Equal);
    test("1.0", "2", 1, Nearest, "2.0", Equal);
    test("1.0", "2", 20, Floor, "2.0", Equal);
    test("1.0", "2", 20, Ceiling, "2.0", Equal);
    test("1.0", "2", 20, Down, "2.0", Equal);
    test("1.0", "2", 20, Up, "2.0", Equal);
    test("1.0", "2", 20, Nearest, "2.0", Equal);
    test("1.0", "2", 100, Nearest, "2.0", Equal);
    test("1.0", "10", 1, Nearest, "4.0E+5", Greater);
    test("1.0", "10", 20, Floor, "3.75fE+5", Equal);
    test("1.0", "10", 20, Ceiling, "3.75fE+5", Equal);
    test("1.0", "10", 20, Down, "3.75fE+5", Equal);
    test("1.0", "10", 20, Up, "3.75fE+5", Equal);
    test("1.0", "10", 20, Nearest, "3.75fE+5", Equal);
    test("1.0", "10", 100, Nearest, "3.75fE+5", Equal);
    test("1.0", "30", 1, Nearest, "1.0E+27", Greater);
    test("1.0", "30", 20, Floor, "d.13f6E+26", Less);
    test("1.0", "30", 20, Ceiling, "d.13f7E+26", Greater);
    test("1.0", "30", 20, Down, "d.13f6E+26", Less);
    test("1.0", "30", 20, Up, "d.13f7E+26", Greater);
    test("1.0", "30", 20, Nearest, "d.13f6E+26", Less);
    test(
        "1.0",
        "30",
        100,
        Nearest,
        "d.13f6370f96865df5dd54E+26",
        Equal,
    );
    test("0.8", "3", 1, Nearest, "2.0", Greater);
    test("0.8", "3", 20, Floor, "1.e", Equal);
    test("0.8", "3", 20, Ceiling, "1.e", Equal);
    test("0.8", "3", 20, Down, "1.e", Equal);
    test("0.8", "3", 20, Up, "1.e", Equal);
    test("0.8", "3", 20, Nearest, "1.e", Equal);
    test("0.8", "3", 100, Nearest, "1.e", Equal);
    test("1.8", "10", 1, Nearest, "1.0E+6", Greater);
    test("1.8", "10", 20, Floor, "c.ce17E+5", Less);
    test("1.8", "10", 20, Ceiling, "c.ce18E+5", Greater);
    test("1.8", "10", 20, Down, "c.ce17E+5", Less);
    test("1.8", "10", 20, Up, "c.ce18E+5", Greater);
    test("1.8", "10", 20, Nearest, "c.ce17E+5", Less);
    test("1.8", "10", 100, Nearest, "cce175.1bc", Equal);
    test("3.243f6a8885a30", "10", 1, Nearest, "1.0E+7", Less);
    test("3.243f6a8885a30", "10", 20, Floor, "1.1dba2E+7", Less);
    test("3.243f6a8885a30", "10", 20, Ceiling, "1.1dba4E+7", Greater);
    test("3.243f6a8885a30", "10", 20, Down, "1.1dba2E+7", Less);
    test("3.243f6a8885a30", "10", 20, Up, "1.1dba4E+7", Greater);
    test("3.243f6a8885a30", "10", 20, Nearest, "1.1dba2E+7", Less);
    test(
        "3.243f6a8885a30",
        "10",
        100,
        Nearest,
        "11dba22c.5db8cf1960888224ee",
        Less,
    );
    test("-0.8", "1", 1, Nearest, "-0.8", Equal);
    test("-0.8", "1", 20, Floor, "-0.8", Equal);
    test("-0.8", "1", 20, Ceiling, "-0.8", Equal);
    test("-0.8", "1", 20, Down, "-0.8", Equal);
    test("-0.8", "1", 20, Up, "-0.8", Equal);
    test("-0.8", "1", 20, Nearest, "-0.8", Equal);
    test("-0.8", "1", 100, Nearest, "-0.8", Equal);
    test("-0.8", "2", 1, Nearest, "-0.4", Equal);
    test("-0.8", "2", 20, Floor, "-0.4", Equal);
    test("-0.8", "2", 20, Ceiling, "-0.4", Equal);
    test("-0.8", "2", 20, Down, "-0.4", Equal);
    test("-0.8", "2", 20, Up, "-0.4", Equal);
    test("-0.8", "2", 20, Nearest, "-0.4", Equal);
    test("-0.8", "2", 100, Nearest, "-0.4", Equal);
    test("-2.8", "4", 1, Nearest, "-1.0", Less);
    test("-2.8", "4", 20, Floor, "-0.f", Equal);
    test("-2.8", "4", 20, Ceiling, "-0.f", Equal);
    test("-2.8", "4", 20, Down, "-0.f", Equal);
    test("-2.8", "4", 20, Up, "-0.f", Equal);
    test("-2.8", "4", 20, Nearest, "-0.f", Equal);
    test("-2.8", "4", 100, Nearest, "-0.f", Equal);
    test("-3.4", "10", 1, Nearest, "4.0E+2", Greater);
    test("-3.4", "10", 20, Floor, "34c.c6", Less);
    test("-3.4", "10", 20, Ceiling, "34c.c64", Greater);
    test("-3.4", "10", 20, Down, "34c.c6", Less);
    test("-3.4", "10", 20, Up, "34c.c64", Greater);
    test("-3.4", "10", 20, Nearest, "34c.c64", Greater);
    test("-3.4", "10", 100, Nearest, "34c.c6305", Equal);
    test("-5.0", "3", 1, Nearest, "-4.0E+1", Less);
    test("-5.0", "3", 20, Floor, "-3c.0", Equal);
    test("-5.0", "3", 20, Ceiling, "-3c.0", Equal);
    test("-5.0", "3", 20, Down, "-3c.0", Equal);
    test("-5.0", "3", 20, Up, "-3c.0", Equal);
    test("-5.0", "3", 20, Nearest, "-3c.0", Equal);
    test("-5.0", "3", 100, Nearest, "-3c.0", Equal);
    test("-5.0", "5", 1, Nearest, "-8.0E+1", Less);
    test("-5.0", "5", 20, Floor, "-78.0", Equal);
    test("-5.0", "5", 20, Ceiling, "-78.0", Equal);
    test("-5.0", "5", 20, Down, "-78.0", Equal);
    test("-5.0", "5", 20, Up, "-78.0", Equal);
    test("-5.0", "5", 20, Nearest, "-78.0", Equal);
    test("-5.0", "5", 100, Nearest, "-78.0", Equal);
    test("0.199999999999a", "7", 1, Nearest, "4.0E+1", Less);
    test("0.199999999999a", "7", 20, Floor, "5b.56d8", Less);
    test("0.199999999999a", "7", 20, Ceiling, "5b.56e", Greater);
    test("0.199999999999a", "7", 20, Down, "5b.56d8", Less);
    test("0.199999999999a", "7", 20, Up, "5b.56e", Greater);
    test("0.199999999999a", "7", 20, Nearest, "5b.56d8", Less);
    test(
        "0.199999999999a",
        "7",
        100,
        Nearest,
        "5b.56da7886fa76c1adf78a0fb8",
        Less,
    );
    // - the exact product would be expensive; the factors are positive, negative, or both
    test("0.555555555555554", "1000", 20, Floor, "2.84a1E+2130", Less);
    test(
        "0.555555555555554",
        "1000",
        20,
        Ceiling,
        "2.84a14E+2130",
        Greater,
    );
    test(
        "0.555555555555554",
        "1000",
        20,
        Nearest,
        "2.84a14E+2130",
        Greater,
    );
    test("1.0", "20000", 20, Floor, "1.c2cfeE+64227", Less);
    test("1.0", "20000", 20, Ceiling, "1.c2dE+64227", Greater);
    test("1.0", "20000", 20, Nearest, "1.c2dE+64227", Greater);
    test(
        "-0.555555555555554",
        "1000",
        20,
        Floor,
        "-4.40a18E+2128",
        Less,
    );
    test(
        "-0.555555555555554",
        "1000",
        20,
        Ceiling,
        "-4.40a1E+2128",
        Greater,
    );
    test(
        "-0.555555555555554",
        "1000",
        20,
        Nearest,
        "-4.40a1E+2128",
        Greater,
    );
    test(
        "-7d0.555555555555554",
        "1000",
        20,
        Floor,
        "f.2963E+2630",
        Less,
    );
    test(
        "-7d0.555555555555554",
        "1000",
        20,
        Ceiling,
        "f.2964E+2630",
        Greater,
    );
    test(
        "-7d0.555555555555554",
        "1000",
        20,
        Nearest,
        "f.2963E+2630",
        Less,
    );
    test(
        "-100.555555555555554",
        "1000",
        20,
        Floor,
        "-3.ddfecE+1925",
        Less,
    );
    test(
        "-100.555555555555554",
        "1000",
        20,
        Ceiling,
        "-3.ddfe8E+1925",
        Greater,
    );
    test(
        "-100.555555555555554",
        "1000",
        20,
        Nearest,
        "-3.ddfe8E+1925",
        Greater,
    );
    test("3.0", "1000000", 20, Floor, "c.d842E+4622230", Less);
    test("3.0", "1000000", 20, Ceiling, "c.d843E+4622230", Greater);
    test("3.0", "1000000", 20, Nearest, "c.d843E+4622230", Greater);
    test("-1000000.8", "1000000", 20, Floor, "d.a968E+5989030", Less);
    test(
        "-1000000.8",
        "1000000",
        20,
        Ceiling,
        "d.a969E+5989030",
        Greater,
    );
    test(
        "-1000000.8",
        "1000000",
        20,
        Nearest,
        "d.a969E+5989030",
        Greater,
    );
    test(
        "-1000000.8",
        "10000000",
        20,
        Floor,
        "5.3cbaE+58608969",
        Less,
    );
    test(
        "-1000000.8",
        "10000000",
        20,
        Ceiling,
        "5.3cba8E+58608969",
        Greater,
    );
    test(
        "-1000000.8",
        "10000000",
        20,
        Nearest,
        "5.3cbaE+58608969",
        Less,
    );
    test(
        "0.4",
        "1000000000000000000000000000000",
        20,
        Floor,
        "5.27e38E+24553786951432976757187414550913",
        Less,
    );
    test(
        "0.4",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "5.27e4E+24553786951432976757187414550913",
        Greater,
    );
    test(
        "0.4",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "5.27e4E+24553786951432976757187414550913",
        Greater,
    );
    test(
        "-3.4",
        "1000000000000000000000000000000",
        20,
        Floor,
        "1.3fcbE+24553786951432976757187414550827",
        Less,
    );
    test(
        "-3.4",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "1.3fcb2E+24553786951432976757187414550827",
        Greater,
    );
    test(
        "-3.4",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "1.3fcb2E+24553786951432976757187414550827",
        Greater,
    );
}

#[test]
fn test_pochhammer_special() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = pochhammer_prec_round_all(x.clone(), n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_pochhammer",
            "({:#x}).pochhammer_prec_round({t}, {prec}, {rm}) = ({:#x}, {o:?})",
            x,
            y
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("NaN", "0", 10, Nearest, "NaN", Equal);
    test("NaN", "1", 10, Nearest, "NaN", Equal);
    test("NaN", "2", 10, Nearest, "NaN", Equal);
    test("NaN", "3", 10, Nearest, "NaN", Equal);
    test("NaN", "4", 10, Nearest, "NaN", Equal);
    test("Infinity", "0", 10, Nearest, "1.0", Equal);
    test("Infinity", "1", 10, Nearest, "Infinity", Equal);
    test("Infinity", "2", 10, Nearest, "Infinity", Equal);
    test("Infinity", "3", 10, Nearest, "Infinity", Equal);
    test("Infinity", "4", 10, Nearest, "Infinity", Equal);
    test("-Infinity", "0", 10, Nearest, "1.0", Equal);
    test("-Infinity", "1", 10, Nearest, "-Infinity", Equal);
    test("-Infinity", "2", 10, Nearest, "Infinity", Equal);
    test("-Infinity", "3", 10, Nearest, "-Infinity", Equal);
    test("-Infinity", "4", 10, Nearest, "Infinity", Equal);
    test("0.0", "0", 10, Nearest, "1.0", Equal);
    test("0.0", "1", 10, Nearest, "0.0", Equal);
    test("0.0", "2", 10, Nearest, "0.0", Equal);
    test("0.0", "3", 10, Nearest, "0.0", Equal);
    test("0.0", "4", 10, Nearest, "0.0", Equal);
    test("1.0", "0", 10, Nearest, "1.0", Equal);
    test("1.0", "1", 10, Nearest, "1.0", Equal);
    test("1.0", "2", 10, Nearest, "2.0", Equal);
    test("1.0", "3", 10, Nearest, "6.0", Equal);
    test("1.0", "4", 10, Nearest, "18.0", Equal);
    test("-1.0", "0", 10, Nearest, "1.0", Equal);
    test("-1.0", "1", 10, Nearest, "-1.0", Equal);
    test("-1.0", "2", 10, Nearest, "0.0", Equal);
    test("-1.0", "3", 10, Nearest, "0.0", Equal);
    test("-1.0", "4", 10, Nearest, "0.0", Equal);
    test("-2.0", "0", 10, Nearest, "1.0", Equal);
    test("-2.0", "1", 10, Nearest, "-2.0", Equal);
    test("-2.0", "2", 10, Nearest, "2.0", Equal);
    test("-2.0", "3", 10, Nearest, "0.0", Equal);
    test("-2.0", "4", 10, Nearest, "0.0", Equal);
    test("-3.0", "0", 10, Nearest, "1.0", Equal);
    test("-3.0", "1", 10, Nearest, "-3.0", Equal);
    test("-3.0", "2", 10, Nearest, "6.0", Equal);
    test("-3.0", "3", 10, Nearest, "-6.0", Equal);
    test("-3.0", "4", 10, Nearest, "0.0", Equal);
    test("0.8", "0", 10, Nearest, "1.0", Equal);
    test("0.8", "1", 10, Nearest, "0.8", Equal);
    test("0.8", "2", 10, Nearest, "0.c", Equal);
    test("0.8", "3", 10, Nearest, "1.e", Equal);
    test("0.8", "4", 10, Nearest, "6.9", Equal);
    test("-0.8", "0", 10, Nearest, "1.0", Equal);
    test("-0.8", "1", 10, Nearest, "-0.8", Equal);
    test("-0.8", "2", 10, Nearest, "-0.4", Equal);
    test("-0.8", "3", 10, Nearest, "-0.6", Equal);
    test("-0.8", "4", 10, Nearest, "-0.f", Equal);
}

// Results that are extremely close to a number with few bits, and very large arguments
#[test]
fn test_pochhammer_extreme() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = pochhammer_prec_round_all(x, n, prec, rm);
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - x is tiny
    test("1.0E-200000000", "2", 20, Floor, "1.0E-200000000", Less);
    test(
        "1.0E-200000000",
        "2",
        20,
        Ceiling,
        "1.00002E-200000000",
        Greater,
    );
    test("1.0E-200000000", "2", 20, Nearest, "1.0E-200000000", Less);
    test("1.0E-200000000", "5", 20, Floor, "1.8E-199999999", Less);
    test(
        "1.0E-200000000",
        "5",
        20,
        Ceiling,
        "1.80002E-199999999",
        Greater,
    );
    test("1.0E-200000000", "5", 20, Nearest, "1.8E-199999999", Less);
    test("-1.0E-200000000", "5", 20, Floor, "-1.8E-199999999", Less);
    test(
        "-1.0E-200000000",
        "5",
        20,
        Ceiling,
        "-1.7fffeE-199999999",
        Greater,
    );
    test("-1.0E-200000000", "5", 20, Nearest, "-1.8E-199999999", Less);
    test("3.0E-1000", "3", 20, Floor, "6.0E-1000", Less);
    test("3.0E-1000", "3", 20, Ceiling, "6.00008E-1000", Greater);
    test("3.0E-1000", "3", 20, Nearest, "6.0E-1000", Less);
    test("-1.0E-1000", "40", 20, Floor, "-3.92ac4E-962", Less);
    test("-1.0E-1000", "40", 20, Ceiling, "-3.92acE-962", Greater);
    test("-1.0E-1000", "40", 20, Nearest, "-3.92ac4E-962", Less);
    test("1.0E-1000", "84", 20, Floor, "3.baf64E-897", Less);
    test("1.0E-1000", "84", 20, Ceiling, "3.baf68E-897", Greater);
    test("1.0E-1000", "84", 20, Nearest, "3.baf68E-897", Greater);
    test("1.0E-1000", "85", 20, Floor, "1.3958cE-895", Less);
    test("1.0E-1000", "85", 20, Ceiling, "1.3958eE-895", Greater);
    test("1.0E-1000", "85", 20, Nearest, "1.3958eE-895", Greater);
    test("1.0E-1000", "1000000", 20, Floor, "1.d9e3E+4621216", Less);
    test(
        "1.0E-1000",
        "1000000",
        20,
        Ceiling,
        "1.d9e32E+4621216",
        Greater,
    );
    test("1.0E-1000", "1000000", 20, Nearest, "1.d9e3E+4621216", Less);
    test(
        "-1.0E-200000000",
        "1000000",
        20,
        Floor,
        "-1.d9e32E-195377784",
        Less,
    );
    test(
        "-1.0E-200000000",
        "1000000",
        20,
        Ceiling,
        "-1.d9e3E-195377784",
        Greater,
    );
    test(
        "-1.0E-200000000",
        "1000000",
        20,
        Nearest,
        "-1.d9e3E-195377784",
        Greater,
    );
    test("-1.8E-1000", "1", 20, Floor, "-1.8E-1000", Equal);
    test("-1.8E-1000", "1", 20, Ceiling, "-1.8E-1000", Equal);
    test("-1.8E-1000", "1", 20, Nearest, "-1.8E-1000", Equal);
    // - x is huge
    test("1.0E+100000000", "2", 20, Floor, "1.0E+200000000", Less);
    test(
        "1.0E+100000000",
        "2",
        20,
        Ceiling,
        "1.00002E+200000000",
        Greater,
    );
    test("1.0E+100000000", "2", 20, Nearest, "1.0E+200000000", Less);
    test("-1.0E+100000000", "2", 20, Floor, "f.ffffE+199999999", Less);
    test(
        "-1.0E+100000000",
        "2",
        20,
        Ceiling,
        "1.0E+200000000",
        Greater,
    );
    test(
        "-1.0E+100000000",
        "2",
        20,
        Nearest,
        "1.0E+200000000",
        Greater,
    );
    test("-1.0E+100000000", "1", 20, Floor, "-1.0E+100000000", Equal);
    test(
        "-1.0E+100000000",
        "1",
        20,
        Ceiling,
        "-1.0E+100000000",
        Equal,
    );
    test(
        "-1.0E+100000000",
        "1",
        20,
        Nearest,
        "-1.0E+100000000",
        Equal,
    );
    test("3.0E+20000000", "5", 20, Floor, "f.3E+100000001", Less);
    test(
        "3.0E+20000000",
        "5",
        20,
        Ceiling,
        "f.3001E+100000001",
        Greater,
    );
    test("3.0E+20000000", "5", 20, Nearest, "f.3E+100000001", Less);
    test("3.0E+1000000", "100", 20, Floor, "5.a465E+100000039", Less);
    test(
        "3.0E+1000000",
        "100",
        20,
        Ceiling,
        "5.a4658E+100000039",
        Greater,
    );
    test(
        "3.0E+1000000",
        "100",
        20,
        Nearest,
        "5.a465E+100000039",
        Less,
    );
    test(
        "-3.0E+1000000",
        "101",
        20,
        Floor,
        "-1.0ed3E+101000040",
        Less,
    );
    test(
        "-3.0E+1000000",
        "101",
        20,
        Ceiling,
        "-1.0ed2eE+101000040",
        Greater,
    );
    test(
        "-3.0E+1000000",
        "101",
        20,
        Nearest,
        "-1.0ed3E+101000040",
        Less,
    );
    test("1.0E+1000", "1000000", 20, Floor, "1.0E+1000000000", Less);
    test(
        "1.0E+1000",
        "1000000",
        20,
        Ceiling,
        "1.00002E+1000000000",
        Greater,
    );
    test("1.0E+1000", "1000000", 20, Nearest, "1.0E+1000000000", Less);
    test("-1.0E+1000", "1000001", 20, Floor, "-1.0E+1000001000", Less);
    test(
        "-1.0E+1000",
        "1000001",
        20,
        Ceiling,
        "-f.ffffE+1000000999",
        Greater,
    );
    test(
        "-1.0E+1000",
        "1000001",
        20,
        Nearest,
        "-1.0E+1000001000",
        Less,
    );
    test("1.8E+20", "1000000", 20, Floor, "5.a8e08E+20146240", Less);
    test(
        "1.8E+20",
        "1000000",
        20,
        Ceiling,
        "5.a8e1E+20146240",
        Greater,
    );
    test(
        "1.8E+20",
        "1000000",
        20,
        Nearest,
        "5.a8e1E+20146240",
        Greater,
    );
    test("-1.8E+20", "1000001", 20, Floor, "-8.7d52E+20146260", Less);
    test(
        "-1.8E+20",
        "1000001",
        20,
        Ceiling,
        "-8.7d51E+20146260",
        Greater,
    );
    test(
        "-1.8E+20",
        "1000001",
        20,
        Nearest,
        "-8.7d51E+20146260",
        Greater,
    );
    test(
        "1.8E+20",
        "1000000000000",
        20,
        Floor,
        "2.efad8E+20146240625180",
        Less,
    );
    test(
        "1.8E+20",
        "1000000000000",
        20,
        Ceiling,
        "2.efadcE+20146240625180",
        Greater,
    );
    test(
        "1.8E+20",
        "1000000000000",
        20,
        Nearest,
        "2.efad8E+20146240625180",
        Less,
    );
    test(
        "1.0E+20",
        "100000000000000000000000000",
        20,
        Floor,
        "8.587eE+2125549792344010924666045072",
        Less,
    );
    test(
        "1.0E+20",
        "100000000000000000000000000",
        20,
        Ceiling,
        "8.587fE+2125549792344010924666045072",
        Greater,
    );
    test(
        "1.0E+20",
        "100000000000000000000000000",
        20,
        Nearest,
        "8.587eE+2125549792344010924666045072",
        Less,
    );
    // - x is close to a negative integer
    test(
        "-0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "2",
        20,
        Floor,
        "-1.0E-400",
        Less,
    );
    test(
        "-0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "2",
        20,
        Ceiling,
        "-f.ffffE-401",
        Greater,
    );
    test(
        "-0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "2",
        20,
        Nearest,
        "-1.0E-400",
        Less,
    );
    test(
        "-0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "3",
        20,
        Floor,
        "-1.0E-400",
        Less,
    );
    test(
        "-0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "3",
        20,
        Ceiling,
        "-f.ffffE-401",
        Greater,
    );
    test(
        "-0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "3",
        20,
        Nearest,
        "-1.0E-400",
        Less,
    );
    test(
        "-1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "3",
        20,
        Floor,
        "f.ffffE-401",
        Less,
    );
    test(
        "-1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "3",
        20,
        Ceiling,
        "1.0E-400",
        Greater,
    );
    test(
        "-1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "3",
        20,
        Nearest,
        "1.0E-400",
        Greater,
    );
    test(
        "-6.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "30",
        20,
        Floor,
        "-4.af9a8E-380",
        Less,
    );
    test(
        "-6.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "30",
        20,
        Ceiling,
        "-4.af9aE-380",
        Greater,
    );
    test(
        "-6.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "30",
        20,
        Nearest,
        "-4.af9a8E-380",
        Less,
    );
    test(
        "-1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "200",
        20,
        Floor,
        "4.4984E-93",
        Less,
    );
    test(
        "-1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "200",
        20,
        Ceiling,
        "4.49848E-93",
        Greater,
    );
    test(
        "-1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "200",
        20,
        Nearest,
        "4.4984E-93",
        Less,
    );
}

#[test]
fn test_pochhammer_very_large_exponent() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let x = BigExponentFloat::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = pochhammer_prec_round_all(x, n, prec, rm);
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "1.0E-10000000000000000000000",
        "5",
        20,
        Floor,
        "1.8E-9999999999999999999999",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "5",
        20,
        Ceiling,
        "1.80002E-9999999999999999999999",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "5",
        20,
        Nearest,
        "1.8E-9999999999999999999999",
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        "5",
        20,
        Floor,
        "-1.8E-9999999999999999999999",
        Less,
    );
    test(
        "-1.0E-10000000000000000000000",
        "5",
        20,
        Ceiling,
        "-1.7fffeE-9999999999999999999999",
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000",
        "5",
        20,
        Nearest,
        "-1.8E-9999999999999999999999",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1000000000000000000000000000000",
        20,
        Floor,
        "9.eadcE+24553786941432976757187414550907",
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "9.eaddE+24553786941432976757187414550907",
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "9.eadcE+24553786941432976757187414550907",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3",
        20,
        Floor,
        "1.0E+30000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "3",
        20,
        Ceiling,
        "1.00002E+30000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "3",
        20,
        Nearest,
        "1.0E+30000000000000000000000",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3",
        20,
        Floor,
        "-1.0E+30000000000000000000000",
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3",
        20,
        Ceiling,
        "-f.ffffE+29999999999999999999999",
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        "3",
        20,
        Nearest,
        "-1.0E+30000000000000000000000",
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "5",
        20,
        Floor,
        "f.3E+50000000000000000000001",
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "5",
        20,
        Ceiling,
        "f.3001E+50000000000000000000001",
        Greater,
    );
    test(
        "3.0E+10000000000000000000000",
        "5",
        20,
        Nearest,
        "f.3E+50000000000000000000001",
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "1000000",
        20,
        Floor,
        "5.a8e08E+10000000000000000000000396240",
        Less,
    );
    test(
        "3.0E+10000000000000000000000",
        "1000000",
        20,
        Ceiling,
        "5.a8e1E+10000000000000000000000396240",
        Greater,
    );
    test(
        "3.0E+10000000000000000000000",
        "1000000",
        20,
        Nearest,
        "5.a8e1E+10000000000000000000000396240",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1000000000000000000000000000000",
        20,
        Floor,
        "1.0E+10000000000000000000000000000000000000000000000000000",
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "1.00002E+10000000000000000000000000000000000000000000000000000",
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "1.0E+10000000000000000000000000000000000000000000000000000",
        Less,
    );
    test(
        "0.8",
        "1000000000000000000000000000000000000000000000000000000000000",
        20,
        Floor,
        "7.2b96E+49468247663088194366214810272090379603615809406830462697287483",
        Less,
    );
    test(
        "0.8",
        "1000000000000000000000000000000000000000000000000000000000000",
        20,
        Ceiling,
        "7.2b968E+49468247663088194366214810272090379603615809406830462697287483",
        Greater,
    );
    test(
        "0.8",
        "1000000000000000000000000000000000000000000000000000000000000",
        20,
        Nearest,
        "7.2b96E+49468247663088194366214810272090379603615809406830462697287483",
        Less,
    );
}

#[test]
fn test_pochhammer_rational_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = pochhammer_rational_prec_round_all(x, n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_pochhammer_rational",
            "BigExponentFloat::pochhammer_rational_prec_round({s}, {t}, {prec}, {rm}) \
            = ({:#x}, {o:?})",
            y
        );
        assert_eq!(y.to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - the exact quotient is computed
    test("1", "5", 1, Nearest, "8.0E+1", Greater);
    test("1", "5", 20, Floor, "78.0", Equal);
    test("1", "5", 20, Ceiling, "78.0", Equal);
    test("1", "5", 20, Down, "78.0", Equal);
    test("1", "5", 20, Up, "78.0", Equal);
    test("1", "5", 20, Nearest, "78.0", Equal);
    test("1", "5", 100, Nearest, "78.0", Equal);
    test("0", "5", 1, Nearest, "0.0", Equal);
    test("0", "5", 20, Floor, "0.0", Equal);
    test("0", "5", 20, Ceiling, "0.0", Equal);
    test("0", "5", 20, Down, "0.0", Equal);
    test("0", "5", 20, Up, "0.0", Equal);
    test("0", "5", 20, Nearest, "0.0", Equal);
    test("0", "5", 100, Nearest, "0.0", Equal);
    test("0", "0", 1, Nearest, "1.0", Equal);
    test("0", "0", 20, Floor, "1.0", Equal);
    test("0", "0", 20, Ceiling, "1.0", Equal);
    test("0", "0", 20, Down, "1.0", Equal);
    test("0", "0", 20, Up, "1.0", Equal);
    test("0", "0", 20, Nearest, "1.0", Equal);
    test("0", "0", 100, Nearest, "1.0", Equal);
    test("-2", "2", 1, Nearest, "2.0", Equal);
    test("-2", "2", 20, Floor, "2.0", Equal);
    test("-2", "2", 20, Ceiling, "2.0", Equal);
    test("-2", "2", 20, Down, "2.0", Equal);
    test("-2", "2", 20, Up, "2.0", Equal);
    test("-2", "2", 20, Nearest, "2.0", Equal);
    test("-2", "2", 100, Nearest, "2.0", Equal);
    test("-2", "3", 1, Nearest, "0.0", Equal);
    test("-2", "3", 20, Floor, "0.0", Equal);
    test("-2", "3", 20, Ceiling, "0.0", Equal);
    test("-2", "3", 20, Down, "0.0", Equal);
    test("-2", "3", 20, Up, "0.0", Equal);
    test("-2", "3", 20, Nearest, "0.0", Equal);
    test("-2", "3", 100, Nearest, "0.0", Equal);
    test("1/3", "0", 1, Nearest, "1.0", Equal);
    test("1/3", "0", 20, Floor, "1.0", Equal);
    test("1/3", "0", 20, Ceiling, "1.0", Equal);
    test("1/3", "0", 20, Down, "1.0", Equal);
    test("1/3", "0", 20, Up, "1.0", Equal);
    test("1/3", "0", 20, Nearest, "1.0", Equal);
    test("1/3", "0", 100, Nearest, "1.0", Equal);
    test("1/3", "1", 1, Nearest, "0.4", Less);
    test("1/3", "1", 20, Floor, "0.55555", Less);
    test("1/3", "1", 20, Ceiling, "0.555558", Greater);
    test("1/3", "1", 20, Down, "0.55555", Less);
    test("1/3", "1", 20, Up, "0.555558", Greater);
    test("1/3", "1", 20, Nearest, "0.555558", Greater);
    test(
        "1/3",
        "1",
        100,
        Nearest,
        "0.55555555555555555555555558",
        Greater,
    );
    test("1/3", "2", 1, Nearest, "0.8", Greater);
    test("1/3", "2", 20, Floor, "0.71c718", Less);
    test("1/3", "2", 20, Ceiling, "0.71c72", Greater);
    test("1/3", "2", 20, Down, "0.71c718", Less);
    test("1/3", "2", 20, Up, "0.71c72", Greater);
    test("1/3", "2", 20, Nearest, "0.71c72", Greater);
    test(
        "1/3",
        "2",
        100,
        Nearest,
        "0.71c71c71c71c71c71c71c71c7",
        Less,
    );
    test("1/3", "10", 1, Nearest, "4.0E+4", Less);
    test("1/3", "10", 20, Floor, "4674f.0", Less);
    test("1/3", "10", 20, Ceiling, "4674f.8", Greater);
    test("1/3", "10", 20, Down, "4674f.0", Less);
    test("1/3", "10", 20, Up, "4674f.8", Greater);
    test("1/3", "10", 20, Nearest, "4674f.0", Less);
    test(
        "1/3",
        "10",
        100,
        Nearest,
        "4674f.3cdf83d5ab58ea1372d28",
        Less,
    );
    test("-1/3", "3", 1, Nearest, "-0.4", Greater);
    test("-1/3", "3", 20, Floor, "-0.5ed098", Less);
    test("-1/3", "3", 20, Ceiling, "-0.5ed09", Greater);
    test("-1/3", "3", 20, Down, "-0.5ed09", Greater);
    test("-1/3", "3", 20, Up, "-0.5ed098", Less);
    test("-1/3", "3", 20, Nearest, "-0.5ed098", Less);
    test(
        "-1/3",
        "3",
        100,
        Nearest,
        "-0.5ed097b425ed097b425ed097b8",
        Less,
    );
    test("-10/3", "10", 1, Nearest, "4.0E+2", Greater);
    test("-10/3", "10", 20, Floor, "3e1.208", Less);
    test("-10/3", "10", 20, Ceiling, "3e1.20c", Greater);
    test("-10/3", "10", 20, Down, "3e1.208", Less);
    test("-10/3", "10", 20, Up, "3e1.20c", Greater);
    test("-10/3", "10", 20, Nearest, "3e1.20c", Greater);
    test(
        "-10/3",
        "10",
        100,
        Nearest,
        "3e1.20b3a8831139772aaa1c9ac",
        Less,
    );
    test("22/7", "30", 1, Nearest, "2.0E+29", Less);
    test("22/7", "30", 20, Floor, "2.462dE+29", Less);
    test("22/7", "30", 20, Ceiling, "2.462d4E+29", Greater);
    test("22/7", "30", 20, Down, "2.462dE+29", Less);
    test("22/7", "30", 20, Up, "2.462d4E+29", Greater);
    test("22/7", "30", 20, Nearest, "2.462dE+29", Less);
    test(
        "22/7",
        "30",
        100,
        Nearest,
        "2.462d03820b8084cb14eaf9ea4E+29",
        Greater,
    );
    test("-100/3", "50", 1, Nearest, "2.0E+41", Less);
    test("-100/3", "50", 20, Floor, "2.b9bfcE+41", Less);
    test("-100/3", "50", 20, Ceiling, "2.b9cE+41", Greater);
    test("-100/3", "50", 20, Down, "2.b9bfcE+41", Less);
    test("-100/3", "50", 20, Up, "2.b9cE+41", Greater);
    test("-100/3", "50", 20, Nearest, "2.b9cE+41", Greater);
    test(
        "-100/3",
        "50",
        100,
        Nearest,
        "2.b9bffa61da2482b57d0d6dedE+41",
        Less,
    );
    test("1/2", "5", 1, Nearest, "2.0E+1", Greater);
    test("1/2", "5", 20, Floor, "1d.88", Equal);
    test("1/2", "5", 20, Ceiling, "1d.88", Equal);
    test("1/2", "5", 20, Down, "1d.88", Equal);
    test("1/2", "5", 20, Up, "1d.88", Equal);
    test("1/2", "5", 20, Nearest, "1d.88", Equal);
    test("1/2", "5", 100, Nearest, "1d.88", Equal);
    test("-7/2", "10", 1, Nearest, "4.0E+2", Less);
    test("-7/2", "10", 20, Floor, "429.e48", Less);
    test("-7/2", "10", 20, Ceiling, "429.e5", Greater);
    test("-7/2", "10", 20, Down, "429.e48", Less);
    test("-7/2", "10", 20, Up, "429.e5", Greater);
    test("-7/2", "10", 20, Nearest, "429.e5", Greater);
    test("-7/2", "10", 100, Nearest, "429.e4c", Equal);
    // - the exact quotient would be expensive
    test("1/3", "10000", 20, Floor, "e.8c8cE+29611", Less);
    test("1/3", "10000", 20, Ceiling, "e.8c8dE+29611", Greater);
    test("1/3", "10000", 20, Nearest, "e.8c8dE+29611", Greater);
    test("-1/3", "10000", 20, Floor, "-5.4ab6E+29609", Less);
    test("-1/3", "10000", 20, Ceiling, "-5.4ab58E+29609", Greater);
    test("-1/3", "10000", 20, Nearest, "-5.4ab6E+29609", Less);
    test("-10000/3", "3000", 20, Floor, "2.3209E+7972", Less);
    test("-10000/3", "3000", 20, Ceiling, "2.32094E+7972", Greater);
    test("-10000/3", "3000", 20, Nearest, "2.32094E+7972", Greater);
    test("-1000000/3", "100000", 20, Floor, "5.67208E+452614", Less);
    test(
        "-1000000/3",
        "100000",
        20,
        Ceiling,
        "5.6721E+452614",
        Greater,
    );
    test("-1000000/3", "100000", 20, Nearest, "5.67208E+452614", Less);
    test(
        "1/3",
        "1000000000000000000000000000000",
        20,
        Floor,
        "8.9e8fE+24553786951432976757187414550915",
        Less,
    );
    test(
        "1/3",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "8.9e9E+24553786951432976757187414550915",
        Greater,
    );
    test(
        "1/3",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "8.9e9E+24553786951432976757187414550915",
        Greater,
    );
    test(
        "-10/3",
        "1000000000000000000000000000000",
        20,
        Floor,
        "1.62666E+24553786951432976757187414550825",
        Less,
    );
    test(
        "-10/3",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "1.62668E+24553786951432976757187414550825",
        Greater,
    );
    test(
        "-10/3",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "1.62666E+24553786951432976757187414550825",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "10000",
        20,
        Floor,
        "2.df768E+236877",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "10000",
        20,
        Ceiling,
        "2.df76cE+236877",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10000",
        20,
        Nearest,
        "2.df76cE+236877",
        Greater,
    );
    test(
        "-100000000000000000000000000000/3",
        "10001",
        20,
        Floor,
        "-1.356dcE+236901",
        Less,
    );
    test(
        "-100000000000000000000000000000/3",
        "10001",
        20,
        Ceiling,
        "-1.356daE+236901",
        Greater,
    );
    test(
        "-100000000000000000000000000000/3",
        "10001",
        20,
        Nearest,
        "-1.356dcE+236901",
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000001",
        "10000",
        20,
        Floor,
        "2.85844E+29576",
        Less,
    );
    test(
        "1/1000000000000000000000000000000000000000001",
        "10000",
        20,
        Ceiling,
        "2.85848E+29576",
        Greater,
    );
    test(
        "1/1000000000000000000000000000000000000000001",
        "10000",
        20,
        Nearest,
        "2.85844E+29576",
        Less,
    );
    test(
        "1267650600228229401496703205376",
        "10000",
        20,
        Floor,
        "1.0E+250000",
        Less,
    );
    test(
        "1267650600228229401496703205376",
        "10000",
        20,
        Ceiling,
        "1.00002E+250000",
        Greater,
    );
    test(
        "1267650600228229401496703205376",
        "10000",
        20,
        Nearest,
        "1.0E+250000",
        Less,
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
fn pochhammer_prec_round_fail_1() {
    x().pochhammer_prec_round(n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_fail_2() {
    x().pochhammer_prec_round(n(), 2, Exact);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_val_ref_fail_1() {
    x().pochhammer_prec_round_val_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_val_ref_fail_2() {
    x().pochhammer_prec_round_val_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_ref_val_fail_1() {
    x().pochhammer_prec_round_ref_val(n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_ref_val_fail_2() {
    x().pochhammer_prec_round_ref_val(n(), 2, Exact);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_ref_ref_fail_1() {
    x().pochhammer_prec_round_ref_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_ref_ref_fail_2() {
    x().pochhammer_prec_round_ref_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_assign_fail_1() {
    let mut x = x();
    x.pochhammer_prec_round_assign(n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_assign_fail_2() {
    let mut x = x();
    x.pochhammer_prec_round_assign(n(), 2, Exact);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_assign_ref_fail_1() {
    let mut x = x();
    x.pochhammer_prec_round_assign_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_prec_round_assign_ref_fail_2() {
    let mut x = x();
    x.pochhammer_prec_round_assign_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn pochhammer_prec_fail_1() {
    x().pochhammer_prec(n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_prec_val_ref_fail_1() {
    x().pochhammer_prec_val_ref(&n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_prec_ref_val_fail_1() {
    x().pochhammer_prec_ref_val(n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_prec_ref_ref_fail_1() {
    x().pochhammer_prec_ref_ref(&n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_prec_assign_fail_1() {
    let mut x = x();
    x.pochhammer_prec_assign(n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_prec_assign_ref_fail_1() {
    let mut x = x();
    x.pochhammer_prec_assign_ref(&n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_round(q(), n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_fail_2() {
    BigExponentFloat::pochhammer_rational_prec_round(q(), n(), 20, Exact);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_val_ref_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_round_val_ref(q(), &n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_val_ref_fail_2() {
    BigExponentFloat::pochhammer_rational_prec_round_val_ref(q(), &n(), 20, Exact);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_ref_val_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_round_ref_val(&q(), n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_ref_val_fail_2() {
    BigExponentFloat::pochhammer_rational_prec_round_ref_val(&q(), n(), 20, Exact);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_ref_ref_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_round_ref_ref(&q(), &n(), 0, Floor);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_round_ref_ref_fail_2() {
    BigExponentFloat::pochhammer_rational_prec_round_ref_ref(&q(), &n(), 20, Exact);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_fail_1() {
    BigExponentFloat::pochhammer_rational_prec(q(), n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_val_ref_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_val_ref(q(), &n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_ref_val_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_ref_val(&q(), n(), 0);
}

#[test]
#[should_panic]
fn pochhammer_rational_prec_ref_ref_fail_1() {
    BigExponentFloat::pochhammer_rational_prec_ref_ref(&q(), &n(), 0);
}

// (x)_n, as a product
fn pochhammer_naive(x: &Rational, n: u64) -> Rational {
    let mut factor = x.clone();
    let mut product = Rational::ONE;
    for _ in 0..n {
        product *= &factor;
        factor += Rational::ONE;
    }
    product
}

// Compares a result with the exact product, if that isn't too large.
fn check_with_product(
    x: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
    y: &BigExponentFloat,
    o: Ordering,
) {
    if let Ok(n) = u64::try_from(n)
        && n <= 200
        && y.is_finite()
    {
        let product = pochhammer_naive(x, n);
        let (y_alt, o_alt) = BigExponentFloat::from_rational_prec_round_ref(&product, prec, rm);
        assert_eq!(y_alt, *y);
        assert_eq!(o_alt, o);
    }
}

#[allow(clippy::needless_pass_by_value)]
#[test]
fn pochhammer_prec_round_properties() {
    big_exponent_float_natural_pochhammer_prec_and_rm_gen().test_properties(|(x, n, prec, rm)| {
        let (y, o) = pochhammer_prec_round_all(x.clone(), n.clone(), prec, rm);
        if x.is_finite() && x.get_exponent().is_none_or(|e| (-500..=500).contains(e)) {
            let q = Rational::try_from(&x).unwrap();
            check_with_product(&q, &n, prec, rm, &y, o);
        }

        // (x)_n = (-1)^n (1 - x - n)_n. It is only checked if 1 - x - n isn't too long.
        if x.is_finite() && x.get_exponent().is_none_or(|e| (-500..=500).contains(e)) {
            let z = BigExponentFloat::ONE - &x - BigExponentFloat::from(&n);
            let (y_alt, o_alt) = if n.even() {
                z.pochhammer_prec_round(n, prec, rm)
            } else {
                let (y, o) = z.pochhammer_prec_round(n, prec, -rm);
                (-y, o.reverse())
            };
            assert_eq!(y_alt, y);
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn pochhammer_prec_properties() {
    big_exponent_float_natural_pochhammer_prec_gen().test_properties(|(x, n, prec)| {
        let (y, o) = pochhammer_prec_all(x.clone(), n.clone(), prec);
        let (y_alt, o_alt) = x.pochhammer_prec_round(n, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_alt),
            ComparableBigExponentFloatRef(&y)
        );
        assert_eq!(o_alt, o);
    });
}

#[test]
fn pochhammer_rational_prec_round_properties() {
    rational_natural_pochhammer_prec_and_rm_gen().test_properties(|(x, n, prec, rm)| {
        let (y, o) = pochhammer_rational_prec_round_all(x.clone(), n.clone(), prec, rm);
        check_with_product(&x, &n, prec, rm, &y, o);
        if let Ok(x) = BigExponentFloat::try_from(&x) {
            let (y_alt, o_alt) = x.pochhammer_prec_round(n, prec, rm);
            assert_eq!(y_alt, y);
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn pochhammer_rational_prec_properties() {
    rational_natural_pochhammer_prec_gen().test_properties(|(x, n, prec)| {
        let (y, o) = pochhammer_rational_prec_all(x.clone(), n.clone(), prec);
        let (y_alt, o_alt) = BigExponentFloat::pochhammer_rational_prec_round(x, n, prec, Nearest);
        assert_eq!(y_alt, y);
        assert_eq!(o_alt, o);
    });
}

// The enclosures contain the exact product, and are narrow. The loop only uses them if the exact
// product is expensive, so the other tests hardly check them.
#[test]
fn pochhammer_bracket_properties() {
    rational_natural_pochhammer_prec_gen().test_properties(|(x, n, prec)| {
        let Ok(m) = u64::try_from(&n) else {
            return;
        };
        if m == 0 || m > 200 {
            return;
        }
        let product = pochhammer_naive(&x, m);
        if product == 0u32 {
            return;
        }
        let w = prec + 64;
        let (lo, hi) = pochhammer_bracket(&x, &n, w).unwrap();
        assert!(lo <= product);
        assert!(hi >= product);
        let width = (hi - lo)
            .div_prec(BigExponentFloat::from_rational_prec(product, 64).0, 64)
            .0;
        assert!(
            width
                .get_exponent()
                .is_none_or(|e| *e <= -i64::try_from(w).unwrap())
        );
    });
}

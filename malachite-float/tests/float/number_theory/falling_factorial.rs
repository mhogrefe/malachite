// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{
    ExactFrom, FromStringBase, RoundingFrom, ToStringBase,
};
use malachite_base::num::float::NiceFloat;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::{FallingFactorial, FallingFactorialAssign};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::float::number_theory::falling_factorial::{
    primitive_float_falling_factorial, primitive_float_falling_factorial_rational,
};
use malachite_float::test_util::generators::*;
use malachite_float::{BigExponentFloat, ComparableFloatRef, Float};
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_prec_round_all(
    x: Float,
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = x.falling_factorial_prec_round_ref_ref(&n, prec, rm);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.falling_factorial_prec_round_assign(n.clone(), prec, rm);
    let mut y_2 = x.clone();
    let o_2 = y_2.falling_factorial_prec_round_assign_ref(&n, prec, rm);
    for (y_alt, o_alt) in [
        x.clone().falling_factorial_prec_round(n.clone(), prec, rm),
        x.clone().falling_factorial_prec_round_val_ref(&n, prec, rm),
        x.falling_factorial_prec_round_ref_val(n.clone(), prec, rm),
        (y_1, o_1),
        (y_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_prec_all(x: Float, n: Natural, prec: u64) -> (Float, Ordering) {
    let (y, o) = x.falling_factorial_prec_ref_ref(&n, prec);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.falling_factorial_prec_assign(n.clone(), prec);
    let mut y_2 = x.clone();
    let o_2 = y_2.falling_factorial_prec_assign_ref(&n, prec);
    for (y_alt, o_alt) in [
        x.clone().falling_factorial_prec(n.clone(), prec),
        x.clone().falling_factorial_prec_val_ref(&n, prec),
        x.falling_factorial_prec_ref_val(n.clone(), prec),
        (y_1, o_1),
        (y_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_round_all(x: Float, n: Natural, rm: RoundingMode) -> (Float, Ordering) {
    let (y, o) = x.falling_factorial_round_ref_ref(&n, rm);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    let o_1 = y_1.falling_factorial_round_assign(n.clone(), rm);
    let mut y_2 = x.clone();
    let o_2 = y_2.falling_factorial_round_assign_ref(&n, rm);
    for (y_alt, o_alt) in [
        x.clone().falling_factorial_round(n.clone(), rm),
        x.clone().falling_factorial_round_val_ref(&n, rm),
        x.falling_factorial_round_ref_val(n.clone(), rm),
        (y_1, o_1),
        (y_2, o_2),
    ] {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_all(x: Float, n: Natural) -> Float {
    let y = (&x).falling_factorial(&n);
    assert!(y.is_valid());
    let mut y_1 = x.clone();
    y_1.falling_factorial_assign(n.clone());
    let mut y_2 = x.clone();
    y_2.falling_factorial_assign(&n);
    for y_alt in [
        x.clone().falling_factorial(n.clone()),
        x.clone().falling_factorial(&n),
        (&x).falling_factorial(n.clone()),
        y_1,
        y_2,
    ] {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
    }
    y
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_rational_prec_round_all(
    x: Rational,
    n: Natural,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (y, o) = Float::falling_factorial_rational_prec_round_ref_ref(&x, &n, prec, rm);
    assert!(y.is_valid());
    for (y_alt, o_alt) in [
        Float::falling_factorial_rational_prec_round(x.clone(), n.clone(), prec, rm),
        Float::falling_factorial_rational_prec_round_val_ref(x.clone(), &n, prec, rm),
        Float::falling_factorial_rational_prec_round_ref_val(&x, n.clone(), prec, rm),
    ] {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

// All the forms of the function give the same result.
#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_rational_prec_all(x: Rational, n: Natural, prec: u64) -> (Float, Ordering) {
    let (y, o) = Float::falling_factorial_rational_prec_ref_ref(&x, &n, prec);
    assert!(y.is_valid());
    for (y_alt, o_alt) in [
        Float::falling_factorial_rational_prec(x.clone(), n.clone(), prec),
        Float::falling_factorial_rational_prec_val_ref(x.clone(), &n, prec),
        Float::falling_factorial_rational_prec_ref_val(&x, n.clone(), prec),
    ] {
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    }
    (y, o)
}

#[test]
fn test_falling_factorial_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = falling_factorial_prec_round_all(x.clone(), n, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_falling_factorial",
            "({:#x}).falling_factorial_prec_round({t}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - the exact product is computed
    test("-1.0", "1", 1, Nearest, "-1.0", Equal);
    test("-1.0", "1", 20, Ceiling, "-1.00000", Equal);
    test("-1.0", "1", 20, Floor, "-1.00000", Equal);
    test("-1.0", "1", 20, Down, "-1.00000", Equal);
    test("-1.0", "1", 20, Up, "-1.00000", Equal);
    test("-1.0", "1", 20, Nearest, "-1.00000", Equal);
    test(
        "-1.0",
        "1",
        100,
        Nearest,
        "-1.0000000000000000000000000",
        Equal,
    );
    test("-1.0", "2", 1, Nearest, "2.0", Equal);
    test("-1.0", "2", 20, Floor, "2.00000", Equal);
    test("-1.0", "2", 20, Ceiling, "2.00000", Equal);
    test("-1.0", "2", 20, Down, "2.00000", Equal);
    test("-1.0", "2", 20, Up, "2.00000", Equal);
    test("-1.0", "2", 20, Nearest, "2.00000", Equal);
    test(
        "-1.0",
        "2",
        100,
        Nearest,
        "2.0000000000000000000000000",
        Equal,
    );
    test("-1.0", "10", 1, Nearest, "4.0E+5", Greater);
    test("-1.0", "10", 20, Floor, "375f00.0", Equal);
    test("-1.0", "10", 20, Ceiling, "375f00.0", Equal);
    test("-1.0", "10", 20, Down, "375f00.0", Equal);
    test("-1.0", "10", 20, Up, "375f00.0", Equal);
    test("-1.0", "10", 20, Nearest, "375f00.0", Equal);
    test(
        "-1.0",
        "10",
        100,
        Nearest,
        "375f00.00000000000000000000",
        Equal,
    );
    test("-1.0", "30", 1, Nearest, "1.0E+27", Greater);
    test("-1.0", "30", 20, Floor, "d.13f6E+26", Less);
    test("-1.0", "30", 20, Ceiling, "d.13f7E+26", Greater);
    test("-1.0", "30", 20, Down, "d.13f6E+26", Less);
    test("-1.0", "30", 20, Up, "d.13f7E+26", Greater);
    test("-1.0", "30", 20, Nearest, "d.13f6E+26", Less);
    test(
        "-1.0",
        "30",
        100,
        Nearest,
        "d.13f6370f96865df5dd540000E+26",
        Equal,
    );
    test("-0.8", "3", 1, Nearest, "-2.0", Less);
    test("-0.8", "3", 20, Ceiling, "-1.e0000", Equal);
    test("-0.8", "3", 20, Floor, "-1.e0000", Equal);
    test("-0.8", "3", 20, Down, "-1.e0000", Equal);
    test("-0.8", "3", 20, Up, "-1.e0000", Equal);
    test("-0.8", "3", 20, Nearest, "-1.e0000", Equal);
    test(
        "-0.8",
        "3",
        100,
        Nearest,
        "-1.e000000000000000000000000",
        Equal,
    );
    test("-1.8", "10", 1, Nearest, "1.0E+6", Greater);
    test("-1.8", "10", 20, Floor, "c.ce17E+5", Less);
    test("-1.8", "10", 20, Ceiling, "c.ce18E+5", Greater);
    test("-1.8", "10", 20, Down, "c.ce17E+5", Less);
    test("-1.8", "10", 20, Up, "c.ce18E+5", Greater);
    test("-1.8", "10", 20, Nearest, "c.ce17E+5", Less);
    test(
        "-1.8",
        "10",
        100,
        Nearest,
        "cce175.1bc0000000000000000",
        Equal,
    );
    test("-3.243f6a8885a30", "10", 1, Nearest, "1.0E+7", Less);
    test("-3.243f6a8885a30", "10", 20, Floor, "1.1dba2E+7", Less);
    test("-3.243f6a8885a30", "10", 20, Ceiling, "1.1dba4E+7", Greater);
    test("-3.243f6a8885a30", "10", 20, Down, "1.1dba2E+7", Less);
    test("-3.243f6a8885a30", "10", 20, Up, "1.1dba4E+7", Greater);
    test("-3.243f6a8885a30", "10", 20, Nearest, "1.1dba2E+7", Less);
    test(
        "-3.243f6a8885a30",
        "10",
        100,
        Nearest,
        "11dba22c.5db8cf1960888224ee",
        Less,
    );
    test("0.8", "1", 1, Nearest, "0.8", Equal);
    test("0.8", "1", 20, Ceiling, "0.80000", Equal);
    test("0.8", "1", 20, Floor, "0.80000", Equal);
    test("0.8", "1", 20, Down, "0.80000", Equal);
    test("0.8", "1", 20, Up, "0.80000", Equal);
    test("0.8", "1", 20, Nearest, "0.80000", Equal);
    test(
        "0.8",
        "1",
        100,
        Nearest,
        "0.8000000000000000000000000",
        Equal,
    );
    test("0.8", "2", 1, Nearest, "-0.4", Equal);
    test("0.8", "2", 20, Floor, "-0.400000", Equal);
    test("0.8", "2", 20, Ceiling, "-0.400000", Equal);
    test("0.8", "2", 20, Down, "-0.400000", Equal);
    test("0.8", "2", 20, Up, "-0.400000", Equal);
    test("0.8", "2", 20, Nearest, "-0.400000", Equal);
    test(
        "0.8",
        "2",
        100,
        Nearest,
        "-0.40000000000000000000000000",
        Equal,
    );
    test("2.8", "4", 1, Nearest, "-1.0", Less);
    test("2.8", "4", 20, Floor, "-0.f0000", Equal);
    test("2.8", "4", 20, Ceiling, "-0.f0000", Equal);
    test("2.8", "4", 20, Down, "-0.f0000", Equal);
    test("2.8", "4", 20, Up, "-0.f0000", Equal);
    test("2.8", "4", 20, Nearest, "-0.f0000", Equal);
    test(
        "2.8",
        "4",
        100,
        Nearest,
        "-0.f000000000000000000000000",
        Equal,
    );
    test("3.4", "10", 1, Nearest, "4.0E+2", Greater);
    test("3.4", "10", 20, Floor, "34c.c60", Less);
    test("3.4", "10", 20, Ceiling, "34c.c64", Greater);
    test("3.4", "10", 20, Down, "34c.c60", Less);
    test("3.4", "10", 20, Up, "34c.c64", Greater);
    test("3.4", "10", 20, Nearest, "34c.c64", Greater);
    test(
        "3.4",
        "10",
        100,
        Nearest,
        "34c.c6305000000000000000000",
        Equal,
    );
    test("5.0", "3", 1, Nearest, "4.0E+1", Greater);
    test("5.0", "3", 20, Ceiling, "3c.0000", Equal);
    test("5.0", "3", 20, Floor, "3c.0000", Equal);
    test("5.0", "3", 20, Down, "3c.0000", Equal);
    test("5.0", "3", 20, Up, "3c.0000", Equal);
    test("5.0", "3", 20, Nearest, "3c.0000", Equal);
    test(
        "5.0",
        "3",
        100,
        Nearest,
        "3c.000000000000000000000000",
        Equal,
    );
    test("5.0", "5", 1, Nearest, "8.0E+1", Greater);
    test("5.0", "5", 20, Ceiling, "78.0000", Equal);
    test("5.0", "5", 20, Floor, "78.0000", Equal);
    test("5.0", "5", 20, Down, "78.0000", Equal);
    test("5.0", "5", 20, Up, "78.0000", Equal);
    test("5.0", "5", 20, Nearest, "78.0000", Equal);
    test(
        "5.0",
        "5",
        100,
        Nearest,
        "78.000000000000000000000000",
        Equal,
    );
    test("-0.199999999999a", "7", 1, Nearest, "-4.0E+1", Greater);
    test("-0.199999999999a", "7", 20, Ceiling, "-5b.56d8", Greater);
    test("-0.199999999999a", "7", 20, Floor, "-5b.56e0", Less);
    test("-0.199999999999a", "7", 20, Down, "-5b.56d8", Greater);
    test("-0.199999999999a", "7", 20, Up, "-5b.56e0", Less);
    test("-0.199999999999a", "7", 20, Nearest, "-5b.56d8", Greater);
    test(
        "-0.199999999999a",
        "7",
        100,
        Nearest,
        "-5b.56da7886fa76c1adf78a0fb8",
        Greater,
    );
    // - the exact product would be expensive; the factors are positive, negative, or both
    test(
        "-0.555555555555554",
        "1000",
        20,
        Floor,
        "2.84a10E+2130",
        Less,
    );
    test(
        "-0.555555555555554",
        "1000",
        20,
        Ceiling,
        "2.84a14E+2130",
        Greater,
    );
    test(
        "-0.555555555555554",
        "1000",
        20,
        Nearest,
        "2.84a14E+2130",
        Greater,
    );
    test("-1.0", "20000", 20, Floor, "1.c2cfeE+64227", Less);
    test("-1.0", "20000", 20, Ceiling, "1.c2d00E+64227", Greater);
    test("-1.0", "20000", 20, Nearest, "1.c2d00E+64227", Greater);
    test(
        "0.555555555555554",
        "1000",
        20,
        Floor,
        "-4.40a18E+2128",
        Less,
    );
    test(
        "0.555555555555554",
        "1000",
        20,
        Ceiling,
        "-4.40a10E+2128",
        Greater,
    );
    test(
        "0.555555555555554",
        "1000",
        20,
        Nearest,
        "-4.40a10E+2128",
        Greater,
    );
    test(
        "7d0.555555555555554",
        "1000",
        20,
        Floor,
        "f.2963E+2630",
        Less,
    );
    test(
        "7d0.555555555555554",
        "1000",
        20,
        Ceiling,
        "f.2964E+2630",
        Greater,
    );
    test(
        "7d0.555555555555554",
        "1000",
        20,
        Nearest,
        "f.2963E+2630",
        Less,
    );
    test(
        "100.555555555555554",
        "1000",
        20,
        Floor,
        "-3.ddfecE+1925",
        Less,
    );
    test(
        "100.555555555555554",
        "1000",
        20,
        Ceiling,
        "-3.ddfe8E+1925",
        Greater,
    );
    test(
        "100.555555555555554",
        "1000",
        20,
        Nearest,
        "-3.ddfe8E+1925",
        Greater,
    );
    test("-3.0", "1000000", 20, Floor, "c.d842E+4622230", Less);
    test("-3.0", "1000000", 20, Ceiling, "c.d843E+4622230", Greater);
    test("-3.0", "1000000", 20, Nearest, "c.d843E+4622230", Greater);
    test("1000000.8", "1000000", 20, Floor, "d.a968E+5989030", Less);
    test(
        "1000000.8",
        "1000000",
        20,
        Ceiling,
        "d.a969E+5989030",
        Greater,
    );
    test(
        "1000000.8",
        "1000000",
        20,
        Nearest,
        "d.a969E+5989030",
        Greater,
    );
    test(
        "1000000.8",
        "10000000",
        20,
        Floor,
        "5.3cba0E+58608969",
        Less,
    );
    test(
        "1000000.8",
        "10000000",
        20,
        Ceiling,
        "5.3cba8E+58608969",
        Greater,
    );
    test(
        "1000000.8",
        "10000000",
        20,
        Nearest,
        "5.3cba0E+58608969",
        Less,
    );
    test(
        "-0.4",
        "1000000000000000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-0.4",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-0.4",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "3.4",
        "1000000000000000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "3.4",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "3.4",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
}

#[test]
fn test_falling_factorial_special() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = falling_factorial_prec_round_all(x.clone(), n, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_falling_factorial",
            "({:#x}).falling_factorial_prec_round({t}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&x),
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test("NaN", "0", 10, Nearest, "NaN", Equal);
    test("NaN", "1", 10, Nearest, "NaN", Equal);
    test("NaN", "2", 10, Nearest, "NaN", Equal);
    test("NaN", "3", 10, Nearest, "NaN", Equal);
    test("NaN", "4", 10, Nearest, "NaN", Equal);
    test("-Infinity", "0", 10, Nearest, "1.000", Equal);
    test("-Infinity", "1", 10, Nearest, "-Infinity", Equal);
    test("-Infinity", "2", 10, Nearest, "Infinity", Equal);
    test("-Infinity", "3", 10, Nearest, "-Infinity", Equal);
    test("-Infinity", "4", 10, Nearest, "Infinity", Equal);
    test("Infinity", "0", 10, Nearest, "1.000", Equal);
    test("Infinity", "1", 10, Nearest, "Infinity", Equal);
    test("Infinity", "2", 10, Nearest, "Infinity", Equal);
    test("Infinity", "3", 10, Nearest, "Infinity", Equal);
    test("Infinity", "4", 10, Nearest, "Infinity", Equal);
    test("-0.0", "0", 10, Nearest, "1.000", Equal);
    test("-0.0", "1", 10, Nearest, "-0.0", Equal);
    test("-0.0", "2", 10, Nearest, "0.0", Equal);
    test("-0.0", "3", 10, Nearest, "-0.0", Equal);
    test("-0.0", "4", 10, Nearest, "0.0", Equal);
    test("0.0", "0", 10, Nearest, "1.000", Equal);
    test("0.0", "1", 10, Nearest, "0.0", Equal);
    test("0.0", "2", 10, Nearest, "-0.0", Equal);
    test("0.0", "3", 10, Nearest, "0.0", Equal);
    test("0.0", "4", 10, Nearest, "-0.0", Equal);
    test("-1.0", "0", 10, Nearest, "1.000", Equal);
    test("-1.0", "1", 10, Nearest, "-1.000", Equal);
    test("-1.0", "2", 10, Nearest, "2.00", Equal);
    test("-1.0", "3", 10, Nearest, "-6.00", Equal);
    test("-1.0", "4", 10, Nearest, "18.00", Equal);
    test("1.0", "0", 10, Nearest, "1.000", Equal);
    test("1.0", "1", 10, Nearest, "1.000", Equal);
    test("1.0", "2", 10, Nearest, "0.0", Equal);
    test("1.0", "3", 10, Nearest, "0.0", Equal);
    test("1.0", "4", 10, Nearest, "0.0", Equal);
    test("2.0", "0", 10, Nearest, "1.000", Equal);
    test("2.0", "1", 10, Nearest, "2.00", Equal);
    test("2.0", "2", 10, Nearest, "2.00", Equal);
    test("2.0", "3", 10, Nearest, "0.0", Equal);
    test("2.0", "4", 10, Nearest, "0.0", Equal);
    test("3.0", "0", 10, Nearest, "1.000", Equal);
    test("3.0", "1", 10, Nearest, "3.00", Equal);
    test("3.0", "2", 10, Nearest, "6.00", Equal);
    test("3.0", "3", 10, Nearest, "6.00", Equal);
    test("3.0", "4", 10, Nearest, "0.0", Equal);
    test("-0.8", "0", 10, Nearest, "1.000", Equal);
    test("-0.8", "1", 10, Nearest, "-0.800", Equal);
    test("-0.8", "2", 10, Nearest, "0.c00", Equal);
    test("-0.8", "3", 10, Nearest, "-1.e00", Equal);
    test("-0.8", "4", 10, Nearest, "6.90", Equal);
    test("0.8", "0", 10, Nearest, "1.000", Equal);
    test("0.8", "1", 10, Nearest, "0.800", Equal);
    test("0.8", "2", 10, Nearest, "-0.400", Equal);
    test("0.8", "3", 10, Nearest, "0.600", Equal);
    test("0.8", "4", 10, Nearest, "-0.f00", Equal);
}

// Results that are extremely close to a number with few bits, and very large arguments
#[test]
fn test_falling_factorial_extreme() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = falling_factorial_prec_round_all(x, n, prec, rm);
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - x is tiny
    test(
        "-1.0E-200000000",
        "2",
        20,
        Floor,
        "1.00000E-200000000",
        Less,
    );
    test(
        "-1.0E-200000000",
        "2",
        20,
        Ceiling,
        "1.00002E-200000000",
        Greater,
    );
    test(
        "-1.0E-200000000",
        "2",
        20,
        Nearest,
        "1.00000E-200000000",
        Less,
    );
    test(
        "-1.0E-200000000",
        "5",
        20,
        Ceiling,
        "-1.80000E-199999999",
        Greater,
    );
    test(
        "-1.0E-200000000",
        "5",
        20,
        Floor,
        "-1.80002E-199999999",
        Less,
    );
    test(
        "-1.0E-200000000",
        "5",
        20,
        Nearest,
        "-1.80000E-199999999",
        Greater,
    );
    test(
        "1.0E-200000000",
        "5",
        20,
        Ceiling,
        "1.80000E-199999999",
        Greater,
    );
    test("1.0E-200000000", "5", 20, Floor, "1.7fffeE-199999999", Less);
    test(
        "1.0E-200000000",
        "5",
        20,
        Nearest,
        "1.80000E-199999999",
        Greater,
    );
    test("-3.0E-1000", "3", 20, Ceiling, "-6.00000E-1000", Greater);
    test("-3.0E-1000", "3", 20, Floor, "-6.00008E-1000", Less);
    test("-3.0E-1000", "3", 20, Nearest, "-6.00000E-1000", Greater);
    test("1.0E-1000", "40", 20, Floor, "-3.92ac4E-962", Less);
    test("1.0E-1000", "40", 20, Ceiling, "-3.92ac0E-962", Greater);
    test("1.0E-1000", "40", 20, Nearest, "-3.92ac4E-962", Less);
    test("-1.0E-1000", "84", 20, Floor, "3.baf64E-897", Less);
    test("-1.0E-1000", "84", 20, Ceiling, "3.baf68E-897", Greater);
    test("-1.0E-1000", "84", 20, Nearest, "3.baf68E-897", Greater);
    test("-1.0E-1000", "85", 20, Ceiling, "-1.3958cE-895", Greater);
    test("-1.0E-1000", "85", 20, Floor, "-1.3958eE-895", Less);
    test("-1.0E-1000", "85", 20, Nearest, "-1.3958eE-895", Less);
    test("-1.0E-1000", "1000000", 20, Floor, "1.d9e30E+4621216", Less);
    test(
        "-1.0E-1000",
        "1000000",
        20,
        Ceiling,
        "1.d9e32E+4621216",
        Greater,
    );
    test(
        "-1.0E-1000",
        "1000000",
        20,
        Nearest,
        "1.d9e30E+4621216",
        Less,
    );
    test(
        "1.0E-200000000",
        "1000000",
        20,
        Floor,
        "-1.d9e32E-195377784",
        Less,
    );
    test(
        "1.0E-200000000",
        "1000000",
        20,
        Ceiling,
        "-1.d9e30E-195377784",
        Greater,
    );
    test(
        "1.0E-200000000",
        "1000000",
        20,
        Nearest,
        "-1.d9e30E-195377784",
        Greater,
    );
    test("1.8E-1000", "1", 20, Ceiling, "1.80000E-1000", Equal);
    test("1.8E-1000", "1", 20, Floor, "1.80000E-1000", Equal);
    test("1.8E-1000", "1", 20, Nearest, "1.80000E-1000", Equal);
    // - x is huge
    test(
        "-1.0E+100000000",
        "2",
        20,
        Floor,
        "1.00000E+200000000",
        Less,
    );
    test(
        "-1.0E+100000000",
        "2",
        20,
        Ceiling,
        "1.00002E+200000000",
        Greater,
    );
    test(
        "-1.0E+100000000",
        "2",
        20,
        Nearest,
        "1.00000E+200000000",
        Less,
    );
    test("1.0E+100000000", "2", 20, Floor, "f.ffffE+199999999", Less);
    test(
        "1.0E+100000000",
        "2",
        20,
        Ceiling,
        "1.00000E+200000000",
        Greater,
    );
    test(
        "1.0E+100000000",
        "2",
        20,
        Nearest,
        "1.00000E+200000000",
        Greater,
    );
    test(
        "1.0E+100000000",
        "1",
        20,
        Ceiling,
        "1.00000E+100000000",
        Equal,
    );
    test(
        "1.0E+100000000",
        "1",
        20,
        Floor,
        "1.00000E+100000000",
        Equal,
    );
    test(
        "1.0E+100000000",
        "1",
        20,
        Nearest,
        "1.00000E+100000000",
        Equal,
    );
    test(
        "-3.0E+20000000",
        "5",
        20,
        Ceiling,
        "-f.3000E+100000001",
        Greater,
    );
    test("-3.0E+20000000", "5", 20, Floor, "-f.3001E+100000001", Less);
    test(
        "-3.0E+20000000",
        "5",
        20,
        Nearest,
        "-f.3000E+100000001",
        Greater,
    );
    test(
        "-3.0E+1000000",
        "100",
        20,
        Floor,
        "5.a4650E+100000039",
        Less,
    );
    test(
        "-3.0E+1000000",
        "100",
        20,
        Ceiling,
        "5.a4658E+100000039",
        Greater,
    );
    test(
        "-3.0E+1000000",
        "100",
        20,
        Nearest,
        "5.a4650E+100000039",
        Less,
    );
    test(
        "3.0E+1000000",
        "101",
        20,
        Ceiling,
        "1.0ed30E+101000040",
        Greater,
    );
    test("3.0E+1000000", "101", 20, Floor, "1.0ed2eE+101000040", Less);
    test(
        "3.0E+1000000",
        "101",
        20,
        Nearest,
        "1.0ed30E+101000040",
        Greater,
    );
    test(
        "-1.0E+1000",
        "1000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test("-1.0E+1000", "1000000", 20, Ceiling, "Infinity", Greater);
    test("-1.0E+1000", "1000000", 20, Nearest, "Infinity", Greater);
    test("1.0E+1000", "1000001", 20, Ceiling, "Infinity", Greater);
    test(
        "1.0E+1000",
        "1000001",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test("1.0E+1000", "1000001", 20, Nearest, "Infinity", Greater);
    test("-1.8E+20", "1000000", 20, Floor, "5.a8e08E+20146240", Less);
    test(
        "-1.8E+20",
        "1000000",
        20,
        Ceiling,
        "5.a8e10E+20146240",
        Greater,
    );
    test(
        "-1.8E+20",
        "1000000",
        20,
        Nearest,
        "5.a8e10E+20146240",
        Greater,
    );
    test(
        "1.8E+20",
        "1000001",
        20,
        Ceiling,
        "8.7d52E+20146260",
        Greater,
    );
    test("1.8E+20", "1000001", 20, Floor, "8.7d51E+20146260", Less);
    test("1.8E+20", "1000001", 20, Nearest, "8.7d51E+20146260", Less);
    test(
        "-1.8E+20",
        "1000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-1.8E+20",
        "1000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-1.8E+20",
        "1000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "-1.0E+20",
        "100000000000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-1.0E+20",
        "100000000000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-1.0E+20",
        "100000000000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    // - x is close to a positive integer
    test(
        "0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "2",
        20,
        Floor,
        "-1.00000E-400",
        Less,
    );
    test(
        "0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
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
        "0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "2",
        20,
        Nearest,
        "-1.00000E-400",
        Less,
    );
    test(
        "0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "3",
        20,
        Ceiling,
        "1.00000E-400",
        Greater,
    );
    test(
        "0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "3",
        20,
        Floor,
        "f.ffffE-401",
        Less,
    );
    test(
        "0.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "3",
        20,
        Nearest,
        "1.00000E-400",
        Greater,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "3",
        20,
        Ceiling,
        "-f.ffffE-401",
        Greater,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "3",
        20,
        Floor,
        "-1.00000E-400",
        Less,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "3",
        20,
        Nearest,
        "-1.00000E-400",
        Less,
    );
    test(
        "6.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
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
        "6.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
        fff",
        "30",
        20,
        Ceiling,
        "-4.af9a0E-380",
        Greater,
    );
    test(
        "6.fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff\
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
        "1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "200",
        20,
        Floor,
        "4.49840E-93",
        Less,
    );
    test(
        "1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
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
        "1.00000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        00000000000000000000000000000000000000000000000000000000000000000000000000000000\
        001",
        "200",
        20,
        Nearest,
        "4.49840E-93",
        Less,
    );
}

#[test]
fn test_falling_factorial_overflow() {
    let test = |s, t, prec, rm, out: &str, o_out: Ordering| {
        let x = Float::from_string_base(16, s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = falling_factorial_prec_round_all(x, n, prec, rm);
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    test(
        "-1.0E+200000000",
        "2",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test("-1.0E+200000000", "2", 20, Ceiling, "Infinity", Greater);
    test("-1.0E+200000000", "2", 20, Nearest, "Infinity", Greater);
    test("1.0E+200000000", "3", 20, Ceiling, "Infinity", Greater);
    test("1.0E+200000000", "3", 20, Floor, "7.ffff8E+268435455", Less);
    test("1.0E+200000000", "3", 20, Nearest, "Infinity", Greater);
    test("-0.8", "100000000", 20, Floor, "7.ffff8E+268435455", Less);
    test("-0.8", "100000000", 20, Ceiling, "Infinity", Greater);
    test("-0.8", "100000000", 20, Nearest, "Infinity", Greater);
    test("0.8", "100000000", 20, Floor, "-Infinity", Less);
    test(
        "0.8",
        "100000000",
        20,
        Ceiling,
        "-7.ffff8E+268435455",
        Greater,
    );
    test("0.8", "100000000", 20, Nearest, "-Infinity", Less);
    test("0.8", "100000000000", 20, Floor, "-Infinity", Less);
    test(
        "0.8",
        "100000000000",
        20,
        Ceiling,
        "-7.ffff8E+268435455",
        Greater,
    );
    test("0.8", "100000000000", 20, Nearest, "-Infinity", Less);
    test(
        "-0.8",
        "100000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-0.8",
        "100000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-0.8",
        "100000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "3.4",
        "100000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "3.4",
        "100000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "3.4",
        "100000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "0.8",
        "10000000000000000000000000000000000000000",
        20,
        Floor,
        "-Infinity",
        Less,
    );
    test(
        "0.8",
        "10000000000000000000000000000000000000000",
        20,
        Ceiling,
        "-7.ffff8E+268435455",
        Greater,
    );
    test(
        "0.8",
        "10000000000000000000000000000000000000000",
        20,
        Nearest,
        "-Infinity",
        Less,
    );
    test(
        "-1.0E-20000000",
        "100000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-1.0E-20000000",
        "100000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-1.0E-20000000",
        "100000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
}

#[test]
fn test_falling_factorial_rational_prec_round() {
    let test = |s, t, prec, rm: RoundingMode, out: &str, o_out: Ordering| {
        let x = Rational::from_str(s).unwrap();
        let n = Natural::from_str(t).unwrap();
        let (y, o) = falling_factorial_rational_prec_round_all(x, n, prec, rm);
        oracle_row!(
            "azurite",
            "az_float_falling_factorial_rational",
            "Float::falling_factorial_rational_prec_round({s}, {t}, {prec}, {rm}) = ({:#x}, {o:?})",
            ComparableFloatRef(&y)
        );
        assert_eq!(ComparableFloatRef(&y).to_string_base(16), out);
        assert_eq!(o, o_out);
    };
    // - the exact quotient is computed
    test("-1", "5", 1, Nearest, "-8.0E+1", Less);
    test("-1", "5", 20, Ceiling, "-78.0000", Equal);
    test("-1", "5", 20, Floor, "-78.0000", Equal);
    test("-1", "5", 20, Down, "-78.0000", Equal);
    test("-1", "5", 20, Up, "-78.0000", Equal);
    test("-1", "5", 20, Nearest, "-78.0000", Equal);
    test(
        "-1",
        "5",
        100,
        Nearest,
        "-78.000000000000000000000000",
        Equal,
    );
    test("0", "5", 1, Nearest, "0.0", Equal);
    test("0", "5", 20, Ceiling, "0.0", Equal);
    test("0", "5", 20, Floor, "0.0", Equal);
    test("0", "5", 20, Down, "0.0", Equal);
    test("0", "5", 20, Up, "0.0", Equal);
    test("0", "5", 20, Nearest, "0.0", Equal);
    test("0", "5", 100, Nearest, "0.0", Equal);
    test("0", "0", 1, Nearest, "1.0", Equal);
    test("0", "0", 20, Floor, "1.00000", Equal);
    test("0", "0", 20, Ceiling, "1.00000", Equal);
    test("0", "0", 20, Down, "1.00000", Equal);
    test("0", "0", 20, Up, "1.00000", Equal);
    test("0", "0", 20, Nearest, "1.00000", Equal);
    test("0", "0", 100, Nearest, "1.0000000000000000000000000", Equal);
    test("2", "2", 1, Nearest, "2.0", Equal);
    test("2", "2", 20, Floor, "2.00000", Equal);
    test("2", "2", 20, Ceiling, "2.00000", Equal);
    test("2", "2", 20, Down, "2.00000", Equal);
    test("2", "2", 20, Up, "2.00000", Equal);
    test("2", "2", 20, Nearest, "2.00000", Equal);
    test("2", "2", 100, Nearest, "2.0000000000000000000000000", Equal);
    test("2", "3", 1, Nearest, "0.0", Equal);
    test("2", "3", 20, Ceiling, "0.0", Equal);
    test("2", "3", 20, Floor, "0.0", Equal);
    test("2", "3", 20, Down, "0.0", Equal);
    test("2", "3", 20, Up, "0.0", Equal);
    test("2", "3", 20, Nearest, "0.0", Equal);
    test("2", "3", 100, Nearest, "0.0", Equal);
    test("-1/3", "0", 1, Nearest, "1.0", Equal);
    test("-1/3", "0", 20, Floor, "1.00000", Equal);
    test("-1/3", "0", 20, Ceiling, "1.00000", Equal);
    test("-1/3", "0", 20, Down, "1.00000", Equal);
    test("-1/3", "0", 20, Up, "1.00000", Equal);
    test("-1/3", "0", 20, Nearest, "1.00000", Equal);
    test(
        "-1/3",
        "0",
        100,
        Nearest,
        "1.0000000000000000000000000",
        Equal,
    );
    test("-1/3", "1", 1, Nearest, "-0.4", Greater);
    test("-1/3", "1", 20, Ceiling, "-0.555550", Greater);
    test("-1/3", "1", 20, Floor, "-0.555558", Less);
    test("-1/3", "1", 20, Down, "-0.555550", Greater);
    test("-1/3", "1", 20, Up, "-0.555558", Less);
    test("-1/3", "1", 20, Nearest, "-0.555558", Less);
    test(
        "-1/3",
        "1",
        100,
        Nearest,
        "-0.55555555555555555555555558",
        Less,
    );
    test("-1/3", "2", 1, Nearest, "0.8", Greater);
    test("-1/3", "2", 20, Floor, "0.71c718", Less);
    test("-1/3", "2", 20, Ceiling, "0.71c720", Greater);
    test("-1/3", "2", 20, Down, "0.71c718", Less);
    test("-1/3", "2", 20, Up, "0.71c720", Greater);
    test("-1/3", "2", 20, Nearest, "0.71c720", Greater);
    test(
        "-1/3",
        "2",
        100,
        Nearest,
        "0.71c71c71c71c71c71c71c71c70",
        Less,
    );
    test("-1/3", "10", 1, Nearest, "4.0E+4", Less);
    test("-1/3", "10", 20, Floor, "4674f.0", Less);
    test("-1/3", "10", 20, Ceiling, "4674f.8", Greater);
    test("-1/3", "10", 20, Down, "4674f.0", Less);
    test("-1/3", "10", 20, Up, "4674f.8", Greater);
    test("-1/3", "10", 20, Nearest, "4674f.0", Less);
    test(
        "-1/3",
        "10",
        100,
        Nearest,
        "4674f.3cdf83d5ab58ea1372d28",
        Less,
    );
    test("1/3", "3", 1, Nearest, "0.4", Less);
    test("1/3", "3", 20, Ceiling, "0.5ed098", Greater);
    test("1/3", "3", 20, Floor, "0.5ed090", Less);
    test("1/3", "3", 20, Down, "0.5ed090", Less);
    test("1/3", "3", 20, Up, "0.5ed098", Greater);
    test("1/3", "3", 20, Nearest, "0.5ed098", Greater);
    test(
        "1/3",
        "3",
        100,
        Nearest,
        "0.5ed097b425ed097b425ed097b8",
        Greater,
    );
    test("10/3", "10", 1, Nearest, "4.0E+2", Greater);
    test("10/3", "10", 20, Floor, "3e1.208", Less);
    test("10/3", "10", 20, Ceiling, "3e1.20c", Greater);
    test("10/3", "10", 20, Down, "3e1.208", Less);
    test("10/3", "10", 20, Up, "3e1.20c", Greater);
    test("10/3", "10", 20, Nearest, "3e1.20c", Greater);
    test(
        "10/3",
        "10",
        100,
        Nearest,
        "3e1.20b3a8831139772aaa1c9ac",
        Less,
    );
    test("-22/7", "30", 1, Nearest, "2.0E+29", Less);
    test("-22/7", "30", 20, Floor, "2.462d0E+29", Less);
    test("-22/7", "30", 20, Ceiling, "2.462d4E+29", Greater);
    test("-22/7", "30", 20, Down, "2.462d0E+29", Less);
    test("-22/7", "30", 20, Up, "2.462d4E+29", Greater);
    test("-22/7", "30", 20, Nearest, "2.462d0E+29", Less);
    test(
        "-22/7",
        "30",
        100,
        Nearest,
        "2.462d03820b8084cb14eaf9ea4E+29",
        Greater,
    );
    test("100/3", "50", 1, Nearest, "2.0E+41", Less);
    test("100/3", "50", 20, Floor, "2.b9bfcE+41", Less);
    test("100/3", "50", 20, Ceiling, "2.b9c00E+41", Greater);
    test("100/3", "50", 20, Down, "2.b9bfcE+41", Less);
    test("100/3", "50", 20, Up, "2.b9c00E+41", Greater);
    test("100/3", "50", 20, Nearest, "2.b9c00E+41", Greater);
    test(
        "100/3",
        "50",
        100,
        Nearest,
        "2.b9bffa61da2482b57d0d6ded0E+41",
        Less,
    );
    test("-1/2", "5", 1, Nearest, "-2.0E+1", Less);
    test("-1/2", "5", 20, Ceiling, "-1d.8800", Equal);
    test("-1/2", "5", 20, Floor, "-1d.8800", Equal);
    test("-1/2", "5", 20, Down, "-1d.8800", Equal);
    test("-1/2", "5", 20, Up, "-1d.8800", Equal);
    test("-1/2", "5", 20, Nearest, "-1d.8800", Equal);
    test(
        "-1/2",
        "5",
        100,
        Nearest,
        "-1d.880000000000000000000000",
        Equal,
    );
    test("7/2", "10", 1, Nearest, "4.0E+2", Less);
    test("7/2", "10", 20, Floor, "429.e48", Less);
    test("7/2", "10", 20, Ceiling, "429.e50", Greater);
    test("7/2", "10", 20, Down, "429.e48", Less);
    test("7/2", "10", 20, Up, "429.e50", Greater);
    test("7/2", "10", 20, Nearest, "429.e50", Greater);
    test(
        "7/2",
        "10",
        100,
        Nearest,
        "429.e4c00000000000000000000",
        Equal,
    );
    // - the exact quotient would be expensive
    test("-1/3", "10000", 20, Floor, "e.8c8cE+29611", Less);
    test("-1/3", "10000", 20, Ceiling, "e.8c8dE+29611", Greater);
    test("-1/3", "10000", 20, Nearest, "e.8c8dE+29611", Greater);
    test("1/3", "10000", 20, Floor, "-5.4ab60E+29609", Less);
    test("1/3", "10000", 20, Ceiling, "-5.4ab58E+29609", Greater);
    test("1/3", "10000", 20, Nearest, "-5.4ab60E+29609", Less);
    test("10000/3", "3000", 20, Floor, "2.32090E+7972", Less);
    test("10000/3", "3000", 20, Ceiling, "2.32094E+7972", Greater);
    test("10000/3", "3000", 20, Nearest, "2.32094E+7972", Greater);
    test("1000000/3", "100000", 20, Floor, "5.67208E+452614", Less);
    test(
        "1000000/3",
        "100000",
        20,
        Ceiling,
        "5.67210E+452614",
        Greater,
    );
    test("1000000/3", "100000", 20, Nearest, "5.67208E+452614", Less);
    test(
        "-1/3",
        "1000000000000000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "-1/3",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "-1/3",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "10/3",
        "1000000000000000000000000000000",
        20,
        Floor,
        "7.ffff8E+268435455",
        Less,
    );
    test(
        "10/3",
        "1000000000000000000000000000000",
        20,
        Ceiling,
        "Infinity",
        Greater,
    );
    test(
        "10/3",
        "1000000000000000000000000000000",
        20,
        Nearest,
        "Infinity",
        Greater,
    );
    test(
        "-100000000000000000000000000000/3",
        "10000",
        20,
        Floor,
        "2.df768E+236877",
        Less,
    );
    test(
        "-100000000000000000000000000000/3",
        "10000",
        20,
        Ceiling,
        "2.df76cE+236877",
        Greater,
    );
    test(
        "-100000000000000000000000000000/3",
        "10000",
        20,
        Nearest,
        "2.df76cE+236877",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10001",
        20,
        Ceiling,
        "1.356dcE+236901",
        Greater,
    );
    test(
        "100000000000000000000000000000/3",
        "10001",
        20,
        Floor,
        "1.356daE+236901",
        Less,
    );
    test(
        "100000000000000000000000000000/3",
        "10001",
        20,
        Nearest,
        "1.356dcE+236901",
        Greater,
    );
    test(
        "-1/1000000000000000000000000000000000000000001",
        "10000",
        20,
        Floor,
        "2.85844E+29576",
        Less,
    );
    test(
        "-1/1000000000000000000000000000000000000000001",
        "10000",
        20,
        Ceiling,
        "2.85848E+29576",
        Greater,
    );
    test(
        "-1/1000000000000000000000000000000000000000001",
        "10000",
        20,
        Nearest,
        "2.85844E+29576",
        Less,
    );
    test(
        "-1267650600228229401496703205376",
        "10000",
        20,
        Floor,
        "1.00000E+250000",
        Less,
    );
    test(
        "-1267650600228229401496703205376",
        "10000",
        20,
        Ceiling,
        "1.00002E+250000",
        Greater,
    );
    test(
        "-1267650600228229401496703205376",
        "10000",
        20,
        Nearest,
        "1.00000E+250000",
        Less,
    );
}

// The arguments of the tests that panic
fn x() -> Float {
    Float::from_str("5.5").unwrap()
}

fn q() -> Rational {
    Rational::from_signeds(1, 3)
}

fn n() -> Natural {
    Natural::from(3u32)
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_fail_1() {
    x().falling_factorial_prec_round(n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_fail_2() {
    x().falling_factorial_prec_round(n(), 2, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_val_ref_fail_1() {
    x().falling_factorial_prec_round_val_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_val_ref_fail_2() {
    x().falling_factorial_prec_round_val_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_ref_val_fail_1() {
    x().falling_factorial_prec_round_ref_val(n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_ref_val_fail_2() {
    x().falling_factorial_prec_round_ref_val(n(), 2, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_ref_ref_fail_1() {
    x().falling_factorial_prec_round_ref_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_ref_ref_fail_2() {
    x().falling_factorial_prec_round_ref_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_assign_fail_1() {
    let mut x = x();
    x.falling_factorial_prec_round_assign(n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_assign_fail_2() {
    let mut x = x();
    x.falling_factorial_prec_round_assign(n(), 2, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_assign_ref_fail_1() {
    let mut x = x();
    x.falling_factorial_prec_round_assign_ref(&n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_prec_round_assign_ref_fail_2() {
    let mut x = x();
    x.falling_factorial_prec_round_assign_ref(&n(), 2, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_prec_fail_1() {
    x().falling_factorial_prec(n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_prec_val_ref_fail_1() {
    x().falling_factorial_prec_val_ref(&n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_prec_ref_val_fail_1() {
    x().falling_factorial_prec_ref_val(n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_prec_ref_ref_fail_1() {
    x().falling_factorial_prec_ref_ref(&n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_prec_assign_fail_1() {
    let mut x = x();
    x.falling_factorial_prec_assign(n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_prec_assign_ref_fail_1() {
    let mut x = x();
    x.falling_factorial_prec_assign_ref(&n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_round_fail_1() {
    x().falling_factorial_round(n(), Exact);
}

#[test]
#[should_panic]
fn falling_factorial_round_val_ref_fail_1() {
    x().falling_factorial_round_val_ref(&n(), Exact);
}

#[test]
#[should_panic]
fn falling_factorial_round_ref_val_fail_1() {
    x().falling_factorial_round_ref_val(n(), Exact);
}

#[test]
#[should_panic]
fn falling_factorial_round_ref_ref_fail_1() {
    x().falling_factorial_round_ref_ref(&n(), Exact);
}

#[test]
#[should_panic]
fn falling_factorial_round_assign_fail_1() {
    let mut x = x();
    x.falling_factorial_round_assign(n(), Exact);
}

#[test]
#[should_panic]
fn falling_factorial_round_assign_ref_fail_1() {
    let mut x = x();
    x.falling_factorial_round_assign_ref(&n(), Exact);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_fail_1() {
    Float::falling_factorial_rational_prec_round(q(), n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_fail_2() {
    Float::falling_factorial_rational_prec_round(q(), n(), 20, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_val_ref_fail_1() {
    Float::falling_factorial_rational_prec_round_val_ref(q(), &n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_val_ref_fail_2() {
    Float::falling_factorial_rational_prec_round_val_ref(q(), &n(), 20, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_ref_val_fail_1() {
    Float::falling_factorial_rational_prec_round_ref_val(&q(), n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_ref_val_fail_2() {
    Float::falling_factorial_rational_prec_round_ref_val(&q(), n(), 20, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_ref_ref_fail_1() {
    Float::falling_factorial_rational_prec_round_ref_ref(&q(), &n(), 0, Floor);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_round_ref_ref_fail_2() {
    Float::falling_factorial_rational_prec_round_ref_ref(&q(), &n(), 20, Exact);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_fail_1() {
    Float::falling_factorial_rational_prec(q(), n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_val_ref_fail_1() {
    Float::falling_factorial_rational_prec_val_ref(q(), &n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_ref_val_fail_1() {
    Float::falling_factorial_rational_prec_ref_val(&q(), n(), 0);
}

#[test]
#[should_panic]
fn falling_factorial_rational_prec_ref_ref_fail_1() {
    Float::falling_factorial_rational_prec_ref_ref(&q(), &n(), 0);
}

// The falling factorial, as a product
fn falling_factorial_naive(x: &Rational, n: u64) -> Rational {
    let mut factor = x.clone();
    let mut product = Rational::ONE;
    for _ in 0..n {
        product *= &factor;
        factor -= Rational::ONE;
    }
    product
}

// Compares a result with the exact product, if that isn't too large.
fn check_with_product(
    x: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
    y: &Float,
    o: Ordering,
) {
    if let Ok(n) = u64::try_from(n)
        && n <= 200
        && y.is_finite()
    {
        let product = falling_factorial_naive(x, n);
        let (y_alt, o_alt) = Float::from_rational_prec_round_ref(&product, prec, rm);
        assert_eq!(y_alt, *y);
        assert_eq!(o_alt, o);
    }
}

#[allow(clippy::needless_pass_by_value)]
fn falling_factorial_prec_round_helper(x: Float, n: Natural, prec: u64, rm: RoundingMode) {
    let (y, o) = falling_factorial_prec_round_all(x.clone(), n.clone(), prec, rm);
    if x.is_finite() && x.get_exponent().is_none_or(|e| (-500..=500).contains(&e)) {
        let q = Rational::try_from(&x).unwrap();
        check_with_product(&q, &n, prec, rm, &y, o);
    }

    // - the result agrees with that of the function of `BigExponentFloat`s, if it is in the range
    //   of `Float`
    let (y_alt, o_alt) =
        BigExponentFloat::from(&x).falling_factorial_prec_round_ref_ref(&n, prec, rm);
    if y_alt
        .get_exponent()
        .is_some_and(|e| *e >= Float::MIN_EXPONENT && *e <= Float::MAX_EXPONENT)
    {
        assert_eq!(BigExponentFloat::from(&y), y_alt);
        assert_eq!(o_alt, o);
    }

    // - the sign is correct
    if x < 0u32 {
        assert_eq!(y > 0u32, n.even());
    } else if x > 0u32 && Float::exact_from(&n) <= x {
        assert!(y > 0u32);
    }
}

#[test]
fn falling_factorial_prec_round_properties() {
    float_natural_falling_factorial_prec_and_rm_gen()
        .test_properties(|(x, n, prec, rm)| falling_factorial_prec_round_helper(x, n, prec, rm));
    float_natural_falling_factorial_prec_and_rm_gen_var_1()
        .test_properties(|(x, n, prec, rm)| falling_factorial_prec_round_helper(x, n, prec, rm));
}

#[test]
fn falling_factorial_prec_properties() {
    for g in [float_natural_pochhammer_prec_gen(), float_natural_pochhammer_prec_gen_var_1()] {
        g.test_properties(|(x, n, prec)| {
            let (y, o) = falling_factorial_prec_all(x.clone(), n.clone(), prec);
            let (y_alt, o_alt) = x.falling_factorial_prec_round(n, prec, Nearest);
            assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            assert_eq!(o_alt, o);
        });
    }
}

#[test]
fn falling_factorial_round_properties() {
    for g in
        [float_natural_falling_factorial_rm_gen(), float_natural_falling_factorial_rm_gen_var_1()]
    {
        g.test_properties(|(x, n, rm)| {
            let (y, o) = falling_factorial_round_all(x.clone(), n.clone(), rm);
            let prec = x.significant_bits();
            let (y_alt, o_alt) = x.falling_factorial_prec_round(n, prec, rm);
            assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            assert_eq!(o_alt, o);
        });
    }
}

#[test]
fn falling_factorial_properties() {
    for g in [float_natural_pochhammer_gen(), float_natural_pochhammer_gen_var_1()] {
        g.test_properties(|(x, n)| {
            let y = falling_factorial_all(x.clone(), n.clone());
            assert_eq!(
                ComparableFloatRef(&x.falling_factorial_round(n, Nearest).0),
                ComparableFloatRef(&y)
            );
        });
    }
}

#[test]
fn falling_factorial_rational_prec_round_properties() {
    rational_natural_falling_factorial_prec_and_rm_gen().test_properties(|(x, n, prec, rm)| {
        let (y, o) = falling_factorial_rational_prec_round_all(x.clone(), n.clone(), prec, rm);
        check_with_product(&x, &n, prec, rm, &y, o);
        if let Ok(x) = Float::try_from(&x) {
            let (y_alt, o_alt) = x.falling_factorial_prec_round_ref_val(n, prec, rm);
            if x == 0u32 {
                // The sign of the `Float` 0.0 changes with every factor.
                assert_eq!(y_alt, y);
            } else {
                assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
            }
            assert_eq!(o_alt, o);
        }
    });
}

#[test]
fn falling_factorial_rational_prec_properties() {
    rational_natural_pochhammer_prec_gen().test_properties(|(x, n, prec)| {
        let (y, o) = falling_factorial_rational_prec_all(x.clone(), n.clone(), prec);
        let (y_alt, o_alt) = Float::falling_factorial_rational_prec_round(x, n, prec, Nearest);
        assert_eq!(ComparableFloatRef(&y_alt), ComparableFloatRef(&y));
        assert_eq!(o_alt, o);
    });
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_falling_factorial() {
    fn test<T: PrimitiveFloat>(x: T, n: u32, out: T)
    where
        Float: From<T> + PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        assert_eq!(
            NiceFloat(primitive_float_falling_factorial(x, &Natural::from(n))),
            NiceFloat(out)
        );
    }
    test::<f32>(-0.5, 3, -1.875);
    test::<f32>(-0.1, 4, 0.71610004);
    test::<f32>(-1.0, 30, 2.6525285e+32);
    test::<f32>(-1.0, 35, f32::NEG_INFINITY);
    test::<f32>(2.5, 4, -0.9375);
    test::<f32>(0.3, 7, 95.54466);
    test::<f32>(-3.25, 10, 354207520.0);
    test::<f32>(-1.0, 170, f32::INFINITY);
    test::<f32>(-1.0, 171, f32::NEG_INFINITY);
    test::<f32>(2.0, 3, 0.0);
    test::<f32>(-100.5, 200, f32::INFINITY);
    test::<f32>(f32::NAN, 0, f32::NAN);
    test::<f32>(f32::NEG_INFINITY, 0, 1.0);
    test::<f32>(f32::INFINITY, 3, f32::INFINITY);
    test::<f32>(f32::INFINITY, 4, f32::INFINITY);
    test::<f32>(0.0, 4, -0.0);
    test::<f64>(-0.5, 3, -1.875);
    test::<f64>(-0.1, 4, 0.7161000000000001);
    test::<f64>(-1.0, 30, 2.6525285981219107e+32);
    test::<f64>(-1.0, 35, -1.0333147966386145e+40);
    test::<f64>(2.5, 4, -0.9375);
    test::<f64>(0.3, 7, 95.5446597);
    test::<f64>(-3.25, 10, 354207519.13654804);
    test::<f64>(-1.0, 170, 7.257415615307999e+306);
    test::<f64>(-1.0, 171, f64::NEG_INFINITY);
    test::<f64>(2.0, 3, 0.0);
    test::<f64>(-100.5, 200, f64::INFINITY);
    test::<f64>(f64::NAN, 0, f64::NAN);
    test::<f64>(f64::NEG_INFINITY, 0, 1.0);
    test::<f64>(f64::INFINITY, 3, f64::INFINITY);
    test::<f64>(f64::INFINITY, 4, f64::INFINITY);
    test::<f64>(0.0, 4, -0.0);
}

#[allow(clippy::type_repetition_in_bounds)]
#[test]
fn test_primitive_float_falling_factorial_rational() {
    fn test<T: PrimitiveFloat>(s: &str, n: u32, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let x = Rational::from_str(s).unwrap();
        assert_eq!(
            NiceFloat(primitive_float_falling_factorial_rational::<T>(
                &x,
                &Natural::from(n)
            )),
            NiceFloat(out)
        );
    }
    test::<f32>("-1/3", 0, 1.0);
    test::<f32>("-1/3", 1, -0.33333334);
    test::<f32>("-1/3", 10, 288591.25);
    test::<f32>("10/3", 10, 993.12775);
    test::<f32>("3", 4, 0.0);
    test::<f32>("3", 3, 6.0);
    test::<f32>("-22/7", 30, 1.8892686e+35);
    test::<f32>("-1/3", 200, f32::INFINITY);
    test::<f64>("-1/3", 0, 1.0);
    test::<f64>("-1/3", 1, -0.3333333333333333);
    test::<f64>("-1/3", 10, 288591.23778556794);
    test::<f64>("10/3", 10, 993.127741367339);
    test::<f64>("3", 4, 0.0);
    test::<f64>("3", 3, 6.0);
    test::<f64>("-22/7", 30, 1.8892685987692986e+35);
    test::<f64>("-1/3", 200, f64::INFINITY);
}

#[allow(clippy::type_repetition_in_bounds)]
fn primitive_float_falling_factorial_properties_helper<T: PrimitiveFloat>()
where
    Float: From<T> + PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    primitive_float_natural_pochhammer_gen::<T>().test_properties(|(x, n)| {
        let y = primitive_float_falling_factorial(x, &n);
        if y.is_normal() {
            let y_alt = Float::from(x)
                .falling_factorial_prec(n, T::MANTISSA_WIDTH + 1)
                .0;
            assert_eq!(NiceFloat(T::exact_from(&y_alt)), NiceFloat(y));
        }
    });
    rational_natural_pochhammer_gen().test_properties(|(x, n)| {
        let y = primitive_float_falling_factorial_rational::<T>(&x, &n);
        if y.is_normal() {
            let y_alt = Float::falling_factorial_rational_prec(x, n, T::MANTISSA_WIDTH + 1).0;
            assert_eq!(NiceFloat(T::exact_from(&y_alt)), NiceFloat(y));
        }
    });
}

#[test]
fn primitive_float_falling_factorial_properties() {
    primitive_float_falling_factorial_properties_helper::<f32>();
    primitive_float_falling_factorial_properties_helper::<f64>();
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.
use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::{
    big_exponent_float_exponent_is_small, parse_big_exponent_float_hex,
};
use malachite_float::test_util::generators::{
    big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23,
    big_exponent_float_rational_unsigned_triple_gen_var_1,
    rational_rational_unsigned_rounding_mode_quadruple_gen_var_6,
};
use malachite_float::{BigExponentFloat, Float};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};
use std::panic::catch_unwind;
use std::str::FromStr;

fn same(x: &BigExponentFloat, y: &BigExponentFloat) -> bool {
    ComparableBigExponentFloatRef(x) == ComparableBigExponentFloatRef(y)
}

// Checks every variant of `hypot_big_exponent_float_rational_prec_round` against the primary one,
// and returns the primary one's result.
fn hypot_big_exponent_float_rational_prec_round_all(
    x: &BigExponentFloat,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (h, o) = x
        .clone()
        .hypot_big_exponent_float_rational_prec_round(q.clone(), prec, rm);
    assert!(h.is_valid());
    let check = |(h_alt, o_alt): (BigExponentFloat, Ordering)| {
        assert!(same(&h_alt, &h));
        assert_eq!(o_alt, o);
    };
    check(
        x.clone()
            .hypot_big_exponent_float_rational_prec_round_val_ref(q, prec, rm),
    );
    check(x.hypot_big_exponent_float_rational_prec_round_ref_val(q.clone(), prec, rm));
    check(x.hypot_big_exponent_float_rational_prec_round_ref_ref(q, prec, rm));
    let mut x_alt = x.clone();
    let o_alt = x_alt.hypot_big_exponent_float_rational_prec_round_assign(q.clone(), prec, rm);
    check((x_alt, o_alt));
    let mut x_alt = x.clone();
    let o_alt = x_alt.hypot_big_exponent_float_rational_prec_round_assign_ref(q, prec, rm);
    check((x_alt, o_alt));
    if rm == Nearest {
        check(
            x.clone()
                .hypot_big_exponent_float_rational_prec(q.clone(), prec),
        );
        check(
            x.clone()
                .hypot_big_exponent_float_rational_prec_val_ref(q, prec),
        );
        check(x.hypot_big_exponent_float_rational_prec_ref_val(q.clone(), prec));
        check(x.hypot_big_exponent_float_rational_prec_ref_ref(q, prec));
        let mut x_alt = x.clone();
        let o_alt = x_alt.hypot_big_exponent_float_rational_prec_assign(q.clone(), prec);
        check((x_alt, o_alt));
        let mut x_alt = x.clone();
        let o_alt = x_alt.hypot_big_exponent_float_rational_prec_assign_ref(q, prec);
        check((x_alt, o_alt));
    }
    (h, o)
}

// The exact computation: the square root of the `Rational` x^2 + q^2. Only for x whose exponent is
// small, since otherwise the `Rational` is enormous.
fn hypot_naive(
    x: &BigExponentFloat,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    BigExponentFloat::sqrt_rational_prec_round(
        Rational::exact_from(x).square() + q.square(),
        prec,
        rm,
    )
}

#[test]
fn test_hypot_big_exponent_float_rational_prec_round() {
    let test = |x_hex: &str,
                q: &str,
                prec: u64,
                rm: RoundingMode,
                out: &str,
                out_hex: &str,
                out_o: Ordering| {
        let x = parse_big_exponent_float_hex(x_hex);
        let q = Rational::from_str(q).unwrap();
        let (h, o) = hypot_big_exponent_float_rational_prec_round_all(&x, &q, prec, rm);
        assert_eq!(h.to_string(), out);
        assert_eq!(format!("{h:#x}"), out_hex);
        assert_eq!(o, out_o);
        if x.is_finite() && big_exponent_float_exponent_is_small(&x) {
            let (h_alt, o_alt) = hypot_naive(&x, &q, prec, rm);
            assert!(same(&h_alt, &h));
            assert_eq!(o_alt, o);
        }
    };
    test("NaN", "1", 10, Floor, "NaN", "NaN", Equal);
    test("Infinity", "1/3", 10, Floor, "Infinity", "Infinity", Equal);
    test("-Infinity", "-1", 10, Exact, "Infinity", "Infinity", Equal);
    test("0x0.0", "0", 10, Exact, "0.0", "0x0.0", Equal);
    test("0x0.0", "-1/3", 10, Floor, "0.3330", "0x0.554", Less);
    test("0x0.0", "-1/3", 10, Ceiling, "0.33350", "0x0.556", Greater);
    test("0x0.0", "-1/3", 10, Nearest, "0.33350", "0x0.556", Greater);
    test("-0x3.0", "0", 10, Exact, "3.0", "0x3.0", Equal);
    test("0x3.0", "0", 1, Floor, "2.0", "0x2.0", Less);
    test("0x3.0", "4", 3, Exact, "5.0", "0x5.0", Equal);
    test("-0x3.0", "-4", 3, Exact, "5.0", "0x5.0", Equal);
    test("0x18.0", "1/3", 20, Floor, "24.002289", "0x18.0096", Less);
    test(
        "0x18.0",
        "1/3",
        20,
        Ceiling,
        "24.00232",
        "0x18.0098",
        Greater,
    );
    test("0x18.0", "1/3", 20, Down, "24.002289", "0x18.0096", Less);
    test("0x18.0", "1/3", 20, Up, "24.00232", "0x18.0098", Greater);
    test(
        "0x18.0",
        "1/3",
        20,
        Nearest,
        "24.00232",
        "0x18.0098",
        Greater,
    );
    test("0x1.0E+25", "1/3", 10, Floor, "1.3e30", "0x1.0E+25", Less);
    test(
        "0x1.0E+25",
        "1/3",
        10,
        Ceiling,
        "1.2701e30",
        "0x1.008E+25",
        Greater,
    );
    test("0x1.0E+25", "1/3", 10, Nearest, "1.3e30", "0x1.0E+25", Less);
    test(
        "0x1.004",
        "1/1267650600228229401496703205376",
        10,
        Floor,
        "1.0",
        "0x1.0",
        Less,
    );
    test(
        "0x1.004",
        "1/1267650600228229401496703205376",
        10,
        Ceiling,
        "1.0020",
        "0x1.008",
        Greater,
    );
    test(
        "0x1.004",
        "1/1267650600228229401496703205376",
        10,
        Nearest,
        "1.0020",
        "0x1.008",
        Greater,
    );
    test("0x1.0E-25", "1/3", 10, Floor, "0.3330", "0x0.554", Less);
    test(
        "0x1.0E-25",
        "1/3",
        10,
        Ceiling,
        "0.33350",
        "0x0.556",
        Greater,
    );
    test(
        "0x1.0E-25",
        "1/3",
        10,
        Nearest,
        "0.33350",
        "0x0.556",
        Greater,
    );
    test("0x1.0E-25", "1025/1024", 10, Floor, "1.0", "0x1.0", Less);
    test(
        "0x1.0E-25",
        "1025/1024",
        10,
        Ceiling,
        "1.0020",
        "0x1.008",
        Greater,
    );
    test(
        "0x1.0E-25",
        "1025/1024",
        10,
        Nearest,
        "1.0020",
        "0x1.008",
        Greater,
    );
    test(
        "0x1.0E+25000000000000000000",
        "1/3",
        10,
        Floor,
        "2.4e30102999566398119521",
        "0x1.0E+25000000000000000000",
        Less,
    );
    test(
        "0x1.0E+25000000000000000000",
        "1/3",
        10,
        Ceiling,
        "2.3699e30102999566398119521",
        "0x1.008E+25000000000000000000",
        Greater,
    );
    test(
        "0x1.0E+25000000000000000000",
        "1/3",
        10,
        Nearest,
        "2.4e30102999566398119521",
        "0x1.0E+25000000000000000000",
        Less,
    );
    test(
        "0x1.0E-25000000000000000000",
        "1/3",
        10,
        Floor,
        "0.3330",
        "0x0.554",
        Less,
    );
    test(
        "0x1.0E-25000000000000000000",
        "1/3",
        10,
        Ceiling,
        "0.33350",
        "0x0.556",
        Greater,
    );
    test(
        "0x1.0E-25000000000000000000",
        "1/3",
        10,
        Nearest,
        "0.33350",
        "0x0.556",
        Greater,
    );
    test(
        "0x1.0E-25000000000000000000",
        "1",
        10,
        Floor,
        "1.0",
        "0x1.0",
        Less,
    );
    test(
        "0x1.0E-25000000000000000000",
        "1",
        10,
        Ceiling,
        "1.0020",
        "0x1.008",
        Greater,
    );
    test(
        "0x1.0E-25000000000000000000",
        "1",
        10,
        Nearest,
        "1.0",
        "0x1.0",
        Less,
    );
}

#[test]
fn hypot_big_exponent_float_rational_prec_round_fail() {
    assert!(
        catch_unwind(|| parse_big_exponent_float_hex("0x18.0")
            .hypot_big_exponent_float_rational_prec_round(
                Rational::from_str("1/3").unwrap(),
                0,
                Floor
            ))
        .is_err()
    );
    assert!(
        catch_unwind(|| parse_big_exponent_float_hex("0x18.0")
            .hypot_big_exponent_float_rational_prec_round(
                Rational::from_str("1/3").unwrap(),
                20,
                Exact
            ))
        .is_err()
    );
    assert!(
        catch_unwind(
            || parse_big_exponent_float_hex("0x1.0E-25000000000000000000")
                .hypot_big_exponent_float_rational_prec_round(
                    Rational::from_str("1").unwrap(),
                    10,
                    Exact
                )
        )
        .is_err()
    );
}

#[test]
fn test_hypot_rational_prec_round() {
    let test = |x: &str,
                y: &str,
                prec: u64,
                rm: RoundingMode,
                out: &str,
                out_hex: &str,
                out_o: Ordering| {
        let x = Rational::from_str(x).unwrap();
        let y = Rational::from_str(y).unwrap();
        let (h, o) = hypot_rational_prec_round_all(&x, &y, prec, rm);
        assert_eq!(h.to_string(), out);
        assert_eq!(format!("{h:#x}"), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", "0", 10, Exact, "0.0", "0x0.0", Equal);
    test("3", "-4", 3, Exact, "5.0", "0x5.0", Equal);
    test("1/3", "1/5", 20, Floor, "0.3887300", "0x0.6383d", Less);
    test(
        "1/3",
        "1/5",
        20,
        Ceiling,
        "0.38873053",
        "0x0.6383d8",
        Greater,
    );
    test("1/3", "1/5", 20, Nearest, "0.3887300", "0x0.6383d", Less);
}

fn hypot_rational_prec_round_all(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let (h, o) = BigExponentFloat::hypot_rational_prec_round(x.clone(), y.clone(), prec, rm);
    assert!(h.is_valid());
    let check = |(h_alt, o_alt): (BigExponentFloat, Ordering)| {
        assert!(same(&h_alt, &h));
        assert_eq!(o_alt, o);
    };
    check(BigExponentFloat::hypot_rational_prec_round_val_ref(
        x.clone(),
        y,
        prec,
        rm,
    ));
    check(BigExponentFloat::hypot_rational_prec_round_ref_val(
        x,
        y.clone(),
        prec,
        rm,
    ));
    check(BigExponentFloat::hypot_rational_prec_round_ref_ref(
        x, y, prec, rm,
    ));
    if rm == Nearest {
        check(BigExponentFloat::hypot_rational_prec(
            x.clone(),
            y.clone(),
            prec,
        ));
        check(BigExponentFloat::hypot_rational_prec_val_ref(
            x.clone(),
            y,
            prec,
        ));
        check(BigExponentFloat::hypot_rational_prec_ref_val(
            x,
            y.clone(),
            prec,
        ));
        check(BigExponentFloat::hypot_rational_prec_ref_ref(x, y, prec));
    }
    (h, o)
}

#[test]
fn hypot_big_exponent_float_rational_prec_round_properties() {
    big_exponent_float_rational_unsigned_rounding_mode_quadruple_gen_var_23().test_properties(
        |(x, q, prec, rm)| {
            let (h, o) = hypot_big_exponent_float_rational_prec_round_all(&x, &q, prec, rm);
            assert!(!h.is_sign_negative() || h.is_nan());
            if x.is_finite() && big_exponent_float_exponent_is_small(&x) {
                let (h_alt, o_alt) = hypot_naive(&x, &q, prec, rm);
                assert!(same(&h_alt, &h));
                assert_eq!(o_alt, o);
            }
            if let Ok(x_float) = Float::try_from(&x) {
                let (h_float, o_float) =
                    x_float.hypot_float_rational_prec_round(q.clone(), prec, rm);
                if let Ok(h_alt) = Float::try_from(&h)
                    && h_float.is_normal()
                {
                    assert_eq!(h_alt, h_float);
                    assert_eq!(o_float, o);
                }
            }
            if o == Equal {
                for rm in exhaustive_rounding_modes() {
                    let (h_alt, o_alt) =
                        x.hypot_big_exponent_float_rational_prec_round_ref_ref(&q, prec, rm);
                    assert!(same(&h_alt, &h));
                    assert_eq!(o_alt, Equal);
                }
            } else {
                assert!(
                    catch_unwind(|| {
                        x.hypot_big_exponent_float_rational_prec_round_ref_ref(&q, prec, Exact)
                    })
                    .is_err()
                );
            }
        },
    );
    big_exponent_float_rational_unsigned_triple_gen_var_1().test_properties(|(x, q, prec)| {
        hypot_big_exponent_float_rational_prec_round_all(&x, &q, prec, Nearest);
    });
}

#[test]
fn hypot_rational_prec_round_properties() {
    rational_rational_unsigned_rounding_mode_quadruple_gen_var_6().test_properties(
        |(x, y, prec, rm)| {
            let (h, o) = hypot_rational_prec_round_all(&x, &y, prec, rm);
            let (h_float, o_float) = Float::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm);
            if let Ok(h_alt) = Float::try_from(&h)
                && h_float.is_normal()
            {
                assert_eq!(h_alt, h_float);
                assert_eq!(o_float, o);
            }
        },
    );
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.
use malachite_base::num::arithmetic::traits::{Abs, Hypot, HypotAssign, Square};
use malachite_base::num::basic::traits::{Infinity, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::rounding_modes::exhaustive::exhaustive_rounding_modes;
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, parse_hex_string, to_hex_string,
};
use malachite_float::test_util::generators::{
    float_rational_pair_gen, float_rational_pair_gen_var_2,
    float_rational_rounding_mode_triple_gen_var_25,
    float_rational_unsigned_rounding_mode_quadruple_gen_var_27,
    float_rational_unsigned_rounding_mode_quadruple_gen_var_28,
    float_rational_unsigned_triple_gen_var_1,
    rational_rational_unsigned_rounding_mode_quadruple_gen_var_6,
};
use malachite_float::{BigExponentFloat, ComparableFloat, ComparableFloatRef, Float};
use malachite_q::Rational;
use malachite_q::test_util::generators::rational_rational_unsigned_triple_gen_var_2;
use std::cmp::Ordering::{self, *};
use std::panic::catch_unwind;
use std::str::FromStr;

// Whether a Float's exponent is small enough that converting it to a Rational is cheap.
fn moderate(x: &Float) -> bool {
    x.get_exponent().is_none_or(|e| e.unsigned_abs() < 10000)
}

// Checks every variant of `hypot_float_rational_prec_round` against the primary one, and returns
// the primary one's result.
fn hypot_float_rational_prec_round_all(
    x: &Float,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (h, o) = x
        .clone()
        .hypot_float_rational_prec_round(q.clone(), prec, rm);
    assert!(h.is_valid());
    let check = |(h_alt, o_alt): (Float, Ordering)| {
        assert_eq!(ComparableFloatRef(&h_alt), ComparableFloatRef(&h));
        assert_eq!(o_alt, o);
    };
    check(
        x.clone()
            .hypot_float_rational_prec_round_val_ref(q, prec, rm),
    );
    check(x.hypot_float_rational_prec_round_ref_val(q.clone(), prec, rm));
    check(x.hypot_float_rational_prec_round_ref_ref(q, prec, rm));
    let mut x_alt = x.clone();
    let o_alt = x_alt.hypot_float_rational_prec_round_assign(q.clone(), prec, rm);
    check((x_alt, o_alt));
    let mut x_alt = x.clone();
    let o_alt = x_alt.hypot_float_rational_prec_round_assign_ref(q, prec, rm);
    check((x_alt, o_alt));
    if rm == Nearest {
        check(x.clone().hypot_float_rational_prec(q.clone(), prec));
        check(x.clone().hypot_float_rational_prec_val_ref(q, prec));
        check(x.hypot_float_rational_prec_ref_val(q.clone(), prec));
        check(x.hypot_float_rational_prec_ref_ref(q, prec));
        let mut x_alt = x.clone();
        let o_alt = x_alt.hypot_float_rational_prec_assign(q.clone(), prec);
        check((x_alt, o_alt));
        let mut x_alt = x.clone();
        let o_alt = x_alt.hypot_float_rational_prec_assign_ref(q, prec);
        check((x_alt, o_alt));
    }
    if prec == x.significant_bits() {
        check(x.clone().hypot_float_rational_round(q.clone(), rm));
        check(x.clone().hypot_float_rational_round_val_ref(q, rm));
        check(x.hypot_float_rational_round_ref_val(q.clone(), rm));
        check(x.hypot_float_rational_round_ref_ref(q, rm));
        let mut x_alt = x.clone();
        let o_alt = x_alt.hypot_float_rational_round_assign(q.clone(), rm);
        check((x_alt, o_alt));
        let mut x_alt = x.clone();
        let o_alt = x_alt.hypot_float_rational_round_assign_ref(q, rm);
        check((x_alt, o_alt));
        if rm == Nearest {
            let check = |h_alt: Float| {
                assert_eq!(ComparableFloatRef(&h_alt), ComparableFloatRef(&h));
            };
            check(x.clone().hypot(q.clone()));
            check(x.clone().hypot(q));
            check((&x.clone()).hypot(q.clone()));
            check((&x.clone()).hypot(q));
            let mut x_alt = x.clone();
            x_alt.hypot_assign(q.clone());
            check(x_alt);
            let mut x_alt = x.clone();
            x_alt.hypot_assign(q);
            check(x_alt);
        }
    }
    (h, o)
}

// Checks `hypot_float_rational_prec_round` against independent computations: the hypotenuse of two
// `Rational`s (when x converts cheaply), the hypotenuse of two `Float`s (when q is a `Float`), and
// the `BigExponentFloat` version.
fn hypot_float_rational_cross_check(x: &Float, q: &Rational, prec: u64, rm: RoundingMode) {
    let (h, o) = x.hypot_float_rational_prec_round_ref_ref(q, prec, rm);
    if x.is_finite() && moderate(x) {
        let (h_alt, o_alt) =
            Float::hypot_rational_prec_round(Rational::exact_from(x), q.clone(), prec, rm);
        assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
        assert_eq!(o_alt, o);
    }
    if let Ok(q_float) = Float::try_from(q) {
        let (h_alt, o_alt) = x.hypot_prec_round_ref_ref(&q_float, prec, rm);
        assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
        assert_eq!(o_alt, o);
    }
    let (h_alt, o_alt) =
        BigExponentFloat::from(x).hypot_big_exponent_float_rational_prec_round(q.clone(), prec, rm);
    if let Ok(h_alt) = Float::try_from(&h_alt)
        && h.is_normal()
    {
        assert_eq!(h_alt, h);
        assert_eq!(o_alt, o);
    }
}

#[test]
fn test_hypot_float_rational_prec_round() {
    let test = |x_hex: &str,
                q: &str,
                prec: u64,
                rm: RoundingMode,
                out: &str,
                out_hex: &str,
                out_o: Ordering| {
        let x = parse_hex_string(x_hex);
        let q = Rational::from_str(q).unwrap();
        let (h, o) = hypot_float_rational_prec_round_all(&x, &q, prec, rm);
        assert_eq!(h.to_string(), out);
        assert_eq!(to_hex_string(&h), out_hex);
        assert_eq!(o, out_o);
        hypot_float_rational_cross_check(&x, &q, prec, rm);
    };
    test("NaN", "1", 10, Floor, "NaN", "NaN", Equal);
    test("Infinity", "1/3", 10, Floor, "Infinity", "Infinity", Equal);
    test("-Infinity", "-1", 10, Exact, "Infinity", "Infinity", Equal);
    test("0x0.0", "0", 10, Exact, "0.0", "0x0.0", Equal);
    test("-0x0.0", "0", 10, Floor, "0.0", "0x0.0", Equal);
    test("-0x0.0", "-1/3", 10, Floor, "0.33301", "0x0.554#10", Less);
    test(
        "-0x0.0",
        "-1/3",
        10,
        Ceiling,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test(
        "-0x0.0",
        "-1/3",
        10,
        Nearest,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test("-0x3.0#2", "0", 10, Exact, "3.0000", "0x3.00#10", Equal);
    test("0x3.0#2", "0", 1, Floor, "2.0", "0x2.0#1", Less);
    test("0x3.0#2", "0", 1, Ceiling, "4.0", "0x4.0#1", Greater);
    test("0x3.0#2", "4", 3, Exact, "5.0", "0x5.0#3", Equal);
    test("-0x3.0#2", "-4", 3, Exact, "5.0", "0x5.0#3", Equal);
    test("0x3.0#2", "4", 1, Floor, "4.0", "0x4.0#1", Less);
    test(
        "0x18.0#2",
        "1/3",
        20,
        Floor,
        "24.002289",
        "0x18.0096#20",
        Less,
    );
    test(
        "0x18.0#2",
        "1/3",
        20,
        Ceiling,
        "24.002319",
        "0x18.0098#20",
        Greater,
    );
    test(
        "0x18.0#2",
        "1/3",
        20,
        Down,
        "24.002289",
        "0x18.0096#20",
        Less,
    );
    test(
        "0x18.0#2",
        "1/3",
        20,
        Up,
        "24.002319",
        "0x18.0098#20",
        Greater,
    );
    test(
        "0x18.0#2",
        "1/3",
        20,
        Nearest,
        "24.002319",
        "0x18.0098#20",
        Greater,
    );
    test(
        "0x3.243f6a8885a30#53",
        "22/7",
        30,
        Floor,
        "4.4437771514",
        "0x4.719b612#30",
        Less,
    );
    test(
        "0x3.243f6a8885a30#53",
        "22/7",
        30,
        Ceiling,
        "4.4437771589",
        "0x4.719b614#30",
        Greater,
    );
    test(
        "0x3.243f6a8885a30#53",
        "22/7",
        30,
        Nearest,
        "4.4437771589",
        "0x4.719b614#30",
        Greater,
    );
    test(
        "0x1.0E+25#1",
        "1/3",
        10,
        Floor,
        "1.2677e30",
        "0x1.000E+25#10",
        Less,
    );
    test(
        "0x1.0E+25#1",
        "1/3",
        10,
        Ceiling,
        "1.2701e30",
        "0x1.008E+25#10",
        Greater,
    );
    test(
        "0x1.0E+25#1",
        "1/3",
        10,
        Down,
        "1.2677e30",
        "0x1.000E+25#10",
        Less,
    );
    test(
        "0x1.0E+25#1",
        "1/3",
        10,
        Up,
        "1.2701e30",
        "0x1.008E+25#10",
        Greater,
    );
    test(
        "0x1.0E+25#1",
        "1/3",
        10,
        Nearest,
        "1.2677e30",
        "0x1.000E+25#10",
        Less,
    );
    test(
        "0x1.004#11",
        "1/1267650600228229401496703205376",
        10,
        Floor,
        "1.0000",
        "0x1.000#10",
        Less,
    );
    test(
        "0x1.004#11",
        "1/1267650600228229401496703205376",
        10,
        Ceiling,
        "1.0020",
        "0x1.008#10",
        Greater,
    );
    test(
        "0x1.004#11",
        "1/1267650600228229401496703205376",
        10,
        Nearest,
        "1.0020",
        "0x1.008#10",
        Greater,
    );
    test(
        "0x1.0E-25#1",
        "1/3",
        10,
        Floor,
        "0.33301",
        "0x0.554#10",
        Less,
    );
    test(
        "0x1.0E-25#1",
        "1/3",
        10,
        Ceiling,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test(
        "0x1.0E-25#1",
        "1/3",
        10,
        Down,
        "0.33301",
        "0x0.554#10",
        Less,
    );
    test(
        "0x1.0E-25#1",
        "1/3",
        10,
        Up,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test(
        "0x1.0E-25#1",
        "1/3",
        10,
        Nearest,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test("0x1.0E-25#1", "1", 10, Floor, "1.0000", "0x1.000#10", Less);
    test(
        "0x1.0E-25#1",
        "1",
        10,
        Ceiling,
        "1.0020",
        "0x1.008#10",
        Greater,
    );
    test(
        "0x1.0E-25#1",
        "1",
        10,
        Nearest,
        "1.0000",
        "0x1.000#10",
        Less,
    );
    test(
        "0x1.0E-25#1",
        "1025/1024",
        10,
        Floor,
        "1.0000",
        "0x1.000#10",
        Less,
    );
    test(
        "0x1.0E-25#1",
        "1025/1024",
        10,
        Ceiling,
        "1.0020",
        "0x1.008#10",
        Greater,
    );
    test(
        "0x1.0E-25#1",
        "1025/1024",
        10,
        Nearest,
        "1.0020",
        "0x1.008#10",
        Greater,
    );
    test(
        "0x4.0E+268435455#1",
        "1/3",
        10,
        Floor,
        "1.0493e323228496",
        "0x4.00E+268435455#10",
        Less,
    );
    test(
        "0x4.0E+268435455#1",
        "1/3",
        10,
        Ceiling,
        "1.0513e323228496",
        "0x4.02E+268435455#10",
        Greater,
    );
    test(
        "0x4.0E+268435455#1",
        "1/3",
        10,
        Nearest,
        "1.0493e323228496",
        "0x4.00E+268435455#10",
        Less,
    );
    test(
        "0x1.0E-268435456#1",
        "1/3",
        10,
        Floor,
        "0.33301",
        "0x0.554#10",
        Less,
    );
    test(
        "0x1.0E-268435456#1",
        "1/3",
        10,
        Ceiling,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test(
        "0x1.0E-268435456#1",
        "1/3",
        10,
        Nearest,
        "0.33350",
        "0x0.556#10",
        Greater,
    );
    test(
        "0x7.feE+268435455#10",
        "1/3",
        10,
        Floor,
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        Less,
    );
    test(
        "0x7.feE+268435455#10",
        "1/3",
        10,
        Ceiling,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "0x7.feE+268435455#10",
        "1/3",
        10,
        Down,
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        Less,
    );
    test(
        "0x7.feE+268435455#10",
        "1/3",
        10,
        Up,
        "Infinity",
        "Infinity",
        Greater,
    );
    test(
        "0x7.feE+268435455#10",
        "1/3",
        10,
        Nearest,
        "2.0965e323228496",
        "0x7.feE+268435455#10",
        Less,
    );
}

#[test]
fn hypot_float_rational_prec_round_fail() {
    assert!(
        catch_unwind(
            || parse_hex_string("0x18.0#2").hypot_float_rational_prec_round(
                Rational::from_str("1/3").unwrap(),
                0,
                Floor
            )
        )
        .is_err()
    );
    assert!(
        catch_unwind(
            || parse_hex_string("0x18.0#2").hypot_float_rational_prec_round(
                Rational::from_str("1/3").unwrap(),
                20,
                Exact
            )
        )
        .is_err()
    );
    assert!(
        catch_unwind(
            || parse_hex_string("0x1.0E+25#1").hypot_float_rational_prec_round(
                Rational::from_str("1/3").unwrap(),
                10,
                Exact
            )
        )
        .is_err()
    );
    assert!(
        catch_unwind(
            || parse_hex_string("0x1.0E-25#1").hypot_float_rational_prec_round(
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
        assert_eq!(to_hex_string(&h), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", "0", 10, Exact, "0.0", "0x0.0", Equal);
    test("0", "-1/3", 10, Floor, "0.33301", "0x0.554#10", Less);
    test("0", "-1/3", 10, Ceiling, "0.33350", "0x0.556#10", Greater);
    test("3", "-4", 3, Exact, "5.0", "0x5.0#3", Equal);
    test("-3", "4", 1, Floor, "4.0", "0x4.0#1", Less);
    test("1/3", "0", 10, Nearest, "0.33350", "0x0.556#10", Greater);
    test("1/3", "1/5", 20, Floor, "0.38873005", "0x0.6383d0#20", Less);
    test(
        "1/3",
        "1/5",
        20,
        Ceiling,
        "0.38873053",
        "0x0.6383d8#20",
        Greater,
    );
    test("1/3", "1/5", 20, Down, "0.38873005", "0x0.6383d0#20", Less);
    test("1/3", "1/5", 20, Up, "0.38873053", "0x0.6383d8#20", Greater);
    test(
        "1/3",
        "1/5",
        20,
        Nearest,
        "0.38873005",
        "0x0.6383d0#20",
        Less,
    );
    test(
        "-1/3",
        "-1/5",
        20,
        Nearest,
        "0.38873005",
        "0x0.6383d0#20",
        Less,
    );
    test(
        "22/7",
        "355/113",
        100,
        Nearest,
        "4.4437773456403535526994711182106",
        "0x4.719b64623b234114a073b2cd8#100",
        Less,
    );
}

#[test]
fn hypot_rational_prec_round_fail() {
    assert!(
        catch_unwind(|| Float::hypot_rational_prec_round(
            Rational::from_str("1/3").unwrap(),
            Rational::from_str("1/5").unwrap(),
            0,
            Floor
        ))
        .is_err()
    );
    assert!(
        catch_unwind(|| Float::hypot_rational_prec_round(
            Rational::from_str("1/3").unwrap(),
            Rational::from_str("1/5").unwrap(),
            20,
            Exact
        ))
        .is_err()
    );
}

// Checks every variant of `hypot_rational_prec_round` against the primary one, and returns the
// primary one's result.
fn hypot_rational_prec_round_all(
    x: &Rational,
    y: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    let (h, o) = Float::hypot_rational_prec_round(x.clone(), y.clone(), prec, rm);
    assert!(h.is_valid());
    let check = |(h_alt, o_alt): (Float, Ordering)| {
        assert_eq!(ComparableFloatRef(&h_alt), ComparableFloatRef(&h));
        assert_eq!(o_alt, o);
    };
    check(Float::hypot_rational_prec_round_val_ref(
        x.clone(),
        y,
        prec,
        rm,
    ));
    check(Float::hypot_rational_prec_round_ref_val(
        x,
        y.clone(),
        prec,
        rm,
    ));
    check(Float::hypot_rational_prec_round_ref_ref(x, y, prec, rm));
    if rm == Nearest {
        check(Float::hypot_rational_prec(x.clone(), y.clone(), prec));
        check(Float::hypot_rational_prec_val_ref(x.clone(), y, prec));
        check(Float::hypot_rational_prec_ref_val(x, y.clone(), prec));
        check(Float::hypot_rational_prec_ref_ref(x, y, prec));
    }
    (h, o)
}

fn hypot_float_rational_prec_round_properties_helper(
    x: &Float,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
    extreme: bool,
) {
    let (h, o) = hypot_float_rational_prec_round_all(x, q, prec, rm);
    assert_rounding_ordering_consistent(&h, rm, o);
    assert!(!h.is_sign_negative() || h.is_nan());
    if x.is_nan() {
        assert!(h.is_nan());
    } else if x.is_infinite() {
        assert_eq!(ComparableFloat(h.clone()), ComparableFloat(Float::INFINITY));
    }
    if h.is_normal() {
        assert_eq!(h.get_prec(), Some(prec));
    }
    let (h_alt, o_alt) = (-x).hypot_float_rational_prec_round_ref_val(-q, prec, rm);
    assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
    assert_eq!(o_alt, o);
    if extreme {
        if let Ok(q_float) = Float::try_from(q) {
            let (h_alt, o_alt) = x.hypot_prec_round_ref_ref(&q_float, prec, rm);
            assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
            assert_eq!(o_alt, o);
        }
    } else {
        hypot_float_rational_cross_check(x, q, prec, rm);
    }
    if o == Equal {
        for rm in exhaustive_rounding_modes() {
            let (h_alt, o_alt) = x.hypot_float_rational_prec_round_ref_ref(q, prec, rm);
            assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
            assert_eq!(o_alt, Equal);
        }
    } else {
        assert!(
            catch_unwind(|| x.hypot_float_rational_prec_round_ref_ref(q, prec, Exact)).is_err()
        );
    }
}

#[test]
fn hypot_float_rational_prec_round_properties() {
    float_rational_unsigned_rounding_mode_quadruple_gen_var_27().test_properties(
        |(x, q, prec, rm)| {
            hypot_float_rational_prec_round_properties_helper(&x, &q, prec, rm, false);
        },
    );
    float_rational_unsigned_rounding_mode_quadruple_gen_var_28().test_properties(
        |(x, q, prec, rm)| {
            hypot_float_rational_prec_round_properties_helper(&x, &q, prec, rm, true);
        },
    );
}

#[test]
fn hypot_float_rational_prec_properties() {
    float_rational_unsigned_triple_gen_var_1().test_properties(|(x, q, prec)| {
        let (h, o) = hypot_float_rational_prec_round_all(&x, &q, prec, Nearest);
        assert_eq!(
            ComparableFloat(h),
            ComparableFloat(x.hypot_float_rational_prec_ref_ref(&q, prec).0)
        );
        let _ = o;
    });
}

#[test]
fn hypot_float_rational_round_properties() {
    float_rational_rounding_mode_triple_gen_var_25().test_properties(|(x, q, rm)| {
        let (h, o) = x.hypot_float_rational_round_ref_ref(&q, rm);
        let (h_alt, o_alt) = hypot_float_rational_prec_round_all(&x, &q, x.significant_bits(), rm);
        assert_eq!(ComparableFloat(h_alt), ComparableFloat(h));
        assert_eq!(o_alt, o);
    });
}

#[test]
fn hypot_float_rational_properties() {
    let test = |x: Float, q: Rational| {
        let h = x.clone().hypot(q.clone());
        assert!(h.is_valid());
        let h_alt = hypot_float_rational_prec_round_all(&x, &q, x.significant_bits(), Nearest).0;
        assert_eq!(ComparableFloatRef(&h_alt), ComparableFloatRef(&h));
    };
    float_rational_pair_gen().test_properties(|(x, q)| test(x, q));
    float_rational_pair_gen_var_2().test_properties(|(x, q)| test(x, q));
}

#[test]
fn hypot_rational_prec_round_properties() {
    rational_rational_unsigned_rounding_mode_quadruple_gen_var_6().test_properties(
        |(x, y, prec, rm)| {
            let (h, o) = hypot_rational_prec_round_all(&x, &y, prec, rm);
            assert_rounding_ordering_consistent(&h, rm, o);
            assert!(!h.is_sign_negative());
            let (h_alt, o_alt) = Float::hypot_rational_prec_round_ref_ref(&y, &x, prec, rm);
            assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
            assert_eq!(o_alt, o);
            let (h_alt, o_alt) = Float::hypot_rational_prec_round(-x.clone(), -&y, prec, rm);
            assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
            assert_eq!(o_alt, o);
            let (h_alt, o_alt) =
                Float::sqrt_rational_prec_round((&x).square() + (&y).square(), prec, rm);
            assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
            assert_eq!(o_alt, o);
            if let Ok(x_float) = Float::try_from(&x) {
                let (h_alt, o_alt) = x_float.hypot_float_rational_prec_round(y.clone(), prec, rm);
                assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
                assert_eq!(o_alt, o);
            }
            if o == Equal {
                for rm in exhaustive_rounding_modes() {
                    let (h_alt, o_alt) = Float::hypot_rational_prec_round_ref_ref(&x, &y, prec, rm);
                    assert_eq!(ComparableFloat(h_alt), ComparableFloat(h.clone()));
                    assert_eq!(o_alt, Equal);
                }
            } else {
                assert!(
                    catch_unwind(|| Float::hypot_rational_prec_round_ref_ref(&x, &y, prec, Exact))
                        .is_err()
                );
            }
        },
    );
    rational_rational_unsigned_triple_gen_var_2().test_properties(|(x, y, prec)| {
        let (h, o) = hypot_rational_prec_round_all(&x, &y, prec, Nearest);
        let (h_alt, o_alt) = Float::hypot_rational_prec_ref_ref(&x, &y, prec);
        assert_eq!(ComparableFloat(h_alt), ComparableFloat(h));
        assert_eq!(o_alt, o);
        let h = Float::hypot_rational_prec_ref_ref(&x, &Rational::ZERO, prec).0;
        assert_eq!(
            ComparableFloat(h),
            ComparableFloat(Float::from_rational_prec_ref(&(&x).abs(), prec).0)
        );
    });
}

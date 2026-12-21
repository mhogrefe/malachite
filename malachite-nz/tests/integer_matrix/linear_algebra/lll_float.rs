// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::cmp::Ordering::{self, *};
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{
    DivRound, FloorSqrt, Parity, PowerOf2, ShrRound, Sign, UnsignedAbs,
};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::common::GenConfig;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::linear_algebra::lll_float::LllFloat;
use malachite_nz::natural::Natural;
use malachite_nz::platform::Limb;
use malachite_nz::test_util::generators::{
    integer_quadruple_gen, integer_unsigned_pair_gen, integer_vec_gen,
};

fn float(m: &str, e: i64) -> LllFloat {
    LllFloat {
        mantissa: Integer::from_str(m).unwrap(),
        exponent: e,
    }
}

// The value in lowest terms, as "m * 2^e" with m odd, or "0".
fn canonical(x: &LllFloat) -> String {
    if x.mantissa == 0u32 {
        return "0".to_string();
    }
    let tz = x.mantissa.trailing_zeros().unwrap();
    format!(
        "{} * 2^{}",
        &x.mantissa >> tz,
        x.exponent + i64::exact_from(tz)
    )
}

// Whether x has at most `prec` significant bits.
fn fits(x: &LllFloat, prec: u64) -> bool {
    x.mantissa == 0u32
        || x.mantissa.significant_bits() - x.mantissa.trailing_zeros().unwrap() <= prec
}

// Exact references: the operands are aligned at the smaller exponent, the operation is done in
// integers, and the result is rounded once.

fn ref_round(m: Integer, e: i64, prec: u64) -> LllFloat {
    ref_round_rm(m, e, prec, Nearest)
}

fn ref_round_rm(m: Integer, e: i64, prec: u64, rm: RoundingMode) -> LllFloat {
    let bits = m.significant_bits();
    if bits <= prec {
        LllFloat {
            mantissa: m,
            exponent: e,
        }
    } else {
        let s = bits - prec;
        LllFloat {
            mantissa: m.shr_round(s, rm).0,
            exponent: e + i64::exact_from(s),
        }
    }
}

fn align(x: &LllFloat, y: &LllFloat) -> (Integer, Integer, i64) {
    let e = x.exponent.min(y.exponent);
    (
        &x.mantissa << u64::exact_from(x.exponent - e),
        &y.mantissa << u64::exact_from(y.exponent - e),
        e,
    )
}

fn ref_add(x: &LllFloat, y: &LllFloat, prec: u64) -> LllFloat {
    ref_add_rm(x, y, prec, Nearest)
}

fn ref_add_rm(x: &LllFloat, y: &LllFloat, prec: u64, rm: RoundingMode) -> LllFloat {
    let (a, b, e) = align(x, y);
    ref_round_rm(a + b, e, prec, rm)
}

fn ref_sub_rm(x: &LllFloat, y: &LllFloat, prec: u64, rm: RoundingMode) -> LllFloat {
    let (a, b, e) = align(x, y);
    ref_round_rm(a - b, e, prec, rm)
}

fn ref_sub(x: &LllFloat, y: &LllFloat, prec: u64) -> LllFloat {
    let (a, b, e) = align(x, y);
    ref_round(a - b, e, prec)
}

fn product(x: &LllFloat, y: &LllFloat) -> LllFloat {
    LllFloat {
        mantissa: &x.mantissa * &y.mantissa,
        exponent: x.exponent + y.exponent,
    }
}

fn ref_div(x: &LllFloat, y: &LllFloat, prec: u64) -> LllFloat {
    ref_div_rm(x, y, prec, Nearest)
}

fn ref_div_rm(x: &LllFloat, y: &LllFloat, prec: u64, rm: RoundingMode) -> LllFloat {
    if x.mantissa == 0u32 {
        return LllFloat::ZERO;
    }
    let n = Integer::from(x.mantissa.unsigned_abs_ref());
    let d = Integer::from(y.mantissa.unsigned_abs_ref());
    // Find k with 2^(prec - 1) <= n 2^k / d < 2^prec.
    let mut k = i64::exact_from(prec) - 1 - i64::exact_from(n.significant_bits())
        + i64::exact_from(d.significant_bits());
    let scaled = |k: i64| {
        if k >= 0 {
            (&n << u64::exact_from(k), d.clone())
        } else {
            (n.clone(), &d << u64::exact_from(-k))
        }
    };
    loop {
        let (num, den) = scaled(k);
        if num >= &den << prec {
            k -= 1;
        } else if num < &den << (prec - 1) {
            k += 1;
        } else {
            // The numerator carries the sign, so that directed rounding goes the right way.
            let num = if x.mantissa.sign() == y.mantissa.sign() {
                num
            } else {
                -num
            };
            let q = num.div_round(den, rm).0;
            return LllFloat {
                mantissa: q,
                exponent: x.exponent - y.exponent - k,
            };
        }
    }
}

// The square root of x = m 2^e >= 0, rounded to `prec` bits in the direction `rm`. The root is
// q 2^f with 2^(prec - 1) <= sqrt(x) / 2^f < 2^prec; q is computed from x 2^(-2f) = m 2^t.
fn ref_sqrt_rm(x: &LllFloat, prec: u64, rm: RoundingMode) -> LllFloat {
    if x.mantissa == 0u32 {
        return LllFloat::ZERO;
    }
    let m = Integer::from(x.mantissa.unsigned_abs_ref());
    let mut f =
        (i64::exact_from(m.significant_bits()) + x.exponent).div_euclid(2) - i64::exact_from(prec);
    loop {
        let t = x.exponent - (f << 1);
        // floor(sqrt(m 2^t)) = floor_sqrt(floor(m 2^t)).
        let floor_x = if t >= 0 {
            &m << u64::exact_from(t)
        } else {
            &m >> u64::exact_from(-t)
        };
        let q = (&floor_x).floor_sqrt();
        if q >= Integer::power_of_2(prec) {
            f += 1;
            continue;
        }
        if q < Integer::power_of_2(prec - 1) {
            f -= 1;
            continue;
        }
        // Compare sqrt(m 2^t) with q and with q + 1/2, scaled by 2^max(0, -t) to stay in integers.
        let s = u64::exact_from((-t).max(0));
        let scaled_m = if t >= 0 {
            &m << u64::exact_from(t)
        } else {
            m.clone()
        };
        let exact = (&q * &q) << s == scaled_m;
        let four_x = &scaled_m << 2u32;
        let mid = {
            let h = (&q << 1u32) + Integer::ONE;
            (&h * &h) << s
        };
        let q = match rm {
            Floor | Down => q,
            Ceiling | Up => {
                if exact {
                    q
                } else {
                    q + Integer::ONE
                }
            }
            Nearest => match four_x.cmp(&mid) {
                Less => q,
                Greater => q + Integer::ONE,
                Equal => {
                    if q.even() {
                        q
                    } else {
                        q + Integer::ONE
                    }
                }
            },
            Exact => panic!(),
        };
        return LllFloat {
            mantissa: q,
            exponent: f,
        };
    }
}

fn ref_cmp(x: &LllFloat, y: &LllFloat) -> Ordering {
    let (a, b, _) = align(x, y);
    a.cmp(&b)
}

fn ref_round_to_integer(x: &LllFloat) -> Integer {
    if x.exponent >= 0 {
        return &x.mantissa << u64::exact_from(x.exponent);
    }
    let s = u64::exact_from(-x.exponent);
    let m2 = &x.mantissa << 1u32;
    let half = Integer::power_of_2(s);
    let den = Integer::power_of_2(s + 1);
    if x.mantissa >= 0u32 {
        (m2 + half).div_round(den, Floor).0
    } else {
        (m2 - half).div_round(den, Ceiling).0
    }
}

fn abs(x: &LllFloat) -> LllFloat {
    LllFloat {
        mantissa: Integer::from(x.mantissa.unsigned_abs_ref()),
        exponent: x.exponent,
    }
}

// Whether `r`, the approximate dot product rounded in the direction `rm`, is within its error bound
// of the exact value: len (n + 5) + 2 units of the accumulator before rounding, twice that with
// directed rounding, plus the final rounding; and, with directed rounding, whether it is on the
// correct side of the exact value.
fn dot_error_ok(
    r: &LllFloat,
    initial: Option<&LllFloat>,
    subtract: bool,
    xs: &[LllFloat],
    ys: &[LllFloat],
    prec: u64,
    rm: RoundingMode,
) -> bool {
    let top = |x: &LllFloat| x.exponent + i64::exact_from(x.mantissa.significant_bits());
    let mut terms: Vec<LllFloat> = Vec::new();
    let mut sexp = i64::MIN;
    if let Some(x) = initial
        && x.mantissa != 0u32
    {
        sexp = top(x);
        terms.push(x.clone());
    }
    for (x, y) in xs.iter().zip(ys) {
        if x.mantissa != 0u32 && y.mantissa != 0u32 {
            sexp = sexp.max(top(x) + top(y));
            let p = product(x, y);
            terms.push(if subtract {
                LllFloat {
                    mantissa: -p.mantissa,
                    exponent: p.exponent,
                }
            } else {
                p
            });
        }
    }
    if sexp == i64::MIN {
        return r.mantissa == 0u32;
    }
    let len = xs.len().min(ys.len());
    sexp += i64::exact_from(u64::exact_from(len + 1).significant_bits()) + 1;
    if rm != Nearest {
        sexp += 1;
    }
    let n = prec.div_ceil(Limb::WIDTH);
    let unit = sexp - i64::exact_from(Limb::WIDTH * (n + 1));
    let mut e = unit.min(r.exponent);
    let rounding_exponent = if r.mantissa == 0u32 {
        None
    } else {
        Some(top(r) + 1 - i64::exact_from(prec))
    };
    if let Some(x) = rounding_exponent {
        e = e.min(x);
    }
    for t in &terms {
        e = e.min(t.exponent);
    }
    let at = |m: &Integer, x: i64| m << u64::exact_from(x - e);
    let mut exact = Integer::ZERO;
    for t in &terms {
        exact += at(&t.mantissa, t.exponent);
    }
    let mut units = len * (usize::exact_from(n) + 5) + 2;
    if rm != Nearest {
        units <<= 1;
    }
    let mut bound = at(&Integer::from(units), unit);
    if let Some(x) = rounding_exponent {
        bound += at(&Integer::ONE, x);
    }
    let diff = at(&r.mantissa, r.exponent) - exact;
    match rm {
        Floor if diff > 0u32 => return false,
        Ceiling if diff < 0u32 => return false,
        _ => {}
    }
    diff.unsigned_abs() <= bound.unsigned_abs()
}

fn assert_same(x: &LllFloat, y: &LllFloat) {
    assert_eq!(canonical(x), canonical(y));
}

#[test]
fn test_from_integer() {
    let test = |s, prec, out| {
        let x = LllFloat::from_integer(&Integer::from_str(s).unwrap(), prec);
        assert!(fits(&x, prec));
        assert_eq!(canonical(&x), out);
    };
    test("0", 1, "0");
    test("1", 1, "1 * 2^0");
    test("-12", 2, "-3 * 2^2");
    test("5", 2, "1 * 2^2");
    // - tie, to even
    test("6", 1, "1 * 2^3");
    test("7", 2, "1 * 2^3");
    test("1000000000000000000000", 10, "867 * 2^60");
    test("-1000000000000000000000", 64, "-476837158203125 * 2^21");
}

#[test]
fn test_from_f64() {
    let test = |x: f64, out| {
        assert_eq!(canonical(&LllFloat::from_f64(x)), out);
    };
    test(0.0, "0");
    test(1.0, "1 * 2^0");
    test(-0.75, "-3 * 2^-2");
    test(0.51, "2296835809958953 * 2^-52");
    test(f64::MIN_POSITIVE, "1 * 2^-1022");
    test(f64::MAX, "9007199254740991 * 2^971");
}

#[test]
fn test_add_sub() {
    let test = |m1, e1, m2, e2, prec, sum, difference| {
        let x = float(m1, e1);
        let y = float(m2, e2);
        let s = x.add(&y, prec);
        let d = x.sub(&y, prec);
        assert!(fits(&s, prec));
        assert!(fits(&d, prec));
        assert_same(&s, &ref_add(&x, &y, prec));
        assert_same(&d, &ref_sub(&x, &y, prec));
        assert_eq!(canonical(&s), sum);
        assert_eq!(canonical(&d), difference);
    };
    test("0", 0, "0", 5, 3, "0", "0");
    test("3", 0, "0", 0, 1, "1 * 2^2", "1 * 2^2");
    test("0", 0, "5", 1, 10, "5 * 2^1", "-5 * 2^1");
    test("1", 0, "1", 0, 1, "1 * 2^1", "0");
    test("3", 0, "1", 0, 2, "1 * 2^2", "1 * 2^1");
    // - exact cancellation
    test("123", -4, "123", -4, 5, "31 * 2^-1", "0");
    // - small operand far below the rounding position: only a sticky bit
    test("1", 100, "1", 0, 64, "1 * 2^100", "1 * 2^100");
    test("1", 100, "-1", 0, 64, "1 * 2^100", "1 * 2^100");
    // - a sticky bit decides between rounding down and a tie
    test("1", 0, "1", -2, 1, "1 * 2^0", "1 * 2^0");
    test("3", 0, "1", -10, 2, "3 * 2^0", "3 * 2^0");
    test("2", 0, "1", -2, 2, "1 * 2^1", "1 * 2^1");
    // - large exponent gaps do not create large integers
    test(
        "1",
        1000000,
        "1",
        -1000000,
        64,
        "1 * 2^1000000",
        "1 * 2^1000000",
    );
    test(
        "-5",
        -1000000,
        "7",
        1000000,
        64,
        "7 * 2^1000000",
        "-7 * 2^1000000",
    );
    // - the small operand straddles the rounding position
    test("1", 10, "1023", 0, 20, "2047 * 2^0", "1 * 2^0");
    test("1", 10, "1023", 0, 5, "1 * 2^11", "1 * 2^0");
    test(
        "340282366920938463463374607431768211455",
        0,
        "1",
        -1,
        64,
        "1 * 2^128",
        "1 * 2^128",
    );
}

#[test]
fn test_mul_div() {
    let test = |m1, e1, m2, e2, prec, product_out, quotient_out| {
        let x = float(m1, e1);
        let y = float(m2, e2);
        let p = x.mul(&y, prec);
        let q = x.div(&y, prec);
        assert!(fits(&p, prec));
        assert!(fits(&q, prec));
        assert_same(
            &p,
            &ref_round(&x.mantissa * &y.mantissa, x.exponent + y.exponent, prec),
        );
        assert_same(&q, &ref_div(&x, &y, prec));
        assert_eq!(canonical(&p), product_out);
        assert_eq!(canonical(&q), quotient_out);
    };
    test("0", 3, "5", 1, 3, "0", "0");
    test("3", 0, "3", 0, 2, "1 * 2^3", "1 * 2^0");
    test("1", 0, "3", 0, 10, "3 * 2^0", "683 * 2^-11");
    test("-1", 0, "3", 0, 53, "-3 * 2^0", "-6004799503160661 * 2^-54");
    test("2", 0, "3", 0, 1, "1 * 2^3", "1 * 2^-1");
    test("7", 5, "-11", -3, 4, "-5 * 2^6", "-5 * 2^5");
    test("1", 1000000, "1", -1000000, 64, "1 * 2^0", "1 * 2^2000000");
    // - quotient exact
    test("12", 0, "4", 0, 2, "3 * 2^4", "3 * 2^0");
    // - a sticky bit breaks a tie
    test("5", 0, "3", 0, 1, "1 * 2^4", "1 * 2^1");
}

#[test]
fn test_add_mul_sub_mul() {
    let test = |m0, e0, m1, e1, m2, e2, prec, add_out, sub_out| {
        let a = float(m0, e0);
        let x = float(m1, e1);
        let y = float(m2, e2);
        let s = a.add_mul(&x, &y, prec);
        let d = a.sub_mul(&x, &y, prec);
        assert!(fits(&s, prec));
        assert!(fits(&d, prec));
        assert_same(&s, &ref_add(&a, &product(&x, &y), prec));
        assert_same(&d, &ref_sub(&a, &product(&x, &y), prec));
        assert_eq!(canonical(&s), add_out);
        assert_eq!(canonical(&d), sub_out);
    };
    test("0", 0, "3", 0, "5", 0, 64, "15 * 2^0", "-15 * 2^0");
    test("1", 0, "0", 0, "5", 0, 3, "1 * 2^0", "1 * 2^0");
    // - fused: the product is not rounded separately
    test("-1", 0, "3", 0, "3", -3, 3, "1 * 2^-3", "-1 * 2^1");
    test("1", 200, "3", -50, "5", -60, 64, "1 * 2^200", "1 * 2^200");
    test("1", 0, "65535", 0, "65537", 0, 8, "1 * 2^32", "-1 * 2^32");
    test(
        "-4294967295",
        0,
        "65535",
        0,
        "65537",
        0,
        8,
        "0",
        "-1 * 2^33",
    );
}

#[test]
fn test_dot() {
    let test = |initial: Option<(&str, i64)>,
                subtract: bool,
                xs: &[(&str, i64)],
                ys: &[(&str, i64)],
                prec: u64,
                out: &str| {
        let initial = initial.map(|(m, e)| float(m, e));
        let xs: Vec<LllFloat> = xs.iter().map(|&(m, e)| float(m, e)).collect();
        let ys: Vec<LllFloat> = ys.iter().map(|&(m, e)| float(m, e)).collect();
        let r = LllFloat::dot(initial.as_ref(), subtract, &xs, &ys, prec);
        assert!(fits(&r, prec));
        assert!(dot_error_ok(
            &r,
            initial.as_ref(),
            subtract,
            &xs,
            &ys,
            prec,
            Nearest
        ));
        for rm in [Floor, Ceiling] {
            let r = LllFloat::dot_rm(initial.as_ref(), subtract, &xs, &ys, prec, rm);
            assert!(fits(&r, prec));
            assert!(dot_error_ok(
                &r,
                initial.as_ref(),
                subtract,
                &xs,
                &ys,
                prec,
                rm
            ));
        }
        assert_eq!(canonical(&r), out);
    };
    test(None, false, &[], &[], 64, "0");
    // - only an initial value
    test(Some(("5", 3)), false, &[], &[], 64, "5 * 2^3");
    // - zero initial value
    test(
        Some(("0", 0)),
        false,
        &[("3", 0)],
        &[("5", 0)],
        64,
        "15 * 2^0",
    );
    // - zero term
    test(
        None,
        false,
        &[("0", 0), ("3", 0)],
        &[("7", 0), ("5", 0)],
        64,
        "15 * 2^0",
    );
    // - cancellation
    test(
        None,
        false,
        &[("1", 0), ("1", 0)],
        &[("1", 0), ("-1", 0)],
        64,
        "0",
    );
    // - subtract, negative result
    test(
        Some(("1", 0)),
        true,
        &[("3", 0)],
        &[("5", 0)],
        64,
        "-7 * 2^1",
    );
    // - a term below the accumulator
    test(
        None,
        false,
        &[("1", 200), ("1", -200)],
        &[("1", 0), ("1", 0)],
        64,
        "1 * 2^200",
    );
    // - a term shifted by at least a limb, using the high limbs of the mantissas
    test(
        None,
        false,
        &[
            ("340282366920938463463374607431768211455", 0),
            ("340282366920938463463374607431768211455", -70),
        ],
        &[
            ("340282366920938463463374607431768211455", 0),
            ("340282366920938463463374607431768211453", 0),
        ],
        128,
        "170141183460469231731831418903959961599 * 2^129",
    );
    // - several limbs, rounding
    test(
        Some(("-12345678901234567890123456789", 10)),
        false,
        &[("1267650600228229401496703205375", 0), ("-1267650600228229401496703205373", -3)],
        &[("1267650600228229401496703205361", -100), ("1237940039285380274899124223", 7)],
        100,
        "-1267650600228229401496703204923 * 2^94",
    );
}

#[test]
fn test_directed() {
    let test = |m1, e1, m2, e2, prec, out: &[&str]| {
        let x = float(m1, e1);
        let y = float(m2, e2);
        let mut results = Vec::new();
        for rm in [Floor, Ceiling] {
            let s = x.add_rm(&y, prec, rm);
            let d = x.sub_rm(&y, prec, rm);
            let p = x.mul_rm(&y, prec, rm);
            assert_same(&s, &ref_add_rm(&x, &y, prec, rm));
            assert_same(&d, &ref_sub_rm(&x, &y, prec, rm));
            assert_same(
                &p,
                &ref_round_rm(&x.mantissa * &y.mantissa, e1 + e2, prec, rm),
            );
            results.push(canonical(&s));
            results.push(canonical(&d));
            results.push(canonical(&p));
        }
        assert_eq!(results, out);
    };
    test(
        "1",
        0,
        "1",
        -10,
        3,
        &["1 * 2^0", "7 * 2^-3", "1 * 2^-10", "5 * 2^-2", "1 * 2^0", "1 * 2^-10"],
    );
    test(
        "-7",
        0,
        "3",
        0,
        2,
        &["-1 * 2^2", "-3 * 2^2", "-3 * 2^3", "-1 * 2^2", "-1 * 2^3", "-1 * 2^4"],
    );
    test(
        "5",
        0,
        "-3",
        0,
        2,
        &["1 * 2^1", "1 * 2^3", "-1 * 2^4", "1 * 2^1", "1 * 2^3", "-3 * 2^2"],
    );
    test(
        "1",
        100,
        "-1",
        0,
        10,
        &["1023 * 2^90", "1 * 2^100", "-1 * 2^100", "1 * 2^100", "513 * 2^91", "-1 * 2^100"],
    );
}

#[test]
fn test_div_sqrt_directed() {
    let test = |m1, e1, m2, e2, prec, out: &[&str]| {
        let x = float(m1, e1);
        let y = float(m2, e2);
        let mut results = Vec::new();
        for rm in [Floor, Ceiling, Nearest] {
            let q = x.div_rm(&y, prec, rm);
            assert_same(&q, &ref_div_rm(&x, &y, prec, rm));
            results.push(canonical(&q));
            let r = abs(&x).sqrt_rm(prec, rm);
            assert_same(&r, &ref_sqrt_rm(&abs(&x), prec, rm));
            results.push(canonical(&r));
        }
        assert_eq!(results, out);
    };
    test(
        "2",
        0,
        "3",
        0,
        4,
        &["5 * 2^-3", "11 * 2^-3", "11 * 2^-4", "3 * 2^-1", "11 * 2^-4", "11 * 2^-3"],
    );
    test(
        "-1",
        0,
        "3",
        0,
        10,
        &["-683 * 2^-11", "1 * 2^0", "-341 * 2^-10", "1 * 2^0", "-683 * 2^-11", "1 * 2^0"],
    );
    test(
        "9",
        -2,
        "1",
        0,
        1,
        &["1 * 2^1", "1 * 2^0", "1 * 2^2", "1 * 2^1", "1 * 2^1", "1 * 2^1"],
    );
    test("0", 0, "7", 3, 5, &["0", "0", "0", "0", "0", "0"]);
    test(
        "1",
        1001,
        "-1",
        0,
        64,
        &[
            "-1 * 2^1001",
            "3260954456333195553 * 2^439",
            "-1 * 2^1001",
            "13043817825332782213 * 2^437",
            "-1 * 2^1001",
            "3260954456333195553 * 2^439",
        ],
    );
}

#[test]
fn test_cmp_value() {
    let test = |m1, e1, m2, e2, out| {
        let x = float(m1, e1);
        let y = float(m2, e2);
        assert_eq!(x.cmp_value(&y), out);
        assert_eq!(y.cmp_value(&x), out.reverse());
        assert_eq!(ref_cmp(&x, &y), out);
        assert_eq!(x.cmp_abs(&y), ref_cmp(&abs(&x), &abs(&y)));
        assert_eq!(y.cmp_abs(&x), ref_cmp(&abs(&y), &abs(&x)));
    };
    test("0", 0, "0", 5, Equal);
    test("0", 0, "1", -5, Less);
    test("-1", 0, "0", 0, Less);
    test("1", 1, "2", 0, Equal);
    test("3", 0, "1", 2, Less);
    test("-3", 0, "-1", 2, Greater);
    test("1", 1000000, "1", -1000000, Greater);
    test("-7", 2, "-29", 0, Greater);
}

#[test]
fn test_round_to_integer() {
    let test = |m, e, out| {
        let x = float(m, e);
        assert_eq!(x.round_to_integer().to_string(), out);
        assert_eq!(ref_round_to_integer(&x).to_string(), out);
    };
    test("0", 0, "0");
    test("5", 3, "40");
    test("1", -1, "1");
    test("-1", -1, "-1");
    test("3", -1, "2");
    test("-3", -1, "-2");
    test("5", -2, "1");
    test("-7", -2, "-2");
    test("1", -2, "0");
    test("1", -1000000, "0");
    test("-1", -1000000, "0");
}

#[test]
fn test_to_integer() {
    let test = |m, e, out| {
        assert_eq!(float(m, e).to_integer().to_string(), out);
    };
    test("0", 0, "0");
    test("5", 3, "40");
    test("-12", -2, "-3");
}

#[test]
#[should_panic]
fn to_integer_fail() {
    float("3", -1).to_integer();
}

#[test]
#[should_panic]
fn div_fail() {
    float("3", 0).div(&LllFloat::ZERO, 10);
}

// Exponents in [-128, 127] taken from the low bits of an Integer.
fn exponent(x: &Integer) -> i64 {
    i64::exact_from(&(x.unsigned_abs_ref() & Natural::from(255u32))) - 128
}

const PRECS: [u64; 7] = [1, 2, 3, 10, 53, 64, 100];

#[test]
fn lll_float_properties() {
    let mut i = 0;
    integer_quadruple_gen().test_properties(|(m1, m2, m3, e)| {
        let prec = PRECS[i % PRECS.len()];
        i += 1;
        let e1 = exponent(&e);
        let e2 = exponent(&(&e >> 8u32));
        let e3 = exponent(&(&e >> 16u32));
        let x = LllFloat {
            mantissa: m1,
            exponent: e1,
        };
        let y = LllFloat {
            mantissa: m2,
            exponent: e2,
        };
        let z = LllFloat {
            mantissa: m3,
            exponent: e3,
        };
        for r in [
            x.add(&y, prec),
            x.sub(&y, prec),
            x.mul(&y, prec),
            x.add_mul(&y, &z, prec),
            x.sub_mul(&y, &z, prec),
        ] {
            assert!(fits(&r, prec));
        }
        assert_same(&x.add(&y, prec), &ref_add(&x, &y, prec));
        assert_same(&x.add(&y, prec), &y.add(&x, prec));
        assert_same(&x.sub(&y, prec), &ref_sub(&x, &y, prec));
        assert_same(
            &x.mul(&y, prec),
            &ref_round(&x.mantissa * &y.mantissa, e1 + e2, prec),
        );
        assert_same(
            &x.add_mul(&y, &z, prec),
            &ref_add(&x, &product(&y, &z), prec),
        );
        assert_same(
            &x.sub_mul(&y, &z, prec),
            &ref_sub(&x, &product(&y, &z), prec),
        );
        if y.mantissa != 0u32 {
            let q = x.div(&y, prec);
            assert!(fits(&q, prec));
            assert_same(&q, &ref_div(&x, &y, prec));
        }
        assert_eq!(x.cmp_value(&y), ref_cmp(&x, &y));
        assert_eq!(x.cmp_value(&x), Equal);
        assert_eq!(x.sign(), x.mantissa.sign());
        assert_eq!(x.round_to_integer(), ref_round_to_integer(&x));
        assert_eq!(x.cmp_abs(&y), ref_cmp(&abs(&x), &abs(&y)));
        assert_eq!(x.cmp_abs(&x), Equal);
        assert_same(&x.abs(), &abs(&x));
        assert_same(&x.neg().neg(), &x);
        assert_same(&x.neg().add(&x, prec), &LllFloat::ZERO);
        for rm in [Floor, Ceiling, Nearest] {
            let s = x.add_rm(&y, prec, rm);
            assert!(fits(&s, prec));
            assert_same(&s, &ref_add_rm(&x, &y, prec, rm));
            assert_same(&x.sub_rm(&y, prec, rm), &ref_sub_rm(&x, &y, prec, rm));
            assert_same(
                &x.mul_rm(&y, prec, rm),
                &ref_round_rm(&x.mantissa * &y.mantissa, e1 + e2, prec, rm),
            );
            assert_same(
                &x.add_mul_rm(&y, &z, prec, rm),
                &ref_add_rm(&x, &product(&y, &z), prec, rm),
            );
            if y.mantissa != 0u32 {
                assert_same(&x.div_rm(&y, prec, rm), &ref_div_rm(&x, &y, prec, rm));
            }
            let r = x.abs().sqrt_rm(prec, rm);
            assert!(fits(&r, prec));
            assert_same(&r, &ref_sqrt_rm(&x.abs(), prec, rm));
        }
        // Rounding down never exceeds rounding to nearest, which never exceeds rounding up.
        let lo = x.add_mul_rm(&y, &z, prec, Floor);
        let mid = x.add_mul(&y, &z, prec);
        let hi = x.add_mul_rm(&y, &z, prec, Ceiling);
        assert_ne!(lo.cmp_value(&mid), Greater);
        assert_ne!(mid.cmp_value(&hi), Greater);
        // A rounded value is unchanged by rounding it again.
        let r = x.add(&LllFloat::ZERO, prec);
        assert_same(&r.add(&LllFloat::ZERO, prec), &r);
    });

    integer_unsigned_pair_gen::<u64>().test_properties(|(n, prec)| {
        let prec = prec % 200 + 1;
        let x = LllFloat::from_integer(&n, prec);
        assert!(fits(&x, prec));
        assert_same(&x, &ref_round(n.clone(), 0, prec));
        assert_eq!(x.to_integer(), x.round_to_integer());
        if n.significant_bits() <= prec {
            assert_eq!(x.to_integer(), n);
        }
        assert_eq!(
            LllFloat::from_integer(&-&n, prec).to_integer(),
            -x.to_integer()
        );
    });
}

fn lll_float_dot_properties_helper(config: &GenConfig, precs: &[u64]) {
    let mut i = 0;
    integer_vec_gen().test_properties_with_config(config, |ms| {
        let prec = precs[i % precs.len()];
        let subtract = i.odd();
        let round_inputs = i % 5 != 0;
        i += 1;
        // Each element gets an exponent from the low bits of its mantissa and, usually, is rounded
        // to `prec` bits.
        let fs: Vec<LllFloat> = ms
            .iter()
            .map(|m| {
                let x = LllFloat {
                    mantissa: m.clone(),
                    exponent: exponent(m) >> 2,
                };
                if round_inputs {
                    x.add(&LllFloat::ZERO, prec)
                } else {
                    x
                }
            })
            .collect();
        let (initial, rest) = match fs.split_first() {
            Some((x, rest)) if i % 3 != 0 => (Some(x), rest),
            _ => (None, &fs[..]),
        };
        let half = rest.len() >> 1;
        let (xs, ys) = rest.split_at(half);
        let ys = &ys[..half];
        let r = LllFloat::dot(initial, subtract, xs, ys, prec);
        assert!(fits(&r, prec));
        assert!(dot_error_ok(&r, initial, subtract, xs, ys, prec, Nearest));
        let lo = LllFloat::dot_rm(initial, subtract, xs, ys, prec, Floor);
        let hi = LllFloat::dot_rm(initial, subtract, xs, ys, prec, Ceiling);
        assert!(fits(&lo, prec));
        assert!(fits(&hi, prec));
        assert!(dot_error_ok(&lo, initial, subtract, xs, ys, prec, Floor));
        assert!(dot_error_ok(&hi, initial, subtract, xs, ys, prec, Ceiling));
        assert_ne!(lo.cmp_value(&hi), Greater);
        // Subtracting is adding the negated products.
        let neg_xs: Vec<LllFloat> = xs.iter().map(LllFloat::neg).collect();
        assert_same(&r, &LllFloat::dot(initial, !subtract, &neg_xs, ys, prec));
    });
}

#[test]
fn lll_float_dot_properties() {
    lll_float_dot_properties_helper(&GenConfig::new(), &[1, 10, 32, 64, 65, 128, 200, 333]);
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 512);
    config.insert("mean_len_n", 16);
    lll_float_dot_properties_helper(&config, &[64, 128, 333, 512, 600]);
    // Long mantissas, so that the high products of 8 or more limbs are approximate.
    let mut config = GenConfig::new();
    config.insert("mean_bits_n", 2048);
    config.insert("mean_len_n", 8);
    lll_float_dot_properties_helper(&config, &[512, 1000, 1500, 2000]);
}

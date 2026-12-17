// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::cmp::Ordering::{self, *};
use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{DivRound, PowerOf2, ShrRound, Sign};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::linear_algebra::lll_float::LllFloat;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{integer_quadruple_gen, integer_unsigned_pair_gen};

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
    let bits = m.significant_bits();
    if bits <= prec {
        LllFloat {
            mantissa: m,
            exponent: e,
        }
    } else {
        let s = bits - prec;
        LllFloat {
            mantissa: m.shr_round(s, Nearest).0,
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
    let (a, b, e) = align(x, y);
    ref_round(a + b, e, prec)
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
            let q = num.div_round(den, Nearest).0;
            let q = if x.mantissa.sign() == y.mantissa.sign() {
                q
            } else {
                -q
            };
            return LllFloat {
                mantissa: q,
                exponent: x.exponent - y.exponent - k,
            };
        }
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

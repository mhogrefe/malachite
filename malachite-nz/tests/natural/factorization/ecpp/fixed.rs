// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::eta::{epsilon_arg, reduce_form};
use malachite_nz::natural::factorization::ecpp::fixed::{
    complex_abs, complex_div, complex_mul, complex_pow, complex_set_prec, complex_sqrt,
    real_round_to_integer, real_shr_round,
};
use malachite_nz::test_util::generators::{ecpp_cm_point_gen, ecpp_complex_exp_gen};
use malachite_nz::test_util::natural::factorization::ecpp::complex_ulp_distance;
use std::str::FromStr;

fn gaussian(re: &str, im: &str) -> GaussianInteger {
    GaussianInteger {
        real: Integer::from_str(re).unwrap(),
        imaginary: Integer::from_str(im).unwrap(),
    }
}

#[test]
fn test_complex_set_prec() {
    let test = |re: &str, im: &str, from: u64, to: u64, out_re: &str, out_im: &str| {
        let z = complex_set_prec(&gaussian(re, im), from, to);
        assert_eq!(z.real.to_string(), out_re);
        assert_eq!(z.imaginary.to_string(), out_im);
    };
    // - to >= from
    test("3", "-5", 2, 6, "48", "-80");
    test("-12", "20", 4, 4, "-12", "20");
    // - to < from
    test("3", "-5", 2, 1, "2", "-2");
    test("7", "-7", 3, 1, "2", "-2");
}

#[test]
fn test_complex_pow() {
    let test = |re: &str, im: &str, e: u64, p: u64, out_re: &str, out_im: &str| {
        let z = complex_pow(&gaussian(re, im), e, p);
        assert_eq!(z.real.to_string(), out_re);
        assert_eq!(z.imaginary.to_string(), out_im);
    };
    // - e == 0
    test("-37", "5", 0, 8, "256", "0");
    test("-37", "5", 1, 8, "-37", "5");
    // - a 0 bit of e
    test("3", "4", 2, 1, "-4", "12");
    // - a 1 bit of e after the leading one
    test("2", "1", 3, 0, "2", "11");
}

#[test]
fn test_complex_sqrt() {
    // values checked against a double-precision complex square root
    let test = |re: &str, im: &str, p: u64, out_re: &str, out_im: &str| {
        let s = complex_sqrt(&gaussian(re, im), p);
        assert_eq!(s.real.to_string(), out_re);
        assert_eq!(s.imaginary.to_string(), out_im);
    };
    // - z == 0
    test("0", "0", 10, "0", "0");
    // - z.real >= 0
    test("1000", "-300", 10, "1023", "-150");
    // - z.real < 0
    // - z.real < 0 && z.imaginary >= 0
    test("-1000", "300", 10, "150", "1023");
    // - z.real < 0 && z.imaginary < 0
    test("-1000", "-300", 10, "150", "-1023");
    test("-5", "-1", 3, "1", "-6");
}

#[test]
fn test_real_round_to_integer() {
    let test = |x: &str, p: u64, margin: u64, out: Option<&str>| {
        assert_eq!(
            real_round_to_integer(&Integer::from_str(x).unwrap(), p, margin),
            out.map(|n| Integer::from_str(n).unwrap())
        );
    };
    // - within 2^-margin of an integer
    test("7", 0, 0, Some("7"));
    test("5123", 10, 8, Some("5"));
    test("-5123", 10, 8, Some("-5"));
    // - not within 2^-margin of an integer
    test("5123", 10, 9, None);
    test("5632", 10, 0, Some("6"));
    test("5632", 10, 1, None);
}

#[test]
fn complex_sqrt_properties() {
    ecpp_complex_exp_gen().test_properties(|(z, p)| {
        let s = complex_sqrt(&z, p);
        // the principal root: Re s >= 0, and Im s has the sign of Im z, or is nonnegative on the
        // negative real axis
        assert!(s.real >= 0u32);
        if z.imaginary < 0u32 {
            assert!(s.imaginary <= 0u32);
        } else {
            assert!(s.imaginary >= 0u32);
        }
        // an error of e in s gives an error of about 2 |s| e in s^2
        let tolerance = (complex_abs(&s) << 2u32 >> p) + Integer::from(4u32);
        assert!(complex_ulp_distance(&complex_mul(&s, &s, p), &z) <= tolerance);
    });
}

#[test]
fn complex_div_properties() {
    ecpp_complex_exp_gen().test_properties(|(x, p)| {
        let y = GaussianInteger {
            real: x.imaginary.clone(),
            imaginary: &x.real + Integer::ONE,
        };
        if y == 0u32 {
            return;
        }
        let q = complex_div(&x, &y, p);
        // an error of e in x / y gives an error of |y| e in (x / y) y
        let tolerance = (complex_abs(&y) << 1u32 >> p) + Integer::TWO;
        assert!(complex_ulp_distance(&complex_mul(&q, &y, p), &x) <= tolerance);
    });
}

#[test]
fn real_round_to_integer_properties() {
    ecpp_complex_exp_gen().test_properties(|(z, p)| {
        let x = z.real;
        for margin in [0, p >> 1, p] {
            let n = real_shr_round(&x, p);
            let frac = (&x - (&n << p)).unsigned_abs();
            let close = frac.significant_bits() + margin <= p;
            assert_eq!(real_round_to_integer(&x, p, margin), close.then_some(n));
        }
    });
}

#[test]
fn reduce_form_properties() {
    ecpp_cm_point_gen().test_properties(|(a, b, d, _)| {
        let c = (b * b - d) / (4 * a);
        let (ar, br, cr, g) = reduce_form(a, b, c);
        // reduced, of the same discriminant
        assert_eq!(br * br - 4 * ar * cr, d);
        assert!(br.abs() <= ar && ar <= cr);
        if br.abs() == ar || ar == cr {
            assert!(br >= 0);
        }
        // g is in SL_2(Z), in normal form
        assert_eq!(g[0] * g[3] - g[1] * g[2], 1);
        assert!((g[2], g[3]) > (0, 0));
        // a reduced form is left alone
        assert_eq!(reduce_form(ar, br, cr), (ar, br, cr, [1, 0, 0, 1]));
        assert!(epsilon_arg(&g) < 24);
    });
}

#[test]
fn test_epsilon_arg() {
    // translations: eta(tau + k) = exp(pi i k / 12) eta(tau)
    for k in -30..30 {
        assert_eq!(i64::from(epsilon_arg(&[1, k, 0, 1])), k.rem_euclid(24));
    }
}

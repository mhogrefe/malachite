// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::factorization::ecpp::eta::{eta_with_pi_cache, form_c, reduce_form};
use crate::natural::factorization::ecpp::fixed::{
    complex_div, complex_mul, complex_mul_real, complex_set_prec, complex_shr_round,
    complex_square, real_sqrt,
};
use crate::natural::factorization::ecpp::fixed_exp::{cm_height_bits, exp_pi_i_rational};
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use malachite_base::num::arithmetic::traits::NegAssign;
use malachite_base::num::basic::traits::Two;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::{DivisibleBy, ModInverse};
use malachite_base::num::number_theory::traits::{CoprimeWith, ExtendedGcd, JacobiSymbol};

const GUARD_BITS: u64 = 48;

// An equivalent form (a', b', c') with gcd(a', N) = 1 and b' = b0 mod 2N (an N-system entry in the
// sense of Schertz), for a primitive form (a, b, c) of discriminant D with b0 = D mod 2. The first
// coefficient of the form transformed by [[x, u], [y, v]] in SL_2(Z) is Q(x, y): a pair (x, y) with
// gcd(Q(x, y), N) = 1 exists among small coprime pairs since the form is primitive, and is
// completed to a matrix with the extended Euclidean algorithm; a translation by k then moves b to b
// + 2 a' k = b0 mod 2N, i.e. k = (b0 - b) / 2 * a'^{-1} mod N.
//
// This is equivalent to `_nsystem_entry` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn nsystem_entry(a: &mut i64, b: &mut i64, n: i64, b0: i64, d: i64) {
    let n_u = n.unsigned_abs();
    let c = form_c(*a, *b, d);
    // Q(x, y) coprime to N, |x|, |y| small: try (1, 0), (0, 1), then a grid
    let mut ap: i64 = 0;
    let mut x: i64 = 1;
    let mut y: i64 = 0;
    let mut r = 0;
    while r <= 8 && !ap.unsigned_abs().coprime_with(n_u) {
        let mut s = -r;
        while s <= r && (r == 0 || !ap.unsigned_abs().coprime_with(n_u)) {
            x = if r == 0 { 1 } else { r };
            y = if r == 0 { 0 } else { s };
            if !x.unsigned_abs().coprime_with(y.unsigned_abs()) {
                s += 1;
                continue;
            }
            ap = *a * x * x + *b * x * y + c * y * y;
            if ap.unsigned_abs().coprime_with(n_u) {
                break;
            }
            // the pair (s, r) as well
            x = s;
            y = r;
            if !x.unsigned_abs().coprime_with(y.unsigned_abs()) {
                s += 1;
                continue;
            }
            ap = *a * x * x + *b * x * y + c * y * y;
            s += 1;
        }
        r += 1;
    }
    if !ap.unsigned_abs().coprime_with(n_u) {
        // not reached for primitive forms; leave the form alone
        return;
    }
    // complete (x, y) to [[x, u], [y, v]] with x v - y u = 1
    let (_, v, minus_u) = x.extended_gcd(y);
    let u = -minus_u;
    // b' = 2 a x u + b (x v + y u) + 2 c y v
    let bp = ((*a * x * u) << 1) + *b * (x * v + y * u) + ((c * y * v) << 1);
    // translate: k = (b0 - b') / 2 * a'^{-1} mod N
    // b0 - b' is even, so the shift is exact
    let k = ((b0 - bp) >> 1).rem_euclid(n);
    // Q is positive definite, so a' = Q(x, y) > 0 (FLINT also handles a' < 0)
    debug_assert!(ap > 0);
    let g = (ap.unsigned_abs() % n_u).mod_inverse(n_u).unwrap();
    let k = i64::exact_from(u128::from(k.unsigned_abs()) * u128::from(g) % u128::from(n_u));
    *a = ap;
    *b = bp + ((ap * k) << 1);
}

// Guard bits for the Weber value at a point equivalent to the root of the reduced form (a, b, c):
// log2 of 1 / |eta(tau)|, which divides, and of the growth of the powers taken, which is less than
// log2(e) pi Im(tau) = log2(e) pi sqrt(|D|) / (2a).
#[inline]
fn weber_guard_bits(a: i64, d: i64) -> u64 {
    cm_height_bits(a, d, 1, 2) + GUARD_BITS
}

// The Weber class invariant g at the class of the form (a, b) of discriminant D, at precision p. D
// must be one to which the invariant applies (FLINT's `_weber_ok`: 4 | D and |D| / 4 not divisible
// by 4), and the form primitive; otherwise the value is not a class invariant.
//
// The result is within about one unit in the last place. The cost is that of three evaluations of
// eta at precision about p + 2.27 sqrt(|D|) / a for the reduced form.
//
// This is equivalent to `_weber_value` from `ecpp/tower.c`, FLINT 3.7.0-dev.
#[inline]
pub fn weber_value(a0: i64, b0: i64, d: i64, p: u64) -> GaussianInteger {
    weber_value_with_pi_cache(a0, b0, d, p, &mut PiCache::default())
}

// `weber_value`, with pi from `pi`.
pub fn weber_value_with_pi_cache(
    a0: i64,
    b0: i64,
    d: i64,
    p: u64,
    pi: &mut PiCache,
) -> GaussianInteger {
    let mut a = a0;
    let mut b = b0;
    let m = d.unsigned_abs() >> 2;
    nsystem_entry(&mut a, &mut b, 48, 0, d);
    let a_red = reduce_form(a, b, form_c(a, b, d)).0;
    let w = p + weber_guard_bits(a_red, d);
    let s2 = real_sqrt(&(Integer::TWO << w), w);
    let e2 = eta_with_pi_cache(a, b, d, w, pi);
    let m_8 = m % 8;
    let mut g;
    if m_8 == 2 || m_8 == 6 {
        // f1 = eta(tau / 2) / eta(tau)
        let e1 = eta_with_pi_cache(a << 2, b << 1, d << 2, w, pi);
        g = complex_square(&complex_div(&e1, &e2, w), w);
        g = complex_shr_round(&complex_mul_real(&g, &s2, w), 1);
    } else {
        // f = zeta_48^{-1} eta((tau + 1) / 2) / eta(tau)
        let e1 = eta_with_pi_cache(a << 2, (b - (a << 1)) << 1, d << 2, w, pi);
        g = complex_div(&e1, &e2, w);
        // zeta_48^{-1} = exp(-2 pi i / 48)
        g = complex_mul(&g, &exp_pi_i_rational(-1, 24, w, pi), w);
        match m_8 {
            5 => {
                g = complex_square(&complex_square(&g, w), w);
                g = complex_shr_round(&g, 1);
            }
            3 => {
                // g = f
            }
            7 => {
                g = complex_shr_round(&complex_mul_real(&g, &s2, w), 1);
            }
            _ => {
                g = complex_square(&g, w);
                g = complex_shr_round(&complex_mul_real(&g, &s2, w), 1);
            }
        }
    }
    if d.unsigned_abs().divisible_by(3) {
        let t = complex_square(&g, w);
        g = complex_mul(&g, &t, w);
    }
    if m_8 != 3 && m_8 != 5 && 2u64.jacobi_symbol(a.unsigned_abs()) == -1 {
        g.neg_assign();
    }
    complex_set_prec(&g, w, p)
}

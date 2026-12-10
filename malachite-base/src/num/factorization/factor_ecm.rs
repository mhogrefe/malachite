// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2015 Kushagra Singh
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::arithmetic::traits::{FloorSqrt, PowerOf2};
use crate::num::basic::integers::PrimitiveInt;
use crate::num::conversion::traits::{ExactFrom, WrappingFrom};
use crate::num::exponential::traits::FloorLogBase;
use crate::num::factorization::factor::FlintRandomState;
use crate::num::factorization::traits::{IsPrime, Primes};
use crate::num::logic::traits::{BitAccess, LeadingZeros};
use crate::num::modular::traits::{ModInverse, ModMulPrecomputed};
use crate::num::number_theory::traits::{CoprimeWith, Gcd};
use alloc::vec;
use alloc::vec::Vec;

// The primorials 2, 2 * 3, 2 * 3 * 5, ..., the last less than 2^64.
//
// This is n_ecm_primorial from ulong_extras/factor_ecm.c and fmpz_factor/ecm.c, FLINT 3.7.0-dev,
// where FLINT64 is true.
#[doc(hidden)]
pub const ECM_PRIMORIALS: [u64; 15] = [
    2,
    6,
    30,
    210,
    2310,
    30030,
    510510,
    9699690,
    223092870,
    6469693230,
    200560490130,
    7420738134810,
    304250263527210,
    13082761331670030,
    614889782588491410,
];

// Whether each of lo, lo + 1, ..., hi is prime, by the sieve of Eratosthenes.
fn sieve_range(lo: u64, hi: u64) -> Vec<bool> {
    let len = usize::exact_from(hi - lo + 1);
    let mut sieve = vec![true; len];
    for x in lo..lo.saturating_add(2).min(hi + 1) {
        if x < 2 {
            sieve[usize::exact_from(x - lo)] = false;
        }
    }
    let mut p = 2;
    while p * p <= hi {
        if !p.is_prime() {
            p += 1;
            continue;
        }
        // the first multiple of p in the range that is not p itself
        let mut multiple = (lo.div_ceil(p) * p).max(p * p);
        while multiple <= hi {
            sieve[usize::exact_from(multiple - lo)] = false;
            multiple += p;
        }
        p += 1;
    }
    sieve
}

// The tables for stage II of ECM with bounds B1 and B2, shared by all curves: the primorial P, the
// range [m_min, m_max] of multipliers of P, and for each m in that range and each odd j <= (P + 1)
// / 2, whether m P + j or m P - j is a prime (only for j coprime to P).
//
// This is the stage II precomputation of n_factor_ecm from ulong_extras/factor_ecm.c and of
// fmpz_factor_ecm from fmpz_factor/ecm.c, FLINT 3.7.0-dev.
#[doc(hidden)]
pub struct EcmStageIiTables {
    pub p: u64,
    pub m_min: u64,
    pub m_max: u64,
    pub max_j: u64,
    // (max_j + 1) entries per multiplier
    pub prime_table: Vec<bool>,
}

impl EcmStageIiTables {
    #[doc(hidden)]
    pub fn new(b1: u64, b2: u64) -> Self {
        let max_p = b2.floor_sqrt();
        let mut j = 1;
        while j < ECM_PRIMORIALS.len() && ECM_PRIMORIALS[j] < max_p {
            j += 1;
        }
        let p = ECM_PRIMORIALS[j - 1];
        let m_min = (b1 + (p >> 1)) / p;
        let m_max = (b2 - (p >> 1)).div_ceil(p);
        assert!(m_max >= m_min, "B1 > B2 encountered");
        let max_j = (p + 1) >> 1;
        let m_diff = usize::exact_from(m_max - m_min + 1);
        let width = usize::exact_from(max_j + 1);
        // FLINT tests each m P + j and m P - j with n_is_prime; they lie in [lo, hi], which is
        // sieved instead
        let lo = (m_min * p).saturating_sub(max_j);
        let hi = m_max * p + max_j;
        let sieve = sieve_range(lo, hi);
        let is_prime = |x: u64| {
            if x >= lo && x <= hi {
                sieve[usize::exact_from(x - lo)]
            } else {
                x.is_prime()
            }
        };
        // the odd j coprime to P: FLINT's GCD_table
        let coprime: Vec<u64> = (1..=max_j)
            .step_by(2)
            .filter(|&j| j.coprime_with(p))
            .collect();
        let mut prime_table = vec![false; m_diff * width];
        for (i, row) in prime_table.chunks_exact_mut(width).enumerate() {
            let m = m_min + u64::wrapping_from(i);
            for &j in &coprime {
                // with m = 0, FLINT's m P - j wraps around
                row[usize::exact_from(j)] =
                    is_prime(m * p + j) || is_prime((m * p).wrapping_sub(j));
            }
        }
        Self {
            p,
            m_min,
            m_max,
            max_j,
            prime_table,
        }
    }

    // Whether m P + j or m P - j is prime, for an odd j coprime to P.
    #[doc(hidden)]
    #[inline]
    pub fn is_prime_entry(&self, m: u64, j: u64) -> bool {
        let width = usize::exact_from(self.max_j + 1);
        self.prime_table[usize::exact_from(m - self.m_min) * width + usize::exact_from(j)]
    }
}

// The state of word-sized ECM: n shifted left so that its top bit is set, and the values, which are
// residues mod the unshifted n, likewise shifted (multiplication shifts the product back).
//
// This is n_ecm_s from ulong_extras.h, FLINT 3.7.0-dev.
struct EcmWord {
    n: u64,
    // the precomputed inverse of n, for multiplication
    inverse: u64,
    norm: u64,
    one: u64,
    x: u64,
    z: u64,
    a24: u64,
}

impl EcmWord {
    // This is n_mulmod_preinv from ulong_extras.h, FLINT 3.7.0-dev, on shifted values: the product
    // of x 2^norm and y 2^norm is shifted back to (x y mod n) 2^norm.
    #[inline]
    fn mul(&self, x: u64, y: u64) -> u64 {
        let x = x >> self.norm;
        if x < self.n && y < self.n {
            x.mod_mul_precomputed(y, self.n, &self.inverse)
        } else {
            // for n < 5, FLINT's shifted constants, such as 4 2^norm, are not reduced, and its
            // multiplication still gives the remainder
            u64::wrapping_from((u128::from(x) * u128::from(y)) % u128::from(self.n))
        }
    }

    #[inline]
    const fn add(&self, x: u64, y: u64) -> u64 {
        let (sum, overflow) = x.overflowing_add(y);
        if overflow || sum >= self.n {
            sum.wrapping_sub(self.n)
        } else {
            sum
        }
    }

    #[inline]
    const fn sub(&self, x: u64, y: u64) -> u64 {
        if x >= y {
            x - y
        } else {
            x.wrapping_sub(y).wrapping_add(self.n)
        }
    }

    // P (x : z) = P1 (x1 : z1) + P2 (x2 : z2), where P0 (x0 : z0) is P2 - P1.
    //
    // This is n_factor_ecm_add from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev.
    fn add_points(&self, x1: u64, z1: u64, x2: u64, z2: u64, x0: u64, z0: u64) -> (u64, u64) {
        if z1 == 0 {
            return (x2, z2);
        }
        if z2 == 0 {
            return (x1, z1);
        }
        if z0 == 0 {
            return self.double(x1, z1);
        }
        let u = self.mul(self.sub(x2, z2), self.add(x1, z1));
        let v = self.mul(self.sub(x1, z1), self.add(x2, z2));
        let w = self.add(u, v);
        let v = self.sub(v, u);
        let w = self.mul(w, w);
        let v = self.mul(v, v);
        (self.mul(z0, w), self.mul(x0, v))
    }

    // P (x : z) = 2 P0 (x0 : z0).
    //
    // This is n_factor_ecm_double from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev.
    fn double(&self, x0: u64, z0: u64) -> (u64, u64) {
        if z0 == 0 {
            return (x0, 0);
        }
        let u = self.add(x0, z0);
        let u = self.mul(u, u);
        let v = self.sub(x0, z0);
        let v = self.mul(v, v);
        let x = self.mul(u, v);
        let w = self.sub(u, v);
        let u = self.add(self.mul(w, self.a24), v);
        (x, self.mul(w, u))
    }

    // k P0 (x0 : z0), by the Montgomery ladder.
    //
    // This is n_factor_ecm_mul_montgomery_ladder from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev.
    fn ladder(&self, x0: u64, z0: u64, k: u64) -> (u64, u64) {
        if k == 0 {
            return (0, 0);
        }
        if k == 1 {
            return (x0, z0);
        }
        let (mut x1, mut z1) = (x0, z0);
        let (mut x2, mut z2) = self.double(x0, z0);
        for i in (0..u64::WIDTH - LeadingZeros::leading_zeros(k) - 1).rev() {
            if k.get_bit(i) {
                (x1, z1) = self.add_points(x1, z1, x2, z2, x0, z0);
                (x2, z2) = self.double(x2, z2);
            } else {
                (x2, z2) = self.add_points(x1, z1, x2, z2, x0, z0);
                (x1, z1) = self.double(x1, z1);
            }
        }
        (x1, z1)
    }

    // Selects the Montgomery curve and starting point given by Suyama's parameterization with
    // parameter sig (shifted). Returns the factor (shifted) if one is found on the way.
    //
    // This is n_factor_ecm_select_curve from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev. When the
    // value to invert is 0 mod n, FLINT leaves the curve and point half-computed, and the stages
    // run on them; so does this.
    fn select_curve(&mut self, sig: u64) -> Option<u64> {
        let norm = self.norm;
        let u = sig;
        let v = self.mul(u, 4 << norm);
        let w = self.mul(u, u);
        let u = self.sub(w, 5 << norm);
        let w = self.mul(u, u);
        self.x = self.mul(w, u);
        let w = self.mul(v, v);
        self.z = self.mul(w, v);
        let w = self.mul(self.x, v);
        let t = self.mul(w, 4 << norm);
        let w = self.mul(u, 3 << norm);
        let u = self.sub(v, u);
        let v = self.add(v, w);
        let w = self.mul(u, u);
        let u = self.mul(u, w);
        self.a24 = self.mul(u, v);
        let v = self.mul(t, self.z);
        // n_gcdinv on the shifted values: the gcd is (gcd of the unshifted values) 2^norm, and the
        // cofactor, reduced mod the unshifted n, is the inverse of the unshifted v
        let n_unshifted = self.n >> norm;
        let v_unshifted = v >> norm;
        let g = v_unshifted.gcd(n_unshifted) << norm;
        if g == self.n {
            return None;
        } else if g > self.one {
            return Some(g);
        }
        let u = v_unshifted.mod_inverse(n_unshifted).unwrap() << norm;
        let v = self.mul(u, t);
        self.x = self.mul(self.x, v);
        let v = self.mul(u, self.z);
        let w = self.mul(self.a24, v);
        self.a24 = self.add(w, 2 << norm);
        self.a24 >>= 2;
        self.a24 >>= norm;
        self.a24 <<= norm;
        self.z = self.one;
        None
    }

    // Stage I: multiplies the point by the largest power of each prime not exceeding B1, checking
    // gcd(z, n) after each prime. Returns the factor (shifted) if one is found.
    //
    // This is n_factor_ecm_stage_I from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev.
    fn stage_i(&mut self, primes: &[u64], b1: u64) -> Option<u64> {
        for &p in primes {
            for _ in 0..b1.floor_log_base(p) {
                (self.x, self.z) = self.ladder(self.x, self.z, p);
            }
            let f = self.z.gcd(self.n);
            if f > self.one && f < self.n {
                return Some(f);
            }
        }
        None
    }

    // Stage II, with the standard continuation using baby steps j Q0 for odd j and giant steps m P
    // Q0. Returns the factor (shifted) if one is found.
    //
    // This is n_factor_ecm_stage_II from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev.
    fn stage_ii(&self, tables: &EcmStageIiTables) -> Option<u64> {
        let half = usize::exact_from(tables.max_j >> 1);
        // arr[j] = (2 j + 1) Q0, as (x, z)
        let mut arr = vec![(0, 0); half + 1];
        let mut g = self.one;
        arr[0] = (self.x, self.z);
        let (q0_x2, q0_z2) = self.double(self.x, self.z);
        arr[1] = self.add_points(q0_x2, q0_z2, self.x, self.z, self.x, self.z);
        for j in 2..=half {
            let ((x1, z1), (x0, z0)) = (arr[j - 1], arr[j - 2]);
            arr[j] = self.add_points(x1, z1, q0_x2, q0_z2, x0, z0);
        }
        let (q_x, q_z) = self.ladder(self.x, self.z, tables.p);
        let mut r = self.ladder(q_x, q_z, tables.m_min);
        // m_min is 0 when B1 < P / 2, and then FLINT's m_min - 1 wraps around
        let mut qd = self.ladder(q_x, q_z, tables.m_min.wrapping_sub(1));
        for m in tables.m_min..=tables.m_max {
            for j in (1..=tables.max_j).step_by(2) {
                if tables.is_prime_entry(m, j) {
                    let (x, z) = arr[usize::exact_from(j >> 1)];
                    let a = self.mul(r.0, z);
                    let b = self.mul(r.1, x);
                    g = self.mul(g, self.sub(a, b));
                }
            }
            // R = R + Q, with difference Qd; then Qd is the old R
            let next = self.add_points(r.0, r.1, q_x, q_z, qd.0, qd.1);
            qd = r;
            r = next;
        }
        let f = g.gcd(self.n);
        if f > self.one && f < self.n {
            Some(f)
        } else {
            None
        }
    }
}

// The elliptic curve method on the nonzero n, with up to `curves` curves, stage I bound B1, and
// stage II bound B2, drawing each curve's parameter from `state`. Returns a factor of n other than
// 1 and n, and the stage that found it (0 while selecting the curve, 1 or 2), or None.
//
// This is n_factor_ecm from ulong_extras/factor_ecm.c, FLINT 3.7.0-dev, where FLINT64 is true,
// which reports the stage as -1, 1, or 2.
#[doc(hidden)]
pub fn u64_factor_ecm(
    state: &mut FlintRandomState,
    n: u64,
    curves: u64,
    b1: u64,
    b2: u64,
) -> Option<(u64, u8)> {
    assert_ne!(n, 0);
    let norm = LeadingZeros::leading_zeros(n);
    let n_shifted = n << norm;
    let mut ecm = EcmWord {
        n: n_shifted,
        inverse: u64::precompute_mod_mul_data(&n_shifted),
        norm,
        one: u64::power_of_2(norm),
        x: 0,
        z: 0,
        a24: 0,
    };
    let primes: Vec<u64> = u64::primes().take_while(|&p| p <= b1).collect();
    let tables = EcmStageIiTables::new(b1, b2);
    for _ in 0..curves {
        let sig = state.next_below(n);
        // n_addmod(sig, 7, n), which, for n <= 7, does not reduce the sum
        let sig = if n.wrapping_sub(7) > sig {
            sig + 7
        } else {
            sig.wrapping_add(7).wrapping_sub(n)
        };
        let sig = sig << norm;
        if let Some(f) = ecm.select_curve(sig) {
            return Some((f >> norm, 0));
        }
        if let Some(f) = ecm.stage_i(&primes, b1) {
            return Some((f >> norm, 1));
        }
        if let Some(f) = ecm.stage_ii(&tables) {
            return Some((f >> norm, 2));
        }
    }
    None
}

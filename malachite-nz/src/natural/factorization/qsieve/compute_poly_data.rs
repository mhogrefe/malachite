// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2006, 2011, 2016 William Hart
//
//      Copyright © 2015 Nitin Kumar
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::factorization::qsieve::{QsPoly, QsState, natural_mod_u64};
use core::cmp::Ordering::*;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{DivExact, Parity, Square};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::comparison::traits::OrdProduct;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{DivisibleBy, ModInverse};

// The number of attempts to find a new A for s > 3.
//
// This is QS_NEXT_A_ATTEMPTS from qsieve/compute_poly_data.c, FLINT 3.7.0-dev.
const QS_NEXT_A_ATTEMPTS: u64 = 100000;

// Computes a b mod p, for a, b < p < 2^32, so that the product fits in a u64.
#[inline]
fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    debug_assert!(a < p && b < p && p >> 32 == 0);
    a * b % p
}

// Computes a^(-1) mod p, for p prime and a mod p != 0.
#[inline]
fn inv_mod(a: u64, p: u64) -> u64 {
    (a % p).mod_inverse(p).unwrap()
}

impl QsState {
    #[inline]
    fn fb_p(&self, i: usize) -> u64 {
        u64::exact_from(self.factor_base[i].p)
    }

    // Has this A been used already? If not, records it.
    //
    // This is qsieve_A_is_new from qsieve/compute_poly_data.c, FLINT 3.7.0-dev.
    fn a_is_new(&mut self, a: &Natural) -> bool {
        if self.a_used.contains(a) {
            return false;
        }
        self.a_used.push(a.clone());
        true
    }

    // This is qsieve_A_rand from qsieve/compute_poly_data.c, FLINT 3.7.0-dev: xorshift64.
    const fn a_rand(&mut self, n: u64) -> u64 {
        let mut x = self.a_rand;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.a_rand = x;
        x % n
    }

    // Computes the bounds for an optimal A, the optimal number of factors of A, and the first A (a
    // product of factor base primes), and sets up the data for the lexicographic ordering of
    // subsequent A's. Returns false if this fails, which should only happen if the tuning
    // parameters are badly off.
    //
    // We try to compute A such that:
    // - A is close to its ideal value, sqrt(2 kn) / M, where M is the size of the sieve;
    // - A has no small prime factors, which would decrease the number of relations;
    // - A has no prime factors that are too large, which would make the first condition hard to
    //   meet;
    // - A has as many factors as possible, to obtain many polynomials.
    //
    // If the optimal number of factors of A is at most 3, we take every possible product of factor
    // base primes in the allowed range, as we will need as many A's as we can get. Otherwise we
    // pick s - 1 factors among the primes whose indices (counted from the smallest allowed factor)
    // are not divisible by 4, and choose the last factor, whose index is divisible by 4, to bring A
    // close to its optimal value.
    //
    // This is qsieve_init_A from qsieve/compute_poly_data.c, FLINT 3.7.0-dev.
    pub(crate) fn init_a(&mut self) -> bool {
        let lower_bound = &self.target_a >> 1u32;
        let upper_bound = &self.target_a << 1u32;
        let bits = self.target_a.significant_bits();
        // Compute the indices of the points in the factor base where the number of bits of the
        // primes increases, starting with the first non-small prime: factor_bound[0] is the index
        // of the first non-small prime, and factor_bound[j] that of the first prime with more than
        // j bits.
        let mut factor_bound = [0usize; 40];
        let mut j = 0;
        for (i, prime) in self
            .factor_base
            .iter()
            .enumerate()
            .take(self.num_primes)
            .skip(self.small_primes)
        {
            let size = usize::from(prime.size);
            if size != j {
                factor_bound[j] = i;
                j = size;
            }
        }
        // This loop, from msieve, tries to determine the number of factors, such that there are
        // enough primes to choose the factors of A from.
        let mut i: u64 = if bits > 210 {
            15
        } else if bits > 190 {
            13
        } else if bits > 180 {
            12
        } else {
            11
        };
        let mut low = 0;
        let mut high = 0;
        let mut num_factors = 0;
        let fbi = |k: u64| factor_bound[usize::exact_from(k)];
        while i > 7 {
            num_factors = bits / i;
            let rem = bits % i;
            // factor too large or not enough factors
            if fbi(i) == 0 || num_factors == 1 {
                i -= 1;
                continue;
            }
            // Let n = bits, num_factors = floor(n / i), and rem = n - i num_factors. We can only
            // guarantee that the bounds cover [2^(n - 1), 2^n]. When the factor base is very small,
            // the algorithm is forced to use very small primes, which grow too rapidly; to
            // compensate, we allow primes that are half the size on the lower end.
            let below = u64::from(i <= 10);
            if rem == 0 && num_factors > 2 && fbi(i + 1) > 0 && fbi(i - 1 - below) > 0 {
                // the optimal case: primes in [2^(i - 1), 2^(i + 1)], products in [2^(n - n / i),
                // 2^(n + n / i)]
                low = fbi(i - 1 - below);
                high = fbi(i + 1);
                // If this would reuse the same range as before (which failed to give enough A's),
                // try a wider range by continuing to smaller i.
                if i64::exact_from(low) != self.low || i64::exact_from(high) != self.high {
                    break;
                }
            } else if rem <= num_factors {
                // some bits left over: primes in [2^i, 2^(i + 2)], products in [2^(n - rem), 2^(n -
                // rem + 2 num_factors)]
                let below = u64::from(i <= 9);
                if num_factors > 2 && fbi(i + 2) > 0 && fbi(i - below) > 0 {
                    low = fbi(i - below);
                    high = fbi(i + 2);
                    if i64::exact_from(low) != self.low || i64::exact_from(high) != self.high {
                        break;
                    }
                }
            } else if i - rem <= num_factors {
                // nearly enough bits for an extra factor: primes in [2^(i - 1), 2^(i + 1)],
                // products in [2^(n + (i - rem) - num_factors - 1), 2^(n + (i - rem) + num_factors
                // + 1)]
                if fbi(i + 1) > 0 && fbi(i - 1 - below) > 0 {
                    num_factors += 1;
                    low = fbi(i - 1 - below);
                    high = fbi(i + 1);
                    if i64::exact_from(low) != self.low || i64::exact_from(high) != self.high {
                        break;
                    }
                }
            }
            i -= 1;
        }
        // not successful: this must be a small factorization
        if i == 7 {
            num_factors = if bits >= 15 { 3 } else { 2 };
            low = self.small_primes;
            high = self.num_primes;
        }
        let s = usize::exact_from(num_factors);
        self.s = s;
        // Save low and high now, so that even if this fails, the next call knows which parameters
        // were attempted and can try a different (wider) range.
        let low = i64::exact_from(low);
        let high = i64::exact_from(high);
        self.low = low;
        self.high = high;
        self.poly_init();
        let span = high - low;
        let low_u = usize::exact_from(low);
        // the index in the factor base of the t-th prime whose index is not divisible by 4
        let idx = |t: u64| usize::exact_from((t << 2) / 3 + 1) + low_u;
        let mut prod: Natural;
        let mut m: i64 = 0;
        let mut h: i64;
        if s <= 3 {
            // a small factorization: we will need all possible triples
            h = i64::exact_from(s);
            // start with the first s allowed primes
            prod = Natural::ONE;
            for j in 0..s {
                self.curr_subset[j] = j as u64;
                // save the first tuple in case of a restart
                self.first_subset[j] = j as u64;
            }
            for j in 0..s {
                let ind = usize::exact_from(self.curr_subset[j]) + low_u;
                prod *= Natural::from(self.fb_p(ind));
                self.a_ind[j] = ind;
            }
        } else {
            h = i64::exact_from(s - 1);
            // the first s - 1 allowed primes, with indices not 0 mod 4
            for (j, t) in self.curr_subset[..s - 1].iter_mut().enumerate() {
                *t = j as u64;
            }
            // The initial subset gives the smallest possible product. If even that product times
            // the smallest prime with index 0 mod 4 exceeds the upper bound, so does every later
            // subset.
            prod = Natural::ONE;
            for j in 0..s - 1 {
                prod *= Natural::from(self.fb_p(idx(self.curr_subset[j])));
            }
            if Natural::cmp_product(&prod, &Natural::from(self.fb_p(low_u)), &upper_bound)
                == Greater
            {
                fail_on_untested_path("natural qsieve, init_a, smallest product too large");
                return false;
            }
            // search until we find an A of the right size, or run out of allowed primes
            let last;
            loop {
                if i64::exact_from(((self.curr_subset[0] + s as u64 - 2) << 2) / 3) >= span {
                    fail_on_untested_path("natural qsieve, init_a, ran out of allowed primes");
                    return false;
                }
                prod = Natural::ONE;
                for j in 0..s - 1 {
                    prod *= Natural::from(self.fb_p(idx(self.curr_subset[j])));
                }
                // binary search for the final prime
                let mut lo: i64 = 0;
                let mut hi: i64 = (span >> 2) - 1;
                let mut found = None;
                while lo < hi {
                    let mid = lo + ((hi - lo) >> 1);
                    let temp =
                        &prod * Natural::from(self.fb_p(usize::exact_from((mid << 2) + low)));
                    if lower_bound > temp {
                        lo = mid + i64::from(lo == mid);
                    } else if temp > upper_bound {
                        hi = mid - i64::from(hi == mid);
                    } else {
                        found = Some(usize::exact_from((mid << 2) + low));
                        break;
                    }
                }
                if let Some(f) = found {
                    last = f;
                    break;
                }
                // The (s - 1)-tuple failed; step to the next one.
                h = if ((m + h + 1) << 2) / 3 >= span {
                    h + 1
                } else {
                    1
                };
                // h must not exceed s - 1: if it does, the index s - h - 1 goes negative and we
                // have exhausted all (s - 1)-subsets
                if h >= i64::exact_from(s) {
                    fail_on_untested_path("natural qsieve, init_a, all (s - 1)-subsets exhausted");
                    return false;
                }
                m = i64::exact_from(self.curr_subset[s - usize::exact_from(h) - 1]) + 1;
                for j in 0..usize::exact_from(h) {
                    self.curr_subset[s + j - usize::exact_from(h) - 1] = (m as u64) + j as u64;
                }
            }
            self.a_ind[s - 1] = last;
            prod *= Natural::from(self.fb_p(last));
            for j in 0..s - 1 {
                self.a_ind[j] = idx(self.curr_subset[j]);
            }
            // save the first tuple for restarts
            for j in 0..s - 1 {
                self.first_subset[j] = self.curr_subset[j];
            }
        }
        if s > 3 {
            // save the s-th factor of A for restarts
            self.j = self.a_ind[s - 1];
        }
        self.h = h;
        self.m = m;
        self.low = low;
        self.high = high;
        self.span = span;
        // the A's used for this factor base, starting with this one
        self.a_used.clear();
        self.a_window = 0;
        self.a_is_new(&prod);
        self.a = prod;
        self.low_bound = lower_bound;
        self.upp_bound = upper_bound;
        true
    }

    // Computes the next coefficient A. Returns false if no new one is found, which should not
    // happen unless the tuning parameters are badly off.
    //
    // For s > 3, the first s - 1 factors of A are chosen at random from the allowed factor base
    // primes whose index (counted from low) is not divisible by 4, and the last, among those whose
    // index is divisible by 4, is chosen to bring A within a factor of two of its optimal value.
    // A's that were already used are rejected.
    //
    // This is qsieve_next_A from qsieve/compute_poly_data.c, FLINT 3.7.0-dev.
    pub(crate) fn next_a(&mut self) -> bool {
        let s = self.s;
        let low = self.low;
        let span = self.span;
        let mut h = self.h;
        let mut m = self.m;
        let mut prod = Natural::ZERO;
        let mut ret = true;
        if s <= 3 {
            let s_i = i64::exact_from(s);
            if i64::exact_from(self.curr_subset[0]) == span - s_i + 1 {
                fail_on_untested_path("natural qsieve, next_a, all triples used");
                ret = false;
            } else {
                h = if m >= span - h { h + 1 } else { 1 };
                m = i64::exact_from(self.curr_subset[usize::exact_from(s_i - h)]) + 1;
                for j in 0..h {
                    self.curr_subset[usize::exact_from(s_i + j - h)] = (m + j) as u64;
                }
                prod = Natural::ONE;
                for j in 0..s {
                    let ind = usize::exact_from(i64::exact_from(self.curr_subset[j]) + low);
                    prod *= Natural::from(self.fb_p(ind));
                    self.a_ind[j] = ind;
                }
            }
            self.h = h;
            self.m = m;
        } else {
            // the number of allowed positions t for the first s - 1 factors, which have index low +
            // 4 t / 3 + 1, and for the last, which has index low + 4 u
            let mut n1: i64 = 0;
            while (n1 << 2) / 3 + 1 < span {
                n1 += 1;
            }
            let n4 = (span + 3) >> 2;
            ret = false;
            let s_i = i64::exact_from(s);
            if n1 >= s_i - 1 && n4 >= 1 {
                // The first factors are drawn from the w smallest allowed primes, where w is
                // adjusted as we go so that the product typically lands in range.
                let wmin = n1.min(s_i + 4);
                let mut w = self.a_window;
                if w <= 0 || w > n1 {
                    w = n1;
                }
                for _ in 0..QS_NEXT_A_ATTEMPTS {
                    w = w.max(wmin);
                    // random distinct positions for the first s - 1 factors
                    for j in 0..s - 1 {
                        loop {
                            let t = self.a_rand(w as u64);
                            if !self.curr_subset[..j].contains(&t) {
                                self.curr_subset[j] = t;
                                break;
                            }
                        }
                    }
                    prod = Natural::ONE;
                    for j in 0..s - 1 {
                        let ind = usize::exact_from(
                            i64::exact_from((self.curr_subset[j] << 2) / 3 + 1) + low,
                        );
                        prod *= Natural::from(self.fb_p(ind));
                    }
                    // binary search for the final prime
                    let mut lo: i64 = 0;
                    let mut hi: i64 = n4 - 1;
                    let mut mid = 0;
                    let mut temp = Natural::ZERO;
                    while lo <= hi {
                        mid = lo + ((hi - lo) >> 1);
                        temp =
                            &prod * Natural::from(self.fb_p(usize::exact_from((mid << 2) + low)));
                        if self.low_bound > temp {
                            lo = mid + 1;
                        } else if temp > self.upp_bound {
                            hi = mid - 1;
                        } else {
                            break;
                        }
                    }
                    if lo > hi {
                        // no final prime brings A in range
                        w = if lo == 0 {
                            // the product is too large
                            w - 1 - (w >> 4)
                        } else {
                            // the product is too small
                            n1.min(w + 1 + (w >> 4))
                        };
                        continue;
                    }
                    if !self.a_is_new(&temp) {
                        continue;
                    }
                    for j in 0..s - 1 {
                        self.a_ind[j] = usize::exact_from(
                            i64::exact_from((self.curr_subset[j] << 2) / 3 + 1) + low,
                        );
                    }
                    self.a_ind[s - 1] = usize::exact_from((mid << 2) + low);
                    prod = temp;
                    ret = true;
                    break;
                }
                self.a_window = w;
            }
        }
        if ret {
            self.a = prod;
        }
        ret
    }

    // Precomputes the data for the polynomials that depends only on the current A and the factor
    // base primes, not on the current B (A_inv, A_divp, B0_terms, B_terms, and A_inv2B), computes
    // the first B, and computes the roots of the first polynomial modulo the factor base primes.
    //
    // This is qsieve_init_poly_first from qsieve/compute_poly_data.c, FLINT 3.7.0-dev. FLINT
    // reduces single-limb values with a precomputed inverse, and others with a division; both give
    // the same residues.
    pub(crate) fn init_poly_first(&mut self) {
        let s = self.s;
        let mut b = Natural::ZERO;
        // A_divp[i] = A / p_i, B0_terms[i] = min(gamma_i, p_i - gamma_i), where gamma_i = sqrt(kn)
        // / A_divp[i] mod p_i, B_terms[i] = A_divp[i] B0_terms[i], and the first B coefficient for
        // the current A
        for i in 0..s {
            let ind = self.a_ind[i];
            let p = self.fb_p(ind);
            self.a_divp[i] = (&self.a).div_exact(Natural::from(p));
            let temp = inv_mod(natural_mod_u64(&self.a_divp[i], p), p);
            let mut b0 = mul_mod(temp, u64::exact_from(self.sqrts[ind]), p);
            if b0 > (p >> 1) {
                b0 = p - b0;
            }
            self.b0_terms[i] = b0;
            self.b_terms[i] = &self.a_divp[i] * Natural::from(b0);
            b += &self.b_terms[i];
        }
        // A_inv[k] = A^(-1) mod p_k
        for k in 3..self.num_primes {
            let p = self.fb_p(k);
            let temp = self.fb_mod(&self.a, k);
            self.a_inv[k] = if temp == 0 { 0 } else { inv_mod(temp, p) };
        }
        // A_inv2B[i][k] = 2 B_terms[i] A^(-1) mod p_k
        let stride = self.a_inv.len();
        for k in 3..self.num_primes {
            let p = self.fb_p(k);
            for i in 0..s {
                let mut temp = self.fb_mod(&self.b_terms[i], k);
                temp <<= 1;
                if temp >= p {
                    temp -= p;
                }
                self.a_inv2b[i * stride + k] = mul_mod(temp, self.a_inv[k], p) as u32;
            }
        }
        // the roots of the first polynomial modulo the factor base primes
        for k in 3..self.num_primes {
            let p = self.fb_p(k);
            let sqrt = u64::exact_from(self.sqrts[k]);
            // the first root
            let mut temp = self.fb_mod(&b, k);
            temp = sqrt + p - temp;
            if temp >= p {
                temp -= p;
            }
            temp = mul_mod(temp, self.a_inv[k], p);
            temp += (self.sieve_size >> 1) as u64;
            temp %= p;
            // the second root
            let mut temp2 = mul_mod(sqrt, self.a_inv[k], p);
            temp2 <<= 1;
            if temp2 >= p {
                temp2 -= p;
            }
            temp2 = temp + p - temp2;
            if temp2 >= p {
                temp2 -= p;
            }
            let (r1, r2) = if temp2 > temp {
                (temp, temp2)
            } else {
                (temp2, temp)
            };
            self.soln1[k] = i32::exact_from(r1);
            self.soln2[k] = i32::exact_from(r2);
        }
        // zero out the roots corresponding to factors of A
        for i in 0..s {
            self.soln1[self.a_ind[i]] = 0;
            self.soln2[self.a_ind[i]] = 0;
        }
        self.b = Integer::from(b);
    }

    // Generates the (i + 1)-th coefficient B from the i-th, using a Gray code, and updates the
    // roots of the polynomial.
    //
    // This is qsieve_init_poly_next from qsieve/compute_poly_data.c, FLINT 3.7.0-dev.
    pub(crate) fn init_poly_next(&mut self, i: u64) {
        let mut v = 0;
        while v < self.s && (i >> v).even() {
            v += 1;
        }
        let sign = (i >> v) & 2 != 0;
        let temp = Integer::from(&self.b_terms[v] << 1u32);
        if sign {
            self.b += temp;
        } else {
            self.b -= temp;
        }
        let stride = self.a_inv.len();
        let np = self.num_primes;
        let a_inv2b = &self.a_inv2b[v * stride + 3..v * stride + np];
        // Branchless, as in FLINT, so that the loops vectorize.
        let roots = self.soln1[3..np]
            .iter_mut()
            .zip(self.soln2[3..np].iter_mut())
            .zip(self.fb_p32[3..np].iter().zip(a_inv2b));
        if sign {
            for ((s1, s2), (&pp, &a)) in roots {
                let (pp, a) = (pp as i32, a as i32);
                let mut t1 = *s1 - a;
                let mut t2 = *s2 - a;
                t1 += if t1 < 0 { pp } else { 0 };
                t2 += if t2 < 0 { pp } else { 0 };
                *s1 = t1.min(t2);
                *s2 = t1.max(t2);
            }
        } else {
            for ((s1, s2), (&pp, &a)) in roots {
                let (pp, a) = (pp as i32, a as i32);
                let mut t1 = *s1 + a;
                let mut t2 = *s2 + a;
                t1 -= if t1 >= pp { pp } else { 0 };
                t2 -= if t2 >= pp { pp } else { 0 };
                *s1 = t1.min(t2);
                *s2 = t1.max(t2);
            }
        }
    }

    // Computes the coefficient C = (B^2 - kn) / A of the polynomial. It is negative except for very
    // small inputs, where B can exceed sqrt(kn).
    //
    // This is qsieve_compute_C from qsieve/compute_poly_data.c, FLINT 3.7.0-dev.
    pub(crate) fn compute_c(&self, poly: &QsPoly) -> Integer {
        let c = (&poly.b).square() - Integer::from(&self.kn);
        let a = Integer::from(&self.a);
        debug_assert!((&c).divisible_by(&a), "B^2 - kn not divisible by A");
        c.div_exact(a)
    }
}

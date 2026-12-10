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

use crate::fail_on_untested_path;
use crate::num::arithmetic::traits::{PowerOf2, WrappingAddAssign, WrappingSubAssign};
use crate::num::conversion::traits::{ExactFrom, WrappingFrom};
use crate::num::factorization::qsieve::large_prime_variant::signed_mod;
use crate::num::factorization::qsieve::{QsFac, QsPrime, QsState};
use crate::num::logic::traits::SignificantBits;
use crate::num::modular::traits::ModInverse;
use crate::num::number_theory::traits::CoprimeWith;

// Subtracted from the number of bits of a polynomial value, to compensate for the approximations of
// the logarithms in the sieve.
//
// This is BITS_ADJUST from qsieve.h, FLINT 3.7.0-dev.
#[doc(hidden)]
pub const BITS_ADJUST: i64 = 25;

// The number of primes that candidates are trial divided by at once.
//
// This is QS_TRIAL_CHUNK from qsieve.h, FLINT 3.7.0-dev.
#[doc(hidden)]
pub const QS_TRIAL_CHUNK: usize = 64;

// This is QS_SCAN_MASK from qsieve/collect_relations.c, FLINT 3.7.0-dev, where FLINT64 is true.
#[doc(hidden)]
pub const QS_SCAN_MASK: u64 = 0x8080808080808080;

// Divides out all factors p from a nonzero r, returning the number removed.
//
// This is QS_REMOVE from qsieve/collect_relations.c, FLINT 3.7.0-dev.
#[doc(hidden)]
#[inline]
pub fn remove(r: &mut u128, p: u64) -> u64 {
    let p = u128::from(p);
    let mut exp = 0;
    while (*r).is_multiple_of(p) {
        *r /= p;
        exp += 1;
    }
    exp
}

// Divides out all factors p from a nonzero r, for the odd prime p with inverse `inv` modulo 2^128
// and `lim` = floor((2^128 - 1) / p), returning the number removed. p divides r if and only if r
// p^(-1) mod 2^128 <= lim, in which case r p^(-1) mod 2^128 is the quotient.
//
// This is QS_REMOVE from qsieve/collect_relations.c, FLINT 3.7.0-dev, with exact division by
// multiplication by the inverse.
#[doc(hidden)]
#[inline]
pub const fn remove_odd(r: &mut u128, (inv, lim): (u128, u128)) -> u64 {
    let mut exp = 0;
    loop {
        let q = r.wrapping_mul(inv);
        if q > lim {
            return exp;
        }
        *r = q;
        exp += 1;
    }
}

// The sieving step: adds the sizes of the factor base primes from index `small_primes` on to the
// sieve entries they divide, given the roots of the polynomial modulo them. The sieve must have at
// least `sieve_size + 8` entries; it is filled with `sieve_fill` and given a sentinel at index
// `sieve_size`.
//
// This is qsieve_do_sieving from qsieve/collect_relations.c, FLINT 3.7.0-dev, which is used when
// the sieve is smaller than 2 QS_L1_SIZE, as it always is for inputs of at most 128 bits.
#[doc(hidden)]
pub fn do_sieving(
    sieve: &mut [u8],
    sieve_size: usize,
    sieve_fill: u8,
    factor_base: &[QsPrime],
    small_primes: usize,
    soln1: &[i32],
    soln2: &[i32],
) {
    let end = sieve_size;
    // set the entries of the sieve to the initial value, and put a sentinel at the end
    sieve[..sieve_size + 8].fill(sieve_fill);
    sieve[sieve_size] = 255;
    for pind in small_primes..factor_base.len() {
        // don't sieve with the factors of A
        if soln2[pind] == 0 {
            continue;
        }
        let p = usize::exact_from(factor_base[pind].p);
        let size = factor_base[pind].size;
        // The roots lo <= hi are less than p, so each chunk of 2 p entries has entries to mark at
        // lo, hi, lo + p, and hi + p. FLINT steps two pointers through the sieve, unrolled by 2,
        // and then deals with the final entries; this marks the same entries. Indexing chunks of a
        // fixed length at fixed offsets lets the bounds be checked once per prime rather than for
        // every entry, which matters in this loop.
        let r1 = usize::exact_from(soln1[pind]);
        let r2 = usize::exact_from(soln2[pind]);
        let (lo, hi) = if r1 <= r2 { (r1, r2) } else { (r2, r1) };
        assert!(hi < p);
        let mut chunks = sieve[..end].chunks_exact_mut(p << 1);
        for chunk in &mut chunks {
            chunk[lo].wrapping_add_assign(size);
            chunk[hi].wrapping_add_assign(size);
            chunk[lo + p].wrapping_add_assign(size);
            chunk[hi + p].wrapping_add_assign(size);
        }
        // the final entries, in the last, partial chunk
        let rest = chunks.into_remainder();
        for q in [lo, hi, lo + p, hi + p] {
            if let Some(e) = rest.get_mut(q) {
                *e = e.wrapping_add(size);
            }
        }
    }
}

impl QsState {
    // Checks position i of the sieve for smoothness, recording a full or partial relation if one is
    // found. Returns the number of full relations found (0 or 1).
    //
    // This is qsieve_evaluate_candidate from qsieve/collect_relations.c, FLINT 3.7.0-dev. For
    // inputs of at most 128 bits, the polynomial value fits in an i128, so it is used in place of
    // FLINT's fmpz and two-word paths.
    fn evaluate_candidate(&mut self, i: usize, sieve: &mut [u8]) -> usize {
        let half = self.sieve_size >> 1;
        // C = (B^2 - kn) / A only depends on the polynomial
        if !self.poly.c_valid {
            self.poly.c = self.compute_c(&self.poly);
            // Modulo a prime q dividing A, the polynomial A x^2 + 2 B x + C is linear, since 2B is
            // invertible mod q (B^2 = kn mod q), so it has the single root x = -C / (2B). Record it
            // as a sieve position, so that the candidates can be checked for q cheaply.
            for k in 0..self.s {
                let q = u64::exact_from(self.factor_base[self.a_ind[k]].p);
                let q128 = u128::from(q);
                let b2 = ((signed_mod(self.poly.b, q128) << 1) % q128) as u64;
                let cq = signed_mod(self.poly.c, q128) as u64;
                let neg_cq = if cq == 0 { 0 } else { q - cq };
                let x =
                    ((u128::from(neg_cq) * u128::from(b2.mod_inverse(q).unwrap())) % q128) as u64;
                self.poly.a_root[k] = (x + (half as u64) % q) % q;
            }
            self.poly.c_valid = true;
        }
        let x = i as i128 - half as i128;
        let y = x * i128::exact_from(self.a) + self.poly.b;
        let res = (y + self.poly.b) * x + self.poly.c;
        let neg = res < 0;
        let mut r = res.unsigned_abs();
        // A zero value, which only occurs when kn is a square (for n > 1, that means that the
        // multiplier divides n, which Knuth-Schroeppel catches first), is not a relation. FLINT
        // goes on to divide it by primes, each of which fmpz_remove finds 0 times, and rejects it
        // at the end.
        if r == 0 {
            return 0;
        }
        // adjust the sieve entry to the number of bits
        sieve[i].wrapping_sub_assign(self.sieve_fill);
        let bits = i64::exact_from(r.significant_bits()) - BITS_ADJUST;
        // bits for the multiplier and the small primes we didn't sieve with
        let mut extra_bits: i64 = 0;
        let mut num_factors = 0;
        let mut relations = 0;
        // divide out powers of the multiplier
        self.poly.small[0] = if self.factor_base[0].p == 1 {
            0
        } else {
            let exp = remove(&mut r, u64::exact_from(self.factor_base[0].p));
            if exp != 0 {
                extra_bits += i64::exact_from(exp) * i64::from(self.factor_base[0].size);
            }
            exp
        };
        // divide out powers of 2
        let exp = r.trailing_zeros();
        r >>= exp;
        let exp = u64::from(exp);
        extra_bits += i64::exact_from(exp);
        self.poly.small[1] = exp;
        // pull out the small primes
        for j in 3..self.small_primes {
            let prime = u64::exact_from(self.factor_base[j].p);
            let modp = i as u64 % prime;
            self.poly.small[j] = if modp == self.soln1[j] as u64 || modp == self.soln2[j] as u64 {
                let exp = remove_odd(&mut r, self.fb_inv_lim128[j]);
                if exp != 0 {
                    extra_bits += i64::from(self.factor_base[j].size);
                }
                exp
            } else {
                0
            };
        }
        // if we have a chance of being a candidate
        if extra_bits + i64::from(sieve[i]) > bits {
            // add the bits from the small primes and the multiplier
            sieve[i].wrapping_add_assign(extra_bits as u8);
            // The primes dividing A are skipped by the sieve, so they do not count towards the
            // sieve value. Remove them first, so that the search below can stop as soon as the
            // primes found account for the sieve value without missing any of them.
            for k in 0..self.s {
                let j = self.a_ind[k];
                let p = u64::exact_from(self.factor_base[j].p);
                let exp = if i as u64 % p == self.poly.a_root[k] {
                    remove_odd(&mut r, self.fb_inv_lim128[j])
                } else {
                    0
                };
                // we are really factoring A f(i)
                self.poly.factor[num_factors] = QsFac {
                    ind: j,
                    exp: exp + 1,
                };
                num_factors += 1;
            }
            // Trial divide by the remaining primes, a chunk at a time, stopping once the primes
            // found account for the sieve value. Prime j divides the value at position i if and
            // only if i - soln1[j] or i - soln2[j] is divisible by p_j. For odd p < 2^32 and 0 <= x
            // < 2^32, p divides x if and only if x p^(-1) mod 2^32 <= (2^32 - 1) / p. Primes
            // dividing A have soln1[j] = soln2[j] = 0 and were dealt with above, so they are
            // skipped.
            let top = self.num_primes;
            let i32 = i as u32;
            let mut j = self.small_primes;
            let mut hit = [false; QS_TRIAL_CHUNK];
            while j < top && extra_bits < i64::from(sieve[i]) {
                let jend = (j + QS_TRIAL_CHUNK).min(top);
                for t in j..jend {
                    let p32 = self.fb_p32[t];
                    let x1 = i32
                        .wrapping_add(p32)
                        .wrapping_sub(self.soln1[t] as u32)
                        .wrapping_mul(self.fb_inv32[t]);
                    let x2 = i32
                        .wrapping_add(p32)
                        .wrapping_sub(self.soln2[t] as u32)
                        .wrapping_mul(self.fb_inv32[t]);
                    hit[t - j] = x1 <= self.fb_lim32[t] || x2 <= self.fb_lim32[t];
                }
                for t in j..jend {
                    if hit[t - j] && self.soln2[t] != 0 {
                        if num_factors >= self.max_factors {
                            fail_on_untested_path("qsieve, evaluate_candidate, too many factors");
                            return 0;
                        }
                        let exp = remove_odd(&mut r, self.fb_inv_lim128[t]);
                        extra_bits += i64::from(self.factor_base[t].size);
                        self.poly.factor[num_factors] = QsFac { ind: t, exp };
                        num_factors += 1;
                    }
                }
                j = jend;
            }
            // the factors must be in order of their index
            self.poly.factor[..num_factors].sort_by_key(|f| f.ind);
            // set the sign among the small factors
            self.poly.small[2] = u64::from(neg);
            self.poly.num_factors = num_factors;
            let y_mod_n = signed_mod(y, self.n);
            if r == 1 {
                // we've found a relation
                self.add_relation(1, y_mod_n);
                self.full_relation += 1;
                relations += 1;
            } else {
                // Not a relation, but perhaps a partial. The cofactor r has no prime factors in the
                // factor base. A large prime is taken heuristically to be below lp_bound, a small
                // multiple of the largest factor base prime (so r is prime if it is below
                // lp_bound). Values not coprime with the multiplier are skipped, as they lead to
                // factors of kn, not of n.
                let r = u64::try_from(r).unwrap_or(0);
                if r != 0 && r < self.lp_bound && r.coprime_with(self.k) {
                    self.add_relation(r, y_mod_n);
                    self.add_partial(r);
                }
            }
        }
        relations
    }

    // Scans the sieve for possible candidates for smooth relations, and processes them.
    //
    // This is qsieve_evaluate_sieve from qsieve/collect_relations.c, FLINT 3.7.0-dev.
    fn evaluate_sieve(&mut self, sieve: &mut [u8]) -> usize {
        let bits = self.sieve_bits;
        let nwords = self.sieve_size >> 3;
        let word = |sieve: &[u8], j: usize| {
            u64::from_le_bytes(sieve[(j << 3)..(j << 3) + 8].try_into().unwrap())
        };
        let mut rels = 0;
        let mut j = 0;
        while j < nwords {
            // Scan 8 bytes at once for sieve entries over the threshold, which have their top bit
            // set, and skip four words at a time while possible.
            while j + 4 <= nwords
                && (word(sieve, j) | word(sieve, j + 1) | word(sieve, j + 2) | word(sieve, j + 3))
                    & QS_SCAN_MASK
                    == 0
            {
                j += 4;
            }
            while word(sieve, j) & QS_SCAN_MASK == 0 {
                j += 1;
            }
            // check the bytes of the word individually
            let mut i = j << 3;
            while i < ((j + 1) << 3) && i < self.sieve_size {
                // if we are over the threshold, check the candidate for smoothness
                if sieve[i] > bits {
                    rels += self.evaluate_candidate(i, sieve);
                }
                i += 1;
            }
            j += 1;
        }
        rels
    }

    // Sieves with every polynomial of the current A, collecting relations. Returns the number of
    // full relations found.
    //
    // This is qsieve_collect_relations from qsieve/collect_relations.c, FLINT 3.7.0-dev, with a
    // single thread, which sieves directly with the roots held in the state.
    pub(crate) fn collect_relations(&mut self, sieve: &mut [u8]) -> usize {
        let iterations = u64::power_of_2(u64::wrapping_from(self.s - 1));
        self.init_poly_first();
        let mut rels = 0;
        for j in 0..iterations {
            if j > 0 {
                self.init_poly_next(j);
            }
            self.poly.b = self.b;
            self.poly.c_valid = false;
            do_sieving(
                sieve,
                self.sieve_size,
                self.sieve_fill,
                &self.factor_base[..self.num_primes],
                self.small_primes,
                &self.soln1,
                &self.soln2,
            );
            rels += self.evaluate_sieve(sieve);
        }
        rels
    }
}

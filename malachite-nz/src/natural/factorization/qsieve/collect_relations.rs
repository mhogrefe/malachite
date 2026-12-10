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
use crate::natural::factorization::qsieve::{QsState, natural_mod_u64};
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{
    AddMul, DivExactAssign, PowerOf2, UnsignedAbs, WrappingAddAssign, WrappingSubAssign,
};
use malachite_base::num::conversion::traits::{ExactFrom, WrappingFrom};
use malachite_base::num::factorization::qsieve::QsFac;
use malachite_base::num::factorization::qsieve::collect_relations::{
    BITS_ADJUST, QS_SCAN_MASK, QS_TRIAL_CHUNK, do_sieving, remove as qs_remove,
    remove_odd as qs_remove_odd,
};
use malachite_base::num::factorization::qsieve::{BLOCK_SIZE, QS_L1_SIZE, QsPrime};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{Mod, ModInverse};
use malachite_base::num::number_theory::traits::CoprimeWith;

// The number of bits of an offset within a block of QS_L1_SIZE entries.
//
// This is QS_L1_BITS from qsieve.h, FLINT 3.7.0-dev.
const QS_L1_BITS: u64 = 15;

// The mask of the offset within a block of QS_L1_SIZE entries.
const QS_L1_MASK: u32 = QS_L1_SIZE as u32 - 1;

// The number of primes added to the buckets between checks of their capacity.
//
// This is QS_BUCKET_CHUNK from qsieve/collect_relations.c, FLINT 3.7.0-dev.
const QS_BUCKET_CHUNK: usize = 256;

// Sieves the entries of the block ending at `end` with the factor base primes of indices
// start..stop, continuing from (and updating) the positions posn1 and posn2: posn1[i] is the next
// sieve position hit by prime i, and posn2[i] the distance from there to the next hit by the other
// root.
//
// This is qsieve_sieve_block from qsieve/collect_relations.c, FLINT 3.7.0-dev. FLINT steps a
// pointer through the block, unrolled by 2, and then deals with the final entries; this marks the
// same entries, and leaves the same positions, by indexing chunks of 2p entries at fixed offsets,
// so that the bounds are checked once per prime rather than for every entry.
#[allow(clippy::too_many_arguments)]
fn sieve_block(
    sieve: &mut [u8],
    end: usize,
    start: usize,
    stop: usize,
    factor_base: &[QsPrime],
    soln2: &[i32],
    posn1: &mut [i32],
    posn2: &mut [i32],
) {
    for (((prime, &r2), p1), p2) in factor_base[start..stop]
        .iter()
        .zip(&soln2[start..stop])
        .zip(&mut posn1[start..stop])
        .zip(&mut posn2[start..stop])
    {
        // skip the primes dividing A
        if r2 == 0 {
            continue;
        }
        let pos = *p1 as usize;
        if pos >= end {
            continue;
        }
        let p = prime.p as usize;
        let size = prime.size;
        // the distance from the next hit to the one by the other root
        let d1 = *p2 as usize;
        assert!(d1 < p);
        // pairs of chunks, as FLINT unrolls by 2
        let block = &mut sieve[pos..end];
        let mut pairs = block.chunks_exact_mut(p << 1);
        for pair in &mut pairs {
            pair[0].wrapping_add_assign(size);
            pair[d1].wrapping_add_assign(size);
            pair[p].wrapping_add_assign(size);
            pair[p + d1].wrapping_add_assign(size);
        }
        let mut rest = pairs.into_remainder();
        let mut full = (end - pos - rest.len()) / p;
        if rest.len() >= p {
            rest[0].wrapping_add_assign(size);
            rest[d1].wrapping_add_assign(size);
            rest = &mut rest[p..];
            full += 1;
        }
        // the final entries, in the last, partial chunk of length r < p
        let r = rest.len();
        let next = pos + full * p;
        if r == 0 {
            // the next hit is that of the same root, past the end
            *p1 = next as i32;
        } else if r <= d1 {
            // only this root hits the last chunk; the next hit is that of the other root
            rest[0].wrapping_add_assign(size);
            *p1 = (next + d1) as i32;
            *p2 = (p - d1) as i32;
        } else {
            rest[0].wrapping_add_assign(size);
            rest[d1].wrapping_add_assign(size);
            *p1 = (next + p) as i32;
        }
    }
}

impl QsState {
    // Allocates the buckets of the sieving thread.
    //
    // This is qsieve_bucket_alloc from qsieve/poly.c, FLINT 3.7.0-dev. The buckets grow as needed,
    // so only their initial capacity, the expected number of hits per block plus some room for
    // fluctuation, is taken from FLINT.
    pub(crate) fn bucket_alloc(&mut self) {
        let poly = &mut self.poly;
        poly.buckets = Vec::new();
        poly.slice_end = Vec::new();
        if !self.use_buckets {
            return;
        }
        let mut expected = 0.0;
        for prime in &self.factor_base[self.bucket_prime..self.num_primes] {
            expected += const { 2.0 * QS_L1_SIZE as f64 } / (prime.p as f64);
        }
        let alloc = (1.1 * expected) as usize + 4096;
        // two more buckets, which receive the hits outside the sieve of the primes larger than it
        poly.buckets = (0..self.num_blocks + 2)
            .map(|_| Vec::with_capacity(alloc))
            .collect();
        poly.slice_end = vec![0; self.slice_size.len() * self.num_blocks];
    }

    // The bucket sieve: as `do_sieving`, but the primes of at least BLOCK_SIZE are first sorted
    // into buckets, one for each block of QS_L1_SIZE entries, from which each block is then sieved.
    //
    // This is qsieve_do_sieving3 from qsieve/collect_relations.c, FLINT 3.7.0-dev, which is used
    // when the sieve has at least 2 QS_L1_SIZE entries. (FLINT's qsieve_do_sieving2, for sieves of
    // that size without buckets, is never used, since they always use buckets.)
    pub(crate) fn do_sieving_buckets(&mut self, sieve: &mut [u8]) {
        let sieve_size = self.sieve_size;
        let num_blocks = self.num_blocks;
        let num_slices = self.slice_size.len();
        let l1_prime = self.l1_prime;
        let bucket_prime = self.bucket_prime;
        let factor_base = &self.factor_base;
        let soln1 = &self.soln1;
        let soln2 = &self.soln2;
        let p32 = &self.fb_p32;
        let poly = &mut self.poly;
        let size32 = u32::exact_from(sieve_size);
        let num_blocks_32 = u32::exact_from(num_blocks);
        // fill the sieve with the initial value, and put a sentinel at the end
        sieve[..sieve_size + 8].fill(self.sieve_fill);
        sieve[sieve_size] = 255;
        // fill the buckets
        for bucket in &mut poly.buckets {
            bucket.clear();
        }
        for k in 0..num_slices {
            let j0 = self.slice_start[k];
            let j1 = self.slice_start[k + 1];
            let mut j = j0;
            while j < j1 {
                let jend = (j + QS_BUCKET_CHUNK).min(j1);
                let p = usize::exact_from(factor_base[j].p);
                // Each root hits the sieve at most m <= 4 times, where m is the same for the whole
                // chunk: bucket primes are at least BLOCK_SIZE, and the sieve has at most 4
                // BLOCK_SIZE entries. So all m possible hits are done without branching on whether
                // they are in the sieve: hits outside it are written to one of two dummy buckets,
                // which are never read. (The primes dividing A are much smaller than these.) FLINT
                // also has a loop for primes that hit the sieve more often, which only its custom
                // tuning parameters, which Malachite does not take, can reach.
                let m = if j >= self.huge_prime {
                    1
                } else {
                    sieve_size.div_ceil(p)
                };
                debug_assert!(m <= 4);
                for jj in j..jend {
                    let mut r1 = u32::exact_from(soln1[jj]);
                    let mut r2 = u32::exact_from(soln2[jj]);
                    let pp = p32[jj];
                    let hi = u32::exact_from(jj - j0) << 16;
                    for _ in 0..m {
                        let b1 = if r1 < size32 {
                            r1 >> QS_L1_BITS
                        } else {
                            num_blocks_32
                        };
                        let b2 = if r2 < size32 {
                            r2 >> QS_L1_BITS
                        } else {
                            num_blocks_32 + 1
                        };
                        poly.buckets[b1 as usize].push(hi | (r1 & QS_L1_MASK));
                        poly.buckets[b2 as usize].push(hi | (r2 & QS_L1_MASK));
                        r1 += pp;
                        r2 += pp;
                    }
                }
                poly.buckets[num_blocks].clear();
                poly.buckets[num_blocks + 1].clear();
                j = jend;
            }
            for b in 0..num_blocks {
                poly.slice_end[k * num_blocks + b] = poly.buckets[b].len();
            }
        }
        // the positions of the primes sieved directly
        for i in self.small_primes..bucket_prime {
            poly.posn1[i] = soln1[i];
            poly.posn2[i] = soln2[i] - soln1[i];
        }
        let block_size = const { BLOCK_SIZE as usize };
        let mut big = 0;
        while big < sieve_size {
            let bigend = (big + block_size).min(sieve_size);
            let mut b = big / QS_L1_SIZE;
            while b * QS_L1_SIZE < bigend {
                let block_start = b * QS_L1_SIZE;
                let end = ((b + 1) * QS_L1_SIZE).min(sieve_size);
                // the small primes, directly over the L1-sized block
                sieve_block(
                    sieve,
                    end,
                    self.small_primes,
                    l1_prime,
                    factor_base,
                    soln2,
                    &mut poly.posn1,
                    &mut poly.posn2,
                );
                // the large primes, from the bucket of the block The offsets are less than
                // QS_L1_SIZE, and the sieve buffer extends to a whole number of blocks (see
                // `sieve_buffer_len`), so indexing a block of that fixed length needs no bounds
                // checks.
                let block: &mut [u8; QS_L1_SIZE] = (&mut sieve
                    [block_start..block_start + QS_L1_SIZE])
                    .try_into()
                    .unwrap();
                let e = &poly.buckets[b];
                let mut start = 0;
                for k in 0..num_slices {
                    let stop = poly.slice_end[k * num_blocks + b];
                    let size = self.slice_size[k];
                    for &x in &e[start..stop] {
                        block[(x & QS_L1_MASK) as usize].wrapping_add_assign(size);
                    }
                    start = stop;
                }
                b += 1;
            }
            // the medium primes, directly over the whole block
            sieve_block(
                sieve,
                bigend,
                l1_prime,
                bucket_prime,
                factor_base,
                soln2,
                &mut poly.posn1,
                &mut poly.posn2,
            );
            big += block_size;
        }
    }

    // The length of the sieve buffer: the sieve, a word for the sentinel and the scan, and enough
    // more for a whole number of blocks of QS_L1_SIZE entries.
    pub(crate) const fn sieve_buffer_len(&self) -> usize {
        let len = self.sieve_size + 72;
        let blocks = self.sieve_size.div_ceil(QS_L1_SIZE) * QS_L1_SIZE;
        if len > blocks { len } else { blocks }
    }

    // Sieves with the current polynomial, choosing the method by the size of the sieve.
    pub(crate) fn sieve(&mut self, sieve: &mut [u8]) {
        if self.use_buckets {
            self.do_sieving_buckets(sieve);
        } else {
            do_sieving(
                sieve,
                self.sieve_size,
                self.sieve_fill,
                &self.factor_base[..self.num_primes],
                self.small_primes,
                &self.soln1,
                &self.soln2,
            );
        }
    }
}

// Returns x mod p, for a nonzero p that fits in a limb, rounding towards negative infinity.
//
// This is fmpz_fdiv_ui from fmpz.h, FLINT 3.7.0-dev.
fn integer_mod_u64(x: &Integer, p: u64) -> u64 {
    let r = natural_mod_u64(x.unsigned_abs_ref(), p);
    if *x < 0u32 && r != 0 { p - r } else { r }
}

// The cofactor of a polynomial value while its factor base primes are divided out. Values that fit
// in two words are held in a u128, as FLINT holds them in two limbs, and larger ones as Naturals.
enum Residue {
    Word(u128),
    Big(Natural),
}

impl Residue {
    fn new(x: Natural) -> Self {
        match u128::try_from(&x) {
            Ok(w) => Self::Word(w),
            Err(_) => Self::Big(x),
        }
    }

    fn is_zero(&self) -> bool {
        match self {
            Self::Word(r) => *r == 0,
            Self::Big(x) => *x == 0u32,
        }
    }

    fn significant_bits(&self) -> u64 {
        match self {
            Self::Word(r) => r.significant_bits(),
            Self::Big(x) => x.significant_bits(),
        }
    }

    // Divides out all factors p from the nonzero residue, returning the number removed. p need not
    // be prime.
    //
    // This is QS_REMOVE from qsieve/collect_relations.c, FLINT 3.7.0-dev.
    fn remove(&mut self, p: u64) -> u64 {
        match self {
            Self::Word(r) => qs_remove(r, p),
            Self::Big(x) => {
                let mut exp = 0;
                while natural_mod_u64(x, p) == 0 {
                    x.div_exact_assign(Natural::from(p));
                    exp += 1;
                }
                // continue with a u128 once the residue fits in one
                if exp != 0
                    && let Ok(w) = u128::try_from(&*x)
                {
                    *self = Self::Word(w);
                }
                exp
            }
        }
    }

    // As `remove`, for the odd prime p with the inverse data `inv_lim` for `qs_remove_odd`.
    fn remove_odd(&mut self, p: u64, inv_lim: (u128, u128)) -> u64 {
        match self {
            Self::Word(r) => qs_remove_odd(r, inv_lim),
            Self::Big(_) => self.remove(p),
        }
    }

    // Divides out all factors 2 from the nonzero residue, returning the number removed.
    fn remove_twos(&mut self) -> u64 {
        match self {
            Self::Word(r) => {
                let exp = r.trailing_zeros();
                *r >>= exp;
                u64::from(exp)
            }
            Self::Big(x) => {
                let exp = x.trailing_zeros().unwrap();
                *x >>= exp;
                exp
            }
        }
    }

    // The residue, if it fits in a u64.
    fn to_u64(&self) -> Option<u64> {
        match self {
            Self::Word(r) => u64::try_from(*r).ok(),
            Self::Big(x) => u64::try_from(x).ok(),
        }
    }
}

impl QsState {
    // Checks position i of the sieve for smoothness, recording a full or partial relation if one is
    // found. Returns the number of full relations found (0 or 1).
    //
    // This is qsieve_evaluate_candidate from qsieve/collect_relations.c, FLINT 3.7.0-dev.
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
                let b2 = ((u128::from(integer_mod_u64(&self.poly.b, q)) << 1) % q128) as u64;
                let cq = integer_mod_u64(&self.poly.c, q);
                let neg_cq = if cq == 0 { 0 } else { q - cq };
                let x =
                    ((u128::from(neg_cq) * u128::from(b2.mod_inverse(q).unwrap())) % q128) as u64;
                self.poly.a_root[k] = (x + (half as u64) % q) % q;
            }
            self.poly.c_valid = true;
            // A and 2B as Integers, for the polynomial values that do not fit in an i128
            self.poly.a_int = Integer::from(&self.a);
            self.poly.two_b = &self.poly.b << 1u32;
            // A, B, and C as i128s, if they fit
            self.poly.small_coefficients = match (
                i128::try_from(&self.a),
                i128::try_from(&self.poly.b),
                i128::try_from(&self.poly.c),
            ) {
                (Ok(a), Ok(b), Ok(c)) => Some((a, b, c)),
                _ => None,
            };
        }
        let x = i64::exact_from(i) - i64::exact_from(half);
        // The polynomial value A x^2 + 2 B x + C = (A x + 2 B) x + C, computed with i128s when the
        // coefficients and the intermediate values fit, as they do for inputs of up to about 200
        // bits, and with Integers otherwise.
        let small_value = self.poly.small_coefficients.and_then(|(a, b, c)| {
            let x = i128::from(x);
            a.checked_mul(x)?
                .checked_add(b)?
                .checked_add(b)?
                .checked_mul(x)?
                .checked_add(c)
        });
        let (neg, mut r) = if let Some(res) = small_value {
            (res < 0, Residue::Word(res.unsigned_abs()))
        } else {
            let x = Integer::from(x);
            let mut res = &self.poly.a_int * &x;
            res += &self.poly.two_b;
            res *= x;
            res += &self.poly.c;
            (res < 0u32, Residue::new(res.unsigned_abs()))
        };
        // A zero value, which only occurs when kn is a square (for n > 1, that means that the
        // multiplier divides n, which Knuth-Schroeppel catches first), is not a relation. FLINT
        // goes on to divide it by primes, each of which fmpz_remove finds 0 times, and rejects it
        // at the end.
        if r.is_zero() {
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
            let exp = r.remove(u64::exact_from(self.factor_base[0].p));
            if exp != 0 {
                extra_bits += i64::exact_from(exp) * i64::from(self.factor_base[0].size);
            }
            exp
        };
        // divide out powers of 2
        let exp = r.remove_twos();
        extra_bits += i64::exact_from(exp);
        self.poly.small[1] = exp;
        // pull out the small primes
        for j in 3..self.small_primes {
            let prime = u64::exact_from(self.factor_base[j].p);
            let modp = i as u64 % prime;
            self.poly.small[j] = if modp == self.soln1[j] as u64 || modp == self.soln2[j] as u64 {
                let exp = r.remove_odd(prime, self.fb_inv_lim128[j]);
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
                    r.remove_odd(p, self.fb_inv_lim128[j])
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
            let mut top = self.num_primes;
            if self.use_buckets {
                // The bucket primes dividing the polynomial value are exactly those with an entry
                // for position i in the bucket of its block, so read them off instead of trial
                // dividing.
                let blk = i >> QS_L1_BITS;
                let off = i as u16 & const { QS_L1_MASK as u16 };
                let e = &self.poly.buckets[blk];
                top = self.bucket_prime;
                let mut start = 0;
                for k in 0..self.slice_size.len() {
                    let stop = self.poly.slice_end[k * self.num_blocks + blk];
                    // look for matches a chunk at a time
                    let mut t = start;
                    while t < stop {
                        let tend = (t + QS_TRIAL_CHUNK).min(stop);
                        if e[t..tend].iter().any(|&x| x as u16 == off) {
                            for &x in &e[t..tend] {
                                if x as u16 == off {
                                    let j = self.slice_start[k] + (x >> 16) as usize;
                                    if num_factors >= self.max_factors {
                                        fail_on_untested_path(
                                            "natural qsieve, evaluate_candidate, too many factors \
                                            in buckets",
                                        );
                                        return 0;
                                    }
                                    let exp = r.remove_odd(
                                        u64::exact_from(self.factor_base[j].p),
                                        self.fb_inv_lim128[j],
                                    );
                                    extra_bits += i64::from(self.factor_base[j].size);
                                    self.poly.factor[num_factors] = QsFac { ind: j, exp };
                                    num_factors += 1;
                                }
                            }
                        }
                        t = tend;
                    }
                    start = stop;
                }
            }
            // Trial divide by the remaining primes, a chunk at a time, stopping once the primes
            // found account for the sieve value. Prime j divides the value at position i if and
            // only if i - soln1[j] or i - soln2[j] is divisible by p_j. For odd p < 2^32 and 0 <= x
            // < 2^32, p divides x if and only if x p^(-1) mod 2^32 <= (2^32 - 1) / p. Primes
            // dividing A have soln1[j] = soln2[j] = 0 and were dealt with above, so they are
            // skipped.
            let i32 = i as u32;
            let mut j = self.small_primes;
            let mut hit = [false; QS_TRIAL_CHUNK];
            while j < top && extra_bits < i64::from(sieve[i]) {
                let jend = (j + QS_TRIAL_CHUNK).min(top);
                // zipped slices and no short circuit, so that the loop vectorizes
                for ((((h, &p32), &r1), &r2), (&inv, &lim)) in hit[..jend - j]
                    .iter_mut()
                    .zip(&self.fb_p32[j..jend])
                    .zip(&self.soln1[j..jend])
                    .zip(&self.soln2[j..jend])
                    .zip(self.fb_inv32[j..jend].iter().zip(&self.fb_lim32[j..jend]))
                {
                    let x1 = i32
                        .wrapping_add(p32)
                        .wrapping_sub(r1 as u32)
                        .wrapping_mul(inv);
                    let x2 = i32
                        .wrapping_add(p32)
                        .wrapping_sub(r2 as u32)
                        .wrapping_mul(inv);
                    *h = (x1 <= lim) | (x2 <= lim);
                }
                for t in j..jend {
                    if hit[t - j] && self.soln2[t] != 0 {
                        if num_factors >= self.max_factors {
                            fail_on_untested_path(
                                "natural qsieve, evaluate_candidate, too many factors",
                            );
                            return 0;
                        }
                        let exp = r.remove_odd(u64::from(self.fb_p32[t]), self.fb_inv_lim128[t]);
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
            // Y = A x + B, modulo n
            let y = (&self.poly.b).add_mul(&Integer::from(x), &self.poly.a_int);
            let y_mod_n = Natural::exact_from(y.mod_op(Integer::from(&self.n)));
            let r = r.to_u64();
            if r == Some(1) {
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
                let r = r.unwrap_or(0);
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
            while j + 4 <= nwords {
                let c: &[u8; 32] = sieve[j << 3..(j << 3) + 32].try_into().unwrap();
                let w = u64::from_le_bytes(c[..8].try_into().unwrap())
                    | u64::from_le_bytes(c[8..16].try_into().unwrap())
                    | u64::from_le_bytes(c[16..24].try_into().unwrap())
                    | u64::from_le_bytes(c[24..].try_into().unwrap());
                if w & QS_SCAN_MASK != 0 {
                    break;
                }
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
            self.poly.b.clone_from(&self.b);
            self.poly.c_valid = false;
            self.sieve(sieve);
            rels += self.evaluate_sieve(sieve);
        }
        rels
    }
}

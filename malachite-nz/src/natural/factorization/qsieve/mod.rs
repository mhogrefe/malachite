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

// The self-initializing quadratic sieve (SIQS) for Naturals, ported from FLINT's qsieve module.
// Inputs below 2^128 are handled by the two-limb version in malachite-base, which this one shares
// its tuning table and linear algebra with.

use crate::integer::Integer;
use crate::natural::InnerNatural::{Large, Small};
use crate::natural::Natural;
use crate::natural::modular::mod_op::{
    limbs_mod_limb, limbs_mod_limb_at_least_2_leading_zeros_precomputed,
};
use crate::platform::{DoubleLimb, Limb};
use alloc::vec::Vec;
use hashbrown::HashMap;
use malachite_base::num::conversion::traits::{ExactFrom, WrappingFrom};
use malachite_base::num::factorization::qsieve::linalg::LaCol;
use malachite_base::num::factorization::qsieve::{
    BLOCK_SIZE, QsFac, QsPrime, QsRelations, qsieve_tune_row,
};
use malachite_base::num::logic::traits::SignificantBits;

pub mod collect_relations;
pub mod compute_poly_data;
pub mod factor;
pub mod knuth_schroeppel;
pub mod large_prime_variant;
pub mod linalg;
pub mod poly;
pub mod primes_init;
pub mod square_root;
#[cfg(feature = "test_build")]
pub mod stages;

// Within a block of the sieve, the primes below this bound are sieved over sub-blocks of QS_L1_SIZE
// entries.
//
// This is QS_SMALL_BOUND from qsieve.h, FLINT 3.7.0-dev.
pub(crate) const QS_SMALL_BOUND: i64 = 4096;

// The state of the sieve.
//
// This is qs_s from qsieve.h, FLINT 3.7.0-dev, for a single sieving thread, without the fields of
// FLINT's union-find large prime graph (see `add_partial`).
#[derive(Clone, Debug, Default)]
pub(crate) struct QsState {
    // the number to factor
    pub(crate) n: Natural,
    // the number of bits of n, and later of kn
    pub(crate) bits: u64,
    // the number of Knuth-Schroeppel primes
    pub(crate) ks_primes: u64,
    // the number of factor base primes to use (including k and 2)
    pub(crate) fb_primes: usize,
    // the number of primes not to sieve with
    pub(crate) small_primes: usize,
    // the size of the sieve
    pub(crate) sieve_size: usize,
    // the sieve threshold
    pub(crate) sieve_bits: u8,
    // the bias of sieve values
    pub(crate) sieve_fill: u8,
    // the multiplier
    pub(crate) k: u64,
    // the multiplied number kn
    pub(crate) kn: Natural,
    // the number of factor base primes, including k and 2
    pub(crate) num_primes: usize,
    // the factor base primes
    pub(crate) factor_base: Vec<QsPrime>,
    // the square roots of kn modulo the factor base primes
    pub(crate) sqrts: Vec<i32>,
    // the approximate target value of the coefficient A
    pub(crate) target_a: Natural,
    // the index of the first factor base prime larger than BLOCK_SIZE
    pub(crate) second_prime: usize,
    // the number of extra relations beyond num_primes
    pub(crate) extra_rels: usize,
    // the maximum number of factors a relation can have
    pub(crate) max_factors: usize,

    // sieve parameters, set up by `poly_init`

    // the number of QS_L1_SIZE blocks in the sieve
    pub(crate) num_blocks: usize,
    // the indices of the first factor base primes that are at least QS_SMALL_BOUND, at least
    // BLOCK_SIZE, and at least the sieve size
    pub(crate) l1_prime: usize,
    pub(crate) bucket_prime: usize,
    pub(crate) huge_prime: usize,
    // the bound on large primes
    pub(crate) lp_bound: u64,
    // the factor base data for trial division by word-size multiplications: p, p^(-1) mod 2^32, and
    // floor((2^32 - 1) / p)
    pub(crate) fb_p32: Vec<u32>,
    pub(crate) fb_inv32: Vec<u32>,
    pub(crate) fb_lim32: Vec<u32>,
    // the factor base data for removing primes from polynomial values that fit in two words:
    // (p^(-1) mod 2^128, floor((2^128 - 1) / p))
    pub(crate) fb_inv_lim128: Vec<(u128, u128)>,
    // the factor base data for reducing multi-limb values modulo the primes: each prime shifted
    // left as limbs_mod_limb_at_least_2_leading_zeros_precomputed requires, and the constants it
    // uses (FLINT stores a precomputed inverse of each prime for the same purpose)
    pub(crate) fb_mod_data: Vec<(Limb, [Limb; 7])>,
    // whether the bucket sieve is used
    pub(crate) use_buckets: bool,
    // the slices of the bucket sieve: runs of consecutive bucket primes of the same size, slice i
    // covering the factor base indices slice_start[i]..slice_start[i + 1], with primes of
    // slice_size[i] bits
    pub(crate) slice_start: Vec<usize>,
    pub(crate) slice_size: Vec<u8>,

    // polynomial data

    // the current coefficient A of the polynomial Ax^2 + 2Bx + C
    pub(crate) a: Natural,
    // the current coefficient B
    pub(crate) b: Integer,
    // the indices of the factor base primes dividing A
    pub(crate) a_ind: Vec<usize>,
    // A_divp[i] = A / p_i, where the p_i are the prime factors of A
    pub(crate) a_divp: Vec<Natural>,
    // B0_terms[i] = min(gamma_i, p_i - gamma_i), where gamma_i = sqrt(kn) / A_divp[i] mod p_i
    pub(crate) b0_terms: Vec<u64>,
    // B_terms[i] = A_divp[i] * B0_terms[i]
    pub(crate) b_terms: Vec<Natural>,
    // A_inv[k] = A^(-1) mod p_k
    pub(crate) a_inv: Vec<u64>,
    // A_inv2B[i][k] = 2 B_terms[i] A^(-1) mod p_k, at index i * a_inv.len() + k
    pub(crate) a_inv2b: Vec<u32>,
    // the first and second roots of the polynomial modulo the factor base primes
    pub(crate) soln1: Vec<i32>,
    pub(crate) soln2: Vec<i32>,
    // the bounds A_target / 2 and 2 A_target on A
    pub(crate) low_bound: Natural,
    pub(crate) upp_bound: Natural,
    // the number of prime factors of A
    pub(crate) s: usize,
    // the minimum and maximum offsets in the factor base of the possible factors of A, and the
    // number of possible factors
    pub(crate) low: i64,
    pub(crate) high: i64,
    pub(crate) span: i64,
    // the state of the lexicographic ordering of tuples of factors of A: the tuple entry just set,
    // numbered from 1 at the end of the tuple, and the value it was set to
    pub(crate) h: i64,
    pub(crate) m: i64,
    // the current tuple, and the first one, in case of a restart
    pub(crate) curr_subset: Vec<u64>,
    pub(crate) first_subset: Vec<u64>,
    // the index of the s-th factor of the first A, if s > 3
    pub(crate) j: usize,
    // the A coefficients used so far
    pub(crate) a_used: Vec<Natural>,
    // the state of the random generator for choosing A
    pub(crate) a_rand: u64,
    // the number of candidates for the first factors of A
    pub(crate) a_window: i64,
    // the polynomial data of the (single) sieving thread
    pub(crate) poly: QsPoly,

    // relation data

    // the relations found so far, in the order they were found
    pub(crate) relations: QsRelations<Natural>,
    // the number of full relations
    pub(crate) full_relation: usize,
    // the number of full relations the partials combine to, counting duplicates: every partial
    // after the first with a given large prime combines with that first one
    pub(crate) num_cycles: i64,
    // the number of partials found with each large prime
    pub(crate) lp_count: HashMap<u64, u64>,
    // a small factor found when combining relations
    pub(crate) small_factor: u64,

    // linear algebra data

    // the number of columns allocated for the matrix
    pub(crate) buffer_size: usize,
    // the matrix over GF(2), in sparse format, by columns
    pub(crate) matrix: Vec<LaCol>,
    // the square roots of the polynomial values of the relations in the matrix, modulo n
    pub(crate) y_arr: Vec<Natural>,
    // the factorizations of the relations in the matrix, as (factor base index, exponent) pairs:
    // the factorization of matrix relation i is relation_entries[relation_end[i - 1]..
    // relation_end[i]] (from 0 for i = 0)
    pub(crate) relation_entries: Vec<(usize, u64)>,
    pub(crate) relation_end: Vec<usize>,
    // the number of relations in the matrix, and of columns
    pub(crate) num_relations: usize,
    pub(crate) columns: usize,
    // the counts of the exponents of primes appearing in the square
    pub(crate) prime_count: Vec<u64>,
}

// The polynomial data of a sieving thread.
//
// This is qs_poly_s from qsieve.h, FLINT 3.7.0-dev, without the roots, which the single sieving
// thread shares with the state, and with the bucket counts kept in the buckets' lengths.
#[derive(Clone, Debug, Default)]
pub(crate) struct QsPoly {
    // the current coefficient B
    pub(crate) b: Integer,
    // C = (B^2 - kn) / A, computed when first needed
    pub(crate) c: Integer,
    // whether C has been computed for the current B
    pub(crate) c_valid: bool,
    // A and 2B, set when C is computed
    pub(crate) a_int: Integer,
    pub(crate) two_b: Integer,
    // A, B, and C, if they all fit in an i128
    pub(crate) small_coefficients: Option<(i128, i128, i128)>,
    // the sieve position mod q of the root of the polynomial for each prime q dividing A
    pub(crate) a_root: Vec<u64>,
    // the exponents of small prime factors in relations
    pub(crate) small: Vec<u64>,
    // the factors of a relation
    pub(crate) factor: Vec<QsFac>,
    // the number of factors found in a relation
    pub(crate) num_factors: usize,
    // the next sieve position hit by each prime sieved directly, and the distance from there to the
    // next hit by the other root
    pub(crate) posn1: Vec<i32>,
    pub(crate) posn2: Vec<i32>,
    // the buckets of the bucket sieve, one for each block of QS_L1_SIZE entries and two that
    // receive the hits outside the sieve; an entry holds the index of the prime within its slice in
    // its high 16 bits and the offset within the block in its low 16
    pub(crate) buckets: Vec<Vec<u32>>,
    // slice_end[k * num_blocks + b] is the end of the entries of slice k in bucket b
    pub(crate) slice_end: Vec<usize>,
}

impl QsState {
    // Computes x mod p_k, for the factor base prime p_k with k >= 3, using its precomputed data.
    #[inline]
    pub(crate) fn fb_mod(&self, x: &Natural, k: usize) -> u64 {
        match x {
            Natural(Small(x)) => u64::wrapping_from(*x % Limb::wrapping_from(self.fb_p32[k])),
            Natural(Large(xs)) => {
                let (d_shifted, cps) = &self.fb_mod_data[k];
                u64::wrapping_from(limbs_mod_limb_at_least_2_leading_zeros_precomputed::<
                    DoubleLimb,
                    Limb,
                >(xs, *d_shifted, cps))
            }
        }
    }
}

// Computes n mod p, for a nonzero p that fits in a limb.
//
// This is fmpz_fdiv_ui from fmpz.h, FLINT 3.7.0-dev, for a nonnegative fmpz.
pub(crate) fn natural_mod_u64(n: &Natural, p: u64) -> u64 {
    let p = Limb::exact_from(p);
    u64::wrapping_from(match n {
        Natural(Small(x)) => x % p,
        Natural(Large(xs)) => limbs_mod_limb::<DoubleLimb, Limb>(xs, p),
    })
}

impl QsState {
    // This is qsieve_init_with_tune from qsieve/init.c, FLINT 3.7.0-dev, without the threading and
    // relation fields, which later stages set up.
    pub(crate) fn init_with_tune(
        n: Natural,
        ks_primes: u64,
        fb_primes: usize,
        small_primes: usize,
        sieve_size: usize,
        sieve_bits: u64,
    ) -> Self {
        // Sieve values are biased so that an entry is over the threshold exactly when its top bit
        // is set, which lets the sieve evaluation skip a word at a time. (FLINT also allows
        // thresholds of 127 or more, which the tuning table never uses.)
        assert!(sieve_bits < 127);
        let (sieve_bits, sieve_fill) = (127, (127 - sieve_bits) as u8);
        Self {
            bits: n.significant_bits(),
            n,
            ks_primes,
            fb_primes,
            small_primes,
            sieve_size,
            sieve_bits,
            sieve_fill,
            a_rand: 0x9e3779b97f4a7c15,
            ..Self::default()
        }
    }

    // This is qsieve_init from qsieve/init.c, FLINT 3.7.0-dev.
    pub(crate) fn init(n: Natural) -> Self {
        let row = qsieve_tune_row(n.significant_bits());
        Self::init_with_tune(
            n,
            row[1],
            usize::exact_from(row[2]),
            usize::exact_from(row[3]),
            usize::exact_from(row[4]),
            row[5],
        )
    }

    // Sets the relation parameters that the polynomial setup needs.
    //
    // This is the start of qsieve_linalg_init from qsieve/linalg.c, FLINT 3.7.0-dev; the rest of it
    // comes with the relation handling.
    pub(crate) const fn linalg_init_parameters(&mut self) {
        // the number of opportunities to factor n
        self.extra_rels = 64;
        // the maximum number of factors a (merged) relation can have
        self.max_factors = 60;
    }

    // Sets the index of the first factor base prime larger than BLOCK_SIZE, as
    // qsieve_factor_with_tune does before sieving.
    pub(crate) fn compute_second_prime(&mut self) {
        let mut j = self.small_primes;
        while j < self.num_primes && self.factor_base[j].p <= BLOCK_SIZE {
            j += 1;
        }
        self.second_prime = j;
    }
}

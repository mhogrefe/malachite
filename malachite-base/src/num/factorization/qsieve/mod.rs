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

// The self-initializing quadratic sieve (SIQS) for inputs of at most 128 bits, ported from FLINT's
// qsieve module. The multiplied number kn can exceed 128 bits; it is held as two u128 halves. The
// parts that do not depend on the size of n (the tuning table, the choice of multiplier, the small
// sieve, the relation store, and the linear algebra) are shared with malachite-nz's sieve for
// Naturals, and are public but hidden for that reason.

use crate::num::arithmetic::traits::{FloorSqrt, XXDivModYToQR};
use crate::num::conversion::traits::ExactFrom;
use crate::num::factorization::is_prime::sqrt_f64;
use crate::num::factorization::qsieve::linalg::LaCol;
use crate::num::logic::traits::SignificantBits;
use crate::num::modular::traits::ModPowerOf2;
use alloc::vec::Vec;
use hashbrown::HashMap;

pub mod block_lanczos;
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

// Tuning parameters {bits, ks_primes, fb_primes, small_primes, sieve_size, sieve_bits}, where
// - bits is the number of bits of n,
// - ks_primes is the maximum number of primes to try in the Knuth-Schroeppel function,
// - fb_primes is the number of factor base primes to use (including k and 2),
// - small_primes is the number of small primes not to sieve with (including k and 2),
// - sieve_size is the size of the sieve to use, and
// - sieve_bits is the sieve threshold.
//
// This is qsieve_tune from qsieve.h, FLINT 3.7.0-dev. The rows from 160 bits on were tuned for the
// bucket sieve.
#[doc(hidden)]
pub const QSIEVE_TUNE: [[u64; 6]; 36] = [
    [10, 49, 84, 4, 4300, 25],
    [20, 10, 120, 5, 4800, 26],
    [30, 14, 25, 3, 4500, 19],
    [40, 28, 73, 9, 5700, 24],
    [50, 25, 85, 7, 5400, 28],
    [60, 27, 100, 14, 11000, 28],
    [65, 26, 110, 19, 13000, 28],
    [70, 26, 180, 3, 12000, 43],
    [75, 26, 190, 4, 12000, 45],
    [80, 27, 240, 5, 12000, 48],
    [85, 28, 150, 5, 10000, 45],
    [90, 34, 200, 5, 10000, 48],
    [100, 40, 210, 6, 14000, 48],
    [110, 46, 400, 7, 13000, 51],
    [120, 50, 300, 7, 13000, 50],
    [130, 47, 310, 9, 16000, 50],
    [135, 39, 450, 10, 20000, 53],
    [140, 47, 580, 8, 17000, 56],
    [145, 47, 610, 9, 16000, 56],
    [150, 45, 610, 8, 17000, 59],
    [155, 43, 860, 10, 21000, 59],
    [160, 150, 1700, 11, 73728, 64],
    [170, 150, 2000, 12, 81920, 66],
    [180, 150, 2500, 12, 81920, 67],
    [190, 150, 3600, 13, 65536, 72],
    [200, 200, 4500, 14, 131072, 72],
    [210, 250, 8000, 14, 327680, 80],
    [220, 300, 13000, 15, 786432, 88],
    [230, 400, 21000, 17, 917504, 90],
    [240, 450, 35000, 19, 1015808, 93],
    [250, 500, 45000, 22, 1245184, 98],
    [260, 600, 60000, 25, 1540096, 102],
    [270, 800, 78000, 26, 1703936, 105],
    [280, 900, 100000, 27, 1835008, 107],
    [290, 1000, 120000, 29, 1966080, 110],
    [300, 1100, 140000, 30, 2097152, 112],
];

// Returns the row of the tuning table for an n with the given number of bits: the last row whose
// bit size is at most `bits`, or the first row if there is none.
//
// This is from qsieve_init in qsieve/init.c, FLINT 3.7.0-dev.
#[doc(hidden)]
pub const fn qsieve_tune_row(bits: u64) -> [u64; 6] {
    let mut i = 1;
    while i < QSIEVE_TUNE.len() {
        if QSIEVE_TUNE[i][0] > bits {
            break;
        }
        i += 1;
    }
    QSIEVE_TUNE[i - 1]
}

// The size of the sieve blocks that primes below BLOCK_SIZE are sieved in.
//
// This is BLOCK_SIZE from qsieve.h, FLINT 3.7.0-dev.
#[doc(hidden)]
pub const BLOCK_SIZE: i64 = 8 * 65536;

// This is QS_L1_SIZE from qsieve.h, FLINT 3.7.0-dev.
#[doc(hidden)]
pub const QS_L1_SIZE: usize = 1 << 15;

// Large primes are less than this times the largest factor base prime.
//
// This is QS_LP_MULT from qsieve.h, FLINT 3.7.0-dev.
#[doc(hidden)]
pub const QS_LP_MULT: u64 = 60;

// A factor base prime with its precomputed data.
//
// This is prime_t from qsieve.h, FLINT 3.7.0-dev, without the precomputed inverses, since the
// primes are reduced modulo directly.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default)]
pub struct QsPrime {
    // the prime; -1 at index 2
    pub p: i64,
    // the number of significant bits of the prime
    pub size: u8,
}

// The state of the sieve.
//
// This is qs_s from qsieve.h, FLINT 3.7.0-dev, with the fields used so far.
#[derive(Clone, Debug, Default)]
pub(crate) struct QsState {
    // the number to factor
    pub(crate) n: u128,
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
    // kn, as its high and low halves
    pub(crate) kn: (u128, u128),
    // the number of factor base primes, including k and 2
    pub(crate) num_primes: usize,
    // the factor base primes
    pub(crate) factor_base: Vec<QsPrime>,
    // the square roots of kn modulo the factor base primes
    pub(crate) sqrts: Vec<i32>,
    // the approximate target value of the coefficient A
    pub(crate) target_a: u128,
    // the index of the first factor base prime larger than BLOCK_SIZE
    pub(crate) second_prime: usize,
    // the number of extra relations beyond num_primes
    pub(crate) extra_rels: usize,
    // the maximum number of factors a relation can have
    pub(crate) max_factors: usize,

    // sieve parameters, set up by `poly_init`

    // the bound on large primes
    pub(crate) lp_bound: u64,
    // the factor base data for trial division by word-size multiplications: p, p^(-1) mod 2^32, and
    // floor((2^32 - 1) / p)
    pub(crate) fb_p32: Vec<u32>,
    pub(crate) fb_inv32: Vec<u32>,
    pub(crate) fb_lim32: Vec<u32>,
    // the factor base data for removing primes from polynomial values: (p^(-1) mod 2^128,
    // floor((2^128 - 1) / p))
    pub(crate) fb_inv_lim128: Vec<(u128, u128)>,

    // polynomial data

    // the current coefficient A of the polynomial Ax^2 + 2Bx + C
    pub(crate) a: u128,
    // the current coefficient B
    pub(crate) b: i128,
    // the indices of the factor base primes dividing A
    pub(crate) a_ind: Vec<usize>,
    // A_divp[i] = A / p_i, where the p_i are the prime factors of A
    pub(crate) a_divp: Vec<u128>,
    // B0_terms[i] = min(gamma_i, p_i - gamma_i), where gamma_i = sqrt(kn) / A_divp[i] mod p_i
    pub(crate) b0_terms: Vec<u64>,
    // B_terms[i] = A_divp[i] * B0_terms[i]
    pub(crate) b_terms: Vec<u128>,
    // A_inv[k] = A^(-1) mod p_k
    pub(crate) a_inv: Vec<u64>,
    // A_inv2B[i][k] = 2 B_terms[i] A^(-1) mod p_k, at index i * a_inv.len() + k
    pub(crate) a_inv2b: Vec<u32>,
    // the first and second roots of the polynomial modulo the factor base primes
    pub(crate) soln1: Vec<i32>,
    pub(crate) soln2: Vec<i32>,
    // the bounds A_target / 2 and 2 A_target on A
    pub(crate) low_bound: u128,
    pub(crate) upp_bound: u128,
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
    pub(crate) a_used: Vec<u128>,
    // the state of the random generator for choosing A
    pub(crate) a_rand: u64,
    // the number of candidates for the first factors of A
    pub(crate) a_window: i64,
    // the polynomial data of the (single) sieving thread
    pub(crate) poly: QsPoly,

    // relation data

    // the relations found so far, in the order they were found
    pub(crate) relations: QsRelations<u128>,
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
    pub(crate) y_arr: Vec<u128>,
    // the factorizations of the relations in the matrix, as (factor base index, exponent) pairs the
    // factorization of matrix relation i is relation_entries[relation_end[i - 1]..relation_end[i]]
    // (from 0 for i = 0)
    pub(crate) relation_entries: Vec<(usize, u64)>,
    pub(crate) relation_end: Vec<usize>,
    // the number of relations in the matrix, and of columns
    pub(crate) num_relations: usize,
    pub(crate) columns: usize,
    // the counts of the exponents of primes appearing in the square
    pub(crate) prime_count: Vec<u64>,
}

// A list of relations. A relation consists of a large prime (1 for a full relation), the exponents
// of the small primes, the other factors, and the square root of the polynomial value, modulo n.
// The relations are stored contiguously, a field at a time: relation i has large prime lp[i],
// square root y[i], small prime exponents small[i * stride..(i + 1) * stride], and factors
// factor[factor_end[i - 1]..factor_end[i]] (from 0 for i = 0).
//
// This is relation_t from qsieve.h, FLINT 3.7.0-dev, and the relation store. FLINT's second large
// prime is omitted: its sieve only produces partials with one large prime, for which it is always
// 1. FLINT keeps Y modulo kn; Malachite keeps it modulo n, which gives the same results, since only
// the residues of the square roots modulo n are used to find factors of n.
//
// The type of the square roots, Y, is u128 for the two-limb sieve and Natural for the Natural one.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct QsRelations<Y> {
    // the number of small prime exponents per relation
    pub stride: usize,
    pub lp: Vec<u64>,
    pub y: Vec<Y>,
    pub small: Vec<u64>,
    pub factor: Vec<QsFac>,
    pub factor_end: Vec<usize>,
}

impl<Y: Clone> QsRelations<Y> {
    pub const fn new(stride: usize) -> Self {
        Self {
            stride,
            lp: Vec::new(),
            y: Vec::new(),
            small: Vec::new(),
            factor: Vec::new(),
            factor_end: Vec::new(),
        }
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.lp.len()
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.lp.is_empty()
    }

    pub fn clear(&mut self) {
        self.lp.clear();
        self.y.clear();
        self.small.clear();
        self.factor.clear();
        self.factor_end.clear();
    }

    // the small prime exponents of relation i
    #[inline]
    pub fn small(&self, i: usize) -> &[u64] {
        &self.small[i * self.stride..(i + 1) * self.stride]
    }

    // the factors of relation i
    #[inline]
    pub fn factor(&self, i: usize) -> &[QsFac] {
        let start = if i == 0 { 0 } else { self.factor_end[i - 1] };
        &self.factor[start..self.factor_end[i]]
    }

    pub fn push(&mut self, lp: u64, y: Y, small: &[u64], factor: &[QsFac]) {
        debug_assert_eq!(small.len(), self.stride);
        self.lp.push(lp);
        self.y.push(y);
        self.small.extend_from_slice(small);
        self.factor.extend_from_slice(factor);
        self.factor_end.push(self.factor.len());
    }

    // Appends relation i of `other`.
    pub fn push_from(&mut self, other: &Self, i: usize) {
        self.push(
            other.lp[i],
            other.y[i].clone(),
            other.small(i),
            other.factor(i),
        );
    }
}

// A factor of a relation: an index in the factor base and an exponent.
//
// This is fac_t from qsieve.h, FLINT 3.7.0-dev.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default)]
pub struct QsFac {
    pub ind: usize,
    pub exp: u64,
}

// The polynomial data of a sieving thread.
//
// This is qs_poly_s from qsieve.h, FLINT 3.7.0-dev, without the bucket sieve data and the temporary
// space of the blockwise sieve, neither of which inputs of at most 128 bits use.
#[derive(Clone, Debug, Default)]
pub(crate) struct QsPoly {
    // the current coefficient B
    pub(crate) b: i128,
    // C = (B^2 - kn) / A, computed when first needed
    pub(crate) c: i128,
    // whether C has been computed for the current B
    pub(crate) c_valid: bool,
    // the sieve position mod q of the root of the polynomial for each prime q dividing A
    pub(crate) a_root: Vec<u64>,
    // the exponents of small prime factors in relations
    pub(crate) small: Vec<u64>,
    // the factors of a relation
    pub(crate) factor: Vec<QsFac>,
    // the number of factors found in a relation
    pub(crate) num_factors: usize,
}

// Computes (hi * 2^128 + lo) mod p, for p != 0.
//
// This is fmpz_fdiv_ui from fmpz.h, FLINT 3.7.0-dev, for a nonnegative fmpz of at most four limbs.
pub(crate) fn wide_rem_u64((hi, lo): (u128, u128), p: u64) -> u64 {
    let p = u128::from(p);
    let mut r = hi % p;
    r = ((r << 64) | (lo >> 64)) % p;
    r = ((r << 64) | lo.mod_power_of_2(64)) % p;
    r as u64
}

// Computes the floor of the square root of hi * 2^128 + lo, for hi < 2^126, by Newton's iteration
// from above.
//
// This is fmpz_sqrt from fmpz.h, FLINT 3.7.0-dev, for a nonnegative fmpz of at most four limbs
// whose square root fits in two.
pub(crate) fn wide_floor_sqrt((hi, lo): (u128, u128)) -> u128 {
    assert!(hi >> 126 == 0);
    if hi == 0 {
        return lo.floor_sqrt();
    }
    // a starting value at or above the root: the floating-point estimate, plus a margin far larger
    // than its error
    let estimate = sqrt_f64((hi as f64) * 3.402823669209385e38 + (lo as f64));
    let mut x = (estimate as u128)
        .saturating_add(estimate as u128 >> 40)
        .saturating_add(2);
    loop {
        // hi < x, since x >= 2^64 > hi when hi != 0, so the quotient fits
        let q = u128::xx_div_mod_y_to_qr(hi, lo, x).0;
        let y = (x >> 1) + (q >> 1) + (x & q & 1);
        if y >= x {
            return x;
        }
        x = y;
    }
}

// Computes (hi * 2^128 + lo) * 2^bits, for a result that fits in 256 bits.
pub(crate) const fn wide_shl((hi, lo): (u128, u128), bits: u32) -> (u128, u128) {
    if bits == 0 {
        (hi, lo)
    } else {
        ((hi << bits) | (lo >> (128 - bits)), lo << bits)
    }
}

// Returns the number of significant bits of hi * 2^128 + lo.
pub(crate) fn wide_significant_bits((hi, lo): (u128, u128)) -> u64 {
    if hi == 0 {
        lo.significant_bits()
    } else {
        128 + hi.significant_bits()
    }
}

// Computes a - b, for 256-bit a >= b.
pub(crate) fn wide_sub((a1, a0): (u128, u128), (b1, b0): (u128, u128)) -> (u128, u128) {
    let (lo, borrow) = a0.overflowing_sub(b0);
    (a1 - b1 - u128::from(borrow), lo)
}

// Computes n k, for n < 2^128 and k < 2^64.
pub(crate) fn wide_mul_u64(n: u128, k: u64) -> (u128, u128) {
    let (n1, n0) = (n >> 64, n.mod_power_of_2(64));
    let k = u128::from(k);
    let low = n0 * k;
    let mid = n1 * k + (low >> 64);
    (mid >> 64, (mid << 64) | low.mod_power_of_2(64))
}

impl QsState {
    // This is qsieve_init_with_tune from qsieve/init.c, FLINT 3.7.0-dev, without the threading and
    // relation fields, which later stages set up.
    pub(crate) fn init_with_tune(
        n: u128,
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
            n,
            bits: n.significant_bits(),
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
    pub(crate) fn init(n: u128) -> Self {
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
}

impl QsState {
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

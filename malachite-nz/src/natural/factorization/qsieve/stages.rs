// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Functions that run the stages of the quadratic sieve in the same sequence as the oracle runs
// FLINT's, so that their intermediate results can be compared. Unlike the full sieve, they run the
// Natural code for every n, including those below 2^128.

use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::factorization::qsieve::QsState;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{Parity, PowerOf2, UnsignedAbs, WrappingMulAssign};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, PowerOf2Digits, WrappingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::ModPowerOf2;

pub fn natural_qsieve_parameters(n: &Natural) -> (u64, u64, usize, Vec<(i64, i32)>, Natural) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev: the
    // Knuth-Schroeppel multiplier, kn, and the factor base. Returns the small factor found (or 0),
    // the multiplier, the number of factor base primes, the factor base primes from index 3 on with
    // the square roots of kn modulo them, and the target value of A. FLINT's knuth_schroeppel
    // returns 2 for even n; ours requires odd n
    if n.even() {
        return (2, 0, 0, Vec::new(), Natural::ZERO);
    }
    let mut qs = QsState::init(n.clone());
    let small_factor = qs.knuth_schroeppel();
    if small_factor != 0 {
        return (small_factor, 0, 0, Vec::new(), Natural::ZERO);
    }
    qs.kn = &qs.n * Natural::from(qs.k);
    qs.bits = qs.kn.significant_bits();
    let small_factor = qs.primes_init();
    if small_factor != 0 {
        return (small_factor, qs.k, 0, Vec::new(), Natural::ZERO);
    }
    let fb = (3..qs.num_primes)
        .map(|i| (qs.factor_base[i].p, qs.sqrts[i]))
        .collect();
    (0, qs.k, qs.num_primes, fb, qs.target_a)
}

// FNV-1a over the little-endian bytes of 64-bit words.
fn fnv_words(mut h: u64, words: &[u64]) -> u64 {
    for &word in words {
        for byte in word.to_le_bytes() {
            h ^= u64::from(byte);
            h.wrapping_mul_assign(0x100000001b3);
        }
    }
    h
}

// FNV-1a over the 64-bit words of the two's complement representation of x, least significant
// first, using the fewest words that hold it, but at least two. Values below 2^127 in absolute
// value are hashed as their low and then high 64-bit words, like the two-limb sieve's.
fn fnv_signed(h: u64, x: &Integer) -> u64 {
    let m = if *x >= 0u32 {
        x.unsigned_abs()
    } else {
        x.unsigned_abs() - Natural::ONE
    };
    let w = ((m.significant_bits() + 1).div_ceil(64)).max(2);
    let mut words = x.mod_power_of_2(w << 6).to_power_of_2_digits_asc(64);
    words.resize(usize::exact_from(w), 0);
    fnv_words(h, &words)
}

pub fn natural_qsieve_polynomials(
    n: &Natural,
    num_a: usize,
    num_b: u64,
) -> (bool, usize, i64, i64, u64) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev, through the
    // first A, then, for each of up to num_a A's (the first and those from next_A), the first num_b
    // polynomials (the first B and those from init_poly_next), computing C for each. Returns
    // whether a first A was found, s, low, high, and an FNV-1a hash of A, B, C (see `fnv_signed`),
    // and both roots modulo the factor base primes from index 3 on, for every polynomial. Returns
    // (false, 0, 0, 0, 0) if a small factor is found first.
    if n.even() {
        return (false, 0, 0, 0, 0);
    }
    let mut qs = QsState::init(n.clone());
    if qs.knuth_schroeppel() != 0 {
        return (false, 0, 0, 0, 0);
    }
    qs.kn = &qs.n * Natural::from(qs.k);
    qs.bits = qs.kn.significant_bits();
    if qs.primes_init() != 0 {
        return (false, 0, 0, 0, 0);
    }
    qs.linalg_init_parameters();
    qs.compute_second_prime();
    if !qs.init_a() {
        return (false, qs.s, qs.low, qs.high, 0);
    }
    let mut h: u64 = 0xcbf29ce484222325;
    let num_polys = u64::power_of_2(u64::wrapping_from(qs.s - 1));
    for a_count in 0..num_a {
        qs.init_poly_first();
        for i in 0..num_b.min(num_polys) {
            if i != 0 {
                qs.init_poly_next(i);
            }
            qs.poly.b.clone_from(&qs.b);
            let c = qs.compute_c(&qs.poly);
            h = fnv_signed(h, &Integer::from(&qs.a));
            h = fnv_signed(h, &qs.b);
            h = fnv_signed(h, &c);
            for k in 3..qs.num_primes {
                h = fnv_words(h, &[qs.soln1[k] as u64, qs.soln2[k] as u64]);
            }
        }
        if a_count + 1 < num_a && !qs.next_a() {
            break;
        }
    }
    (true, qs.s, qs.low, qs.high, h)
}

pub fn natural_qsieve_sieve(n: &Natural, num_b: u64) -> (bool, u64) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev, through the
    // first A, then sieves with the first num_b polynomials of that A. Returns whether a first A
    // was found and an FNV-1a hash of the bytes of the sieve, up to its size, after each
    // polynomial.
    if n.even() {
        return (false, 0);
    }
    let mut qs = QsState::init(n.clone());
    if qs.knuth_schroeppel() != 0 {
        return (false, 0);
    }
    qs.kn = &qs.n * Natural::from(qs.k);
    qs.bits = qs.kn.significant_bits();
    if qs.primes_init() != 0 {
        return (false, 0);
    }
    qs.linalg_init_parameters();
    qs.compute_second_prime();
    if !qs.init_a() {
        return (false, 0);
    }
    let mut h: u64 = 0xcbf29ce484222325;
    let num_polys = u64::power_of_2(u64::wrapping_from(qs.s - 1));
    let mut sieve = vec![0u8; qs.sieve_buffer_len()];
    qs.init_poly_first();
    for i in 0..num_b.min(num_polys) {
        if i != 0 {
            qs.init_poly_next(i);
        }
        qs.poly.b.clone_from(&qs.b);
        qs.poly.c_valid = false;
        qs.sieve(&mut sieve);
        for &byte in &sieve[..qs.sieve_size] {
            h ^= u64::from(byte);
            h.wrapping_mul_assign(0x100000001b3);
        }
    }
    (true, h)
}

// FNV-1a over the 64-bit words of x, least significant first, using the fewest words that hold it,
// but at least two. Values below 2^128 are hashed as their low and then high 64-bit words, like the
// two-limb sieve's.
fn fnv_unsigned(h: u64, x: &Natural) -> u64 {
    let mut words: Vec<u64> = x.to_power_of_2_digits_asc(64);
    if words.len() < 2 {
        words.resize(2, 0);
    }
    fnv_words(h, &words)
}

pub fn natural_qsieve_relations(
    n: &Natural,
    num_a: usize,
) -> (bool, usize, i64, usize, usize, u64) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev, through the
    // first A, then collects relations with up to num_a A's (the first and those from next_A).
    // Returns whether a first A was found, the numbers of full relations, of cycles, of partial
    // edges, and of large prime vertices, and an FNV-1a hash, over the relations in the order they
    // were found, of the large primes, the number of factors, the small prime exponents, the
    // factors (index and exponent), and Y modulo n (see `fnv_unsigned`).
    if n.even() {
        return (false, 0, 0, 0, 0, 0);
    }
    let mut qs = QsState::init(n.clone());
    if qs.knuth_schroeppel() != 0 {
        return (false, 0, 0, 0, 0, 0);
    }
    qs.kn = &qs.n * Natural::from(qs.k);
    qs.bits = qs.kn.significant_bits();
    if qs.primes_init() != 0 {
        return (false, 0, 0, 0, 0, 0);
    }
    qs.linalg_init();
    qs.compute_second_prime();
    if !qs.init_a() {
        return (false, 0, 0, 0, 0, 0);
    }
    let mut sieve = vec![0u8; qs.sieve_buffer_len()];
    for a_count in 0..num_a {
        qs.collect_relations(&mut sieve);
        if a_count + 1 < num_a && !qs.next_a() {
            break;
        }
    }
    let mut h: u64 = 0xcbf29ce484222325;
    let rels = &qs.relations;
    for i in 0..rels.len() {
        let factor = rels.factor(i);
        // FLINT's second large prime is always 1
        h = fnv_words(h, &[rels.lp[i], 1, factor.len() as u64]);
        h = fnv_words(h, rels.small(i));
        for f in factor {
            h = fnv_words(h, &[f.ind as u64, f.exp]);
        }
        h = fnv_unsigned(h, &rels.y[i]);
    }
    // FLINT's large prime graph has an edge 1 -- p for every partial with large prime p, and its
    // vertices are the vertex 1, once there is a partial, and the large primes
    let edges = usize::exact_from(qs.lp_count.values().sum::<u64>());
    let vertices = if edges == 0 { 0 } else { qs.lp_count.len() + 1 };
    (true, qs.full_relation, qs.num_cycles, edges, vertices, h)
}

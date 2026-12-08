// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Functions that run the stages of the quadratic sieve in the same sequence as the oracle runs
// FLINT's, so that their intermediate results can be compared.

use crate::num::arithmetic::traits::{Parity, PowerOf2, WrappingMulAssign};
use crate::num::conversion::traits::{ExactFrom, WrappingFrom};
use crate::num::factorization::qsieve::{QsState, wide_mul_u64, wide_significant_bits};

pub fn u128_qsieve_parameters(n: u128) -> (u64, u64, usize, Vec<(i64, i32)>, u128) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev: the
    // Knuth-Schroeppel multiplier, kn, and the factor base. Returns the small factor found (or 0),
    // the multiplier, the number of factor base primes, the factor base primes from index 3 on with
    // the square roots of kn modulo them, and the target value of A. FLINT's knuth_schroeppel
    // returns 2 for even n; ours requires odd n
    if n.even() {
        return (2, 0, 0, Vec::new(), 0);
    }
    let mut qs = QsState::init(n);
    let small_factor = qs.knuth_schroeppel();
    if small_factor != 0 {
        return (small_factor, 0, 0, Vec::new(), 0);
    }
    qs.kn = wide_mul_u64(qs.n, qs.k);
    qs.bits = wide_significant_bits(qs.kn);
    let small_factor = qs.primes_init();
    if small_factor != 0 {
        return (small_factor, qs.k, 0, Vec::new(), 0);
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

pub fn u128_qsieve_polynomials(n: u128, num_a: usize, num_b: u64) -> (bool, usize, i64, i64, u64) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev, through the
    // first A, then, for each of up to num_a A's (the first and those from next_A), the first num_b
    // polynomials (the first B and those from init_poly_next), computing C for each. Returns
    // whether a first A was found, s, low, high, and an FNV-1a hash of A, B, C, and both roots
    // modulo the factor base primes from index 3 on, for every polynomial, as 64-bit words (128-bit
    // values as their low and then high halves). Returns (false, 0, 0, 0, 0) if a small factor is
    // found first.
    if n.even() {
        return (false, 0, 0, 0, 0);
    }
    let mut qs = QsState::init(n);
    if qs.knuth_schroeppel() != 0 {
        return (false, 0, 0, 0, 0);
    }
    qs.kn = wide_mul_u64(qs.n, qs.k);
    qs.bits = wide_significant_bits(qs.kn);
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
            qs.poly.b = qs.b;
            let c = qs.compute_c(&qs.poly);
            h = fnv_words(
                h,
                &[
                    qs.a as u64,
                    (qs.a >> 64) as u64,
                    qs.b as u64,
                    (qs.b >> 64) as u64,
                    c as u64,
                    (c >> 64) as u64,
                ],
            );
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

pub fn u128_qsieve_relations(n: u128, num_a: usize) -> (bool, usize, i64, usize, usize, u64) {
    // Runs the start of qsieve_factor_with_tune from qsieve/factor.c, FLINT 3.7.0-dev, through the
    // first A, then collects relations with up to num_a A's (the first and those from next_A).
    // Returns whether a first A was found, the numbers of full relations, of cycles, of partial
    // edges, and of large prime vertices, and an FNV-1a hash, over the relations in the order they
    // were found, of the large primes, the number of factors, the small prime exponents, the
    // factors (index and exponent), and Y modulo n (as its low and then high 64-bit word).
    if n.even() {
        return (false, 0, 0, 0, 0, 0);
    }
    let mut qs = QsState::init(n);
    if qs.knuth_schroeppel() != 0 {
        return (false, 0, 0, 0, 0, 0);
    }
    qs.kn = wide_mul_u64(qs.n, qs.k);
    qs.bits = wide_significant_bits(qs.kn);
    if qs.primes_init() != 0 {
        return (false, 0, 0, 0, 0, 0);
    }
    qs.linalg_init();
    qs.compute_second_prime();
    if !qs.init_a() {
        return (false, 0, 0, 0, 0, 0);
    }
    let mut sieve = vec![0u8; qs.sieve_size + 8];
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
        let y = rels.y[i];
        h = fnv_words(h, &[y as u64, (y >> 64) as u64]);
    }
    // FLINT's large prime graph has an edge 1 -- p for every partial with large prime p, and its
    // vertices are the vertex 1, once there is a partial, and the large primes
    let edges = usize::exact_from(qs.lp_count.values().sum::<u64>());
    let vertices = if edges == 0 { 0 } else { qs.lp_count.len() + 1 };
    (true, qs.full_relation, qs.num_cycles, edges, vertices, h)
}

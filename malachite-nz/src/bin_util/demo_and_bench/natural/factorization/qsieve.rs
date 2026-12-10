// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPrime};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::qsieve::factor::natural_qsieve_factor;
use malachite_nz::natural::factorization::qsieve::stages::{
    natural_qsieve_parameters, natural_qsieve_polynomials, natural_qsieve_relations,
    natural_qsieve_sieve,
};
use malachite_nz::test_util::generators::natural_gen_var_2;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_qsieve_parameters);
    register_demo!(runner, demo_natural_qsieve_polynomials);
    register_demo!(runner, demo_natural_qsieve_sieve);
    register_demo!(runner, demo_natural_qsieve_relations);
    register_demo!(runner, demo_natural_qsieve_factor);
}

// The inputs of the stage demos: positive n of at most 320 bits, a little beyond the last row of
// the tuning table (larger inputs are far too large for the sieve, and choosing the factors of A
// for them can take very long). The random modes draw n with a mean of 200 bits unless the
// configuration says otherwise, so that the rows of the tuning table above 128 bits, which only the
// Natural sieve uses, are reached.
fn qsieve_inputs(gm: GenMode, config: &GenConfig) -> impl Iterator<Item = Natural> {
    let mut config = config.clone();
    if config.get_or("mean_bits_n", 0) == 0 {
        config.insert("mean_bits_n", 200);
    }
    natural_gen_var_2()
        .get(gm, &config)
        .filter(|n| n.significant_bits() <= 320)
}

// FNV-1a over the little-endian bytes of the factor base primes and square roots, as 64-bit words.
fn factor_base_hash(fb: &[(i64, i32)]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &(p, s) in fb {
        for word in [p as u64, s as u64] {
            for byte in word.to_le_bytes() {
                h ^= u64::from(byte);
                h = h.wrapping_mul(0x100000001b3);
            }
        }
    }
    h
}

fn demo_natural_qsieve_parameters(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in qsieve_inputs(gm, config).take(limit) {
        let (small, k, num_primes, fb, target_a) = natural_qsieve_parameters(&n);
        println!(
            "natural_qsieve_parameters({n}) = ({small}, {k}, {num_primes}, 0x{:016x}, {target_a})",
            factor_base_hash(&fb)
        );
    }
}

fn demo_natural_qsieve_polynomials(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in qsieve_inputs(gm, config).take(limit) {
        let (ok, s, low, high, h) = natural_qsieve_polynomials(&n, 3, 4);
        println!("natural_qsieve_polynomials({n}, 3, 4) = ({ok}, {s}, {low}, {high}, 0x{h:016x})");
    }
}

fn demo_natural_qsieve_sieve(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in qsieve_inputs(gm, config).take(limit) {
        let (ok, h) = natural_qsieve_sieve(&n, 3);
        println!("natural_qsieve_sieve({n}, 3) = ({ok}, 0x{h:016x})");
    }
}

fn demo_natural_qsieve_relations(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in qsieve_inputs(gm, config).take(limit) {
        let (ok, full, cycles, edges, vertices, h) = natural_qsieve_relations(&n, 2);
        println!(
            "natural_qsieve_relations({n}, 2) = ({ok}, {full}, {cycles}, {edges}, {vertices}, \
            0x{h:016x})"
        );
    }
}

fn demo_natural_qsieve_factor(gm: GenMode, config: &GenConfig, limit: usize) {
    // natural_qsieve_factor requires an odd composite that is not a perfect power. Inputs are kept
    // to at most 220 bits, which take at most a few seconds.
    for n in qsieve_inputs(gm, config)
        .filter(|n| {
            n.significant_bits() <= 220
                && n.odd()
                && *n > 1u32
                && !n.is_prime()
                && n.express_as_power().is_none()
        })
        .take(limit)
    {
        let mut factors = natural_qsieve_factor(&n);
        factors.sort_unstable();
        println!("natural_qsieve_factor({n}) = {factors:?}");
    }
}

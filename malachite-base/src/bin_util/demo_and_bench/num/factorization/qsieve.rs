// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::qsieve::factor::u128_qsieve_factor;
use malachite_base::num::factorization::qsieve::stages::{
    u128_qsieve_parameters, u128_qsieve_polynomials, u128_qsieve_relations,
};
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPrime};
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_1;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_u128_qsieve_parameters);
    register_demo!(runner, demo_u128_qsieve_polynomials);
    register_demo!(runner, demo_u128_qsieve_relations);
    register_demo!(runner, demo_u128_qsieve_factor);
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

fn demo_u128_qsieve_parameters(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen_var_1::<u128>().get(gm, config).take(limit) {
        let (small, k, num_primes, fb, target_a) = u128_qsieve_parameters(n);
        println!(
            "u128_qsieve_parameters({n}) = ({small}, {k}, {num_primes}, 0x{:016x}, {target_a})",
            factor_base_hash(&fb)
        );
    }
}

fn demo_u128_qsieve_polynomials(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen_var_1::<u128>().get(gm, config).take(limit) {
        let (ok, s, low, high, h) = u128_qsieve_polynomials(n, 3, 4);
        println!("u128_qsieve_polynomials({n}, 3, 4) = ({ok}, {s}, {low}, {high}, 0x{h:016x})");
    }
}

fn demo_u128_qsieve_relations(gm: GenMode, config: &GenConfig, limit: usize) {
    for n in unsigned_gen_var_1::<u128>().get(gm, config).take(limit) {
        let (ok, full, cycles, edges, vertices, h) = u128_qsieve_relations(n, 2);
        println!(
            "u128_qsieve_relations({n}, 2) = ({ok}, {full}, {cycles}, {edges}, {vertices}, \
            0x{h:016x})"
        );
    }
}

fn demo_u128_qsieve_factor(gm: GenMode, config: &GenConfig, limit: usize) {
    // u128_qsieve_factor requires an odd composite that is not a perfect power
    for n in unsigned_gen_var_1::<u128>()
        .get(gm, config)
        .map(|n| n | 1)
        .filter(|&n| n > 1 && !n.is_prime() && n.express_as_power().is_none())
        .take(limit)
    {
        let mut factors = u128_qsieve_factor(n);
        factors.sort_unstable();
        println!("u128_qsieve_factor({n}) = {factors:?}");
    }
}

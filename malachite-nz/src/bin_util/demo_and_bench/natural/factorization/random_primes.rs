// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::random::random_primitive_ints;
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_31;
use malachite_base::test_util::runner::Runner;
use malachite_nz::natural::random::{
    get_random_prime_with_bits, get_random_probable_prime_with_bits, random_primes,
    random_primes_with_bits, random_probable_primes, random_probable_primes_with_bits,
};

pub(crate) fn register(runner: &mut Runner) {
    register_demo!(runner, demo_natural_get_random_prime_with_bits);
    register_demo!(runner, demo_natural_get_random_probable_prime_with_bits);
    register_demo!(runner, demo_natural_random_primes_with_bits);
    register_demo!(runner, demo_natural_random_probable_primes_with_bits);
    register_demo!(runner, demo_natural_random_primes);
    register_demo!(runner, demo_natural_random_probable_primes);
}

// One prime for each bit length that the generator gives.
fn demo_natural_get_random_prime_with_bits(gm: GenMode, config: &GenConfig, limit: usize) {
    let mut xs = random_primitive_ints(EXAMPLE_SEED);
    for bits in unsigned_gen_var_31::<u64>().get(gm, config).take(limit) {
        println!("{} is prime", get_random_prime_with_bits(&mut xs, bits));
    }
}

fn demo_natural_get_random_probable_prime_with_bits(gm: GenMode, config: &GenConfig, limit: usize) {
    let mut xs = random_primitive_ints(EXAMPLE_SEED);
    for bits in unsigned_gen_var_31::<u64>().get(gm, config).take(limit) {
        println!(
            "{} is a probable prime",
            get_random_probable_prime_with_bits(&mut xs, bits)
        );
    }
}

// Primes with one bit length, which is the `bits` config value (64 by default).
fn demo_natural_random_primes_with_bits(_gm: GenMode, config: &GenConfig, limit: usize) {
    for p in random_primes_with_bits(EXAMPLE_SEED, config.get_or("bits", 64)).take(limit) {
        println!("{p} is prime");
    }
}

fn demo_natural_random_probable_primes_with_bits(_gm: GenMode, config: &GenConfig, limit: usize) {
    for p in random_probable_primes_with_bits(EXAMPLE_SEED, config.get_or("bits", 64)).take(limit) {
        println!("{p} is a probable prime");
    }
}

fn demo_natural_random_primes(_gm: GenMode, config: &GenConfig, limit: usize) {
    for p in random_primes(
        EXAMPLE_SEED,
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )
    .take(limit)
    {
        println!("{p} is prime");
    }
}

fn demo_natural_random_probable_primes(_gm: GenMode, config: &GenConfig, limit: usize) {
    for p in random_probable_primes(
        EXAMPLE_SEED,
        config.get_or("mean_bits_n", 64),
        config.get_or("mean_bits_d", 1),
    )
    .take(limit)
    {
        println!("{p} is a probable prime");
    }
}

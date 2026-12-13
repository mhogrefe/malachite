// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::IsProbablePrime;
use malachite_base::num::random::{
    random_unsigned_primes, random_unsigned_primes_with_bits, random_unsigned_probable_primes,
    random_unsigned_probable_primes_with_bits,
};
use malachite_base::random::EXAMPLE_SEED;
use malachite_base::test_util::generators::common::{GenConfig, GenMode};
use malachite_base::test_util::generators::unsigned_gen_var_3;
use malachite_base::test_util::runner::Runner;

pub(crate) fn register(runner: &mut Runner) {
    register_unsigned_demos!(runner, demo_random_unsigned_primes_with_bits);
    register_unsigned_demos!(runner, demo_random_unsigned_probable_primes_with_bits);
    register_unsigned_demos!(runner, demo_random_unsigned_primes);
    register_unsigned_demos!(runner, demo_random_unsigned_probable_primes);
}

// One prime for each bit length that the generator gives, from 2 to the width of the type.
fn demo_random_unsigned_primes_with_bits<T: PrimitiveUnsigned + IsProbablePrime>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for bits in unsigned_gen_var_3::<T>()
        .get(gm, config)
        .filter(|&bits| bits >= 2)
        .take(limit)
    {
        let p = random_unsigned_primes_with_bits::<T>(EXAMPLE_SEED.fork(&bits.to_string()), bits)
            .next()
            .unwrap();
        println!("{p} is prime");
    }
}

fn demo_random_unsigned_probable_primes_with_bits<T: PrimitiveUnsigned + IsProbablePrime>(
    gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for bits in unsigned_gen_var_3::<T>()
        .get(gm, config)
        .filter(|&bits| bits >= 2)
        .take(limit)
    {
        let p = random_unsigned_probable_primes_with_bits::<T>(
            EXAMPLE_SEED.fork(&bits.to_string()),
            bits,
        )
        .next()
        .unwrap();
        println!("{p} is a probable prime");
    }
}

fn demo_random_unsigned_primes<T: PrimitiveUnsigned + IsProbablePrime>(
    _gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for p in random_unsigned_primes::<T>(
        EXAMPLE_SEED,
        config.get_or("mean_bits_n", T::WIDTH >> 1),
        config.get_or("mean_bits_d", 1),
    )
    .take(limit)
    {
        println!("{p} is prime");
    }
}

fn demo_random_unsigned_probable_primes<T: PrimitiveUnsigned + IsProbablePrime>(
    _gm: GenMode,
    config: &GenConfig,
    limit: usize,
) {
    for p in random_unsigned_probable_primes::<T>(
        EXAMPLE_SEED,
        config.get_or("mean_bits_n", T::WIDTH >> 1),
        config.get_or("mean_bits_d", 1),
    )
    .take(limit)
    {
        println!("{p} is a probable prime");
    }
}

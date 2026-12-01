// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::WrappingAddAssign;
use malachite_base::num::conversion::traits::PowerOf2Digits;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::ModPowerOf2Assign;

// The pseudorandom generator of the ECPP prover: xoshiro256** (Blackman and Vigna), seeded by
// splitmix64. The prover only needs random residues for its randomized algorithms (root finding,
// the Kummer descent, and points on curves); every result is checked, so the quality of the
// generator affects only the running time. It is deterministic, like FLINT's fixed-seed
// `flint_rand_t`, and needs no optional dependencies, unlike Malachite's `random` feature.
#[derive(Clone, Debug)]
pub struct EcppRng {
    s: [u64; 4],
}

impl EcppRng {
    // A generator seeded with `seed`.
    //
    // The time is O(1).
    pub fn new(seed: u64) -> Self {
        let mut x = seed;
        let mut next = || {
            x.wrapping_add_assign(0x9e3779b97f4a7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        };
        Self {
            s: [next(), next(), next(), next()],
        }
    }

    // The next 64 random bits.
    //
    // The time is O(1).
    pub const fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        let s3 = self.s[3];
        self.s[3] = s3.rotate_left(45);
        result
    }

    // A uniformly random residue modulo n > 0, by rejection: random numbers of the bit length of n
    // until one is less than n (at most two tries on average).
    //
    // Panics if n is 0. Each try is accepted with probability more than 1/2, so the expected time
    // is O(log n).
    //
    // This is equivalent to `fmpz_randm` from `fmpz/randm.c`, FLINT 3.7.0-dev, with a different
    // generator.
    pub fn random_mod(&mut self, n: &Natural) -> Natural {
        assert_ne!(*n, 0u32);
        let bits = n.significant_bits();
        let words = bits.div_ceil(64);
        let top_bits = bits - ((words - 1) << 6);
        loop {
            let mut ws: Vec<u64> = (0..words).map(|_| self.next_u64()).collect();
            if let Some(w) = ws.last_mut()
                && top_bits < 64
            {
                w.mod_power_of_2_assign(top_bits);
            }
            let x = Natural::from_power_of_2_digits_asc(64, ws.into_iter()).unwrap();
            if x < *n {
                return x;
            }
        }
    }
}

// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::ecpp::disc::{
    ECPP_BIGPOOL_BITS, ECPP_DISC_COST_MAX, ECPP_POOL_HMAX, ECPP_POOL_OMAX, EcppDisc,
    ecpp_dmax_bits, f64_from_i64,
};
use crate::natural::factorization::ecpp::disc_table::disc_table;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::tune::ecpp_tune;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::number_theory::traits::Primorial;

// The state of the ECPP prover for one run: the pool of discriminants and the odd primes they are
// built from, for each prime the pool indices (in order) of the discriminants whose largest odd
// prime it is, the primorials used by the trial division (computed on demand), the trial division
// exponent (fixed from the size of the input for the whole chain), and the random generator.
//
// This is equivalent to `ecpp_ctx_struct` from `ecpp/prove.c`, FLINT 3.7.0-dev, without the
// threading state and with the number of tries per n as a constant (`MAX_TRIES` in `prove`).
#[derive(Clone, Debug)]
pub struct EcppContext {
    pub discs: Vec<EcppDisc>,
    pub primes: Vec<u64>,
    pub discs_by_largest_prime: Vec<Vec<usize>>,
    pub primorials: Vec<Option<Natural>>,
    pub tdivexp: i64,
    pub rng: EcppRng,
    // pi and the roots of unity for the class polynomials, at the largest precision used so far
    pub pi: PiCache,
}

impl EcppContext {
    // A context with the given pool, primes, and trial division exponent, and the random generator
    // seeded with `seed`. The prime indices in the `fac` of each discriminant must be less than
    // `primes.len()` and increasing; otherwise this may panic.
    pub fn new(discs: Vec<EcppDisc>, primes: Vec<u64>, tdivexp: i64, seed: u64) -> Self {
        let mut discs_by_largest_prime = alloc::vec![Vec::new(); primes.len()];
        for (i, d) in discs.iter().enumerate() {
            // the primes of a discriminant are in increasing order
            if d.nfac != 0 {
                discs_by_largest_prime[usize::from(d.fac[d.nfac - 1])].push(i);
            }
        }
        Self {
            discs,
            primes,
            discs_by_largest_prime,
            primorials: alloc::vec![None; 32],
            tdivexp,
            rng: EcppRng::new(seed),
            pi: PiCache::default(),
        }
    }

    // The context for an n of the given number of bits at the given attempt (0 first; each retry
    // doubles the largest prime of the set and the class number bounds, and admits more expensive
    // discriminants): the odd primes up to pmax, and the pool of smooth discriminants up to Dmax
    // (all up to 2^ecpp_dmax_bits(bits) from ECPP_BIGPOOL_BITS bits on, those up to pmax^2 below
    // that, and at least those up to 40000). The time is that of `disc_table`; the result depends
    // only on `bits` and `attempt`, apart from the random generator.
    //
    // This is equivalent to the setup of `ecpp_prove` from `ecpp/prove.c`, FLINT 3.7.0-dev.
    pub fn for_bits(bits: i64, attempt: u64, seed: u64) -> Self {
        let (pmax, _, tdivexp) = ecpp_tune(bits);
        let pmax = pmax << attempt;
        let primes: Vec<u64> = u64::primes_less_than_or_equal_to(&u64::exact_from(pmax))
            .skip(1)
            .collect();
        let bigpool = bits >= ECPP_BIGPOOL_BITS;
        let dmax_cap = i64::power_of_2(ecpp_dmax_bits(bits));
        let dmax = core::cmp::max(
            if bigpool {
                dmax_cap
            } else {
                core::cmp::min(pmax * pmax, dmax_cap)
            },
            40000,
        );
        let costmax = if bigpool { ECPP_DISC_COST_MAX } else { 0.0 }
            * if attempt == 0 {
                1.0
            } else {
                f64_from_i64(3 << attempt)
            };
        let discs = disc_table(
            &primes,
            dmax,
            core::cmp::min(4000, ECPP_POOL_HMAX << attempt),
            core::cmp::min(256, ECPP_POOL_OMAX << attempt),
            costmax,
        );
        Self::new(discs, primes, tdivexp, seed)
    }

    // The product of the primes below 2^e, computed once.
    //
    // Panics if e is negative or at least 32.
    //
    // This is equivalent to `_ecpp_primorial` from `ecpp/prove.c`, FLINT 3.7.0-dev, without the
    // chunks of its parallel reduction.
    pub fn primorial(&mut self, e: i64) -> &Natural {
        let i = usize::exact_from(e);
        self.primorials[i]
            .get_or_insert_with(|| Natural::primorial(u64::power_of_2(u64::exact_from(e))))
    }
}

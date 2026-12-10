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

use crate::natural::factorization::qsieve::{QsState, natural_mod_u64};
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::conversion::traits::WrappingFrom;
use malachite_base::num::factorization::qsieve::knuth_schroeppel::knuth_schroeppel_multiplier;

impl QsState {
    // Chooses a multiplier k, setting `self.k`, such that there are many small primes modulo which
    // kn is a quadratic residue. Returns a small prime factor of n if one is found during this
    // process, and 0 otherwise.
    //
    // This is qsieve_knuth_schroeppel from qsieve/knuth_schroeppel.c, FLINT 3.7.0-dev.
    pub(crate) fn knuth_schroeppel(&mut self) -> u64 {
        // n is odd, so 2 is not a factor; FLINT checks this here
        debug_assert!(self.n.odd());
        // The maximum number of primes to try. FLINT bounds it by the number of factor base primes
        // minus 3, which is not yet known here, so the unsigned subtraction wraps and the bound is
        // ks_primes.
        let max = self.ks_primes.min((self.num_primes as u64).wrapping_sub(3));
        let n = &self.n;
        match knuth_schroeppel_multiplier(u64::wrapping_from(n) % 8, max, |p| natural_mod_u64(n, p))
        {
            Ok(k) => {
                self.k = k;
                0
            }
            Err(p) => p,
        }
    }
}

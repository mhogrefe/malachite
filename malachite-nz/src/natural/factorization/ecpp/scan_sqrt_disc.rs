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
use crate::natural::factorization::ecpp::disc::EcppDisc;
use crate::natural::factorization::ecpp::scan::EcppScan;
use malachite_base::num::basic::traits::One;
use malachite_base::num::modular::traits::ModMulAssign;

impl EcppScan {
    // sqrt(D) modulo n as the product of the cached roots of its p^* (and 2 sqrt(q0 / 4) for q0 !=
    // 1); None if a root is missing.
    //
    // This is equivalent to `_scan_sqrt_disc` from `ecpp/prove.c`, FLINT 3.7.0-dev.
    pub fn sqrt_disc(&self, primes: &[u64], d: &EcppDisc) -> Option<Natural> {
        let mut r = Natural::ONE;
        for (_, x) in self.disc_roots(primes, d)? {
            r.mod_mul_assign(x, &self.n);
        }
        Some(r)
    }
}

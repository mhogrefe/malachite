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
use crate::natural::factorization::ecpp::context::EcppContext;
use crate::natural::factorization::ecpp::scan::{EcppScan, Root, q0_index};
use crate::natural::factorization::ecpp::sqrt_mod_shared::sqrt_mod_shared;
use alloc::vec;
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::modular::traits::ModPowerOf2;

impl EcppScan {
    // Computes the square roots modulo n that the discriminants at the pool indices `idx` need and
    // that are not known yet: those of the p^* of their odd primes, and of -1, 2, or -2 for q0 =
    // -4, 8, or -8. A root that fails is marked as failed (n composite). For prime n no root fails:
    // the discriminants of the pool are only admitted when the characters of their primes are 1, so
    // each p^* (and -1, 2, or -2) is a square. The time is O(log n M(log n)) per new root.
    //
    // This is equivalent to `_scan_sqrt_prefetch` from `ecpp/prove.c`, FLINT 3.7.0-dev, with the
    // roots computed one after the other.
    pub fn sqrt_prefetch(&mut self, ctx: &EcppContext, idx: &[usize]) {
        let np = ctx.primes.len();
        let mut need = vec![false; np];
        let mut need2 = [false; 3];
        for &i in idx {
            let d = &ctx.discs[i];
            if let Some(j) = q0_index(d.q0) {
                need2[j] = true;
            }
            for &f in &d.fac[..d.nfac] {
                need[usize::from(f)] = true;
            }
        }
        // the roots of -1, 2, -2, then those of the p^*, as in FLINT
        for j in 0..3 {
            if need2[j] && self.roots2[j] == Root::Unknown {
                let t = match j {
                    0 => &self.n - Natural::ONE,
                    1 => Natural::TWO,
                    _ => &self.n - Natural::TWO,
                };
                self.roots2[j] =
                    sqrt_mod_shared(&t, &self.ts, &self.n).map_or(Root::Failed, Root::Known);
            }
        }
        for k in 0..np {
            if need[k] && self.roots[k] == Root::Unknown {
                let p = ctx.primes[k];
                // p^* = p for p = 1 mod 4, -p otherwise (p < n)
                let t = if p.mod_power_of_2(2) == 1 {
                    Natural::from(p)
                } else {
                    &self.n - Natural::from(p)
                };
                self.roots[k] =
                    sqrt_mod_shared(&t, &self.ts, &self.n).map_or(Root::Failed, Root::Known);
            }
        }
    }
}

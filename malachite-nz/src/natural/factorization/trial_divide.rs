// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the GNU MP Library.
//
//      Contributed to the GNU project by Torbjörn Granlund.
//
//      Copyright © 2009, 2010, 2012, 2013 Free Software Foundation, Inc.
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::modular::mod_op::limbs_mod_limb_at_least_2_leading_zeros_precomputed;
use crate::platform::{DoubleLimb, Limb, TRIAL_DIV_PRIMES, TRIAL_DIV_PRODUCTS};
use malachite_base::num::conversion::traits::ExactFrom;

// Divides `xs` by the primes in `TRIAL_DIV_PRIMES`, starting with the group `*where_`, until one
// divides it or `nprimes` primes have been tried. If one divides it, returns the inverse of that
// prime modulo B and sets `*where_` to its group; otherwise returns 0.
//
// This is equivalent to `mpn_trialdiv` from `mpn/generic/trialdiv.c`, GMP 6.3.0.
crate_test_fn! {limbs_trial_divide(xs: &[Limb], nprimes: usize, where_: &mut usize) -> Limb {
    assert!(!xs.is_empty());
    let mut nprimes = isize::exact_from(nprimes);
    for (i, (ppp, cps, idx, np)) in TRIAL_DIV_PRODUCTS.iter().enumerate().skip(*where_) {
        let r = limbs_mod_limb_at_least_2_leading_zeros_precomputed::<DoubleLimb, Limb>(
            xs,
            ppp << cps[1],
            cps,
        );
        // Check divisibility by individual primes.
        for &(binv, lim) in &TRIAL_DIV_PRIMES[*idx..idx + np] {
            let q = r.wrapping_mul(binv);
            if q <= lim {
                *where_ = i;
                return binv;
            }
        }
        nprimes -= isize::exact_from(*np);
        if nprimes <= 0 {
            return 0;
        }
    }
    0
}}

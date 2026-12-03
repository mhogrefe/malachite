// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{Mod, ModSquare};
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::context::EcppContext;
use malachite_nz::natural::factorization::ecpp::scan::{EcppScan, Root, q0_index};
use malachite_nz::test_util::generators::ecpp_scan_gen;

#[test]
fn sqrt_disc_properties() {
    ecpp_scan_gen().test_properties_with_limit(50, |(n, _)| {
        let ctx = EcppContext::for_bits(i64::exact_from(n.significant_bits()), 0, 0);
        let mut scan = EcppScan::new(&n, &ctx);
        // before the prefetch, no root is known
        for d in &ctx.discs {
            assert_eq!(
                scan.sqrt_disc(&ctx.primes, d).is_some(),
                d.q0 == 1 && d.nfac == 0
            );
        }
        let idx: Vec<usize> = (0..ctx.discs.len()).collect();
        scan.sqrt_prefetch(&ctx, &idx);
        let n_i = Integer::from(&n);
        for d in &ctx.discs {
            let roots = d.fac[..d.nfac]
                .iter()
                .all(|&f| matches!(scan.roots[usize::from(f)], Root::Known(_)))
                && q0_index(d.q0).is_none_or(|j| matches!(scan.roots2[j], Root::Known(_)));
            let r = scan.sqrt_disc(&ctx.primes, d);
            // a root of D exactly when the roots of its factors are known
            assert_eq!(r.is_some(), roots);
            if let Some(r) = r {
                assert!(r < n);
                assert_eq!(
                    Integer::from(r.mod_square(&n)),
                    Integer::from(d.d).mod_op(&n_i)
                );
            }
        }
    });
}

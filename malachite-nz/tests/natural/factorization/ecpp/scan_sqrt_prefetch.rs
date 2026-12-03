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
use malachite_base::num::number_theory::traits::JacobiSymbol;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::context::EcppContext;
use malachite_nz::natural::factorization::ecpp::scan::{EcppScan, Root};
use malachite_nz::test_util::generators::ecpp_scan_gen;

#[test]
fn sqrt_prefetch_properties() {
    ecpp_scan_gen().test_properties_with_limit(50, |(n, _)| {
        let ctx = EcppContext::for_bits(i64::exact_from(n.significant_bits()), 0, 0);
        let mut scan = EcppScan::new(&n, &ctx);
        let idx: Vec<usize> = (0..ctx.discs.len()).collect();
        scan.sqrt_prefetch(&ctx, &idx);
        let n_i = Integer::from(&n);
        // n is a probable prime: a root of x exactly when x is a square, and a root is a root
        let check = |x: i64, root: &Root| {
            let x = Integer::from(x);
            if (&x).jacobi_symbol(&n_i) == 1 {
                let Root::Known(root) = root else {
                    panic!("{root:?}");
                };
                assert_eq!(Integer::from(root.mod_square(&n)), x.mod_op(&n_i));
            } else {
                assert_eq!(*root, Root::Failed);
            }
        };
        for (j, &x) in [-1, 2, -2].iter().enumerate() {
            let needed = ctx.discs.iter().any(|d| d.q0 == [-4, 8, -8][j]);
            if needed {
                check(x, &scan.roots2[j]);
            } else {
                assert_eq!(scan.roots2[j], Root::Unknown);
            }
        }
        for (k, &p) in ctx.primes.iter().enumerate() {
            let p = i64::exact_from(p);
            let needed = ctx
                .discs
                .iter()
                .any(|d| d.fac[..d.nfac].contains(&u16::exact_from(k)));
            if needed {
                check(if p & 3 == 1 { p } else { -p }, &scan.roots[k]);
            } else {
                assert_eq!(scan.roots[k], Root::Unknown);
            }
        }
        // a second prefetch computes nothing new
        let old = scan.clone();
        scan.sqrt_prefetch(&ctx, &idx);
        assert_eq!(scan.roots, old.roots);
        assert_eq!(scan.roots2, old.roots2);
    });
}

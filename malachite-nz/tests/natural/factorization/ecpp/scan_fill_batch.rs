// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{FloorSqrt, Square};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::context::EcppContext;
use malachite_nz::natural::factorization::ecpp::scan::{BatchStatus, EcppScan};
use malachite_nz::test_util::generators::ecpp_scan_gen;

#[test]
fn fill_batch_properties() {
    ecpp_scan_gen().test_properties_with_limit(50, |(n, _)| {
        let mut ctx = EcppContext::for_bits(i64::exact_from(n.significant_bits()), 0, 0);
        let mut scan = EcppScan::new(&n, &ctx);
        let four_n = &n << 2u32;
        // the batches, until the prime set is exhausted
        loop {
            let pprime = scan.pprime;
            let count = scan.fill_batch(&mut ctx);
            assert_eq!(count, scan.batch.len());
            assert_eq!(scan.bpos, 0);
            if count == 0 {
                // empty only once the primes are exhausted
                assert_eq!(scan.pprime, ctx.primes.len());
                break;
            }
            assert!(scan.pprime > pprime);
            for (i, e) in scan.batch.iter().enumerate() {
                // sorted by q, admissible, untested
                if i > 0 {
                    assert!(scan.batch[i - 1].q <= e.q);
                }
                assert!(e.q >= scan.qmin && e.q <= scan.qmax);
                assert_eq!(e.status, BatchStatus::Untested);
                // q divides m and something was removed from m
                assert!((&e.m).divisible_by(&e.q));
                assert!(e.m > e.q);
                // m is an order of a curve with complex multiplication by D: m = n + 1 - t with
                // 4n = t^2 + |D| v^2
                let d = &ctx.discs[e.d_index];
                assert!(scan.used[e.d_index]);
                let t = Integer::from(&n) + Integer::ONE - Integer::from(&e.m);
                let rest = Integer::from(&four_n) - t.square();
                let dd = Integer::from(d.d.unsigned_abs());
                assert!((&rest).divisible_by(&dd));
                let v2 = Natural::exact_from(rest / dd);
                let v = (&v2).floor_sqrt();
                assert_eq!((&v).square(), v2);
            }
        }
    });
}

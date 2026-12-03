// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::number_theory::traits::Primorial;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::context::EcppContext;
use malachite_nz::natural::factorization::ecpp::tune::ecpp_tune;

#[test]
fn test_for_bits() {
    // values from a script: the number of primes and the largest, the number of discriminants,
    // the largest h and odd part o of h, and the trial division exponent
    let test = |bits: i64, attempt: u64, out: &str| {
        let ctx = EcppContext::for_bits(bits, attempt, 0);
        assert_eq!(
            format!(
                "{} {} {} {} {} {}",
                ctx.primes.len(),
                ctx.primes.last().unwrap(),
                ctx.discs.len(),
                ctx.discs.iter().map(|d| d.h).max().unwrap(),
                ctx.discs.iter().map(|d| d.o).max().unwrap(),
                ctx.tdivexp
            ),
            out
        );
    };
    // - the smallest size
    test(65, 0, "24 97 1622 128 16 16");
    test(100, 0, "24 97 1622 128 16 16");
    // - a retry: twice the primes, larger class numbers
    test(100, 1, "45 199 3203 200 32 16");
    test(100, 2, "77 397 12549 512 64 16");
    test(300, 0, "24 97 1622 128 16 16");
    // - the second row of the table
    test(301, 0, "29 113 1942 128 16 17");
    test(700, 0, "52 241 3727 176 16 20");
    test(1000, 0, "69 349 6075 224 16 21");
    test(1000, 1, "124 691 25184 512 32 21");
    // - pmax^2 above 2^ecpp_dmax_bits(bits): Dmax capped
    test(1000, 2, "221 1399 72401 1024 64 21");
    // - from ECPP_BIGPOOL_BITS bits on, the pool up to 2^ecpp_dmax_bits(bits)
    test(1500, 0, "86 449 8431 256 16 22");
    test(2000, 0, "86 449 8431 256 16 23");
}

#[test]
fn for_bits_properties() {
    for bits in (1..3000).step_by(97) {
        for attempt in 0..2 {
            let ctx = EcppContext::for_bits(bits, attempt, 0);
            let (pmax, _, tdivexp) = ecpp_tune(bits);
            // the odd primes up to pmax << attempt
            let primes: Vec<u64> =
                u64::primes_less_than_or_equal_to(&u64::try_from(pmax << attempt).unwrap())
                    .skip(1)
                    .collect();
            assert_eq!(ctx.primes, primes);
            assert_eq!(ctx.tdivexp, tdivexp);
            // each discriminant is q0 times the p^* of its primes, all in the set
            for d in &ctx.discs {
                let mut prod = d.q0;
                for &f in &d.fac[..d.nfac] {
                    let p = i64::try_from(ctx.primes[usize::from(f)]).unwrap();
                    prod *= if p & 3 == 1 { p } else { -p };
                }
                assert_eq!(prod, d.d);
            }
        }
    }
}

#[test]
fn test_primorial() {
    let mut ctx = EcppContext::new(Vec::new(), Vec::new(), 16, 0);
    for e in 1..=16 {
        let expected = Natural::primorial(u64::power_of_2(e));
        assert_eq!(*ctx.primorial(i64::try_from(e).unwrap()), expected);
        // computed once
        assert!(ctx.primorials[usize::try_from(e).unwrap()].is_some());
        assert_eq!(*ctx.primorial(i64::try_from(e).unwrap()), expected);
    }
}

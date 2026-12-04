// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{
    CheckedNextPrime, IsPrime, NextPrime, NextPrimeAssign, NextProbablePrime,
};
use malachite_base::oracle_row;
use malachite_base::test_util::generators::unsigned_gen;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::natural_gen;
use std::str::FromStr;

#[test]
fn test_next_prime() {
    // values from a script, checked against FLINT by the oracle (fmpz_nextprime) and by brute force
    let test = |s, out| {
        let n = Natural::from_str(s).unwrap();
        let p = (&n).next_prime();
        oracle_row!("flint", "fmpz_nextprime", "{n}.next_prime() = {p}");
        assert_eq!(p.to_string(), out);
        assert_eq!(n.clone().next_prime(), p);
        let mut n = n;
        n.next_prime_assign();
        assert_eq!(n, p);
    };
    test("0", "2");
    test("1", "2");
    test("2", "3");
    test("89", "97");
    // below the largest prime of a u64: the search of a u64
    test("18446744073709551556", "18446744073709551557");
    // - at least the largest prime of a u64: the sieve, with the small primes of the table up to
    //   200 bits
    test("18446744073709551557", "18446744073709551629");
    test("18446744073709551615", "18446744073709551629");
    // - no probable prime among the first 5 * bits odd numbers of the sieve: the next window (the
    //   gap after this 66-bit prime is 672)
    test("36893488147450773491", "36893488147450774163");
    // 2^127 - 1
    test(
        "170141183460469231731687303715884105726",
        "170141183460469231731687303715884105727",
    );
    // 2^200
    test(
        "1606938044258990275541962092341162602522202993782792835301376",
        "1606938044258990275541962092341162602522202993782792835301611",
    );
    // - more than 200 bits: the primes of a sieve up to about bits^(5/2) / 124
    // 2^300
    test(
        "203703597633448608626844568840937816105146839366593625063614044935438129976333670618339737\
        6",
        "203703597633448608626844568840937816105146839366593625063614044935438129976333670618339753\
        3",
    );
}

#[test]
fn next_prime_properties() {
    natural_gen().test_properties(|n| {
        let p = (&n).next_prime();
        assert_eq!(n.clone().next_prime(), p);
        let mut n_alt = n.clone();
        n_alt.next_prime_assign();
        assert_eq!(n_alt, p);
        assert!(p > n);
        // p.is_prime() is checked in next_probable_prime_properties
        assert_eq!((&n).next_probable_prime(), p);
        let mut x = &n + Natural::ONE;
        while x < p {
            assert!(!x.is_prime());
            x += Natural::ONE;
        }
    });

    unsigned_gen::<u128>().test_properties(|x| {
        if let Some(p) = x.checked_next_prime() {
            assert_eq!(Natural::from(x).next_prime(), p);
        }
    });
}

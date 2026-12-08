// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::u128_factor_pollard_brent;
use malachite_base::test_util::generators::unsigned_gen_var_1;

#[test]
fn test_u128_factor_pollard_brent() {
    let test = |n: u128, max_tries: u64, max_iters: u64, out: Option<u128>| {
        assert_eq!(u128_factor_pollard_brent(n, max_tries, max_iters), out);
    };
    // - in u128_factor_pollard_brent
    // - q == 0 in u128_factor_pollard_brent
    test(107147989236579157409, 1, 2048, None);
    // - g != 1 in u128_factor_pollard_brent
    test(37171857688600246323811, 3, 256, Some(12121));
    // - n < 2^64 || n.even() in u128_factor_pollard_brent
    test(18446744073709551616, 1, 2048, None);
}

#[test]
fn u128_factor_pollard_brent_properties() {
    unsigned_gen_var_1::<u128>().test_properties(|n| {
        let result = u128_factor_pollard_brent(n, 1, 2048);
        if n >> 64 == 0 || n.even() {
            assert_eq!(result, None);
        }
        if let Some(f) = result {
            assert!(1 < f && f < n);
            assert_eq!(n % f, 0);
        }
    });
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::u64_factor_pollard_brent_single;
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::test_util::generators::unsigned_gen_var_1;

#[test]
fn test_u64_factor_pollard_brent_single() {
    let test = |n: u64, a: u64, x: u64, max_iters: u64, out: Option<u64>| {
        assert_eq!(u64_factor_pollard_brent_single(n, a, x, max_iters), out);
    };
    // - in u64_factor_pollard_brent_single
    // - n < 4 || n.even() in u64_factor_pollard_brent_single
    test(0, 1, 1, 100, None);
    test(3, 1, 1, 100, None);
    test(4, 1, 1, 100, None);
    test(10, 1, 1, 100, None);
    // - in pollard_brent_single_helper
    // - !j in pollard_brent_single_helper
    // - factor == n in pollard_brent_single_helper
    // - ctx.norm >= 2 in u64_factor_pollard_brent_single
    // - factor == 1 || factor == n in u64_factor_pollard_brent_single
    test(9, 1, 1, 100, None);
    // - 1 < factor < n in u64_factor_pollard_brent_single
    test(10403, 1, 1, 32768, None);
    test(10403, 2, 1, 32768, None);
    test(10403, 3, 7, 32768, Some(103));
    // - iter > max_iters in pollard_brent_single_helper
    // - ctx.norm < 2 in u64_factor_pollard_brent_single
    test(18446744073709551557, 1, 1, 32768, None);
    test(4294967291, 1, 1, 1000, None);
    test(6775432907, 1, 1, 32768, Some(78919));
    test(6775432907, 2, 3, 32768, Some(78919));
    test(6775432907, 1, 1, 16, None);
    test(6775432907, 1000, 5, 256, Some(78919));
    test(379121894339, 1, 1, 32768, Some(552971));
    test(379121894339, 2, 3, 32768, Some(685609));
    test(379121894339, 1, 1, 16, None);
    test(379121894339, 1000, 5, 256, Some(685609));
    test(414117412802273, 1, 1, 32768, Some(22370443));
    test(414117412802273, 2, 3, 32768, Some(22370443));
    test(414117412802273, 1, 1, 16, None);
    test(414117412802273, 1000, 5, 256, None);
    test(395444555562135349, 1, 1, 32768, Some(552801407));
    test(395444555562135349, 2, 3, 32768, Some(715346507));
    test(395444555562135349, 1, 1, 16, None);
    test(395444555562135349, 1000, 5, 256, None);
    test(7368561922778760883, 1, 1, 32768, Some(2726504213));
    test(7368561922778760883, 2, 3, 32768, Some(2702567591));
    test(7368561922778760883, 1, 1, 16, None);
    test(7368561922778760883, 1000, 5, 256, None);
    test(172945732056384389, 1, 1, 32768, Some(728843));
    test(172945732056384389, 2, 3, 32768, Some(283009));
    test(172945732056384389, 1, 1, 16, None);
    test(172945732056384389, 1000, 5, 256, Some(838447));
    test(15985676583308561, 1, 1, 32768, Some(206047));
    test(15985676583308561, 2, 3, 32768, Some(77582670863));
    test(15985676583308561, 1, 1, 16, None);
    test(15985676583308561, 1000, 5, 256, Some(206047));
    test(104528044123, 1, 1, 32768, Some(123269));
    test(104528044123, 2, 3, 32768, Some(123269));
    test(104528044123, 1, 1, 16, None);
    test(104528044123, 1000, 5, 256, Some(123269));
}

#[test]
fn u64_factor_pollard_brent_single_properties() {
    unsigned_gen_var_1::<u64>().test_properties(|n| {
        let result = u64_factor_pollard_brent_single(n, 1, 1, 32768);
        if n < 4 || n.even() || n.is_prime() {
            assert_eq!(result, None);
        }
        if let Some(f) = result {
            assert!(1 < f && f < n);
            assert_eq!(n % f, 0);
        }
    });
}

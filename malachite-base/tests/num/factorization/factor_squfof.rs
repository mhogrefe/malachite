// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::{u64_factor_squfof, u128_factor_squfof};
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::test_util::generators::unsigned_gen_var_1;

#[test]
fn test_u64_factor_squfof() {
    let test = |n: u64, iters: usize, out: u64| {
        assert_eq!(u64_factor_squfof(n, iters), out);
    };
    // - in ll_factor_squfof_u64
    // - n_hi == 0 in ll_factor_squfof_u64
    // - i.odd() in ll_factor_squfof_u64
    // - q is not a square in ll_factor_squfof_u64
    // - qupto == 0 in ll_factor_squfof_u64
    // - sqrt_hi == 0 in ll_factor_squfof_u64
    // - p == pnext in ll_factor_squfof_u64
    // - !finished_loop && q.odd() in ll_factor_squfof_u64
    // - in u64_factor_squfof
    // - factor != 0 at the start of a pass in u64_factor_squfof
    test(11111111111111111, 50000, 2071723);
    // - q <= l in ll_factor_squfof_u64
    // - q <= l && q.even() in ll_factor_squfof_u64
    // - r == q for some q in qarr in ll_factor_squfof_u64
    // - r != q for every q in qarr in ll_factor_squfof_u64
    // - !finished_loop && q.even() in ll_factor_squfof_u64
    test(17543877193, 50000, 52579);
    // - in limbs_sqrt_rem_to_out_u64
    // - n_hi != 0 in ll_factor_squfof_u64
    // - q <= l && q.odd() && q <= l2 in ll_factor_squfof_u64
    // - finished_loop first time in ll_factor_squfof_u64
    // - factor != 0 after a pass with a multiplier in u64_factor_squfof
    // - rem == 0 in u64_factor_squfof
    // - factor == 1 || factor == n in u64_factor_squfof
    test(1111111111111111111, 50000, 0);
    // - q <= l && q.even() && qupto >= 50 in ll_factor_squfof_u64
    test(1058313049, 50000, 0);
    // - r == 1 in ll_factor_squfof_u64
    test(21993833369, 50000, 0);
    // - q <= l && q.odd() && q <= l2 && qupto >= 50 in ll_factor_squfof_u64
    test(999999000001, 50000, 0);
    // - q == 0 || num == 0 in ll_factor_squfof_u64
    test(568345381095148801, 50000, 753886849);
    // - finished_loop second time in ll_factor_squfof_u64
    test(19351596059, 1, 0);
}

#[test]
fn u64_factor_squfof_properties() {
    unsigned_gen_var_1::<u64>().test_properties(|n| {
        if n == 1 || n.even() || n.is_prime() {
            return;
        }
        let f = u64_factor_squfof(n, 50000);
        if f != 0 {
            assert!(1 < f && f < n);
            assert_eq!(n % f, 0);
        }
    });
}

#[test]
fn test_u128_factor_squfof() {
    let test = |n: u128, iters: usize, out: u64| {
        assert_eq!(u128_factor_squfof(n, iters), out);
    };
    // - in ll_factor_squfof_u64
    // - n_hi == 0 in ll_factor_squfof_u64
    // - i.odd() in ll_factor_squfof_u64
    // - q is not a square in ll_factor_squfof_u64
    // - qupto == 0 in ll_factor_squfof_u64
    // - sqrt_hi == 0 in ll_factor_squfof_u64
    // - p == pnext in ll_factor_squfof_u64
    // - !finished_loop && q.odd() in ll_factor_squfof_u64
    // - in ll_factor_squfof
    // - factor != 0 at the start of a pass in ll_factor_squfof
    test(11111111111111111, 50000, 2071723);
    // - finished_loop first time in ll_factor_squfof_u64
    test(11111111111111111, 1, 0);
    // - q <= l in ll_factor_squfof_u64
    // - q <= l && q.even() in ll_factor_squfof_u64
    // - q <= l && q.odd() && q <= l2 in ll_factor_squfof_u64
    // - r == q for some q in qarr in ll_factor_squfof_u64
    // - !finished_loop && q.even() in ll_factor_squfof_u64
    // - factor != 0 after a pass with a multiplier in ll_factor_squfof
    // - rem == 0 in ll_factor_squfof
    // - factor == 1 || (factor == n_lo && n_hi == 0) in ll_factor_squfof
    test(11111111111111111, 300, 0);
    // - r != q for every q in qarr in ll_factor_squfof_u64
    test(17543877193, 50000, 52579);
    // - in limbs_sqrt_rem_to_out_u64
    // - shift != 0 in limbs_sqrt_rem_to_out_u64
    // - n_hi != 0 in ll_factor_squfof_u64
    test(1111111111111111111, 50000, 0);
    // - q <= l && q.even() && qupto >= 50 in ll_factor_squfof_u64
    test(1058313049, 50000, 0);
    // - r == 1 in ll_factor_squfof_u64
    test(21993833369, 50000, 0);
    // - q <= l && q.odd() && q <= l2 && qupto >= 50 in ll_factor_squfof_u64
    test(999999000001, 50000, 0);
    // - q == 0 || num == 0 in ll_factor_squfof_u64
    test(568345381095148801, 50000, 753886849);
    // - finished_loop second time in ll_factor_squfof_u64
    test(19351596059, 1, 0);
    // - shift == 0 in limbs_sqrt_rem_to_out_u64
    // - sqrt_hi >= qlast in ll_factor_squfof_u64
    // - n_hi >= 2^48 in ll_factor_squfof
    test(340282366920938463463374607431768211455, 50000, 0);
    // - 0 < sqrt_hi < qlast in ll_factor_squfof_u64
    test(16080582095916219527339543104523, 50000, 3982487773926313);
}

#[test]
fn u128_factor_squfof_properties() {
    unsigned_gen_var_1::<u128>().test_properties(|n| {
        // SQUFOF is applied to inputs of at most 72 bits
        let n = (n >> 56) | 1;
        if n == 1 || n.is_prime() {
            return;
        }
        let f = u128_factor_squfof(n, 50000);
        if f != 0 {
            assert_eq!(n % u128::from(f), 0);
        }
    });
}

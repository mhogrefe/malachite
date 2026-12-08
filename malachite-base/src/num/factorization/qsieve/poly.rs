// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2006, 2011, 2016 William Hart
//
//      Copyright © 2015 Nitin Kumar
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::arithmetic::traits::WrappingSubMul;
use crate::num::conversion::traits::ExactFrom;
use crate::num::factorization::is_prime::binvert;
use crate::num::factorization::qsieve::{QS_L1_SIZE, QS_LP_MULT, QsFac, QsPoly, QsState};

impl QsState {
    // Sets up the data for checking candidates that depends only on the factor base: the large
    // prime bound, and the factor base data for trial division.
    //
    // This is qsieve_sieve_init from qsieve/poly.c, FLINT 3.7.0-dev, without the ranges of primes
    // for the blockwise and bucket sieves, which are only used for sieves of at least 2 QS_L1_SIZE
    // entries; no input of at most 128 bits uses one.
    fn sieve_init(&mut self) {
        let num_primes = self.num_primes;
        let fb = &self.factor_base;
        self.lp_bound =
            (QS_LP_MULT * u64::exact_from(fb[num_primes - 1].p)).min(const { u32::MAX as u64 });
        // data for trial division of candidates
        self.fb_p32 = vec![0; num_primes];
        self.fb_inv32 = vec![0; num_primes];
        self.fb_lim32 = vec![0; num_primes];
        self.fb_inv_lim128 = vec![(0, 0); num_primes];
        // the first three entries are the multiplier, 2, and -1
        for i in 3..num_primes {
            let p = u64::exact_from(fb[i].p);
            self.fb_p32[i] = u32::exact_from(p);
            let inv = binvert(p);
            self.fb_inv32[i] = inv as u32;
            self.fb_lim32[i] = u32::MAX / self.fb_p32[i];
            // one Newton step lifts the inverse from 2^64 to 2^128
            let p = u128::from(p);
            let inv = u128::from(inv);
            self.fb_inv_lim128[i] = (
                inv.wrapping_mul(2u128.wrapping_sub_mul(p, inv)),
                u128::MAX / p,
            );
        }
        assert!(
            self.sieve_size < const { QS_L1_SIZE << 1 },
            "the bucket sieve is not supported"
        );
    }

    // Allocates the polynomial data.
    //
    // This is qsieve_poly_init from qsieve/poly.c, FLINT 3.7.0-dev, for a single sieving thread.
    pub(crate) fn poly_init(&mut self) {
        let num_primes = self.num_primes;
        let s = self.s;
        self.a = 0;
        self.b = 0;
        self.upp_bound = 0;
        self.low_bound = 0;
        self.curr_subset = vec![0; s];
        self.first_subset = vec![0; s];
        self.b_terms = vec![0; s];
        self.a_ind = vec![0; s];
        self.a_divp = vec![0; s];
        self.b0_terms = vec![0; s];
        self.a_inv = vec![0; num_primes];
        self.soln1 = vec![0; num_primes];
        self.soln2 = vec![0; num_primes];
        self.sieve_init();
        self.poly = QsPoly {
            b: 0,
            c: 0,
            c_valid: false,
            a_root: vec![0; s],
            small: vec![0; self.small_primes],
            factor: vec![QsFac::default(); self.max_factors],
            num_factors: 0,
        };
        // s rows of num_primes entries
        self.a_inv2b = vec![0; s * num_primes];
    }
}

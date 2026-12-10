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

use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::factorization::qsieve::{QS_SMALL_BOUND, QsPoly, QsState};
use crate::natural::modular::mod_op::limbs_mod_limb_at_least_2_leading_zeros_cps;
use crate::platform::{DoubleLimb, Limb};
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::qsieve::{BLOCK_SIZE, QS_L1_SIZE, QS_LP_MULT, QsFac};
use malachite_base::num::modular::traits::ModPowerOf2Inverse;

impl QsState {
    // Sets up the data for sieving and checking candidates that depends only on the factor base:
    // the ranges of primes for the blockwise and bucket sieves, the large prime bound, the factor
    // base data for trial division, and the slices of the bucket sieve.
    //
    // This is qsieve_sieve_init from qsieve/poly.c, FLINT 3.7.0-dev.
    fn sieve_init(&mut self) {
        let num_primes = self.num_primes;
        let fb = &self.factor_base;
        self.num_blocks = self.sieve_size.div_ceil(QS_L1_SIZE);
        let mut lp = self.small_primes;
        while lp < num_primes && fb[lp].p < QS_SMALL_BOUND {
            lp += 1;
        }
        let mut bp = lp;
        while bp < num_primes && fb[bp].p < BLOCK_SIZE {
            bp += 1;
        }
        self.l1_prime = lp;
        self.bucket_prime = bp;
        // the first prime that is at least the sieve size (the possible factors of A are much
        // smaller, but make sure they are not included)
        let mut i = bp.max(usize::exact_from(self.high));
        while i < num_primes && fb[i].p < i64::exact_from(self.sieve_size) {
            i += 1;
        }
        self.huge_prime = i;
        self.lp_bound =
            (QS_LP_MULT * u64::exact_from(fb[num_primes - 1].p)).min(const { u32::MAX as u64 });
        // data for trial division of candidates
        self.fb_p32 = vec![0; num_primes];
        self.fb_inv32 = vec![0; num_primes];
        self.fb_lim32 = vec![0; num_primes];
        self.fb_inv_lim128 = vec![(0, 0); num_primes];
        self.fb_mod_data = vec![(0, [0; 7]); num_primes];
        // the first three entries are the multiplier, 2, and -1
        for i in 3..num_primes {
            let p = u64::exact_from(fb[i].p);
            self.fb_p32[i] = u32::exact_from(p);
            let p128 = u128::from(p);
            let inv = p128.mod_power_of_2_inverse(128).unwrap();
            self.fb_inv32[i] = inv as u32;
            self.fb_lim32[i] = u32::MAX / self.fb_p32[i];
            self.fb_inv_lim128[i] = (inv, u128::MAX / p128);
            let d = Limb::exact_from(p);
            let cps = limbs_mod_limb_at_least_2_leading_zeros_cps::<DoubleLimb, Limb>(d);
            self.fb_mod_data[i] = (d << cps[1], cps);
        }
        // the bucket sieve is used unless the sieve is small
        self.use_buckets = self.sieve_size >= const { QS_L1_SIZE << 1 };
        self.slice_start = Vec::new();
        self.slice_size = Vec::new();
        if !self.use_buckets {
            return;
        }
        // A slice is a run of consecutive bucket primes of the same size, of length less than 2^16
        // so that the index within the slice fits in the top half of a bucket entry.
        for i in bp..num_primes {
            if i == bp
                || fb[i].size != fb[i - 1].size
                || i - self.slice_start.last().unwrap() >= 65535
            {
                self.slice_start.push(i);
                self.slice_size.push(fb[i].size);
            }
        }
        self.slice_start.push(num_primes);
    }

    // Allocates the polynomial data.
    //
    // This is qsieve_poly_init from qsieve/poly.c, FLINT 3.7.0-dev, for a single sieving thread.
    pub(crate) fn poly_init(&mut self) {
        let num_primes = self.num_primes;
        let s = self.s;
        self.a = Natural::ZERO;
        self.b = Integer::ZERO;
        self.upp_bound = Natural::ZERO;
        self.low_bound = Natural::ZERO;
        self.curr_subset = vec![0; s];
        self.first_subset = vec![0; s];
        self.b_terms = vec![Natural::ZERO; s];
        self.a_ind = vec![0; s];
        self.a_divp = vec![Natural::ZERO; s];
        self.b0_terms = vec![0; s];
        self.a_inv = vec![0; num_primes];
        self.soln1 = vec![0; num_primes];
        self.soln2 = vec![0; num_primes];
        self.sieve_init();
        self.poly = QsPoly {
            b: Integer::ZERO,
            c: Integer::ZERO,
            c_valid: false,
            small_coefficients: None,
            a_int: Integer::ZERO,
            two_b: Integer::ZERO,
            a_root: vec![0; s],
            small: vec![0; self.small_primes],
            factor: vec![QsFac::default(); self.max_factors],
            num_factors: 0,
            posn1: vec![0; num_primes + 16],
            posn2: vec![0; num_primes + 16],
            buckets: Vec::new(),
            slice_end: Vec::new(),
        };
        self.bucket_alloc();
        // s rows of num_primes entries
        self.a_inv2b = vec![0; s * num_primes];
    }
}

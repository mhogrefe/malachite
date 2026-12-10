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

use crate::natural::Natural;
use crate::natural::factorization::qsieve::QsState;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::qsieve::block_lanczos::get_null_entry;
use malachite_base::num::logic::traits::{NotAssign, SignificantBits};
use malachite_base::num::modular::traits::{ModMulAssign, ModSquareAssign};

impl QsState {
    // Computes, for the l-th nullspace vector, the square roots X and Y modulo n of the two sides
    // of the congruence of squares: Y is the product of the square roots of the polynomial values
    // of the relations in the vector, and X the product of the factor base primes raised to half
    // their total exponents.
    //
    // This is qsieve_square_root from qsieve/square_root.c, FLINT 3.7.0-dev, working modulo n
    // rather than kn (see `QsRelations`). X is evaluated by Horner's rule over the bits of the
    // exponents, as in FLINT: one modular squaring per bit of the largest exponent, plus a
    // multiplication by the product of the primes whose exponent has that bit set.
    pub(crate) fn square_root(
        &mut self,
        nullrows: &[u64],
        ncols: usize,
        l: u64,
    ) -> (Natural, Natural) {
        let n = &self.n;
        let num_primes = self.num_primes;
        self.prime_count[..num_primes].fill(0);
        let mut y = Natural::ONE % n;
        for i in 0..ncols {
            if get_null_entry(nullrows, i, l) {
                let orig = self.matrix[i].orig;
                let start = if orig == 0 {
                    0
                } else {
                    self.relation_end[orig - 1]
                };
                for &(ind, e) in &self.relation_entries[start..self.relation_end[orig]] {
                    self.prime_count[ind] += e;
                }
                y.mod_mul_assign(&self.y_arr[orig], n);
            }
        }
        // The entry of the factor base with p = -1 carries the sign of the polynomial value rather
        // than a prime, so its parity is applied at the end; entries with |p| <= 1 contribute
        // nothing to the product.
        let mut maxexp = 0;
        let mut neg = false;
        for i in 0..num_primes {
            let half = self.prime_count[i] >> 1;
            if self.factor_base[i].p < 0 && half.odd() {
                neg.not_assign();
            }
            if self.factor_base[i].p.unsigned_abs() > 1 && half > maxexp {
                maxexp = half;
            }
        }
        let mut x = Natural::ONE % n;
        for k in (0..maxexp.significant_bits()).rev() {
            x.mod_square_assign(n);
            for i in 0..num_primes {
                if ((self.prime_count[i] >> 1) >> k).odd() {
                    let p = self.factor_base[i].p.unsigned_abs();
                    // the sign entry, or an absent multiplier; the factor base primes are much
                    // smaller than n
                    if p > 1 {
                        x.mod_mul_assign(Natural::from(p), n);
                    }
                }
            }
        }
        if neg && x != 0u32 {
            x = n - x;
        }
        (x, y)
    }
}

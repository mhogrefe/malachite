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

use crate::num::arithmetic::traits::Parity;
use crate::num::factorization::qsieve::QsState;
use crate::num::factorization::qsieve::block_lanczos::get_null_entry;
use crate::num::factorization::qsieve::large_prime_variant::mul_mod_u128;
use crate::num::logic::traits::{NotAssign, SignificantBits};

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
    pub(crate) fn square_root(&mut self, nullrows: &[u64], ncols: usize, l: u64) -> (u128, u128) {
        let n = self.n;
        let num_primes = self.num_primes;
        self.prime_count[..num_primes].fill(0);
        let mut y = 1 % n;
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
                y = mul_mod_u128(y, self.y_arr[orig], n);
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
        let mut x = 1 % n;
        for k in (0..maxexp.significant_bits()).rev() {
            x = mul_mod_u128(x, x, n);
            for i in 0..num_primes {
                if ((self.prime_count[i] >> 1) >> k).odd() {
                    let p = self.factor_base[i].p.unsigned_abs();
                    // the sign entry, or an absent multiplier
                    if p > 1 {
                        x = mul_mod_u128(x, u128::from(p), n);
                    }
                }
            }
        }
        if neg && x != 0 {
            x = n - x;
        }
        (x, y)
    }
}

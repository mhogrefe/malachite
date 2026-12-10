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

use crate::num::arithmetic::traits::{NegAssign, Parity};
use crate::num::conversion::traits::ExactFrom;
use crate::num::factorization::is_prime_n_pm_1::ln_f64;
use crate::num::factorization::qsieve::QsState;
use crate::num::factorization::traits::Primes;
use crate::num::number_theory::traits::JacobiSymbol;

// The possible Knuth-Schroeppel multipliers.
//
// This is multipliers from qsieve/knuth_schroeppel.c, FLINT 3.7.0-dev.
const MULTIPLIERS: [u64; 29] = [
    1, 2, 3, 5, 6, 7, 10, 11, 13, 14, 15, 17, 19, 21, 22, 23, 26, 29, 30, 31, 33, 34, 35, 37, 38,
    41, 42, 43, 47,
];

// The Kronecker symbol (a/p) for an odd prime p and a < p, with the powers of 2 in a, which
// n_jacobi does not handle, taken out first.
fn kronecker_with_twos(mut a: u64, p: u64) -> i8 {
    let mut kron: i8 = 1;
    while a.even() {
        if p % 8 == 3 || p % 8 == 5 {
            kron.neg_assign();
        }
        a >>= 1;
    }
    kron * a.jacobi_symbol(p)
}

// Chooses a Knuth-Schroeppel multiplier k such that there are many small primes modulo which kn is
// a quadratic residue, given n mod 8, the number of odd primes to try, and a function returning n
// mod p for a prime p. Returns `Ok(k)`, or `Err(p)` if a small prime factor p of n is found during
// this process.
//
// The weights are computed in the mixture of single and double precision that the C code uses, so
// that the same multiplier is chosen.
//
// This is qsieve_knuth_schroeppel from qsieve/knuth_schroeppel.c, FLINT 3.7.0-dev, with the
// residues of n supplied by the caller.
#[doc(hidden)]
pub fn knuth_schroeppel_multiplier(
    n_mod_8: u64,
    max: u64,
    mut n_mod_p: impl FnMut(u64) -> u64,
) -> Result<u64, u64> {
    // initialize the weight of each multiplier k depending on kn mod 8
    let mut weights = [0.0f32; MULTIPLIERS.len()];
    for (weight, &k) in weights.iter_mut().zip(MULTIPLIERS.iter()) {
        let mod_8 = (n_mod_8 * k) % 8;
        // ln(2) / 2
        *weight = 0.34657359f64 as f32;
        if mod_8 == 1 {
            *weight *= 4.0;
        }
        if mod_8 == 5 {
            *weight *= 2.0;
        }
        *weight = (f64::from(*weight) - ln_f64(f64::from(k as f32)) / 2.0) as f32;
    }
    for p in u64::primes().skip(1).take(usize::exact_from(max)) {
        let log_p_div_p = (ln_f64(f64::from(p as f32)) / f64::from(p as f32)) as f32;
        let n_mod = n_mod_p(p);
        if n_mod == 0 {
            // we found a small factor
            return Err(p);
        }
        let kron = kronecker_with_twos(n_mod, p);
        for (weight, &k) in weights.iter_mut().zip(MULTIPLIERS.iter()) {
            let mult = if k >= p { k % p } else { k };
            if mult == 0 {
                // kn = 0 mod p
                *weight += log_p_div_p;
            } else if kron * kronecker_with_twos(mult, p) == 1 {
                // kn is a square mod p
                *weight = (f64::from(*weight) + 2.0 * f64::from(log_p_div_p)) as f32;
            }
        }
    }
    // search for the multiplier with the best weight
    let mut best_weight = -10.0f32;
    let mut best_k = 0;
    for (&weight, &k) in weights.iter().zip(MULTIPLIERS.iter()) {
        if weight > best_weight {
            best_weight = weight;
            best_k = k;
        }
    }
    // we didn't find any small factors
    Ok(best_k)
}

impl QsState {
    // Chooses a multiplier k, setting `self.k`, such that there are many small primes modulo which
    // kn is a quadratic residue. Returns a small prime factor of n if one is found during this
    // process, and 0 otherwise.
    //
    // This is qsieve_knuth_schroeppel from qsieve/knuth_schroeppel.c, FLINT 3.7.0-dev.
    pub(crate) fn knuth_schroeppel(&mut self) -> u64 {
        // n is odd, so 2 is not a factor; FLINT checks this here
        debug_assert!(self.n.odd());
        // The maximum number of primes to try. FLINT bounds it by the number of factor base primes
        // minus 3, which is not yet known here, so the unsigned subtraction wraps and the bound is
        // ks_primes.
        let max = self.ks_primes.min((self.num_primes as u64).wrapping_sub(3));
        let n = self.n;
        match knuth_schroeppel_multiplier((n % 8) as u64, max, |p| (n % u128::from(p)) as u64) {
            Ok(k) => {
                self.k = k;
                0
            }
            Err(p) => p,
        }
    }
}

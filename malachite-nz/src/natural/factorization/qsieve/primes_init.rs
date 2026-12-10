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
use crate::natural::factorization::qsieve::{QsState, natural_mod_u64};
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{FloorSqrt, NegAssign, Parity};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::qsieve::QsPrime;
use malachite_base::num::factorization::traits::Primes;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{ModMul, ModSqrt};
use malachite_base::num::number_theory::traits::JacobiSymbol;

impl QsState {
    // Extends the factor base to `num_primes` primes, starting after the ones already present (or
    // after the three reserved entries for k, 2, and -1). Returns a prime factor of n if one is
    // found, and 0 otherwise.
    //
    // This is compute_factor_base from qsieve/primes_init.c, FLINT 3.7.0-dev.
    fn compute_factor_base(&mut self, num_primes: usize) -> u64 {
        let k = self.k;
        let mut num = self.num_primes;
        // the last prime in the factor base
        let mut p = if num == 0 {
            2
        } else {
            u64::exact_from(self.factor_base[num - 1].p)
        };
        if num == 0 {
            num = 3;
        }
        self.factor_base.resize(num_primes, QsPrime::default());
        self.sqrts.resize(num_primes, 0);
        let last = p;
        let mut primes = u64::primes().skip_while(|&q| q <= last);
        let mut fb_prime = num;
        while fb_prime < num_primes {
            p = primes.next().unwrap();
            let n_mod = natural_mod_u64(&self.n, p);
            if n_mod == 0 {
                return p;
            }
            let kn_mod = n_mod.mod_mul(k % p, p);
            // don't sieve with factors of the multiplier
            if kn_mod == 0 {
                continue;
            }
            // kn is a quadratic residue mod p, and hence p is a factor base prime
            let mut a = kn_mod;
            let mut kron: i8 = 1;
            while a.even() {
                if p % 8 == 3 || p % 8 == 5 {
                    kron.neg_assign();
                }
                a >>= 1;
            }
            if kron * a.jacobi_symbol(p) == 1 {
                self.factor_base[fb_prime] = QsPrime {
                    p: i64::exact_from(p),
                    size: u8::exact_from(p.significant_bits()),
                };
                self.sqrts[fb_prime] = i32::exact_from(kn_mod.mod_sqrt(p).unwrap());
                fb_prime += 1;
            }
        }
        0
    }

    // Computes the target value of A, sqrt(2 kn) / (sieve_size / 2), for the hypercube of
    // polynomials.
    fn compute_target_a(&mut self) {
        self.target_a = (&self.kn << 1u32).floor_sqrt() / Natural::from(self.sieve_size >> 1);
    }

    // Computes the factor base and the target value of A. Returns a prime factor of n if one is
    // found, and 0 otherwise.
    //
    // This is qsieve_primes_init from qsieve/primes_init.c, FLINT 3.7.0-dev.
    pub(crate) fn primes_init(&mut self) -> u64 {
        let k = self.k;
        let num_primes = self.fb_primes;
        assert!(num_primes >= 3, "Too few factor base primes");
        assert!(
            self.small_primes <= num_primes,
            "Too few factor base primes"
        );
        let small_factor = self.compute_factor_base(num_primes + usize::exact_from(self.ks_primes));
        if small_factor != 0 {
            return small_factor;
        }
        self.num_primes = num_primes;
        self.compute_target_a();
        // consider k, 2, and -1 as factor base primes
        self.factor_base[0] = QsPrime {
            p: i64::exact_from(k),
            size: u8::exact_from(k.significant_bits()),
        };
        self.factor_base[1] = QsPrime { p: 2, size: 2 };
        self.factor_base[2] = QsPrime { p: -1, size: 0 };
        0
    }

    // Increases the number of factor base primes by `delta`. Returns a prime factor of n if one is
    // found, and 0 otherwise.
    //
    // This is qsieve_primes_increment from qsieve/primes_init.c, FLINT 3.7.0-dev.
    pub(crate) fn primes_increment(&mut self, delta: usize) -> u64 {
        fail_on_untested_path("natural qsieve, primes_increment");
        let num_primes = self.num_primes + delta;
        let small_factor = self.compute_factor_base(num_primes + usize::exact_from(self.ks_primes));
        self.compute_target_a();
        self.num_primes = num_primes;
        small_factor
    }
}

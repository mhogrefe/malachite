// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::ecpp::context::EcppContext;
use crate::natural::factorization::ecpp::cornacchia::cornacchia;
use crate::natural::factorization::ecpp::disc::{ECPP_MIN_PRIME, f64_from_i64};
use crate::natural::factorization::ecpp::remainder_tree::remainder_tree;
use crate::natural::factorization::ecpp::scan::{BatchEntry, BatchStatus, EcppScan};
use crate::natural::factorization::ecpp::tune::ecpp_tune;
use crate::platform::Limb;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{DivExactAssign, Parity};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::number_theory::traits::{Gcd, JacobiSymbol};

const THREE: Natural = Natural::const_from(3);

impl EcppScan {
    // The curve orders of the discriminant at pool index i, from Cornacchia's 4n = t^2 + |D| v^2:
    // n + 1 +- t, and also n + 1 +- 2v for D = -4 and n + 1 +- (t - 3v) / 2, n + 1 +- (t + 3v) / 2
    // for D = -3; with whether v is even. Empty if sqrt(D) is missing or Cornacchia fails. All the
    // orders are positive: the traces are at most 2 sqrt(n) < n + 1 in absolute value (Hasse).
    //
    // This is equivalent to `_corn_worker` from `ecpp/prove.c`, FLINT 3.7.0-dev.
    fn orders(&self, ctx: &EcppContext, i: usize) -> (Vec<Natural>, bool) {
        let d = &ctx.discs[i];
        let Some(sqrt_d) = self.sqrt_disc(&ctx.primes, d) else {
            return (Vec::new(), false);
        };
        let Some((t, v)) = cornacchia(&self.n, d.d, &sqrt_d) else {
            return (Vec::new(), false);
        };
        let np1 = &self.np1;
        let veven = v.even();
        let mut ms = Vec::from([np1 + &t, np1 - &t]);
        if d.d == -4 {
            let u = v << 1u32;
            ms.push(np1 + &u);
            ms.push(np1 - u);
        } else if d.d == -3 {
            // t and v have the same parity, so (t +- 3v) / 2 are integers; t - 3v may be negative
            let u = v * THREE;
            let a = (&t + &u) >> 1u32;
            if t >= u {
                let b = (t - u) >> 1u32;
                ms.push(np1 + &b);
                ms.push(np1 - b);
            } else {
                let b = (u - t) >> 1u32;
                ms.push(np1 - &b);
                ms.push(np1 + b);
            }
            ms.push(np1 + &a);
            ms.push(np1 - a);
        }
        (ms, veven)
    }

    // Collects the next batch of orders. The set of primes with a square root modulo n is extended,
    // in increasing order and skipping the non-residues, until the discriminants of the pool that
    // become available (all their odd primes in the set, the character at 2 equal to 1, not yet
    // used for this n) are expected to yield ECPP_MIN_PRIME prime cofactors; then the square roots,
    // Cornacchia for those discriminants, the removal of the prime factors below 2^tdivexp of all
    // the orders at once (the primorial reduced modulo their product, then a remainder tree), and
    // the admissible cofactors (qmin <= q <= qmax, not tried yet) sorted by size. Returns the
    // number of cofactors, 0 when the primes are exhausted. Orders with no prime factor below
    // 2^tdivexp are dropped (as in FLINT): with trial division the cofactor q is m itself, which
    // gains nothing. The cofactors are not tested for primality here.
    //
    // This is equivalent to `_scan_fill_batch` from `ecpp/prove.c`, FLINT 3.7.0-dev.
    pub fn fill_batch(&mut self, ctx: &mut EcppContext) -> usize {
        let mut tdivexp = ctx.tdivexp;
        if self.bits < 1000 {
            // down the chain of a small input, the size-tuned bound rather than the input's
            tdivexp = core::cmp::min(ecpp_tune(self.bits).2, ctx.tdivexp);
        }
        let prob_prime = 1.7811 * f64_from_i64(tdivexp) / f64_from_i64(self.bits);
        let np = ctx.primes.len();
        // the orders, and for each the pool index of D and whether v is even
        let mut ms: Vec<Natural> = Vec::new();
        let mut origins: Vec<(usize, bool)> = Vec::new();
        self.batch.clear();
        self.bpos = 0;
        while ms.is_empty() && self.pprime < np {
            let mut idx: Vec<usize> = Vec::new();
            let mut nnew = 0;
            // extend the prime set until enough is expected
            let mut expected = 0.0;
            while expected < ECPP_MIN_PRIME && self.pprime < np {
                let k = self.pprime;
                self.pprime += 1;
                let p = ctx.primes[k];
                if self.sym[k] == 0 {
                    let r = u64::exact_from(self.n.rem_limb_ref(Limb::exact_from(p)));
                    self.sym[k] = if r.jacobi_symbol(p) == 1 { 1 } else { -1 };
                }
                if self.sym[k] != 1 {
                    continue;
                }
                self.active[k] = true;
                nnew += 1;
                // the discriminants that become available with p: those whose largest odd prime is
                // p (the larger primes are not active yet), with all their other primes active and
                // the character at 2 equal to 1
                for &i in &ctx.discs_by_largest_prime[k] {
                    let d = &ctx.discs[i];
                    if self.used[i]
                        || (d.q0 == -4 && self.sym2[0] != 1)
                        || (d.q0 == 8 && self.sym2[1] != 1)
                        || (d.q0 == -8 && self.sym2[2] != 1)
                        || d.fac[..d.nfac - 1]
                            .iter()
                            .any(|&f| !self.active[usize::from(f)])
                    {
                        continue;
                    }
                    self.used[i] = true;
                    idx.push(i);
                    // orders per success (6 for D = -3; D = -4 has no odd prime and is not admitted
                    // here) times the success probability 2^{g-1} / h
                    let orders = if d.d == -3 { 6.0 } else { 2.0 };
                    expected += prob_prime * orders / f64_from_i64(d.o);
                }
            }
            // the discriminants without an odd prime factor (-4, -8, 8) on the first round
            if self.pprime <= nnew + 1 {
                for (i, d) in ctx.discs.iter().enumerate() {
                    if d.nfac == 0
                        && !self.used[i]
                        && ((d.q0 == -4 && self.sym2[0] == 1)
                            || (d.q0 == 8 && self.sym2[1] == 1)
                            || (d.q0 == -8 && self.sym2[2] == 1))
                    {
                        self.used[i] = true;
                        idx.push(i);
                    }
                }
            }
            if idx.is_empty() {
                continue;
            }
            self.sqrt_prefetch(ctx, &idx);
            for &i in &idx {
                let (ms_i, veven) = self.orders(ctx, i);
                origins.extend(ms_i.iter().map(|_| (i, veven)));
                ms.extend(ms_i);
            }
        }
        if ms.is_empty() {
            return 0;
        }
        // the removal of the primes below 2^tdivexp: r_i = primorial mod m_i
        let rs = remainder_tree(ctx.primorial(tdivexp), &ms);
        for ((m, (i, veven)), r) in ms.into_iter().zip(origins).zip(rs) {
            let mut g = (&r).gcd(&m);
            if g == 1u32 {
                // no small factor at all: unusable
                continue;
            }
            let mut q = m.clone();
            while g != 1u32 {
                q.div_exact_assign(&g);
                g = (&q).gcd(&g);
            }
            if q < self.qmin || q > self.qmax || self.tried.contains(&q) {
                continue;
            }
            self.batch.push(BatchEntry {
                m,
                q,
                d_index: i,
                veven,
                status: BatchStatus::Untested,
            });
        }
        self.batch.sort_by(|x, y| x.q.cmp(&y.q));
        self.batch.len()
    }
}

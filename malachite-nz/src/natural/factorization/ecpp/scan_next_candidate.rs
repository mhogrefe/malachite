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
use crate::natural::factorization::ecpp::candidate::EcppCandidate;
use crate::natural::factorization::ecpp::context::EcppContext;
use crate::natural::factorization::ecpp::disc::f64_from_i64;
use crate::natural::factorization::ecpp::disc_cost::disc_cost_n;
use crate::natural::factorization::ecpp::disc_use_tower::disc_use_tower;
use crate::natural::factorization::ecpp::scan::{BatchStatus, EcppScan};
use alloc::vec::Vec;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::IsProbablePrime;
use malachite_base::num::logic::traits::SignificantBits;

// The number of tests beyond the first probable prime when its realisation is not cheap.
const EXTRA_TESTS: usize = 16;

impl EcppScan {
    // The next candidate (D, m, q) for n: among the probable prime cofactors of the current batch,
    // the one with the best estimated cost per bit gained that has not been returned yet; when the
    // batch is used up, the next batch. The cofactors are tested smallest first; testing stops once
    // a probable prime with a cheap realisation (estimated cost below 6) has been found, and
    // otherwise EXTRA_TESTS tests after the first probable prime. When the prime set is exhausted
    // with a minimum gain above 1, the pool is run again with every gain accepted. None if the pool
    // is exhausted.
    //
    // A returned candidate has a probable prime q with qmin <= q <= qmax dividing m, m = n + 1 - t
    // for a trace t of a curve with CM by D (when n is prime), and the square roots of the p^* of
    // D. For composite n the candidate may be meaningless; realising it then fails or finds n
    // composite. The returned q is not added to `tried`: a caller that runs the pool again (or
    // calls this after a rerun) must push it, or the same candidate can come back, as in FLINT,
    // whose prover does this.
    //
    // This is equivalent to `_scan_next_candidate` from `ecpp/prove.c`, FLINT 3.7.0-dev, with one
    // thread. FLINT also skips the candidates whose estimated cost is at least 10^5, which never
    // happens: the cost is at most that of the genus field route, below 6000 for o <= h <= 4000.
    pub fn next_candidate(&mut self, ctx: &mut EcppContext) -> Option<EcppCandidate> {
        loop {
            let unused = self.batch[..self.bpos]
                .iter()
                .any(|e| matches!(e.status, BatchStatus::Candidate(_)));
            if self.bpos >= self.batch.len() && !unused {
                // the current batch is used up: the next one
                if self.pprime >= ctx.primes.len() {
                    // the minimum gain is only a speed heuristic: run the pool again with every
                    // gain accepted, keeping the square roots
                    if self.delta > 1 {
                        self.delta = 1;
                        self.qmax = &self.n >> 1u32;
                        self.pprime = 0;
                        self.active.fill(false);
                        self.used.fill(false);
                        self.batch.clear();
                        self.bpos = 0;
                        continue;
                    }
                    return None;
                }
                if self.fill_batch(ctx) == 0 {
                    continue;
                }
            }
            // test the untested cofactors, smallest first
            let mut first: Option<(usize, f64)> = None;
            while self.bpos < self.batch.len() {
                if let Some((b, cost)) = first
                    && (cost < 6.0 || self.bpos >= b + EXTRA_TESTS)
                {
                    break;
                }
                let e = &mut self.batch[self.bpos];
                // the cofactors have no small prime factors
                e.status = if e.q.is_probable_prime() {
                    let cost =
                        disc_cost_n(&ctx.discs[e.d_index], e.veven, Some(&self.nmodp), self.bits);
                    if first.is_none() {
                        first = Some((self.bpos, cost));
                    }
                    BatchStatus::Candidate(cost)
                } else {
                    BatchStatus::Done
                };
                self.bpos += 1;
            }
            // the best score: realisation cost plus the per-step cost of the scan, in units of a
            // scalar multiplication, per bit gained
            let mut best: Option<(usize, f64)> = None;
            for (i, e) in self.batch[..self.bpos].iter().enumerate() {
                let BatchStatus::Candidate(cost) = e.status else {
                    continue;
                };
                let gain = core::cmp::max(1, self.bits - i64::exact_from(e.q.significant_bits()));
                let score = (cost + 4.0 + f64_from_i64(self.bits) / 500.0) / f64_from_i64(gain);
                if best.is_none_or(|(_, s)| score < s) {
                    best = Some((i, score));
                }
            }
            if let Some((b, _)) = best {
                let e = &mut self.batch[b];
                let BatchStatus::Candidate(cost) = e.status else {
                    unreachable!()
                };
                e.status = BatchStatus::Done;
                let e = &self.batch[b];
                let d = &ctx.discs[e.d_index];
                let d_tower = disc_use_tower(d, e.veven);
                // the roots are known: the orders of D were computed from them
                let (pstar, sqrts): (Vec<i64>, Vec<Natural>) =
                    self.disc_roots(&ctx.primes, d).unwrap().into_iter().unzip();
                return Some(EcppCandidate {
                    d: d.d,
                    h: d.h,
                    o: d.o,
                    cost,
                    use_tower: d_tower.is_some(),
                    d_tower: d_tower.unwrap_or(d.d),
                    veven: e.veven,
                    g: i64::exact_from(pstar.len()),
                    pstar,
                    sqrts,
                    m: e.m.clone(),
                    q: e.q.clone(),
                });
            }
        }
    }
}

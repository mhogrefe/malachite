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
use crate::natural::factorization::ecpp::disc::EcppDisc;
use crate::natural::factorization::ecpp::sqrt_mod_shared::TonelliShanks;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{FloorRoot, Square};
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{ModAdd, ModPowerOf2};

// The square root modulo n of one of the p^* (or of -1, 2, or -2): not computed yet, known, or
// failed (n composite).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Root {
    Unknown,
    Known(Natural),
    Failed,
}

// The index in `EcppScan::roots2` of the root that a discriminant with the given q0 needs: that of
// -1 for q0 = -4, of 2 for q0 = 8, and of -2 for q0 = -8; None for q0 = 1.
pub const fn q0_index(q0: i64) -> Option<usize> {
    match q0 {
        -4 => Some(0),
        8 => Some(1),
        -8 => Some(2),
        _ => None,
    }
}

// The state of an order of the current batch: its cofactor not tested yet, a probable prime not yet
// returned (with the estimated cost of realising it), or composite or returned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BatchStatus {
    Untested,
    Candidate(f64),
    Done,
}

// An order of the current batch: the order m, its cofactor q, the index of D in the pool, whether v
// is even in 4n = t^2 + |D| v^2, and the state of q.
#[derive(Clone, Debug)]
pub struct BatchEntry {
    pub m: Natural,
    pub q: Natural,
    pub d_index: usize,
    pub veven: bool,
    pub status: BatchStatus,
}

// The state of the discriminant search for one n: the genus characters (p^* / n) (0 unknown) and
// the square roots of the p^*, those of -1, 2, and -2 with the characters (-4 / n), (8 / n), and
// (-8 / n), the next prime of the set to consider and the primes made active, the discriminants
// already used, the minimum gain in bits, the shared Tonelli-Shanks data, n mod 5, 7, 11, 13 (for
// the cost of the Kummer descents), the admissible range of q, the current batch with the position
// of the next cofactor to test, and the q already tried.
//
// This is equivalent to `ecpp_scan_struct` from `ecpp/prove.c`, FLINT 3.7.0-dev, without its unused
// fields `pos` and `composite`.
#[derive(Clone, Debug)]
pub struct EcppScan {
    pub n: Natural,
    pub bits: i64,
    pub sym: Vec<i8>,
    pub sym2: [i8; 3],
    pub roots: Vec<Root>,
    pub roots2: [Root; 3],
    pub pprime: usize,
    pub active: Vec<bool>,
    pub used: Vec<bool>,
    pub delta: u64,
    pub ts: TonelliShanks,
    pub nmodp: [u64; 4],
    pub qmin: Natural,
    pub qmax: Natural,
    pub np1: Natural,
    pub batch: Vec<BatchEntry>,
    pub bpos: usize,
    pub tried: Vec<Natural>,
}

impl EcppScan {
    // The search state for an odd prime (or probable prime) n that is not a square, with the primes
    // and pool of `ctx`. qmin = (floor(n^{1/4}) + 2)^2 and qmax = n / 2^delta bound the cofactors;
    // n must be large enough that qmin <= qmax for any to be found (the prover uses ECPP only on
    // inputs of more than 64 bits). The time is that of `TonelliShanks::new`.
    //
    // Warning: does not terminate for a square n (see `TonelliShanks::new`).
    //
    // This is equivalent to `scan_init` from `ecpp/prove.c`, FLINT 3.7.0-dev.
    pub fn new(n: &Natural, ctx: &EcppContext) -> Self {
        let bits = i64::exact_from(n.significant_bits());
        let n8 = u64::exact_from(&n.mod_power_of_2(3));
        let sym2 = [
            // (-4 / n)
            if n8.mod_power_of_2(2) == 1 { 1 } else { -1 },
            // (8 / n)
            if n8 == 1 || n8 == 7 { 1 } else { -1 },
            // (-8 / n)
            if n8 == 1 || n8 == 3 { 1 } else { -1 },
        ];
        let nmodp = [5, 7, 11, 13].map(|p| u64::exact_from(n.rem_limb_ref(p)));
        // q must exceed (n^{1/4} + 1)^2; qmin = (floor(n^{1/4}) + 2)^2 suffices
        let qmin = (n.floor_root(4) + Natural::TWO).square();
        // the minimum gain: half the bits removed on average by the trial division (Franke,
        // Kleinjung, Morain, Wirth), for large n
        let delta = if bits >= 1000 {
            u64::exact_from((ctx.tdivexp >> 1) + 1)
        } else {
            1
        };
        let np = ctx.primes.len();
        Self {
            n: n.clone(),
            bits,
            sym: vec![0; np],
            sym2,
            roots: vec![Root::Unknown; np],
            roots2: [Root::Unknown, Root::Unknown, Root::Unknown],
            pprime: 0,
            active: vec![false; np],
            used: vec![false; ctx.discs.len()],
            delta,
            ts: TonelliShanks::new(n),
            nmodp,
            qmin,
            qmax: n >> delta,
            np1: n + Natural::ONE,
            batch: Vec::new(),
            bpos: 0,
            tried: Vec::new(),
        }
    }

    // The p^* of the odd primes of D and then q0 (unless q0 = 1), each with its square root modulo
    // n (that of q0 being 2 sqrt(q0 / 4)), so that D is their product; None if a root is not known.
    // `d` must belong to the pool of the context that `primes` comes from.
    pub fn disc_roots(&self, primes: &[u64], d: &EcppDisc) -> Option<Vec<(i64, Natural)>> {
        let mut out = Vec::with_capacity(d.nfac + 1);
        for &f in &d.fac[..d.nfac] {
            let k = usize::from(f);
            let Root::Known(x) = &self.roots[k] else {
                return None;
            };
            let p = i64::exact_from(primes[k]);
            out.push((if p & 3 == 1 { p } else { -p }, x.clone()));
        }
        if let Some(j) = q0_index(d.q0) {
            let Root::Known(x) = &self.roots2[j] else {
                return None;
            };
            out.push((d.q0, x.mod_add(x, &self.n)));
        }
        Some(out)
    }
}

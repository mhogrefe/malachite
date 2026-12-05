// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::factorization::ecpp::fixed::{real_shr_round, real_sqrt};
use crate::natural::factorization::ecpp::fixed_limbs::EtaWorkspace;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{
    AddMul, DivRound, DivRoundAssign, MulAddMul, NegAssign, Parity, Pow, PowerOf2,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::rounding_modes::RoundingMode::*;

const CHUDNOVSKY_A: u64 = 13591409;
const CHUDNOVSKY_B: u64 = 545140134;
// 640320^3 / 24
const CHUDNOVSKY_C3_OVER_24: u64 = 10939058860032000;
// Each term of the series adds log2(640320^3 / 1728) bits, a little more than 47.
const CHUDNOVSKY_BITS_PER_TERM: u64 = 47;
const CHUDNOVSKY_SQRT_ARG: Integer = Integer::const_from_unsigned(10005);
const CHUDNOVSKY_FACTOR: Integer = Integer::const_from_unsigned(426880);
const GUARD_BITS: u64 = 32;

// Binary splitting of the terms a <= k < b: returns (P, Q, T) with T / Q = sum_{a <= k < b} of the
// k-th term times Q(0, a) / P(0, a).
fn binary_split(a: u64, b: u64) -> (Integer, Integer, Integer) {
    if b - a == 1 {
        let (p, q) = if a == 0 {
            (Integer::ONE, Integer::ONE)
        } else {
            let a_int = Integer::from(a);
            (
                Integer::from(6 * a - 5) * Integer::from((a << 1) - 1) * Integer::from(6 * a - 1),
                (&a_int).pow(3) * Integer::from(CHUDNOVSKY_C3_OVER_24),
            )
        };
        let mut t =
            &p * Integer::from(CHUDNOVSKY_A).add_mul(Integer::from(CHUDNOVSKY_B), Integer::from(a));
        if a.odd() {
            t.neg_assign();
        }
        (p, q, t)
    } else {
        let m = (a + b) >> 1;
        let (p1, q1, t1) = binary_split(a, m);
        let (p2, q2, t2) = binary_split(m, b);
        let t = (&q2).mul_add_mul(&t1, &p1, &t2);
        (p1 * p2, q1 * q2, t)
    }
}

// pi at precision p, from the Chudnovsky series pi = 426880 sqrt(10005) / sum_k (-1)^k (6k)! (A + B
// k) / ((3k)! (k!)^3 640320^(3k)), summed by binary splitting, with 32 guard bits. The result is
// the nearest value, except with probability about 2^-31, when it is one unit off.
//
// The cost is O(M(p) log^2 p).
pub fn fixed_pi(p: u64) -> Integer {
    let w = p + GUARD_BITS;
    let terms = w / CHUDNOVSKY_BITS_PER_TERM + 2;
    let (_, q, t) = binary_split(0, terms);
    let sqrt_10005 = real_sqrt(&(CHUDNOVSKY_SQRT_ARG << w), w);
    let pi_w = (CHUDNOVSKY_FACTOR * sqrt_10005 * q).div_round(t, Nearest).0;
    real_shr_round(&pi_w, GUARD_BITS)
}

// Pi at the largest precision requested so far, so that a computation that needs pi at several
// precisions computes it once. A request beyond the stored precision recomputes pi with some slack,
// so that slightly larger later requests are served too.
//
// The cache also holds the 48th roots of unity exp(pi i j / 24), each with its precision, for
// `exp_pi_i_rational`, which fills them in as they are asked for: the eta and Weber functions
// multiply by these at every evaluation. And it holds sqrt(|d|) for a few discriminants d, for
// `cm_exp_argument`, since all the forms of a class polynomial share their d.
#[derive(Clone, Debug, Default)]
pub struct PiCache {
    pi: Option<(Integer, u64)>,
    // log(2), with its precision
    ln_2: Option<(Integer, u64)>,
    pub(crate) roots_of_unity: Vec<Option<(GaussianInteger, u64)>>,
    // sqrt(|d|), with its precision, for the last few discriminants d (the Weber function uses d
    // and 4 d alternately)
    pub(crate) sqrt_d: Vec<(i64, Integer, u64)>,
    // the workspaces of `eta_reduced`, by number of limbs
    pub(crate) eta_workspaces: Vec<Option<EtaWorkspace>>,
}

impl PiCache {
    const SLACK_BITS: u64 = 64;

    // pi at precision p.
    pub fn get(&mut self, p: u64) -> Integer {
        match &self.pi {
            Some((pi, prec)) if *prec >= p => real_shr_round(pi, prec - p),
            _ => {
                let prec = p + Self::SLACK_BITS;
                let pi = fixed_pi(prec);
                let result = real_shr_round(&pi, Self::SLACK_BITS);
                self.pi = Some((pi, prec));
                result
            }
        }
    }

    // log(2) at precision p, kept like pi.
    pub fn ln_2(&mut self, p: u64) -> Integer {
        match &self.ln_2 {
            Some((ln_2, prec)) if *prec >= p => real_shr_round(ln_2, prec - p),
            _ => {
                let prec = p + Self::SLACK_BITS;
                let ln_2 = fixed_ln_2(prec);
                let result = real_shr_round(&ln_2, Self::SLACK_BITS);
                self.ln_2 = Some((ln_2, prec));
                result
            }
        }
    }
}

// log(2) at precision p, within a few units in the last place: 2 atanh(1/3) = sum_{j >= 0} 2 /
// ((2j + 1) 3^(2j + 1)), summed with GUARD_BITS more bits, each term about 3.17 bits smaller than
// the last.
//
// The cost is O(p^2).
pub fn fixed_ln_2(p: u64) -> Integer {
    let w = p + GUARD_BITS;
    // 2 / 3^(2j + 1) at precision w
    const THREE: Natural = Natural::const_from(3);
    const NINE: Natural = Natural::const_from(9);
    let mut power = Natural::power_of_2(w + 1).div_round(THREE, Nearest).0;
    let mut sum = Natural::ZERO;
    let mut j = 0u64;
    while power != 0u32 {
        sum += (&power).div_round(Natural::from((j << 1) + 1), Nearest).0;
        power.div_round_assign(&NINE, Nearest);
        j += 1;
    }
    real_shr_round(&Integer::from(sum), GUARD_BITS)
}

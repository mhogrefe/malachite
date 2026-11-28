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

use crate::natural::factorization::ecpp::disc::{ECPP_KUMMER_BITS, EcppDisc, f64_from_i64};
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::{DivisibleBy, ModPowerOf2};

// With the standard library, the platform's `pow`, which FLINT also calls, so that the costs are
// the same as FLINT's on the same platform; otherwise `libm`'s, which may differ from it in the
// last bit.
#[cfg(feature = "std")]
#[inline]
fn pow_f64(x: f64, y: f64) -> f64 {
    x.powf(y)
}

#[cfg(not(feature = "std"))]
#[inline]
fn pow_f64(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

// Estimated cost of realising a step with D for an n of `bits` bits, in units of one scalar
// multiplication on the curve; `veven` says whether the v of 4n = t^2 + |D| v^2 is even.
//
// With nmodp = {n mod 5, n mod 7, n mod 11, n mod 13} the actual descent costs are used: a level
// of prime degree p is a single p-th root (in F_n or F_{n^2}) when n = +-1 mod p, and a powering
// of a degree-p polynomial otherwise; without nmodp the average over n.
//
// The three products that are added to another term are fused, as in FLINT built by Clang for
// aarch64 (whose default contraction of floating-point expressions does so), so that the costs, and
// therefore the order of the discriminant pool, are the same as FLINT's there; `fma` rounds
// correctly on every platform, so the costs do not depend on the platform.
//
// This is equivalent to `ecpp_disc_cost_n` from `ecpp/disc.c`, FLINT 3.7.0-dev.
pub fn disc_cost_n(d: &EcppDisc, veven: bool, nmodp: Option<&[u64; 4]>, bits: i64) -> f64 {
    // The class polynomial numerics do not depend on n, while the unit (a scalar multiplication)
    // shrinks with n: their relative cost at bits is that at 4000 bits times (4000 / bits)^2.6, so
    // that for small n only small class numbers are worth it.
    let mut numfac = pow_f64(4000.0 / f64_from_i64(bits.max(200)), 2.6);
    numfac = numfac.min(500.0);
    numfac = numfac.max(1.0);
    let mut h = d.h;
    let abs_d = d.d.unsigned_abs();
    let weber = d.weber(veven);
    let mut cost = 1.5;
    // the twists are tried in turn: 6 for D = -3, 4 for D = -4, 2 else
    if d.d == -3 {
        cost = 1.0 + 3.5;
    } else if d.d == -4 {
        cost = 1.0 + 2.5;
    }
    if h == 1 {
        return cost;
    }
    if weber && abs_d.odd() && abs_d.mod_power_of_2(3) == 3 {
        h *= 3;
    }
    // the alternative: a root of the factor of H_D over the genus field, of degree o (by radicals
    // up to 4)
    let o = f64_from_i64(d.o);
    let genus = 1.5
        + if d.o <= 4 {
            0.3 * o
        } else {
            libm::fma(1.4, o, 4.0)
        };
    // class polynomial numerics
    if weber {
        cost = libm::fma(0.03 * f64_from_i64(h), numfac, cost);
    } else if h <= 48 {
        cost = libm::fma(f64_from_i64(h), numfac, cost);
    } else {
        cost += 1e6;
    }
    let mut p = 2;
    while h > 1 {
        while h.divisible_by(p) {
            h /= p;
            cost += match p {
                2 => 0.3,
                3 => 1.5,
                5 | 7 | 11 | 13 => {
                    let cheap = 1.0;
                    // the index of p in nmodp, and the cost of the powering (3p for p >= 11)
                    let (idx, powmod) = match p {
                        5 => (0, 6.0),
                        7 => (1, 10.0),
                        11 => (2, 33.0),
                        _ => (3, 39.0),
                    };
                    if let Some(nmodp) = nmodp {
                        let r = nmodp[idx];
                        if bits >= ECPP_KUMMER_BITS && (r == 1 || r == u64::exact_from(p) - 1) {
                            cheap
                        } else {
                            powmod
                        }
                    } else {
                        // n = +-1 mod p
                        let prob = 2.0 / f64_from_i64(p - 1);
                        prob * cheap + (1.0 - prob) * powmod
                    }
                }
                _ => 1e6,
            };
        }
        p += 1;
    }
    cost.min(genus)
}

// Estimated cost of realising a step with D, in units of one scalar multiplication on the curve at
// a few thousand bits: the optimistic estimate (v even), used to order and admit the pool.
//
// This is equivalent to `ecpp_disc_cost` from `ecpp/disc.c`, FLINT 3.7.0-dev, which FLINT computes
// through `ecpp_disc_cost_v`.
#[inline]
pub fn disc_cost(d: &EcppDisc) -> f64 {
    disc_cost_n(d, true, None, 4000)
}

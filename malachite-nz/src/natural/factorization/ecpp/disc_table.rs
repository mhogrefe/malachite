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

use crate::natural::factorization::ecpp::disc::{ECPP_DISC_MAXFAC, EcppDisc, f64_from_i64};
use crate::natural::factorization::ecpp::disc_cost::disc_cost;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{
    DivRound, Parity, ShrRound, Sqrt, WrappingAddAssign,
};
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom, WrappingFrom};
use malachite_base::num::modular::traits::{DivisibleBy, DivisibleByPowerOf2};
use malachite_base::rounding_modes::RoundingMode::*;

// The number of units of the order of discriminant D, which is the number of twists of a curve with
// that order as its endomorphism ring.
const fn units(d: i64) -> u32 {
    match d {
        -3 => 6,
        -4 => 4,
        _ => 2,
    }
}

// More units first, then by increasing odd part, cost, and |D|.
//
// This is equivalent to `_disc_cmp` from `ecpp/disc.c`, FLINT 3.7.0-dev.
fn disc_cmp(a: &EcppDisc, b: &EcppDisc) -> Ordering {
    units(b.d)
        .cmp(&units(a.d))
        .then(a.o.cmp(&b.o))
        .then(a.cost.total_cmp(&b.cost))
        .then(b.d.cmp(&a.d))
}

// The first term d0 + k * step, k >= 0, that is at least lo.
fn first_term_at_least(d0: i64, lo: i64, step: i64) -> i64 {
    if d0 >= lo {
        d0
    } else {
        d0 + step * (lo - d0).div_round(step, Ceiling).0
    }
}

// Returns the fundamental discriminants D, -dmax <= D < 0, whose odd prime factors are among the
// odd primes in `primes` (increasing), with class number h(D) <= hmax and odd part o <= omax (or
// cost below costmax), sorted by `disc_cmp`.
//
// Class numbers are obtained by counting reduced forms (a, b, c) of discriminant b^2 - 4ac = D,
// i.e. |b| <= a <= c with b >= 0 when |b| = a or a = c, in one pass over all (a, b, c). As in FLINT
// the counts are 16-bit and wrap past 2^16; up to the prover's largest table, |D| <= 2^23, no D has
// more than 5819 reduced forms (|D| = 8282039).
//
// The time is O(dmax^(3/2) + k dmax), where k is the number of primes, and the memory is O(dmax).
//
// `primes` must be odd primes in increasing order, and `dmax` must be nonnegative. Panics if `dmax`
// or a prime exceeds `u32::MAX`.
//
// This is equivalent to `ecpp_disc_table` from `ecpp/disc.c`, FLINT 3.7.0-dev.
pub fn disc_table(primes: &[u64], dmax: i64, hmax: i64, omax: i64, costmax: f64) -> Vec<EcppDisc> {
    let size = usize::exact_from(dmax + 1);
    let mut h = vec![0u16; size];
    // Class numbers: reduced forms (a, b, c), |b| <= a <= c, with b >= 0 when |b| = a or a = c; for
    // fixed (a, b) the discriminants |D| = 4ac - b^2, c >= a, form an arithmetic progression with
    // step 4a. Forms with 0 < |b| < a < c count twice (b and -b). The range of D is processed in
    // chunks that fit in the cache.
    const CHUNK: i64 = 1 << 18;
    // amax = floor(sqrt(dmax / 3)) + 1, computed in floating point as in FLINT
    let amax = i64::rounding_from(Sqrt::sqrt(f64_from_i64(dmax) / 3.0), Floor).0 + 1;
    let mut lo = 0;
    while lo <= dmax {
        let hi = (lo + CHUNK).min(dmax + 1);
        for a in 1..=amax {
            let step = a << 2;
            // b = 0 and b = a: once each, c >= a
            for b in [0, a] {
                let d0 = ((a * a) << 2) - b * b;
                if d0 >= hi {
                    continue;
                }
                let mut d = first_term_at_least(d0, lo, step);
                while d < hi {
                    let i = usize::exact_from(d);
                    h[i].wrapping_add_assign(1);
                    d += step;
                }
            }
            // 0 < b < a: c = a once, c > a twice
            for b in 1..a {
                let mut d0 = ((a * a) << 2) - b * b;
                if d0 >= hi {
                    continue;
                }
                if d0 >= lo {
                    let i = usize::exact_from(d0);
                    h[i].wrapping_add_assign(1);
                    d0 += step;
                } else {
                    d0 = first_term_at_least(d0, lo, step);
                }
                let mut d = d0;
                while d < hi {
                    let i = usize::exact_from(d);
                    h[i].wrapping_add_assign(2);
                    d += step;
                }
            }
        }
        lo += CHUNK;
    }
    // smooth part: rem[D] = D with 2 and the primes of the set divided out
    let mut rem: Vec<u32> = (0..size)
        .map(|d| {
            let d = u32::exact_from(d);
            if d == 0 { 0 } else { d >> d.trailing_zeros() }
        })
        .collect();
    for &p in primes {
        let p = usize::exact_from(p);
        let p_32 = u32::exact_from(p);
        for d in (p..size).step_by(p) {
            while rem[d].divisible_by(p_32) {
                rem[d] /= p_32;
            }
        }
    }
    // Fundamental: D = 1 mod 4 squarefree, or D = 4m with m = 2, 3 mod 4 squarefree; in terms of
    // |D|, |D| = 3 mod 4, or |D| = 4m with m = 1, 2 mod 4. Squarefreeness of the smooth ones is
    // checked while factoring below.
    let mut t = Vec::new();
    for d in 3..=dmax {
        let i = usize::exact_from(d);
        let hd = i64::from(h[i]);
        if !(hd > 0 && hd <= hmax && rem[i] == 1) {
            continue;
        }
        let mut m = if d % 4 == 3 {
            d
        } else if d.divisible_by_power_of_2(2) && ((d >> 2) % 4 == 1 || (d >> 2) % 4 == 2) {
            d >> 2
        } else {
            continue;
        };
        // factor m; the odd part of m must be squarefree
        let mut nfac = 0;
        let mut fac = [0; ECPP_DISC_MAXFAC];
        let mut prodstar = 1;
        if m.even() {
            m >>= 1;
        }
        let mut i = 0;
        while m > 1 {
            let p = i64::exact_from(primes[i]);
            if m.divisible_by(p) {
                m /= p;
                if m.divisible_by(p) {
                    break;
                }
                if nfac == ECPP_DISC_MAXFAC {
                    // A ninth odd prime factor needs |D| > 3 * 5 * ... * 29 > 3 * 10^9, a table far
                    // larger than the prover builds.
                    fail_on_untested_path(
                        "disc_table, more than ECPP_DISC_MAXFAC odd prime factors",
                    );
                    break;
                }
                fac[nfac] = u16::wrapping_from(i);
                nfac += 1;
                prodstar *= if p % 4 == 1 { p } else { -p };
            }
            i += 1;
        }
        if m != 1 {
            continue;
        }
        // 1, -4, 8 or -8
        let q0 = -d / prodstar;
        // one genus character per odd prime, and one for q0 != 1
        let g = i64::wrapping_from(nfac) + i64::from(q0 != 1);
        let mut entry = EcppDisc {
            d: -d,
            h: hd,
            g,
            q0,
            // o = h / 2^{g-1} (h is divisible by 2^{g-1} for fundamental D)
            o: hd.shr_round(u64::exact_from(g - 1), Ceiling).0,
            nfac,
            fac,
            cost: 0.0,
        };
        entry.cost = disc_cost(&entry);
        // admitted if the genus factor is small, or if the class field tower is cheap: class number
        // with small prime factors only
        if entry.o > omax && entry.cost >= costmax {
            continue;
        }
        t.push(entry);
    }
    t.sort_unstable_by(disc_cmp);
    t
}

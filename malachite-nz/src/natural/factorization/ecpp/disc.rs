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

// Discriminant pool for ECPP (in the spirit of fastECPP, Franke, Kleinjung, Morain, Wirth 2004).
//
// A fundamental discriminant D < 0 factors as D = q0 * prod p^*, where p^* = (-1)^{(p-1)/2} p runs
// over the odd primes dividing D and q0 is 1, -4, 8 or -8. The Kronecker symbols (p^* / n), (q0 /
// n) are the genus characters. n is represented by the principal form of discriminant D (which is
// what Cornacchia decides) only if all of them are 1, and in that case it is with probability 2^{g
// - 1} / h, where g is the number of characters: one over the odd part o = h / 2^{g - 1} of the
// class number.
//
// The pool is sorted by increasing cost of realising a step with D: by number of units (D = -3, -4
// first: more curves per solution), then odd part o, then class number, then |D|.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::conversion::traits::RoundingFrom;
use malachite_base::num::modular::traits::{DivisibleByPowerOf2, ModPowerOf2};
use malachite_base::rounding_modes::RoundingMode::*;

pub const ECPP_DISC_MAXFAC: usize = 8;

// From this size the class field tower carries Kummer data: levels of prime degree p >= 5 are
// descended with a p-th root when n = +-1 mod p.
//
// This is `ECPP_KUMMER_BITS` from `ecpp.h`, FLINT 3.7.0-dev.
pub const ECPP_KUMMER_BITS: i64 = 1500;

// This is `ECPP_DISC_COST_MAX` from `ecpp.h`, FLINT 3.7.0-dev.
pub const ECPP_DISC_COST_MAX: f64 = 20.0;

// This is `ecpp_disc_struct` from `ecpp.h`, FLINT 3.7.0-dev.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EcppDisc {
    pub d: i64,
    pub h: i64,
    // number of genus characters
    pub g: i64,
    // odd part h / 2^(g-1) of the class number
    pub o: i64,
    // 1, -4, 8 or -8: D = q0 prod p^*
    pub q0: i64,
    // odd primes dividing D, as indices into the prime list
    pub nfac: usize,
    pub fac: [u16; ECPP_DISC_MAXFAC],
    // estimated realisation cost, see disc_cost
    pub cost: f64,
}

impl EcppDisc {
    // Whether Weber's function can be used: even D directly; odd D through the order of conductor 2
    // (discriminant 4D) when the v of 4n = t^2 + |D| v^2 is even.
    pub(crate) fn weber(&self, veven: bool) -> bool {
        let abs_d = self.d.unsigned_abs();
        let m_8 = (abs_d >> 2).mod_power_of_2(3);
        (abs_d.divisible_by_power_of_2(2) && m_8 != 4 && m_8 != 0) || (abs_d.odd() && veven)
    }
}

pub(crate) fn f64_from_i64(x: i64) -> f64 {
    f64::rounding_from(x, Nearest).0
}

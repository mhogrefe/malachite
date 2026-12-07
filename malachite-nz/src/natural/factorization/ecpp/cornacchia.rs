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
use crate::natural::number_theory::gcd::extended_gcd_partial::extended_gcd_partial;
use malachite_base::num::arithmetic::traits::{
    CheckedSqrt, CheckedSub, DivExact, FloorSqrt, Parity, Square,
};
use malachite_base::num::modular::traits::{DivisibleBy, Mod};

// Modified Cornacchia (Cohen, Algorithm 1.5.3): given a discriminant `d` < 0, an odd `n` with
// gcd(n, d) = 1, and a square root `sqrt_d` of d modulo n, finds t >= 0 and v > 0 with
// t^2 + |d| v^2 = 4n. Returns `None` if there is no solution, or if n is composite and the
// algorithm fails.
//
// The cost is that of a partial extended GCD of 2n and a number at most n, plus two square roots of
// numbers at most 4n.
//
// This is equivalent to `ecpp_cornacchia` from `ecpp/cornacchia.c`, FLINT 3.7.0-dev, except that
// the Euclidean loop stops exactly at the first remainder at most l, as Cohen's algorithm requires.
// FLINT's `fmpz_xgcd_partial` occasionally takes one more step, and then usually finds no solution
// (or, for d = -3, a different one); `extended_gcd_partial` does not.
pub fn cornacchia(n: &Natural, d: i64, sqrt_d: &Natural) -> Option<(Natural, Natural)> {
    let abs_d = d.unsigned_abs();
    // x0 = sqrt(d) mod n, with x0 = d mod 2, 0 < x0 <= n
    let mut x0 = sqrt_d.mod_op(n);
    if x0.odd() != abs_d.odd() {
        x0 = n - x0;
    }
    // now x0 = d mod 2 provided n odd; x0 is a root of x^2 = d mod 4n
    let four_n = n << 2u32;
    // Euclid on (2n, x0) until the remainder is at most l = floor(sqrt(4n)); the partial extended
    // GCD stops at the first such remainder, and returns x0 itself when it is already at most l.
    let l = (&four_n).floor_sqrt();
    let b = extended_gcd_partial(n << 1u32, x0, &l).3;
    // b^2 + |d| v^2 = 4n with v > 0 ?
    let r = four_n.checked_sub((&b).square())?;
    if r == 0u32 {
        return None;
    }
    let abs_d = Natural::from(abs_d);
    if !(&r).divisible_by(&abs_d) {
        return None;
    }
    let v = r.div_exact(abs_d).checked_sqrt()?;
    Some((b, v))
}

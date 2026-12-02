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
use crate::natural::factorization::ecpp::mod_n::{
    mod_inverse_nonzero, mod_inverse_small, mod_mul_small,
};
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::root_cubic::root_cubic;
use crate::natural::factorization::ecpp::root_quadratic::root_quadratic;
use malachite_base::fail_on_untested_path;
use malachite_base::num::modular::traits::{ModAdd, ModMul, ModNeg, ModSqrt, ModSquare, ModSub};

// A root of x^4 + c3 x^3 + c2 x^2 + c1 x + c0 modulo n (Ferrari), or None on failure.
//
// Requires the coefficients reduced modulo n, and n odd. For prime n a root is found whenever the
// quartic splits completely and the resolvent cubic is handled by `root_cubic`, and every returned
// value is a root; FLINT's fallback to the second quadratic factor is fixed here (see the comment
// in the body), so some quartics that do not split completely, with a repeated root, also succeed.
// The time is O(log n M(log n)): `root_cubic` and up to three square roots.
//
// This is equivalent to `_root_quartic` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn root_quartic(
    c3: &Natural,
    c2: &Natural,
    c1: &Natural,
    c0: &Natural,
    n: &Natural,
    rng: &mut EcppRng,
) -> Option<Natural> {
    // x = y - c3/4: y^4 + p y^2 + q y + r
    let i2 = mod_inverse_small(2, n)?;
    // c3 / 4
    let shift = c3.mod_mul(&i2, n).mod_mul(&i2, n);
    // p = c2 - 6 shift^2, q = c1 - 2 c2 shift + 8 shift^3, r = c0 - c1 shift + c2 shift^2 - 3
    // shift^4
    let t = (&shift).mod_square(n);
    let p = c2.mod_sub(mod_mul_small(&t, 6, n), n);
    let u = (&t).mod_mul(&shift, n);
    let s = c2.mod_mul(&shift, n);
    let q = mod_mul_small(&u, 8, n)
        .mod_sub(&s, n)
        .mod_sub(&s, n)
        .mod_add(c1, n);
    let r = mod_mul_small(&(&t).mod_square(n), 3, n)
        .mod_neg(n)
        .mod_add(c2.mod_mul(&t, n), n)
        .mod_sub(c1.mod_mul(&shift, n), n)
        .mod_add(c0, n);
    if q == 0u32 {
        // biquadratic: z = y^2 root of z^2 + p z + r
        let t = root_quadratic(&p, &r, n)?;
        let t = t.mod_sqrt(n)?;
        return Some((&t).mod_sub(&shift, n));
    }
    // Resolvent: 8 m^3 + 8 p m^2 + (2 p^2 - 8 r) m - q^2 = 0, i.e. m^3 + p m^2 + (p^2/4 - r) m -
    // q^2/8 = 0; then y^4 + p y^2 + q y + r = (y^2 + p/2 + m)^2 - (sqrt(2m) y - q / (2
    // sqrt(2m)))^2.
    let a1 = (&p)
        .mod_square(n)
        .mod_mul(&i2, n)
        .mod_mul(&i2, n)
        .mod_sub(&r, n);
    let a0 = (&q)
        .mod_square(n)
        .mod_mul(&i2, n)
        .mod_mul(&i2, n)
        .mod_mul(&i2, n)
        .mod_neg(n);
    // m is nonzero, since q is (FLINT checks; here m = 0 would fail at the inverse of 2 s)
    let m = root_cubic(&p, &a1, &a0, n, rng)?;
    // s = sqrt(2m)
    let s = (&m).mod_add(&m, n).mod_sqrt(n)?;
    // y^2 - s y + (p/2 + m + q/(2s)) = 0
    let q_2s = mod_inverse_nonzero((&s).mod_add(&s, n), n)?.mod_mul(&q, n);
    let mut u = (&p).mod_mul(&i2, n).mod_add(&m, n).mod_add(&q_2s, n);
    let mut x = root_quadratic(&(&s).mod_neg(n), &u, n);
    if x.is_none() {
        // the other factor: y^2 + s y + (p/2 + m - q/(2s)). FLINT subtracts -s twice here instead
        // of q/(2s), so its fallback never finds a root.
        u = u.mod_sub(&q_2s, n).mod_sub(&q_2s, n);
        x = root_quadratic(&s, &u, n);
    }
    let x = x?.mod_sub(&shift, n);
    // check
    let t = (&x)
        .mod_add(c3, n)
        .mod_mul(&x, n)
        .mod_add(c2, n)
        .mod_mul(&x, n)
        .mod_add(c1, n)
        .mod_mul(&x, n)
        .mod_add(c0, n);
    if t == 0u32 {
        Some(x)
    } else {
        // not reached for prime n, nor for the composite n tried
        fail_on_untested_path("root_quartic, a root that does not check");
        None
    }
}

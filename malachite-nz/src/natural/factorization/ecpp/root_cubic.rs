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
use crate::natural::factorization::ecpp::cbrt_mod::cbrt_mod;
use crate::natural::factorization::ecpp::fn2_cbrt::fn2_cbrt;
use crate::natural::factorization::ecpp::mod_n::{
    mod_inverse_nonzero, mod_inverse_small, mod_mul_small,
};
use crate::natural::factorization::ecpp::rng::EcppRng;
use malachite_base::fail_on_untested_path;
use malachite_base::num::basic::traits::One;
use malachite_base::num::modular::traits::{
    Mod, ModAdd, ModMul, ModNeg, ModPow, ModSqrt, ModSquare, ModSub,
};

const THREE: Natural = Natural::const_from(3);
// x^3 + c2 x^2 + c1 x + c0 at x, modulo n.
fn eval_cubic(x: &Natural, c2: &Natural, c1: &Natural, c0: &Natural, n: &Natural) -> Natural {
    x.mod_add(c2, n)
        .mod_mul(x, n)
        .mod_add(c1, n)
        .mod_mul(x, n)
        .mod_add(c0, n)
}

// A root of x^3 + c2 x^2 + c1 x + c0 modulo n (Cardano), or None on failure.
//
// Requires the coefficients reduced modulo n, and n odd and not divisible by 3 (otherwise None).
// For prime n a root is found whenever the cubic splits completely and n = 1 mod 3 or n = 2, 5 mod
// 9, it may be found otherwise, and every returned value is a root; for composite n the case p = 0
// with n != 1 mod 3 takes the cube root (-q)^e, which may not be one, as in FLINT. The time is
// O(log n M(log n)): a square root and a cube root (in F_n or F_{n^2}).
//
// This is equivalent to `_root_cubic` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn root_cubic(
    c2: &Natural,
    c1: &Natural,
    c0: &Natural,
    n: &Natural,
    rng: &mut EcppRng,
) -> Option<Natural> {
    // x = y - c2/3: y^3 + p y + q, p = c1 - c2^2/3, q = c0 - c1 c2/3 + 2 c2^3/27
    let i3 = mod_inverse_small(3, n)?;
    // c2 / 3
    let shift = c2.mod_mul(&i3, n);
    // c2^2 / 3
    let t = c2.mod_mul(&shift, n);
    let p = c1.mod_sub(&t, n);
    // c2^3 / 27
    let t = (&shift).mod_square(n).mod_mul(&shift, n);
    let q = (&t)
        .mod_add(&t, n)
        .mod_sub(c1.mod_mul(&shift, n), n)
        .mod_add(c0, n);
    let n_mod_3 = n.mod_op(THREE);
    if p == 0u32 {
        // y^3 = -q
        let t = (&q).mod_neg(n);
        let u = if n_mod_3 == 1u32 {
            cbrt_mod(&t, n, rng)?
        } else {
            // cube roots are unique: (-q)^e with 3 e = 1 mod n - 1
            let v = n - Natural::ONE;
            let e = mod_inverse_small(3, &v)?;
            t.mod_pow(&e, n)
        };
        return Some((&u).mod_sub(&shift, n));
    }
    if n_mod_3 != 1u32 {
        // n = 2 mod 3: the resolvent z = -q/2 + sqrt(disc) s / 18, with s = sqrt(-3), lies in
        // F_{n^2}; for a cube root u of z the conjugate of u is -p/(3u), so y = u + conj(u) = 2
        // re(u).
        //
        // disc = -(4 p^3 + 27 q^2)
        let t = mod_mul_small(&(&p).mod_square(n).mod_mul(&p, n), 4, n);
        let u = mod_mul_small(&(&q).mod_square(n), 27, n);
        let disc = (&t).mod_add(u, n).mod_neg(n);
        let disc = disc.mod_sqrt(n)?;
        let za = (&q).mod_mul(mod_inverse_small(2, n)?, n).mod_neg(n);
        let zb = (&disc).mod_mul(mod_inverse_small(18, n)?, n);
        let ua = fn2_cbrt(&za, &zb, n)?.0;
        let x = (&ua).mod_add(&ua, n).mod_sub(&shift, n);
        return if eval_cubic(&x, c2, c1, c0, n) == 0u32 {
            Some(x)
        } else {
            None
        };
    }
    // u^3 = (-q + sqrt(q^2 + 4 p^3 / 27)) / 2, v = -p / (3 u)
    let t = mod_mul_small(&(&p).mod_square(n).mod_mul(&p, n), 4, n)
        .mod_mul(&i3, n)
        .mod_mul(&i3, n)
        .mod_mul(&i3, n)
        .mod_add((&q).mod_square(n), n)
        .mod_sqrt(n)?;
    // t is nonzero for prime n: t = 0 would need sqrt(q^2 + 4 p^3 / 27) = q, so p = 0, which is
    // handled above. (FLINT then tries the other sign, and then gives up if u = 0; here u = 0 fails
    // at the inverse of 3 u.)
    let t = t.mod_sub(&q, n).mod_mul(mod_inverse_small(2, n)?, n);
    let u = cbrt_mod(&t, n, rng)?;
    let v = mod_inverse_nonzero(mod_mul_small(&u, 3, n), n)?.mod_mul(&p, n);
    // u - p/(3u)
    let x = (&u).mod_sub(v, n).mod_sub(&shift, n);
    // check
    if eval_cubic(&x, c2, c1, c0, n) == 0u32 {
        Some(x)
    } else {
        // not reached for prime n, nor for the composite n tried
        fail_on_untested_path("root_cubic, a root that does not check");
        None
    }
}

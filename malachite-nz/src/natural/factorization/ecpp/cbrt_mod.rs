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
use crate::natural::factorization::ecpp::mod_n::{mod_cube, mod_inverse_small};
use crate::natural::factorization::ecpp::rng::EcppRng;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{AddMulAssign, DivExact, DivExactAssign, Pow};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::modular::traits::{
    DivisibleBy, ModInverse, ModMulAssign, ModMulPrecomputed, ModPow, ModPowAssign,
};

const THREE: Natural = Natural::const_from(3);

// w with w^3 = z, for a cube z modulo n = 1 mod 3 (Adleman-Manders-Miller for r = 3); or None on
// failure.
//
// Requires z < n. For prime n a cube root is found for every cube (unless all 100 draws of G fail),
// and every returned value is one; n need not be prime, but then the result may be None for a cube,
// and the case z^t = 1 returns z^e unchecked, which may not be a cube root, as in FLINT. With n - 1
// = 3^s t, t coprime to 3, the time is O(log n M(log n)) for the powers, an expected O(1) random
// draws of G (each succeeds with probability 2/3 for prime n), and O(s^2 M(log n)) for the discrete
// logarithm.
//
// This is equivalent to `_cbrtmod` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn cbrt_mod(z: &Natural, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    if *z == 0u32 {
        return Some(Natural::ZERO);
    }
    // n - 1 = 3^s t
    let mut t = n - Natural::ONE;
    let mut s = 0u64;
    while (&t).divisible_by(&THREE) {
        t.div_exact_assign(&THREE);
        s += 1;
    }
    if s == 0 {
        return None;
    }
    // w = z^e with 3 e = 1 mod t; then w^3 = z y^k, y = z^t of order | 3^{s-1}
    let e = mod_inverse_small(3, &t)?;
    let mut w = z.mod_pow(&e, n);
    let mut y = z.mod_pow(&t, n);
    if y == 1u32 {
        return Some(w);
    }
    // k = (3 e - 1) / t
    let k = (e * THREE - Natural::ONE).div_exact(&t);
    // y^k, in the 3-Sylow subgroup, a cube there
    y.mod_pow_assign(&k, n);
    // G = g^t of order 3^s for a non-cube g
    let mut big_g = None;
    for _ in 0..100 {
        let g = rng.random_mod(n);
        let candidate = g.mod_pow(&t, n);
        let mut pw = candidate.clone();
        for _ in 0..s - 1 {
            pw = mod_cube(&pw, n);
        }
        if pw != 1u32 && pw != 0u32 {
            big_g = Some(candidate);
            break;
        }
    }
    let big_g = big_g?;
    // Discrete logarithm of y^k = G^{3 m} to base G (Pohlig-Hellman in a cyclic group of order
    // 3^s, digit by digit); then w /= G^m.
    let data = <&Natural as ModMulPrecomputed<&Natural, &Natural>>::precompute_mod_mul_data(&n);
    let mul = |x: &Natural, y: &Natural| x.mod_mul_precomputed(y, n, &data);
    let cube = |x: &Natural| mul(&mul(x, x), x);
    let mut m = Natural::ZERO;
    let target = y;
    let gi = (&big_g).mod_inverse(n)?;
    // pw = G^{3^{s-1}}, an element of order 3, and its inverse pw^2
    let mut pw = big_g;
    for _ in 0..s - 1 {
        pw = cube(&pw);
    }
    let pw_inverse = mul(&pw, &pw);
    // gi^m and gi^{3^k}, updated as the digits are found
    let mut gi_m = Natural::ONE;
    let mut gi_3k = gi.clone();
    let mut k = 0;
    while k < s {
        // digit d: (target / G^{3m})^{3^{s-1-k}} = (G^{3^{s-1}})^d
        let mut cur = mul(&gi_m, &target);
        for _ in 0..s - 1 - k {
            cur = cube(&cur);
        }
        let mut digit = 0u32;
        while digit < 3 {
            if cur == 1u32 {
                break;
            }
            cur = mul(&cur, &pw_inverse);
            digit += 1;
        }
        if digit == 3 {
            break;
        }
        m.add_mul_assign(THREE.pow(k), Natural::from(digit));
        for _ in 0..digit {
            gi_m = mul(&gi_m, &gi_3k);
        }
        gi_3k = cube(&gi_3k);
        k += 1;
    }
    if k == s && (&m).divisible_by(&THREE) {
        m.div_exact_assign(&THREE);
        w.mod_mul_assign((&gi).mod_pow(&m, n), n);
        if mod_cube(&w, n) == *z {
            return Some(w);
        }
        // not reached for prime n, nor for the composite n tried
        fail_on_untested_path("cbrt_mod, a cube root that does not check");
    }
    None
}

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
use crate::natural::factorization::ecpp::mod_n::mod_inverse_small;
use crate::natural::factorization::ecpp::rng::EcppRng;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{AddMulAssign, DivExact, DivExactAssign};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::{
    DivisibleBy, ModInverse, ModMulAssign, ModMulPrecomputed, ModPow, ModPowAssign,
};

// w with w^p = z, for a p-th power z modulo n = 1 mod p, p prime (Adleman-Manders-Miller); or None
// on failure.
//
// Requires z < n and p prime; p = 1 loops forever. A returned w always satisfies w^p = z, also for
// composite n. For nonzero z and n != 1 mod p, None is returned (although every z is then a p-th
// power modulo a prime n). For prime n = 1 mod p, None is returned exactly when z is not a p-th
// power, unless all 100 draws for G are p-th powers, which happens with probability about p^-100.
//
// With s the exponent of p in n - 1 and M = M(log n), the time is O(log n M) for the
// exponentiations, an expected p / (p - 1) draws for G at O(log n M) each, and O((s^2 log p + s p)
// M) for the digits of the discrete logarithm. The memory is O(p log n), for the powers of the
// element of order p.
//
// This is equivalent to `_rootmod_p` from `ecpp/tower.c` (and, for p = 3, `_cbrtmod` from
// `ecpp/roots.c`), FLINT 3.7.0-dev.
pub fn root_mod_p(z: &Natural, p: u64, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    if *z == 0u32 {
        return Some(Natural::ZERO);
    }
    let big_p = Natural::from(p);
    // n - 1 = p^s t
    let mut t = n - Natural::ONE;
    let mut s = 0u64;
    while (&t).divisible_by(&big_p) {
        t.div_exact_assign(&big_p);
        s += 1;
    }
    if s == 0 {
        return None;
    }
    // w = z^e with p e = 1 mod t; then w^p = z y^k, y = z^t of order | p^{s-1}. For t = 1 (n - 1 a
    // power of p, so p = 2 and n a Fermat prime), e = 1 keeps k = p - 1 nonnegative; FLINT takes e
    // = 0 and k = -1.
    let e = if t == 1u32 {
        Natural::ONE
    } else {
        mod_inverse_small(p, &t)?
    };
    let mut w = z.mod_pow(&e, n);
    let mut y = z.mod_pow(&t, n);
    if y == 1u32 {
        return Some(w);
    }
    // k = (p e - 1) / t; y^k is in the p-Sylow subgroup, a p-th power there
    let k = (e * &big_p - Natural::ONE).div_exact(&t);
    y.mod_pow_assign(&k, n);
    let data = <&Natural as ModMulPrecomputed<&Natural, &Natural>>::precompute_mod_mul_data(&n);
    let mul = |x: &Natural, y: &Natural| x.mod_mul_precomputed(y, n, &data);
    // the p-th power of x
    let pth = |x: &Natural| x.mod_pow(&big_p, n);
    // G = g^t of order p^s for a non-p-th power g, and pw = G^{p^{s-1}}, of order p
    let mut found = None;
    for _ in 0..100 {
        let g = rng.random_mod(n);
        let big_g = g.mod_pow(&t, n);
        let mut pw = big_g.clone();
        for _ in 0..s - 1 {
            pw = pth(&pw);
        }
        if pw != 1u32 && pw != 0u32 {
            found = Some((big_g, pw));
            break;
        }
    }
    let (big_g, pw) = found?;
    // pw^0, ..., pw^{p-1}
    let mut pw_powers = Vec::with_capacity(usize::exact_from(p));
    pw_powers.push(Natural::ONE);
    for i in 1..p {
        let next = mul(&pw_powers[usize::exact_from(i - 1)], &pw);
        pw_powers.push(next);
    }
    // Discrete logarithm of y^k = G^{p m} to base G (Pohlig-Hellman in a cyclic group of order p^s,
    // digit by digit); then w /= G^m. gi^m and gi^{p^k} are updated as the digits are found.
    let gi = (&big_g).mod_inverse(n)?;
    let mut m = Natural::ZERO;
    let mut gi_m = Natural::ONE;
    let mut gi_pk = gi.clone();
    let mut p_k = Natural::ONE;
    let mut k = 0;
    while k < s {
        // digit d: (y^k / G^{p m})^{p^{s-1-k}} = pw^d
        let mut cur = mul(&gi_m, &y);
        for _ in 0..s - 1 - k {
            cur = pth(&cur);
        }
        let Some(digit) = pw_powers.iter().position(|x| *x == cur) else {
            break;
        };
        m.add_mul_assign(&p_k, Natural::from(digit));
        p_k *= &big_p;
        for _ in 0..digit {
            gi_m = mul(&gi_m, &gi_pk);
        }
        gi_pk = pth(&gi_pk);
        k += 1;
    }
    if k == s && (&m).divisible_by(&big_p) {
        m.div_exact_assign(&big_p);
        w.mod_mul_assign((&gi).mod_pow(&m, n), n);
        if pth(&w) == *z {
            return Some(w);
        }
        // not reached for prime n, nor for the composite n tried
        fail_on_untested_path("root_mod_p, a root that does not check");
    }
    None
}

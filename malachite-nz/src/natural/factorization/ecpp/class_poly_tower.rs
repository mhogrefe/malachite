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

use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::factorization::ecpp::disc::ECPP_KUMMER_BITS;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly_with_pi_cache;
use crate::natural::factorization::ecpp::kummer_descent::{eval_integer_poly_mod, kummer_descent};
use crate::natural::factorization::ecpp::kummer_descent_fn2::kummer_descent_fn2;
use crate::natural::factorization::ecpp::poly_root::poly_root;
use crate::natural::factorization::ecpp::reduced_forms::reduced_forms;
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::tower_numerics::tower_numerics_with_pi_cache;
use crate::natural::factorization::ecpp::weber_to_j::weber_to_j;
use crate::natural_polynomial::NaturalPolynomial;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{
    Mod, ModInverse, ModMul, ModNeg, ModNegAssign, ModSqrt,
};
use malachite_base::polynomial::Polynomial;

// A root modulo n of the Hilbert class polynomial H_D, by the class field tower: the numerical data
// of the tower (`tower_numerics`, with Kummer data if `kummer` and j as the invariant if
// `force_j`), then the descent modulo n, level by level, by a Kummer descent where the data and n
// allow it (n = 1 or -1 modulo the degree) and by `poly_root` otherwise; for Weber's invariant the
// root is then converted to j. None if d is not a discriminant, the numerics fail, or a step of the
// descent fails (n is assumed to be prime, and H_D to split completely modulo n).
//
// Requires |d| < 2^30 (checked only in debug builds) and n >= 2. For prime n a returned j is always
// a root of H_D modulo n, since every step returns a root of its polynomial. None also comes, for
// prime n, from V'(r) = 0 modulo n or the Kummer A = 0 (both seen only for small n), and from
// failed random searches. For composite n the result is unspecified, and for even n the F_{n^2}
// descent panics if it is reached (for example n = 4 and a Kummer level of degree 5).
//
// The time is that of `tower_numerics` (dominant unless n is large) plus the descent: per level of
// degree m, the m + 1 evaluations of the data at r (O(m N M(log n)), N the degree of the field
// below) and either a Kummer descent (see `kummer_descent`, `kummer_descent_fn2`) or `poly_root`
// (expected O(log m) splittings, each O(log n M(m log n))). For h = 1 it is that of
// `hilbert_class_poly`.
//
// This is equivalent to `_ecpp_class_poly_tower` from `ecpp/tower.c`, FLINT 3.7.0-dev; `kummer` and
// `force_j` are its flags `ECPP_TOWER_KUMMER` and `ECPP_TOWER_J`.
#[inline]
pub fn class_poly_tower_with_flags(
    d: i64,
    kummer: bool,
    force_j: bool,
    n: &Natural,
    rng: &mut EcppRng,
) -> Option<Natural> {
    class_poly_tower_with_flags_and_pi_cache(d, kummer, force_j, n, rng, &mut PiCache::default())
}

// `class_poly_tower_with_flags`, with pi and the roots of unity from `pi`, which several
// computations can share.
pub fn class_poly_tower_with_flags_and_pi_cache(
    d: i64,
    kummer: bool,
    force_j: bool,
    n: &Natural,
    rng: &mut EcppRng,
    pi: &mut PiCache,
) -> Option<Natural> {
    if d >= 0 {
        return None;
    }
    let h = reduced_forms(d).len();
    if h == 0 {
        return None;
    }
    if h == 1 {
        // H_D = x - j
        let f = hilbert_class_poly_with_pi_cache(d, pi);
        return Some(f.mod_op(n).coefficient(0).mod_neg(n));
    }
    let numerics = tower_numerics_with_pi_cache(d, kummer, force_j, pi)?;
    let levels = numerics.degs.len();
    let mut kummer_flags = numerics.kummer.clone();
    // sqrt(D) mod n, needed by the Kummer data (either sign works for one of the two conjugate data
    // sets; both are tried)
    let mut sqrt_d = Natural::ZERO;
    if kummer_flags.iter().any(|&k| k) {
        let d_mod_n = Integer::from(d).mod_op(&Integer::from(n)).unsigned_abs();
        if let Some(s) = d_mod_n.mod_sqrt(n) {
            sqrt_d = s;
        } else {
            kummer_flags.fill(false);
        }
    }
    let f = (&numerics.w[0][0]).mod_op(n);
    let mut r = poly_root(&f, n, rng)?;
    for lev in 1..levels {
        let m = numerics.degs[lev];
        let w = &numerics.w[lev];
        let den = eval_integer_poly_mod(&w[m], &r, n);
        if den == 0u32 {
            return None;
        }
        let deninv = den.mod_inverse(n)?;
        // the relative polynomial x^m + sum_jj W_jj(r) / V'(r) x^jj
        let mut cs: Vec<Natural> = (0..m)
            .map(|jj| eval_integer_poly_mod(&w[jj], &r, n).mod_mul(&deninv, n))
            .collect();
        cs.push(Natural::ONE);
        let f = NaturalPolynomial::from_coefficients_asc(cs);
        let nm = n.mod_op(Natural::from(u64::exact_from(m)));
        let mut next = None;
        if kummer_flags[lev] && nm == 1u32 {
            next = kummer_descent(w, m, &r, &deninv, &sqrt_d, &f, n, rng);
            if next.is_none() {
                sqrt_d.mod_neg_assign(n);
                next = kummer_descent(w, m, &r, &deninv, &sqrt_d, &f, n, rng);
            }
        } else if kummer_flags[lev] && nm == m - 1 {
            next = kummer_descent_fn2(w, m, &r, &deninv, &sqrt_d, &f, n, rng);
            if next.is_none() {
                sqrt_d.mod_neg_assign(n);
                next = kummer_descent_fn2(w, m, &r, &deninv, &sqrt_d, &f, n, rng);
            }
        }
        r = match next {
            Some(x) => x,
            None => poly_root(&f, n, rng)?,
        };
    }
    if numerics.weber {
        weber_to_j(&r, d, n)
    } else {
        Some(r)
    }
}

// A root modulo n of the Hilbert class polynomial H_D, by the class field tower, with Kummer data
// when n has at least `ECPP_KUMMER_BITS` bits. See `class_poly_tower_with_flags` for the
// requirements, guarantees and cost.
//
// This is equivalent to `ecpp_class_poly_tower` from `ecpp/tower.c`, FLINT 3.7.0-dev.
#[inline]
pub fn class_poly_tower(d: i64, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    class_poly_tower_with_pi_cache(d, n, rng, &mut PiCache::default())
}

// `class_poly_tower`, with pi and the roots of unity from `pi`, which several computations can
// share.
pub fn class_poly_tower_with_pi_cache(
    d: i64,
    n: &Natural,
    rng: &mut EcppRng,
    pi: &mut PiCache,
) -> Option<Natural> {
    let kummer = i64::exact_from(n.significant_bits()) >= ECPP_KUMMER_BITS;
    class_poly_tower_with_flags_and_pi_cache(d, kummer, false, n, rng, pi)
}

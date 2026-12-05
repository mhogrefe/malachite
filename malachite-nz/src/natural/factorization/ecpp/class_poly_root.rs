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
use crate::natural::factorization::ecpp::candidate::EcppCandidate;
use crate::natural::factorization::ecpp::class_poly_tower::class_poly_tower_with_pi_cache;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::genus_poly::class_poly_genus_with_pi_cache;
use crate::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly_with_pi_cache;
use crate::natural::factorization::ecpp::poly_root::poly_root;
use crate::natural::factorization::ecpp::rng::EcppRng;
use malachite_base::fail_on_untested_path;
use malachite_base::num::modular::traits::Mod;

// One root modulo n of the Hilbert class polynomial H_D of a candidate, which splits into linear
// factors modulo n when Cornacchia succeeded for D (n splits completely in the Hilbert class
// field): by the class field tower if the candidate uses it, else from the factor of H_D over the
// genus field (degree h / 2^{g-1}) when there is one, else from H_D itself, by `poly_root`. None if
// no root was found, or if the genus factor failed and H_D is much larger than what the candidate
// was priced at.
//
// Requires n prime with n > |D| (n coprime to 2D: `class_poly_genus` panics otherwise when g >= 2),
// |D| < 2^30, and the candidate's square roots reduced modulo n. A returned j is a root of H_D
// modulo n, or, when the tower is built on 4D (odd D, v even), of H_{4D}, whose curves have the
// same orders. None also when H_D does not split modulo n. The time is that of
// `class_poly_tower`, of `class_poly_genus` or `hilbert_class_poly`, and of `poly_root` on a
// polynomial of degree h / 2^{g-1} or h.
//
// This is equivalent to `_ecpp_class_poly_root` from `ecpp/prove.c`, FLINT 3.7.0-dev.
#[inline]
pub fn class_poly_root(c: &EcppCandidate, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    class_poly_root_with_pi_cache(c, n, rng, &mut PiCache::default())
}

// `class_poly_root`, with pi and the roots of unity from `pi`, which the prover shares between all
// the class polynomials of a proof.
pub fn class_poly_root_with_pi_cache(
    c: &EcppCandidate,
    n: &Natural,
    rng: &mut EcppRng,
    pi: &mut PiCache,
) -> Option<Natural> {
    // odd D with v even: the order of conductor 2 admits the Weber invariant, and its curves have
    // Frobenius (t + v sqrt D) / 2 in Z[sqrt D], so a curve of the right order is among them
    if c.use_tower
        && let Some(j) = class_poly_tower_with_pi_cache(c.d_tower, n, rng, pi)
    {
        return Some(j);
    }
    let f = if c.g >= 2
        && let Some(f) = class_poly_genus_with_pi_cache(c.d, &c.pstar, &c.sqrts, n, pi)
    {
        f
    } else {
        if c.g >= 2 && c.h > (c.o << 2) + 8 {
            // not reached: the genus factor does not fail when the p_i^* are those of D
            fail_on_untested_path("class_poly_root, the genus factor failed and h is large");
            return None;
        }
        // H_D is monic, so FLINT's fmpz_mod_poly_make_monic leaves it unchanged
        hilbert_class_poly_with_pi_cache(c.d, pi).mod_op(n)
    };
    poly_root(&f, n, rng)
}

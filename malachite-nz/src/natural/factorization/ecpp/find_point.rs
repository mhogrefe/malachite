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
use crate::natural::factorization::ecpp::candidate::EcppSearch;
use crate::natural::factorization::ecpp::point::{EcppPoint, point_mul};
use crate::natural::factorization::ecpp::random_point::random_point;
use crate::natural::factorization::ecpp::rng::EcppRng;
use malachite_base::num::basic::traits::One;
use malachite_base::num::number_theory::traits::CoprimeWith;

// Given a curve y^2 = x^3 + a x + b modulo n and m = k q, looks for a point P with m P = O and k P
// != O, in up to 4 random points. Returns the point if one is found, NotFound if m is not the order
// of the curve (or the points were unlucky), and Composite if n was found to be composite. m P is
// computed as q (k P), with k P normalised to affine coordinates first, so that the cost is that of
// a multiplication by q plus one by k.
//
// Requires a, b < n and n odd. A Found point lies on the curve, with (k q) P = O and k P != O
// (checked by the computation, also for composite n). Composite means that an inverse the
// computation assumed did not exist modulo n; for prime n that needs a point of order 2 to be
// doubled within a scalar multiplication, which was not observed (FLINT's arithmetic is the same).
// NotFound comes from the wrong order, from 4 points with k P = O, or from `random_point` failing.
// The time is O(log(k q) M(log n)) per point tried, with M(b) the cost of multiplying b-bit
// numbers.
//
// This is equivalent to `_ecpp_find_point` from `ecpp/prove.c`, FLINT 3.7.0-dev.
pub fn find_point(
    a: &Natural,
    b: &Natural,
    q: &Natural,
    k: &Natural,
    n: &Natural,
    rng: &mut EcppRng,
) -> EcppSearch<(Natural, Natural)> {
    for _ in 0..4 {
        let Some((x, y)) = random_point(a, b, n, rng) else {
            return EcppSearch::NotFound;
        };
        let p = EcppPoint::from_affine(x.clone(), y.clone());
        let mut acc = Natural::ONE;
        // R = k P; then q R should be O and R != O
        let r = point_mul(&p, k, a, &mut acc, n).0;
        if r.is_zero() {
            // an unlucky point (or the wrong order); try another
            continue;
        }
        // affine R = (X / Z^2, Y / Z^3)
        let Some(r) = r.into_affine(n) else {
            return EcppSearch::Composite;
        };
        let p = point_mul(&r, q, a, &mut acc, n).0;
        if !(&acc).coprime_with(n) {
            return EcppSearch::Composite;
        }
        return if p.is_zero() {
            EcppSearch::Found((x, y))
        } else {
            // m is not the order of this twist
            EcppSearch::NotFound
        };
    }
    EcppSearch::NotFound
}

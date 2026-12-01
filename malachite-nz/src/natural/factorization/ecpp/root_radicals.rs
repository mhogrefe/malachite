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
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::root_cubic::root_cubic;
use crate::natural::factorization::ecpp::root_quadratic::root_quadratic;
use crate::natural::factorization::ecpp::root_quartic::root_quartic;
use crate::natural_polynomial::NaturalPolynomial;
use malachite_base::num::modular::traits::Mod;
use malachite_base::polynomial::Polynomial;

const THREE: Natural = Natural::const_from(3);
const NINE: Natural = Natural::const_from(9);
// A root of the monic polynomial f of degree 2, 3 or 4, assumed to split completely modulo the
// prime n, by radicals; or None if the degree is not handled (degrees 3 and 4 require n = 1 mod 3,
// or n = 2, 5 mod 9) or the computation failed.
//
// Requires the coefficients of f reduced modulo n. For prime n every returned value is a root (see
// `root_cubic` for composite n). The time is that of `root_quadratic`, `root_cubic`, or
// `root_quartic`, O(log n M(log n)).
//
// This is equivalent to `ecpp_root_radicals` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn root_radicals(f: &NaturalPolynomial, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    let d = f.degree()?;
    if !(2..=4).contains(&d) {
        return None;
    }
    if d >= 3 {
        // n = 1 mod 3 in F_n; n = 2, 5 mod 9 through F_{n^2}
        let n9 = n.mod_op(NINE);
        if (&n9).mod_op(THREE) != 1u32 && n9 != 2u32 && n9 != 5u32 {
            return None;
        }
    }
    if *f.coefficient(d) != 1u32 {
        return None;
    }
    let c = |i: u64| f.coefficient(i);
    match d {
        2 => root_quadratic(c(1), c(0), n),
        3 => root_cubic(c(2), c(1), c(0), n, rng),
        _ => root_quartic(c(3), c(2), c(1), c(0), n, rng),
    }
}

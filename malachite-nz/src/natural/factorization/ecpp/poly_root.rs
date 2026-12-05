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
use crate::natural::factorization::ecpp::pow_mod_polynomial::pow_mod_polynomial;
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::root_radicals::root_radicals;
use crate::natural_polynomial::NaturalPolynomial;
use crate::natural_polynomial::modular::mod_gcd::checked_mod_gcd_helper;
use alloc::vec::Vec;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::modular::traits::{ModNeg, ModSubAssign};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::ModDivRem;

// The root -c_0 of a monic linear polynomial.
fn linear_root(f: &NaturalPolynomial, n: &Natural) -> Natural {
    f.coefficient(0).mod_neg(n)
}

// A root of the monic polynomial f, assumed to split completely modulo the prime n: by radicals
// when possible, else by random splitting with (x + r)^((n - 1) / 2); or None.
//
// Requires f monic, with coefficients reduced modulo n. When f splits completely into distinct
// linear factors modulo the prime n, each try splits g with probability at least about 1/2, so a
// root is found after an expected O(log d) tries, d the degree of f, unless all 30 fail; with
// repeated roots or other n the result may be None. For prime n every returned value is a root of f
// (from a linear factor, or by radicals). Each try costs O(log n M(d log n)), for a power of x + r
// modulo g, plus a gcd.
//
// This is equivalent to `ecpp_poly_root` from `ecpp/roots.c`, FLINT 3.7.0-dev.
pub fn poly_root(f: &NaturalPolynomial, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    let deg = f.degree()?;
    if deg < 1 {
        return None;
    }
    if deg == 1 {
        return Some(linear_root(f, n));
    }
    if deg <= 4
        && let Some(x) = root_radicals(f, n, rng)
    {
        return Some(x);
    }
    let mut g = f.clone();
    let e = (n - Natural::ONE) >> 1u32;
    let mut tries = 0;
    while let Some(d) = g.degree()
        && d > 1
        && tries < 30
    {
        if d <= 4
            && let Some(x) = root_radicals(&g, n, rng)
        {
            return Some(x);
        }
        // gcd(g, (x + r)^((n-1)/2) - 1)
        let r = rng.random_mod(n);
        let base = NaturalPolynomial::from_coefficients_asc(Vec::from([r, Natural::ONE]));
        let pw = pow_mod_polynomial(&base, &e, &g, n);
        let mut cs = pw.into_coefficients_asc();
        if cs.is_empty() {
            cs.push(Natural::ZERO);
        }
        cs[0].mod_sub_assign(Natural::ONE, n);
        let pw = NaturalPolynomial::from_coefficients_asc(cs);
        let pw = checked_mod_gcd_helper(&pw, &g, n)?;
        if let Some(dp) = pw.degree()
            && dp >= 1
            && dp < d
        {
            let pw = if dp << 1 > d {
                (&g).mod_div_rem(&pw, n).0
            } else {
                pw
            };
            // the gcd and the cofactor of monic polynomials are monic
            g = pw;
        }
        tries += 1;
    }
    if g.degree() == Some(1) {
        Some(linear_root(&g, n))
    } else {
        None
    }
}

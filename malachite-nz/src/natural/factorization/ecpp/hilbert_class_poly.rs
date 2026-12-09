// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2014 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_polynomial::IntegerPolynomial;
use crate::natural::factorization::ecpp::fixed::{real_round_to_integer, real_shr_round};
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::j_invariant::j_invariant_with_pi_cache;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{AbsSquared, PowerOf2, Sqrt};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::num::number_theory::traits::{CoprimeWith, Gcd};
use malachite_base::polynomial::Polynomial;
use malachite_base::rounding_modes::RoundingMode::*;

// Guard bits beyond the height of the polynomial, and the closeness to an integer that each
// coefficient must have.
const GUARD_BITS: u64 = 32;
const MARGIN_BITS: u64 = 32;

// The reduced primitive forms (a, b, c) of discriminant d < 0 (Cohen, Algorithm 5.3.5), with b >=
// 0; a form is listed with b replaced by -b when it stands for both (a, b, c) and (a, -b, c), whose
// roots are complex conjugates.
//
// The time is O(|d|), from the pairs (a, b) tried.
//
// This is the form enumeration in `acb_modular_hilbert_class_poly` from
// `acb_modular/hilbert_class_poly.c`, FLINT 3.7.0-dev.
pub fn class_group_forms(d: i64) -> Vec<(i64, i64, i64)> {
    let mut forms = Vec::new();
    let mut b = d.rem_euclid(2);
    loop {
        let ac = (b * b - d) >> 2;
        let mut a = b.max(1);
        loop {
            if ac.divisible_by(a) {
                let c = ac / a;
                if a.unsigned_abs()
                    .gcd(b.unsigned_abs())
                    .coprime_with(c.unsigned_abs())
                {
                    // (a, b, c) and (a, -b, c) are the same reduced form when b = 0, b = a, or a =
                    // c
                    forms.push((a, if b == 0 || a == b || a == c { b } else { -b }, c));
                }
            }
            a += 1;
            if a * a > ac {
                break;
            }
        }
        b += 2;
        if 3 * b * b > -d {
            break;
        }
    }
    forms
}

// FLINT's estimate of the height (the bits of the largest coefficient) of the product of the
// factors of the forms, log2(e) pi sqrt(|d|) sum 1 / a, counting paired forms twice, from p. 7 of
// Enge's "The complexity of class polynomial computation via floating point approximations". FLINT
// writes pi as 3.141593 here; the same constant keeps the estimate the same as FLINT's.
#[allow(clippy::approx_constant)]
pub(crate) fn height_estimate(d: i64, forms: &[(i64, i64, i64)]) -> f64 {
    let mut lgh = 0.0;
    for &(a, b, _) in forms {
        let a = f64::rounding_from(a, Nearest).0;
        lgh += if b < 0 { 2.0 / a } else { 1.0 / a };
    }
    lgh * (3.141593 * Sqrt::sqrt(f64::rounding_from(-d, Nearest).0)) * 1.442696
}

// The working precision: FLINT's, from the height estimate, plus guard bits for the absolute
// precision of fixed point.
fn initial_precision(d: i64, forms: &[(i64, i64, i64)]) -> u64 {
    let flint_prec = u64::rounding_from(height_estimate(d, forms) * 1.005 + 20.0, Floor).0;
    flint_prec + GUARD_BITS + u64::exact_from(forms.len()).significant_bits()
}

// The polynomial with the coefficients of f divided by 2^p and rounded to the nearest integers.
fn poly_shr_round(f: IntegerPolynomial, p: u64) -> IntegerPolynomial {
    IntegerPolynomial::from_coefficients_asc(
        f.into_coefficients_asc()
            .iter()
            .map(|c| real_shr_round(c, p))
            .collect(),
    )
}

// The product of the linear and quadratic factors of the forms lo <= i < hi, as a polynomial of
// fixed-point coefficients at precision p.
pub(crate) fn product_tree(
    forms: &[(i64, i64, i64)],
    d: i64,
    lo: usize,
    hi: usize,
    p: u64,
    pi: &mut PiCache,
) -> IntegerPolynomial {
    if hi - lo == 1 {
        let (a, b, _) = forms[lo];
        // j((-|b| + sqrt(d)) / (2a))
        let j = j_invariant_with_pi_cache(a, b.abs(), d, p, pi);
        let one = Integer::power_of_2(p);
        if b < 0 {
            // x^2 - 2 Re(j) x + |j|^2
            let norm = real_shr_round(&(&j).abs_squared(), p);
            IntegerPolynomial::from_coefficients_asc(Vec::from([norm, -(j.real << 1u32), one]))
        } else {
            // x - j
            IntegerPolynomial::from_coefficients_asc(Vec::from([-j.real, one]))
        }
    } else {
        let mid = lo + ((hi - lo) >> 1);
        let x = product_tree(forms, d, lo, mid, p, pi);
        let y = product_tree(forms, d, mid, hi, p, pi);
        poly_shr_round(x * y, p)
    }
}

// The polynomial at precision p, or None if a coefficient is not close enough to an integer.
fn hilbert_class_poly_at_precision(
    d: i64,
    forms: &[(i64, i64, i64)],
    p: u64,
    pi: &mut PiCache,
) -> Option<IntegerPolynomial> {
    let coefficients = product_tree(forms, d, 0, forms.len(), p, pi)
        .into_coefficients_asc()
        .iter()
        .map(|c| real_round_to_integer(c, p, MARGIN_BITS))
        .collect::<Option<Vec<_>>>()?;
    Some(IntegerPolynomial::from_coefficients_asc(coefficients))
}

// The Hilbert class polynomial H_d = prod (x - j(tau)) over the reduced primitive forms of the
// discriminant d < 0, d = 0 or 1 mod 4 (for a non-fundamental d, the ring class polynomial); the
// zero polynomial for any other d. Conjugate roots are paired into real quadratic factors, the
// factors multiplied in a product tree, and the coefficients rounded to integers; if one is not
// close enough to an integer, the precision is raised and the computation repeated.
//
// The result is not proven: each coefficient is accepted when the fixed-point value is within 2^-32
// of an integer, so a wrong polynomial would need every coefficient of a too-imprecise computation
// to be that close by coincidence; the prover's certificates are verified in any case. The cost is
// dominated by the h evaluations of j at a precision of about the height H of the polynomial, H ~
// 4.53 sqrt(|d|) sum 1 / a bits; the product tree adds O(M(h H) log h).
//
// The form arithmetic is in i64, which requires |d| < 2^30 (see `reduce_form`); the prover's
// discriminants are far smaller.
//
// This is equivalent to `acb_modular_hilbert_class_poly` from `acb_modular/hilbert_class_poly.c`,
// FLINT 3.7.0-dev.
#[inline]
pub fn hilbert_class_poly(d: i64) -> IntegerPolynomial {
    hilbert_class_poly_with_pi_cache(d, &mut PiCache::default())
}

// `hilbert_class_poly`, with pi and the roots of unity from `pi`, which several computations can
// share.
pub fn hilbert_class_poly_with_pi_cache(d: i64, pi: &mut PiCache) -> IntegerPolynomial {
    if d >= 0 || d.rem_euclid(4) > 1 {
        return IntegerPolynomial::ZERO;
    }
    let forms = class_group_forms(d);
    let mut p = initial_precision(d, &forms);
    loop {
        if let Some(h) = hilbert_class_poly_at_precision(d, &forms, p, pi) {
            return h;
        }
        p = p * 6 / 5 + 10;
    }
}

// `hilbert_class_poly` for a discriminant d with the forms of `class_group_forms`, starting at
// precision p. Panics if p < 32.
pub fn hilbert_class_poly_from_precision(
    d: i64,
    forms: &[(i64, i64, i64)],
    mut p: u64,
) -> IntegerPolynomial {
    loop {
        if let Some(h) = hilbert_class_poly_at_precision(d, forms, p, &mut PiCache::default()) {
            return h;
        }
        p = p * 6 / 5 + 10;
    }
}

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

// The factor of the Hilbert class polynomial over the genus field.
//
// Let D = p_1^* ... p_g^* be a fundamental discriminant (with q0 in {-4, 8, -8} counted among the
// p_i^* when D is even), K = Q(sqrt D), H its Hilbert class field and L = K(sqrt(p_1^*), ...,
// sqrt(p_g^*)) the genus field, the fixed field of the subgroup Cl^2 of the class group Cl =
// Gal(H/K); [L : K] = 2^{g-1}. Accordingly
//
//     H_D = prod_{gamma in Cl / Cl^2} F_gamma,
//     F_gamma = prod_{[a] in the coset gamma} (X - j(a)),
//
// where the F_gamma are the conjugates over K of F_0, the factor of the principal genus, whose
// coefficients lie in L. By Artin reciprocity the class [a] acts on sqrt(p_i^*) by the genus
// character chi_i([a]) = (p_i^* / a). Writing a coefficient of F_0 as sum_S kappa_S b_S with b_S =
// prod_{i in S} sqrt(p_i^*) over the subsets S of {1, ..., g-1} and kappa_S in K, the coefficients
// of the conjugates are sum_S chi_gamma(S) kappa_S b_S, so that kappa_S b_S is recovered by a
// character sum over the genera. The kappa_S = u + v sqrt(D) have 2-power denominators.
//
// Modulo a prime n with all chi_i(n) = 1, the square roots of the p_i^* exist and F_0 maps to a
// factor of H_D mod n of degree o = h / 2^{g-1}, whose roots are j-invariants of curves with CM by
// the maximal order of K just as well as those of H_D. Finding a root of F_0 instead of H_D costs a
// fraction 1 / 2^{g-1} of the work.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::integer_polynomial::IntegerPolynomial;
use crate::natural::Natural;
use crate::natural::factorization::ecpp::fixed::{
    complex_div, complex_mul_real, complex_one, real_round_to_integer, real_shr_round, real_sqrt,
};
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::factorization::ecpp::hilbert_class_poly::{
    class_group_forms, height_estimate, product_tree,
};
use crate::natural_polynomial::NaturalPolynomial;
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{DivRound, MulIAssign, Parity, PowerOf2};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::num::modular::traits::{
    DivisibleBy, Mod, ModAdd, ModAddAssign, ModInverse, ModMul, ModMulAssign,
};
use malachite_base::num::number_theory::traits::KroneckerSymbol;
use malachite_base::polynomial::Polynomial;
use malachite_base::rounding_modes::RoundingMode::*;

const GUARD_BITS: u64 = 32;
const MARGIN_BITS: u64 = 32;

// The genus of the form (a, b, c): bit i set if chi_i = -1, where chi_i is evaluated at a value of
// the form coprime to p_i: a, or c if p_i divides a (2 for p_i^* = -4, 8, or -8).
//
// This is equivalent to `_form_genus` from `ecpp/genus_poly.c`, FLINT 3.7.0-dev.
fn form_genus(a: i64, c: i64, pstar: &[i64]) -> usize {
    let mut code = 0;
    for (i, &ps) in pstar.iter().enumerate() {
        let p = ps.abs();
        let modulus = if p == 4 || p == 8 { 2 } else { p };
        let x = if a.divisible_by(modulus) { c } else { a };
        if ps.kronecker_symbol(x) == -1 {
            code.set_bit(u64::exact_from(i));
        }
    }
    code
}

// The coefficients of F_0 mod n at precision p, from the factors F_gamma, or None if some kappa_S
// was not identified.
#[allow(clippy::too_many_arguments)]
fn genus_coefficients(
    fg: &[IntegerPolynomial],
    genus_code: &[usize],
    pstar: &[i64],
    sqrts: &[Natural],
    n: &Natural,
    o: usize,
    p: u64,
) -> Option<NaturalPolynomial> {
    // what depends only on the subset S: b_S at precision p; the scale 2^{g+1} den, den =
    // prod_{i in S} |p_i^*|; and b_S / (2^{g+1} den) modulo n
    struct Subset {
        b_s: GaussianInteger,
        scale: Integer,
        factor: Natural,
    }
    let g = pstar.len();
    let g_u = u64::exact_from(g);
    // numerical square roots: sqrt(p^*) is sqrt(|p^*|) or i sqrt(|p^*|)
    let sqrt_abs: Vec<Integer> = pstar
        .iter()
        .map(|&ps| real_sqrt(&(Integer::from(ps.unsigned_abs()) << p), p))
        .collect();
    let mul_sqrt = |z: &mut GaussianInteger, i: usize| {
        *z = complex_mul_real(z, &sqrt_abs[i], p);
        if pstar[i] < 0 {
            z.mul_i_assign();
        }
    };
    // sqrt(D) = the product of the sqrt(p^*), numerically and (consistently) modulo n
    let mut sqrt_d_num = complex_one(p);
    for i in 0..g {
        mul_sqrt(&mut sqrt_d_num, i);
    }
    let mut sqrt_d_mod = Natural::ONE;
    for s in sqrts {
        sqrt_d_mod.mod_mul_assign(s, n);
    }
    let inv2 = Natural::power_of_2(g_u + 1)
        .mod_op(n)
        .mod_inverse(n)
        .unwrap();
    let subsets: Vec<Subset> = (0..genus_code.len())
        .map(|s_set| {
            let mut b_s = complex_one(p);
            let mut b_s_mod = Natural::ONE;
            let mut den = 1i64;
            for i in 0..g - 1 {
                if s_set.get_bit(u64::exact_from(i)) {
                    mul_sqrt(&mut b_s, i);
                    b_s_mod.mod_mul_assign(&sqrts[i], n);
                    den *= pstar[i].abs();
                }
            }
            let den_inv = Natural::from(den.unsigned_abs())
                .mod_op(n)
                .mod_inverse(n)
                .unwrap();
            Subset {
                b_s,
                scale: Integer::from(den) << (g_u + 1),
                factor: inv2.clone().mod_mul(den_inv, n).mod_mul(b_s_mod, n),
            }
        })
        .collect();
    let n_int = Integer::from(n);
    let mut coefficients = vec![Natural::ZERO; o + 1];
    coefficients[o] = Natural::ONE.mod_op(n);
    for (k, coeff) in coefficients.iter_mut().take(o).enumerate() {
        for (s_set, subset) in subsets.iter().enumerate() {
            // t_S = 2^{-(g-1)} sum_gamma chi_gamma(S) c_{gamma,k}
            let mut t = Integer::ZERO;
            for (gamma, &code) in genus_code.iter().enumerate() {
                let c = &fg[gamma].coefficients_asc()[k];
                if (code & s_set).count_ones().odd() {
                    t -= c;
                } else {
                    t += c;
                }
            }
            t = real_shr_round(&t, g_u - 1);
            // kappa_S = t_S / b_S = (U + V sqrt(D)) / (2^{g+1} den): dividing an algebraic
            // integer by b_S brings in the primes of S
            let kappa = complex_div(
                &GaussianInteger {
                    real: t,
                    imaginary: Integer::ZERO,
                },
                &subset.b_s,
                p,
            );
            let u = kappa.real * &subset.scale;
            let v = (kappa.imaginary << p)
                .div_round(&sqrt_d_num.imaginary, Nearest)
                .0
                * &subset.scale;
            let u = real_round_to_integer(&u, p, MARGIN_BITS)?;
            let v = real_round_to_integer(&v, p, MARGIN_BITS)?;
            // coefficient += b_S (U + V sqrt(D)) / (2^{g+1} den)
            let u_mod = Natural::exact_from(u.mod_op(&n_int));
            let v_mod = Natural::exact_from(v.mod_op(&n_int));
            let term = u_mod.mod_add(v_mod.mod_mul(&sqrt_d_mod, n), n);
            coeff.mod_add_assign(term.mod_mul(&subset.factor, n), n);
        }
    }
    Some(NaturalPolynomial::from_coefficients_asc(coefficients))
}

// The factor F_0 of the Hilbert class polynomial H_D over the genus field, reduced modulo the prime
// n: monic, of degree o = h / 2^{g-1}, and dividing H_D mod n. `pstar` holds the p_i^* (and q0
// when D is even), whose product is D, and `sqrts` their square roots modulo n, which exist since
// all the genus characters of n are 1. Returns None if g < 2 or the coefficients could not be
// identified, in which case the caller falls back to H_D.
//
// The p_i^* must be D's, with product D: other inputs are not detected, and give a meaningless
// result, None, or (when the product is positive) a panic. n must be a prime coprime to 2D (the
// inverses of 2 and of the |p_i^*| modulo n panic otherwise), and the `sqrts` must be square roots
// of the p_i^* modulo n. As with `hilbert_class_poly`, the result is not
// proven: each U and V is accepted when within 2^-32 of an integer.
//
// The cost is dominated by the h evaluations of j, at about the height of the largest genus
// factor, H_D's height / 2^{g-1}, plus 32 + log2(h) + log2(|D|) + g bits; the coefficients take o
// 2^{g-1} complex divisions at that precision and character sums of 2^{g-1} terms.
//
// This is equivalent to `ecpp_class_poly_genus` from `ecpp/genus_poly.c`, FLINT 3.7.0-dev.
// FLINT multiplies the factors of each genus in sequence; here they are multiplied in a product
// tree, which gives the same polynomials up to rounding. FLINT also inverts 2^{g+1} and the
// products of the |p_i^*| without reducing them modulo n, which gives wrong factors (or crashes)
// when one of them is at least n; here they are reduced first, so any prime n works (see
// `pending-bug-reports/flint-ecpp-class-poly-genus-unreduced-inverse.md`). The prover's n are far
// larger than |D|, where the two agree.
#[inline]
pub fn class_poly_genus(
    d: i64,
    pstar: &[i64],
    sqrts: &[Natural],
    n: &Natural,
) -> Option<NaturalPolynomial> {
    class_poly_genus_from_precision(d, pstar, sqrts, n, None)
}

// `class_poly_genus`, with pi and the roots of unity from `pi`, which several computations can
// share.
#[inline]
pub fn class_poly_genus_with_pi_cache(
    d: i64,
    pstar: &[i64],
    sqrts: &[Natural],
    n: &Natural,
    pi: &mut PiCache,
) -> Option<NaturalPolynomial> {
    class_poly_genus_from_precision_with_pi_cache(d, pstar, sqrts, n, None, pi)
}

// `class_poly_genus`, starting at precision p if one is given instead of the estimate. Panics if p
// < 32.
#[inline]
pub fn class_poly_genus_from_precision(
    d: i64,
    pstar: &[i64],
    sqrts: &[Natural],
    n: &Natural,
    p: Option<u64>,
) -> Option<NaturalPolynomial> {
    class_poly_genus_from_precision_with_pi_cache(d, pstar, sqrts, n, p, &mut PiCache::default())
}

// `class_poly_genus_from_precision`, with pi and the roots of unity from `pi`.
pub fn class_poly_genus_from_precision_with_pi_cache(
    d: i64,
    pstar: &[i64],
    sqrts: &[Natural],
    n: &Natural,
    p: Option<u64>,
    pi: &mut PiCache,
) -> Option<NaturalPolynomial> {
    let g = pstar.len();
    if g < 2 {
        return None;
    }
    // the reduced forms with their genera
    let forms = class_group_forms(d);
    let codes: Vec<usize> = forms
        .iter()
        .map(|&(a, _, c)| form_genus(a, c, pstar))
        .collect();
    // the genera that occur (2^{g-1} of them), in order of first appearance
    let ngenus = usize::power_of_2(u64::exact_from(g - 1));
    let mut genus_of: Vec<Option<usize>> = vec![None; usize::power_of_2(u64::exact_from(g))];
    let mut genus_code = Vec::with_capacity(ngenus);
    for &code in &codes {
        if genus_of[code].is_none() {
            if genus_code.len() == ngenus {
                // not reached when the p_i^* are those of D
                fail_on_untested_path("class_poly_genus, more than 2^(g - 1) genera");
                return None;
            }
            genus_of[code] = Some(genus_code.len());
            genus_code.push(code);
        }
    }
    if genus_code.len() != ngenus || genus_of[0] != Some(0) {
        // not reached when the p_i^* are those of D
        fail_on_untested_path("class_poly_genus, fewer than 2^(g - 1) genera");
        return None;
    }
    let mut genus_forms: Vec<Vec<(i64, i64, i64)>> = vec![Vec::new(); ngenus];
    for (form, &code) in forms.iter().zip(codes.iter()) {
        genus_forms[genus_of[code].unwrap()].push(*form);
    }
    // precision from the largest factor height (estimated as for H_D), plus guard bits for fixed
    // point and for the scaling by 2^{g+1} den
    let height = genus_forms
        .iter()
        .map(|gf| height_estimate(d, gf))
        .fold(0.0, f64::max);
    let flint_prec = u64::rounding_from(
        height * 1.01 + 40.0 + 2.0 * f64::from(u32::exact_from(g)),
        Floor,
    )
    .0;
    let mut p = p.unwrap_or(
        flint_prec
            + GUARD_BITS
            + u64::exact_from(forms.len()).significant_bits()
            + d.unsigned_abs().significant_bits()
            + u64::exact_from(g),
    );
    let limit = u64::rounding_from(20.0 * (height + 100.0), Floor).0;
    loop {
        let fg: Vec<IntegerPolynomial> = genus_forms
            .iter()
            .map(|gf| product_tree(gf, d, 0, gf.len(), p, pi))
            .collect();
        let o = usize::exact_from(fg[0].degree().unwrap());
        if fg.iter().any(|f| f.degree() != Some(u64::exact_from(o))) {
            // not reached when the p_i^* are those of D: the genera are cosets of Cl^2
            fail_on_untested_path("class_poly_genus, genera of different sizes");
            return None;
        }
        if let Some(f) = genus_coefficients(&fg, &genus_code, pstar, sqrts, n, o, p) {
            return Some(f);
        }
        // not enough precision: retry, at most a few times
        if p > limit {
            // 20 times the estimated height has never been needed
            fail_on_untested_path("class_poly_genus, precision limit reached");
            return None;
        }
        p = ((p * 3) >> 1) + 50;
    }
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::arithmetic::add::limbs_slice_add_same_length_in_place_left;
use crate::natural::arithmetic::sub::limbs_sub_same_length_in_place_left;
use crate::natural::comparison::cmp::limbs_cmp_same_length;
use crate::natural::modular::mod_pow::LimbsRedc;
use crate::natural_polynomial::NaturalPolynomial;
use crate::natural_polynomial::mod_polynomial::mod_mul_mod_polynomial_precomputed::*;
use crate::platform::Limb;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::ModDivRemPrecomputed;
use malachite_base::slices::{slice_set_zero, slice_test_zero};

// The modulus must have more than this many limbs for `pow_mod_polynomial` to use Montgomery
// arithmetic; below it, the word kernels of the general polynomial arithmetic do as well.
const MONTGOMERY_MIN_LIMBS: u64 = 2;

// a^e modulo f, with coefficients modulo n, by left-to-right binary powering with a precomputed
// inverse of f, in the general polynomial arithmetic.
//
// This is equivalent to `fmpz_mod_poly_powmod_fmpz_binexp_preinv` from
// `fmpz_mod_poly/powmod_fmpz_binexp_preinv.c`, FLINT 3.7.0-dev.
fn pow_mod_polynomial_general(
    a: &NaturalPolynomial,
    e: &Natural,
    f: &NaturalPolynomial,
    n: &Natural,
) -> NaturalPolynomial {
    let data = NaturalPolynomial::precompute_mod_div_rem_data(f, n);
    let mut r = a.clone();
    for i in (0..e.significant_bits() - 1).rev() {
        r = mod_mul_mod_polynomial_precomputed_helper(&r, &r, f, n, &data);
        if e.get_bit(i) {
            r = mod_mul_mod_polynomial_precomputed_helper(&r, a, f, n, &data);
        }
    }
    r
}

// Polynomials modulo a monic f of degree d, with coefficients modulo an odd n of k limbs, in
// Montgomery form: a polynomial is a slice of whole k-limb coefficients, lowest first, each reduced
// modulo n.
//
// A product modulo f is found in accumulators of 2k limbs, one for each coefficient of the product
// of two polynomials of d coefficients. Each holds a sum of products of two coefficients, kept less
// than n B^k, where B is the limb base, so that its Montgomery reduction is less than 2n. The
// coefficients of the product of degree d and above are then reduced, highest first, and each one,
// times n - f_j, is added to the accumulator d - j places below: this is schoolbook division by f,
// on the accumulators. Only the d coefficients that are left are reduced modulo n.
//
// With M the cost of multiplying two coefficients, and R that of a Montgomery reduction, about
// equal to it, a product costs 2 d^2 M + 2 d R, and a square 3 d^2 / 2 M + 2 d R, with no
// allocation.
struct MontgomeryPolynomials<'a> {
    redc: LimbsRedc<'a>,
    k: usize,
    d: usize,
    // The coefficients n - f_j for j < d, or 0 where f_j is 0.
    negated_f: Vec<Limb>,
    accumulators: Vec<Limb>,
    product: Vec<Limb>,
    coefficient: Vec<Limb>,
}

// acc += product, where acc < n B^k is an accumulator and product < n B^k, keeping acc < n B^k.
fn accumulate(acc: &mut [Limb], product: &[Limb], ms: &[Limb]) {
    let carry = limbs_slice_add_same_length_in_place_left(acc, product);
    let acc_hi = &mut acc[ms.len()..];
    // The sum is less than 2 n B^k. Subtracting n B^k only changes the high half; when the sum
    // overflowed, the borrow of the subtraction cancels the carry.
    if carry || limbs_cmp_same_length(acc_hi, ms) != Less {
        limbs_sub_same_length_in_place_left(acc_hi, ms);
    }
}

impl<'a> MontgomeryPolynomials<'a> {
    // f must be monic of degree at least 1 with coefficients reduced modulo n, whose limbs are
    // `ms`, and n must be odd.
    fn new(f: &NaturalPolynomial, ms: &'a [Limb]) -> Self {
        let k = ms.len();
        let d = f.coefficients_asc().len() - 1;
        let redc = LimbsRedc::new(ms);
        let mut negated_f = Vec::with_capacity(d * k);
        for c in &f.coefficients_asc()[..d] {
            let c = encode(&redc, c);
            if slice_test_zero(&c) {
                negated_f.extend_from_slice(&c);
            } else {
                let start = negated_f.len();
                negated_f.extend_from_slice(ms);
                limbs_sub_same_length_in_place_left(&mut negated_f[start..], &c);
            }
        }
        Self {
            redc,
            k,
            d,
            negated_f,
            accumulators: alloc::vec![0; ((d << 1) - 1) * (k << 1)],
            product: alloc::vec![0; k << 1],
            coefficient: alloc::vec![0; k],
        }
    }

    // Reduces the first `len` accumulators modulo f and n, writing d coefficients to `out`.
    fn reduce(&mut self, out: &mut [Limb], len: usize) {
        let (k, d) = (self.k, self.d);
        let two_k = k << 1;
        for i in (d..len).rev() {
            let (lower, upper) = self.accumulators.split_at_mut(i * two_k);
            self.redc.reduce(&mut self.coefficient, &mut upper[..two_k]);
            reduce_once(&mut self.coefficient, self.redc.ms);
            if slice_test_zero(&self.coefficient) {
                continue;
            }
            for (acc, f_j) in lower[(i - d) * two_k..]
                .chunks_exact_mut(two_k)
                .zip(self.negated_f.chunks_exact(k))
            {
                if !slice_test_zero(f_j) {
                    self.redc
                        .mul_unreduced(&mut self.product, &self.coefficient, f_j);
                    accumulate(acc, &self.product, self.redc.ms);
                }
            }
        }
        for (out, acc) in out
            .chunks_exact_mut(k)
            .zip(self.accumulators.chunks_exact_mut(two_k))
            .take(len)
        {
            self.redc.reduce(out, acc);
            reduce_once(out, self.redc.ms);
        }
        slice_set_zero(&mut out[len.min(d) * k..]);
    }

    // out = xs * ys modulo f, where xs and ys are nonempty and have at most d coefficients, and out
    // has d.
    fn mul(&mut self, out: &mut [Limb], xs: &[Limb], ys: &[Limb]) {
        let k = self.k;
        let two_k = k << 1;
        let len = xs.len() / k + ys.len() / k - 1;
        slice_set_zero(&mut self.accumulators[..len * two_k]);
        for (i, x) in xs.chunks_exact(k).enumerate() {
            if slice_test_zero(x) {
                continue;
            }
            for (acc, y) in self.accumulators[i * two_k..]
                .chunks_exact_mut(two_k)
                .zip(ys.chunks_exact(k))
            {
                self.redc.mul_unreduced(&mut self.product, x, y);
                accumulate(acc, &self.product, self.redc.ms);
            }
        }
        self.reduce(out, len);
    }

    // out = xs^2 modulo f, where xs is nonempty and has at most d coefficients, and out has d.
    fn square(&mut self, out: &mut [Limb], xs: &[Limb]) {
        let k = self.k;
        let two_k = k << 1;
        let x_len = xs.len() / k;
        let len = (x_len << 1) - 1;
        slice_set_zero(&mut self.accumulators[..len * two_k]);
        for (i, x) in xs.chunks_exact(k).enumerate() {
            if slice_test_zero(x) {
                continue;
            }
            let (acc, accs) = self.accumulators[(i << 1) * two_k..].split_at_mut(two_k);
            self.redc.square_unreduced(&mut self.product, x);
            accumulate(acc, &self.product, self.redc.ms);
            // each product of two different coefficients counts twice
            for (acc, y) in accs
                .chunks_exact_mut(two_k)
                .zip(xs[(i + 1) * k..].chunks_exact(k))
            {
                self.redc.mul_unreduced(&mut self.product, x, y);
                accumulate(acc, &self.product, self.redc.ms);
                accumulate(acc, &self.product, self.redc.ms);
            }
        }
        self.reduce(out, len);
    }
}

// Reduces x < 2n modulo n.
fn reduce_once(xs: &mut [Limb], ms: &[Limb]) {
    if limbs_cmp_same_length(xs, ms) != Less {
        limbs_sub_same_length_in_place_left(xs, ms);
    }
}

// x, reduced modulo n, in Montgomery form.
fn encode(redc: &LimbsRedc, x: &Natural) -> Vec<Limb> {
    if *x == 0u32 {
        alloc::vec![0; redc.ms.len()]
    } else {
        redc.to_redc(&x.to_limbs_asc())
    }
}

// a^e modulo f, with coefficients modulo the odd n, for a nonzero and reduced modulo f, and e >= 1,
// with the coefficients in Montgomery form.
fn pow_mod_polynomial_montgomery(
    a: &NaturalPolynomial,
    e: &Natural,
    f: &NaturalPolynomial,
    n: &Natural,
) -> NaturalPolynomial {
    let ms = n.to_limbs_asc();
    let k = ms.len();
    let mut ring = MontgomeryPolynomials::new(f, &ms);
    let d = ring.d;
    let mut xs = Vec::with_capacity(a.coefficients_asc().len() * k);
    for c in a.coefficients_asc() {
        xs.extend_from_slice(&encode(&ring.redc, c));
    }
    let mut rs = alloc::vec![0; d * k];
    rs[..xs.len()].copy_from_slice(&xs);
    let mut scratch = alloc::vec![0; d * k];
    for i in (0..e.significant_bits() - 1).rev() {
        ring.square(&mut scratch, &rs);
        core::mem::swap(&mut rs, &mut scratch);
        if e.get_bit(i) {
            ring.mul(&mut scratch, &rs, &xs);
            core::mem::swap(&mut rs, &mut scratch);
        }
    }
    NaturalPolynomial::from_coefficients_asc(
        rs.chunks_exact(k)
            .map(|c| Natural::from_owned_limbs_asc(ring.redc.redc_to_reduced(c)))
            .collect(),
    )
}

// a^e modulo f, with coefficients modulo n, for a reduced modulo f and e >= 1, by left-to-right
// binary powering.
//
// Requires f monic of degree at least 2 (with lower terms reduced modulo n), and e >= 1. With d the
// degree of f, the time is O(log e d^2 M(log n)) when n is odd and has more than 2 limbs, as then
// the powers are multiplied by the schoolbook algorithm, which is the fastest for the degrees that
// the ECPP prover uses (at most a few dozen), and O(log e M(d log n)) otherwise.
//
// This is equivalent to `fmpz_mod_poly_powmod_fmpz_binexp_preinv` from
// `fmpz_mod_poly/powmod_fmpz_binexp_preinv.c`, FLINT 3.7.0-dev.
pub fn pow_mod_polynomial(
    a: &NaturalPolynomial,
    e: &Natural,
    f: &NaturalPolynomial,
    n: &Natural,
) -> NaturalPolynomial {
    if *e == 0u32 {
        NaturalPolynomial::one()
    } else if n.odd() && n.limb_count() > MONTGOMERY_MIN_LIMBS && *a != 0u32 {
        pow_mod_polynomial_montgomery(a, e, f, n)
    } else {
        pow_mod_polynomial_general(a, e, f, n)
    }
}

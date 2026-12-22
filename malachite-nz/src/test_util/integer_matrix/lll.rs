// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::natural::Natural;
use core::cmp::Ordering::*;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{MulAddMul, MulSubMul, NegAssign, PowerOf2};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::comparison::traits::OrdProducts;
use malachite_base::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::Gcd;

// Parameters for demos and tests, chosen by index: the default, the classical delta = 3/4, a delta
// near its lower limit, and parameters near their upper limits.
pub fn lll_params_for_index(i: usize) -> LllParams {
    match i % 4 {
        0 => LllParams::default(),
        1 => LllParams::new(0.75, 0.5),
        2 => LllParams::new(0.3, 0.5),
        _ => LllParams::new(0.999, 0.999),
    }
}

// A precision for the multiprecision L^2 algorithm, chosen by index independently of
// `lll_params_for_index`: low precisions, which often fail, as well as FLINT's first ones.
pub const fn lll_prec_for_index(i: usize) -> u64 {
    match (i >> 2) % 4 {
        0 => 16,
        1 => 32,
        2 => 64,
        _ => 128,
    }
}

// A rational number num / den, with den > 0 and the fraction in lowest terms.
#[derive(Clone)]
struct Fraction {
    num: Integer,
    den: Integer,
}

impl Fraction {
    fn new(num: Integer, den: Integer) -> Self {
        assert_ne!(den, 0u32);
        let g = Integer::from(num.unsigned_abs_ref().gcd(den.unsigned_abs_ref()));
        let (mut num, mut den) = (num / &g, den / g);
        if den < 0u32 {
            num.neg_assign();
            den.neg_assign();
        }
        Self { num, den }
    }

    const fn from_integer(x: Integer) -> Self {
        Self {
            num: x,
            den: Integer::ONE,
        }
    }

    fn from_f64(x: f64) -> Self {
        let (m, e) = x.integer_mantissa_and_exponent();
        let m = Integer::from(m);
        if e >= 0 {
            Self::from_integer(m << u64::exact_from(e))
        } else {
            Self::new(m, Integer::power_of_2(u64::exact_from(-e)))
        }
    }

    fn add(&self, other: &Self) -> Self {
        Self::new(
            (&self.num).mul_add_mul(&other.den, &other.num, &self.den),
            &self.den * &other.den,
        )
    }

    fn sub(&self, other: &Self) -> Self {
        Self::new(
            (&self.num).mul_sub_mul(&other.den, &other.num, &self.den),
            &self.den * &other.den,
        )
    }

    fn mul(&self, other: &Self) -> Self {
        Self::new(&self.num * &other.num, &self.den * &other.den)
    }

    fn div(&self, other: &Self) -> Self {
        Self::new(&self.num * &other.den, &self.den * &other.num)
    }

    fn abs(&self) -> Self {
        Self {
            num: Integer::from(self.num.unsigned_abs_ref()),
            den: self.den.clone(),
        }
    }

    fn le(&self, other: &Self) -> bool {
        Integer::cmp_products(&self.num, &other.den, &other.num, &self.den) != Greater
    }
}

// Whether the rows of `a`, after any leading zero rows, are (delta, eta)-LLL-reduced, computing the
// Gram–Schmidt vectors with rational arithmetic, as in the definition.
pub fn is_lll_reduced_naive(a: &IntegerMatrix, params: LllParams) -> bool {
    let rows: Vec<Vec<Integer>> = (0..a.height())
        .map(|i| a.row_iter(i).cloned().collect())
        .skip_while(|row: &Vec<Integer>| row.iter().all(|x| *x == 0u32))
        .collect();
    let m = rows.len();
    if m <= 1 {
        return true;
    }
    let delta = Fraction::from_f64(params.delta());
    let eta = Fraction::from_f64(params.eta());
    let zero = Fraction::from_integer(Integer::ZERO);
    // The Gram–Schmidt vectors and their squared lengths.
    let mut stars: Vec<Vec<Fraction>> = Vec::with_capacity(m);
    let mut norms: Vec<Fraction> = Vec::with_capacity(m);
    for (i, row) in rows.iter().enumerate() {
        let mut star: Vec<Fraction> = row
            .iter()
            .map(|x| Fraction::from_integer(x.clone()))
            .collect();
        let mut last_mu = zero.clone();
        for j in 0..i {
            if norms[j].num == 0u32 {
                return false;
            }
            let dot = row.iter().zip(&stars[j]).fold(zero.clone(), |s, (x, y)| {
                s.add(&Fraction::from_integer(x.clone()).mul(y))
            });
            let mu = dot.div(&norms[j]);
            if !mu.abs().le(&eta) {
                return false;
            }
            for (s, y) in star.iter_mut().zip(&stars[j]) {
                *s = s.sub(&mu.mul(y));
            }
            last_mu = mu;
        }
        let norm = star.iter().fold(zero.clone(), |s, x| s.add(&x.mul(x)));
        if i != 0
            && !delta
                .sub(&last_mu.mul(&last_mu))
                .mul(&norms[i - 1])
                .le(&norm)
        {
            return false;
        }
        stars.push(star);
        norms.push(norm);
    }
    true
}

// Whether the rows of `a` are reduced with removal, as `IsLllReducedWithRemoval` defines it,
// computing the Gram–Schmidt vectors with rational arithmetic, as in the definition: the first
// `newd` rows, after any leading zero rows, are (delta, eta)-LLL-reduced, every later row has a
// squared Gram–Schmidt length greater than `bound`, and either `newd` is 0 or row `newd - 1` has
// a squared Gram–Schmidt length at most `bound`.
pub fn is_lll_reduced_with_removal_naive(
    a: &IntegerMatrix,
    params: LllParams,
    bound: &Natural,
    newd: u64,
) -> bool {
    let height = a.height();
    if newd > height {
        return false;
    }
    let newd = usize::exact_from(newd);
    let all_rows: Vec<Vec<Integer>> = (0..height)
        .map(|i| a.row_iter(i).cloned().collect())
        .collect();
    let zeros = all_rows
        .iter()
        .take_while(|row| row.iter().all(|x| *x == 0u32))
        .count();
    if newd < zeros {
        return false;
    }
    let rows = &all_rows[zeros..];
    let kept = newd - zeros;
    let delta = Fraction::from_f64(params.delta());
    let eta = Fraction::from_f64(params.eta());
    let zero = Fraction::from_integer(Integer::ZERO);
    let bound = Fraction::from_integer(Integer::from(bound));
    // The Gram–Schmidt vectors, their squared lengths, and the coefficients mu.
    let mut stars: Vec<Vec<Fraction>> = Vec::with_capacity(rows.len());
    let mut norms: Vec<Fraction> = Vec::with_capacity(rows.len());
    let mut mus: Vec<Vec<Fraction>> = Vec::with_capacity(rows.len());
    for row in rows {
        let mut star: Vec<Fraction> = row
            .iter()
            .map(|x| Fraction::from_integer(x.clone()))
            .collect();
        let mut row_mus = Vec::with_capacity(stars.len());
        for (s_j, n_j) in stars.iter().zip(&norms) {
            let mu = if n_j.num == 0u32 {
                zero.clone()
            } else {
                row.iter()
                    .zip(s_j)
                    .fold(zero.clone(), |s, (x, y)| {
                        s.add(&Fraction::from_integer(x.clone()).mul(y))
                    })
                    .div(n_j)
            };
            for (s, y) in star.iter_mut().zip(s_j) {
                *s = s.sub(&mu.mul(y));
            }
            row_mus.push(mu);
        }
        norms.push(star.iter().fold(zero.clone(), |s, x| s.add(&x.mul(x))));
        stars.push(star);
        mus.push(row_mus);
    }
    for i in 0..kept {
        if norms[i].num == 0u32 || mus[i].iter().any(|mu| !mu.abs().le(&eta)) {
            return false;
        }
        if i != 0 {
            let mu = &mus[i][i - 1];
            if !delta.sub(&mu.mul(mu)).mul(&norms[i - 1]).le(&norms[i]) {
                return false;
            }
        }
    }
    norms[kept..].iter().all(|norm| !norm.le(&bound)) && (kept == 0 || norms[kept - 1].le(&bound))
}

// A bound for LLL with removal, chosen by index: 0, or a power of 2 at some fraction of the range
// of the squared lengths of the rows of `a`, or beyond it.
pub fn lll_removal_bound_for_index(i: usize, a: &IntegerMatrix) -> Natural {
    let max_bits = a
        .elements_ref()
        .iter()
        .map(SignificantBits::significant_bits)
        .max()
        .unwrap_or(0);
    let range = (max_bits << 1) + a.width().significant_bits();
    match (i >> 2) % 6 {
        0 => Natural::ZERO,
        k => Natural::power_of_2((range * (u64::exact_from(k) - 1)) >> 2),
    }
}

// A truncation size for ULLL, chosen by index independently of `lll_params_for_index` and
// `lll_prec_for_index`: sizes small enough that ordinary test matrices are truncated, as well as
// FLINT's 250.
pub const fn lll_ulll_new_size_for_index(i: usize) -> u64 {
    match (i >> 4) % 4 {
        0 => 8,
        1 => 16,
        2 => 64,
        _ => 250,
    }
}

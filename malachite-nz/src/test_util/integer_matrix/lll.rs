// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use core::cmp::Ordering::*;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{MulAddMul, MulSubMul, NegAssign, PowerOf2};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::comparison::traits::OrdProducts;
use malachite_base::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use malachite_base::num::linear_algebra::lll::LllParams;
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

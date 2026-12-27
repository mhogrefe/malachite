// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::rounding::beside;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::{Reverse, max};
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// These types are used to compute exact products and powers, or good approximations of them, even
// if the exponents of the parts of the factors are so different that the result has too many bits
// to fit in memory.

// Terms whose bits are separated by more than this number of zeros are kept apart in a
// `SparseReal`. The sum of any number of terms that are smaller by this many bits is still smaller.
const MIN_GAP: u64 = 128;

// How much of a `SparseReal` is kept: at most `terms` terms, each rounded to the nearest number
// with `prec` bits, if this is not `None`.
#[derive(Clone, Copy)]
pub(crate) struct SparseLimits {
    pub(crate) terms: usize,
    pub(crate) prec: Option<u64>,
}

pub(crate) const EXACT: SparseLimits = SparseLimits {
    terms: usize::MAX,
    prec: None,
};

// A real number that is given as a sum of terms, in order of decreasing absolute value, with gaps
// of more than `MIN_GAP` zeros between their bits. If `error_exponent` is e, the error is less than
// 2^e; if it is `None`, the sum is exact.
#[derive(Clone)]
pub(crate) struct SparseReal {
    terms: Vec<BigExponentFloat>,
    error_exponent: Option<Integer>,
}

// An e such that x, which is finite and nonzero, is a multiple of 2^e.
pub(crate) fn lowest_bit(x: &BigExponentFloat) -> Integer {
    x.get_exponent().unwrap() - Integer::from(x.get_prec().unwrap())
}

impl SparseReal {
    // A finite number
    pub(crate) fn new(x: &BigExponentFloat) -> Self {
        Self {
            terms: if *x == 0u32 { vec![] } else { vec![x.clone()] },
            error_exponent: None,
        }
    }

    // The sum of finite numbers whose errors add up to less than 2^`error_exponent`.
    pub(crate) fn from_terms(
        mut terms: Vec<BigExponentFloat>,
        error_exponent: Option<Integer>,
        limits: SparseLimits,
    ) -> Self {
        terms.retain(|x| *x != 0u32);
        terms.sort_by_cached_key(|x| Reverse(x.get_exponent().unwrap().clone()));
        let mut out = Vec::new();
        // The errors from rounding the terms add up to less than 2^`rounding_exponent`, since the
        // error of the first rounded term is at most half of that.
        let mut rounding_exponent: Option<Integer> = None;
        let mut dropped_exponent = None;
        let mut i = 0;
        while i < terms.len() {
            // The bits of the terms from i to j - 1 are at the position `low` or higher, and
            // overlap or almost do. So the sum of these terms doesn't have many more bits than they
            // do.
            let mut low = lowest_bit(&terms[i]);
            let mut j = i + 1;
            while j < terms.len()
                && *terms[j].get_exponent().unwrap() >= &low - Integer::from(MIN_GAP)
            {
                low = low.min(lowest_bit(&terms[j]));
                j += 1;
            }
            let mut sum: BigExponentFloat = terms[i..j].iter().sum();
            if let Some(exponent) = sum.get_exponent() {
                if out.len() == limits.terms
                    || rounding_exponent.as_ref().is_some_and(|e| exponent < e)
                {
                    // This includes the terms after this one.
                    dropped_exponent = Some(exponent + Integer::ONE);
                    break;
                }
                if let Some(prec) = limits.prec {
                    let exponent = exponent.clone();
                    if sum.round_to_prec_assign(prec) != Equal && rounding_exponent.is_none() {
                        rounding_exponent = Some(exponent - Integer::from(prec));
                    }
                }
                out.push(sum);
            }
            i = j;
        }
        // There are three errors.
        Self {
            terms: out,
            error_exponent: max(error_exponent, max(rounding_exponent, dropped_exponent))
                .map(|e| e + Integer::TWO),
        }
    }

    // An e such that the absolute value is less than 2^e, including the error, or `None` if this is
    // 0.
    pub(crate) fn exponent(&self) -> Option<Integer> {
        max(
            self.terms.first().map(|x| x.get_exponent().unwrap()),
            self.error_exponent.as_ref(),
        )
        .map(|e| e + Integer::TWO)
    }

    // An e such that the error of the product, if it is computed from the terms, is less than 2^e.
    fn product_error_exponent(&self, other: &Self) -> Option<Integer> {
        let cross = |x: &Self, y: &Self| Some(x.exponent()? + y.error_exponent.as_ref()?);
        max(cross(self, other), cross(other, self)).map(|e| e + Integer::ONE)
    }

    fn products<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = BigExponentFloat> + 'a {
        other
            .terms
            .iter()
            .flat_map(|y| self.terms.iter().map(move |x| x * y))
    }

    // An additional error of less than 2^e
    pub(crate) fn add_error(&mut self, e: Integer) {
        self.error_exponent = Some(match self.error_exponent.take() {
            Some(f) => max(e, f) + Integer::ONE,
            None => e,
        });
    }

    pub(crate) fn add(&self, other: &Self, limits: SparseLimits) -> Self {
        Self::from_terms(
            self.terms.iter().chain(&other.terms).cloned().collect(),
            max(&self.error_exponent, &other.error_exponent)
                .as_ref()
                .map(|e| e + Integer::ONE),
            limits,
        )
    }

    pub(crate) fn neg(&self) -> Self {
        Self {
            terms: self.terms.iter().map(|x| -x).collect(),
            error_exponent: self.error_exponent.clone(),
        }
    }

    pub(crate) fn mul(&self, other: &Self, limits: SparseLimits) -> Self {
        Self::from_terms(
            self.products(other).collect(),
            self.product_error_exponent(other),
            limits,
        )
    }

    // self * a + b * c, or self * a - b * c if `subtract` is true
    pub(crate) fn mul_add_mul(
        &self,
        a: &Self,
        b: &Self,
        c: &Self,
        subtract: bool,
        limits: SparseLimits,
    ) -> Self {
        let terms = self
            .products(a)
            .chain(b.products(c).map(|x| if subtract { -x } else { x }))
            .collect();
        let error_exponent = max(self.product_error_exponent(a), b.product_error_exponent(c))
            .map(|e| e + Integer::ONE);
        Self::from_terms(terms, error_exponent, limits)
    }

    // A number that rounds to `prec` bits, with any rounding mode, in the same way as every number
    // whose distance from the sum of the terms is less than the error, or `None` if they don't all
    // round in the same way.
    pub(crate) fn unrounded(&self, prec: u64) -> Option<BigExponentFloat> {
        let floor = |error: Option<BigExponentFloat>| {
            sum_helper(self.terms.iter().chain(error.iter()), prec + 1, Floor)
        };
        let (t, o) = if let Some(e) = &self.error_exponent {
            // 2^(e - 1) * 2
            let bound = |sign| BigExponentFloat::from_parts(sign, e + Integer::ONE, Natural::ONE);
            let (low, o_low) = floor(Some(bound(false)));
            let (high, o_high) = floor(Some(bound(true)));
            if low != high || o_low == Equal || o_high == Equal {
                return None;
            }
            (low, Less)
        } else {
            floor(None)
        };
        // No number with `prec` + 1 bits is strictly between t and the numbers in question.
        Some(if o == Equal { t } else { beside(t, true, prec) })
    }

    // Whether this is known to be 0
    pub(crate) const fn is_zero(&self) -> bool {
        self.terms.is_empty() && self.error_exponent.is_none()
    }

    // An approximation with `prec` bits, whose relative error is less than 2^(-`accuracy`), or
    // `None` if the error isn't known to be small enough. `prec` is at least `accuracy` + 2.
    fn approximation(&self, prec: u64, accuracy: u64) -> Option<BigExponentFloat> {
        // The absolute value is greater than 2^(the first exponent - 2).
        let exponent = self.terms.first()?.get_exponent().unwrap();
        if self
            .error_exponent
            .as_ref()
            .is_some_and(|e| *e > exponent - Integer::from(accuracy + 3))
        {
            return None;
        }
        Some(sum_helper(self.terms.iter(), prec, Nearest).0)
    }

    // The sign, or `None` if it isn't known because of the error.
    pub(crate) fn sign(&self) -> Option<Ordering> {
        let Some(first) = self.terms.first() else {
            return self.error_exponent.is_none().then_some(Equal);
        };
        // The sum of the terms is greater than 2^(the first exponent - 2) in absolute value.
        if self
            .error_exponent
            .as_ref()
            .is_some_and(|e| *e > first.get_exponent().unwrap() - Integer::TWO)
        {
            None
        } else {
            first.partial_cmp(&0u32)
        }
    }

    // A number that rounds to `prec` bits, with any rounding mode, in the same way as self / other,
    // or `None` if it can't be found because of the errors. `other` is positive.
    //
    // Let q be an approximation of the quotient with a relative error of less than 2^(-`prec` - 3),
    // and t the nearest number to q with `prec` + 1 bits. If two such numbers next to each other
    // are 1 unit apart, t is at most 1/2 away from q, which is at most 1/4 away from the quotient.
    // So no other number with `prec` + 1 bits is between t and the quotient, and the sign of self -
    // t * other tells on which side of t the quotient is.
    pub(crate) fn unrounded_quotient(
        &self,
        other: &Self,
        prec: u64,
        limits: SparseLimits,
    ) -> Option<BigExponentFloat> {
        let approximation = |x: &Self| x.approximation(prec + 7, prec + 5);
        let t = approximation(self)?
            .div_prec(approximation(other)?, prec + 7)
            .0
            .round_to_prec(prec + 1)
            .0;
        let one = Self::new(&BigExponentFloat::ONE);
        let o = self
            .mul_add_mul(&one, &Self::new(&t), other, true, limits)
            .sign()?;
        Some(if o == Equal {
            t
        } else {
            beside(t, o == Greater, prec)
        })
    }
}

// A complex number whose parts are `SparseReal`s.
#[derive(Clone)]
pub(crate) struct SparseComplex {
    pub(crate) real: SparseReal,
    pub(crate) imaginary: SparseReal,
}

impl SparseComplex {
    // A finite number
    pub(crate) fn new(x: &ComplexBigExponentFloat) -> Self {
        Self {
            real: SparseReal::new(&x.real),
            imaginary: SparseReal::new(&x.imaginary),
        }
    }

    // The sums of the terms of the parts, rounded to the nearest numbers with `prec` bits
    pub(crate) fn approximation(&self, prec: u64) -> ComplexBigExponentFloat {
        let part = |x: &SparseReal| sum_helper(x.terms.iter(), prec, Nearest).0;
        ComplexBigExponentFloat {
            real: part(&self.real),
            imaginary: part(&self.imaginary),
        }
    }

    pub(crate) fn mul(&self, other: &Self, limits: SparseLimits) -> Self {
        let [a, b, c, d] = [&self.real, &self.imaginary, &other.real, &other.imaginary];
        Self {
            real: a.mul_add_mul(c, b, d, true, limits),
            imaginary: a.mul_add_mul(d, b, c, false, limits),
        }
    }

    pub(crate) fn conjugate(self) -> Self {
        Self {
            imaginary: self.imaginary.neg(),
            real: self.real,
        }
    }

    pub(crate) fn abs_squared(&self, limits: SparseLimits) -> SparseReal {
        let (a, b) = (&self.real, &self.imaginary);
        a.mul_add_mul(a, b, b, false, limits)
    }
}

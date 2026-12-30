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
        // The sum of n errors that are less than 2^e is less than 2^(e + n - 1), if n <= 3.
        let errors = [error_exponent, rounding_exponent, dropped_exponent];
        let count = errors.iter().flatten().count();
        Self {
            terms: out,
            error_exponent: errors
                .into_iter()
                .flatten()
                .max()
                .map(|e| e + Integer::from(count - 1)),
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

    pub(crate) fn sub(&self, other: &Self, limits: SparseLimits) -> Self {
        self.add(&other.neg(), limits)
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

    // The exponent of the first term
    pub(crate) fn leading_exponent(&self) -> Option<&Integer> {
        self.terms.first().map(|x| x.get_exponent().unwrap())
    }

    pub(crate) const fn error_exponent(&self) -> Option<&Integer> {
        self.error_exponent.as_ref()
    }

    // self / 2
    pub(crate) fn half(self) -> Self {
        Self {
            terms: self.terms.into_iter().map(|x| x >> 1u32).collect(),
            error_exponent: self.error_exponent.map(|e| e - Integer::ONE),
        }
    }

    // The sum of the terms, rounded to `prec` bits, and an e such that the error, including that of
    // the rounding, is less than 2^e, or `None` if there is no error
    pub(crate) fn rounded(&self, prec: u64) -> (BigExponentFloat, Option<Integer>) {
        let (x, o) = sum_helper(self.terms.iter(), prec, Nearest);
        let rounding_exponent = if o == Equal {
            None
        } else {
            Some(x.get_exponent().unwrap() - Integer::from(prec))
        };
        let e =
            max(self.error_exponent.as_ref(), rounding_exponent.as_ref()).map(|e| e + Integer::ONE);
        (x, e)
    }

    // The same number, given as a single term with `prec` bits. Unlike `SparseLimits` with one
    // term, this doesn't make the error greater if there are gaps between the bits of the sum: the
    // relative error of the rounding always depends on `prec`.
    pub(crate) fn single_term(&self, prec: u64) -> Self {
        let (x, error_exponent) = self.rounded(prec);
        Self {
            terms: if x == 0u32 { vec![] } else { vec![x] },
            error_exponent,
        }
    }

    // The square root, computed with a precision of `prec` bits, or `None` if this isn't known to
    // be positive with some accuracy.
    pub(crate) fn sqrt(&self, prec: u64) -> Option<Self> {
        let (x, e) = self.rounded(prec);
        if x <= 0u32
            || e.as_ref()
                .is_some_and(|e| *e > x.get_exponent().unwrap() - Integer::TWO)
        {
            return None;
        }
        let r = x.sqrt_prec(prec).0;
        let r_exponent = r.get_exponent().unwrap();
        // If the error of x is less than 2^e, that of the root is less than 2^e / sqrt(x), and 1 /
        // sqrt(x) <= 2^(2 - r_exponent).
        let mut root = Self {
            error_exponent: Some(r_exponent - Integer::from(prec)),
            terms: vec![],
        };
        if let Some(e) = e {
            root.add_error(e - r_exponent + Integer::TWO);
        }
        root.terms.push(r);
        Some(root)
    }

    // self / other, computed with a precision of `prec` bits, or `None` if `other` isn't known to
    // be nonzero with some accuracy.
    pub(crate) fn div(&self, other: &Self, prec: u64) -> Option<Self> {
        let (y, y_error) = other.rounded(prec);
        let y_exponent = y.get_exponent()?;
        if y_error
            .as_ref()
            .is_some_and(|e| *e > y_exponent - const { Integer::const_from_unsigned(3) })
        {
            return None;
        }
        if self.is_zero() {
            return Some(self.clone());
        }
        let (x, x_error) = self.rounded(prec);
        // The absolute value of `other`, and that of y, are greater than 2^(y_exponent - 2). If the
        // errors of x and y are less than d and e, that of the quotient x / y is less than (d + |x
        // / y|e) / |other|.
        let shift = Integer::TWO - y_exponent;
        let q = x.div_prec_ref_ref(&y, prec).0;
        let mut quotient = Self {
            error_exponent: x_error.map(|e| e + &shift),
            terms: vec![],
        };
        if let Some(q_exponent) = q.get_exponent() {
            quotient.add_error(q_exponent - Integer::from(prec));
            if let Some(e) = y_error {
                quotient.add_error(q_exponent + e + shift);
            }
            quotient.terms.push(q);
        }
        Some(quotient)
    }

    // The natural logarithm, computed with a precision of `prec` bits, or `None` if this isn't
    // known to be positive with some accuracy.
    pub(crate) fn ln(&self, prec: u64) -> Option<Self> {
        let (x, e) = self.rounded(prec);
        if x <= 0u32 {
            return None;
        }
        // If the error of x is less than 2^e, and at most x / 4, that of the logarithm is less than
        // 4 / 3 * 2^e / x, and 1 / x <= 2^(1 - x_exponent).
        let x_exponent = x.get_exponent().unwrap().clone();
        if e.as_ref()
            .is_some_and(|e| *e > &x_exponent - const { Integer::const_from_unsigned(3) })
        {
            return None;
        }
        let ln = x.ln_prec(prec).0;
        let mut out = Self {
            error_exponent: e.map(|e| e - x_exponent + Integer::TWO),
            terms: vec![],
        };
        if let Some(e) = ln.get_exponent() {
            out.add_error(e - Integer::from(prec));
            out.terms.push(ln);
        }
        Some(out)
    }

    // The sine and cosine, computed with a precision of `prec` bits
    pub(crate) fn sin_cos(&self, prec: u64) -> (Self, Self) {
        let (x, e) = self.rounded(prec);
        let (s, c, _, _) = x.sin_cos_prec(prec);
        // The derivatives of the sine and cosine are at most 1.
        let with_errors = |y: BigExponentFloat| {
            let mut out = Self {
                error_exponent: e.clone(),
                terms: vec![],
            };
            if let Some(f) = y.get_exponent() {
                out.add_error(f - Integer::from(prec));
                out.terms.push(y);
            }
            out
        };
        (with_errors(s), with_errors(c))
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

// If x and y are the results of `SparseReal::unrounded_quotient` for the ends of an interval, and
// they are equal, every number in the interval rounds in the same way as they do.
pub(crate) fn common_value([x, y]: [Option<BigExponentFloat>; 2]) -> Option<BigExponentFloat> {
    if x == y { x } else { None }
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

    pub(crate) const fn zero() -> Self {
        const ZERO: SparseReal = SparseReal {
            terms: Vec::new(),
            error_exponent: None,
        };
        Self {
            real: ZERO,
            imaginary: ZERO,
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

    pub(crate) fn add(&self, other: &Self, limits: SparseLimits) -> Self {
        Self {
            real: self.real.add(&other.real, limits),
            imaginary: self.imaginary.add(&other.imaginary, limits),
        }
    }

    pub(crate) fn neg(&self) -> Self {
        Self {
            real: self.real.neg(),
            imaginary: self.imaginary.neg(),
        }
    }

    // self / 2
    pub(crate) fn half(self) -> Self {
        Self {
            real: self.real.half(),
            imaginary: self.imaginary.half(),
        }
    }

    // The same number, whose parts are given as single terms with `prec` bits
    pub(crate) fn single_terms(&self, prec: u64) -> Self {
        Self {
            real: self.real.single_term(prec),
            imaginary: self.imaginary.single_term(prec),
        }
    }

    // self / other, computed with a precision of `prec` bits, or `None` if `other` isn't known to
    // be nonzero with some accuracy.
    pub(crate) fn div(&self, other: &Self, prec: u64) -> Option<Self> {
        let numerator = self.mul(&other.clone().conjugate(), EXACT);
        let denominator = other.abs_squared(EXACT);
        Some(Self {
            real: numerator.real.div(&denominator, prec)?,
            imaginary: numerator.imaginary.div(&denominator, prec)?,
        })
    }

    // One of the square roots, computed with a precision of `prec` bits, or `None` if this isn't
    // known to be nonzero with some accuracy.
    //
    // If this is a + bi, and c = sqrt((|a + bi| + |a|) / 2), a square root is c + bi / (2c) if a >=
    // 0, and b / (2c) + ci if a <= 0.
    pub(crate) fn sqrt(&self, prec: u64) -> Option<Self> {
        let (a, b) = (&self.real, &self.imaginary);
        let is_negative = a.terms.first().is_some_and(|x| *x < 0u32);
        let abs = self.abs_squared(EXACT).sqrt(prec)?;
        let abs_a = if is_negative { a.neg() } else { a.clone() };
        let c = abs.add(&abs_a, EXACT).half().sqrt(prec)?;
        let other = b.clone().half().div(&c, prec)?;
        Some(if is_negative {
            Self {
                real: other,
                imaginary: c,
            }
        } else {
            Self {
                real: c,
                imaginary: other,
            }
        })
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

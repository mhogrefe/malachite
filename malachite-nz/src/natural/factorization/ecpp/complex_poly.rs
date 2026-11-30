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

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::integer_polynomial::IntegerPolynomial;
use crate::natural::factorization::ecpp::fixed::{real_div, real_round_to_integer, real_shr_round};
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::polynomial::Polynomial;

// The coefficients of the polynomials are accepted as integers when within 2^-MARGIN_BITS of one.
pub const MARGIN_BITS: u64 = 32;

// A polynomial with complex fixed-point coefficients at a precision p: the coefficient of x^i is
// (re_i + im_i i) / 2^p.
#[derive(Clone, Debug, Default)]
pub struct ComplexPolynomial {
    pub re: IntegerPolynomial,
    pub im: IntegerPolynomial,
}

impl ComplexPolynomial {
    // The constant polynomial c.
    pub fn constant(c: &GaussianInteger) -> Self {
        Self {
            re: IntegerPolynomial::from_coefficients_asc(Vec::from([c.real.clone()])),
            im: IntegerPolynomial::from_coefficients_asc(Vec::from([c.imaginary.clone()])),
        }
    }

    // The polynomial x - y, at precision p.
    pub fn x_minus(y: &GaussianInteger, p: u64) -> Self {
        Self {
            re: IntegerPolynomial::from_coefficients_asc(Vec::from([
                -&y.real,
                Integer::power_of_2(p),
            ])),
            im: IntegerPolynomial::from_coefficients_asc(Vec::from([-&y.imaginary])),
        }
    }

    // The number of coefficients, up to the last nonzero one.
    #[inline]
    pub fn coefficient_count(&self) -> u64 {
        self.re.len().max(self.im.len())
    }

    // The coefficient of x^i.
    pub fn coefficient(&self, i: u64) -> GaussianInteger {
        GaussianInteger {
            real: self.re.coefficient(i).clone(),
            imaginary: self.im.coefficient(i).clone(),
        }
    }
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

// x + y.
pub fn complex_poly_add(x: &ComplexPolynomial, y: &ComplexPolynomial) -> ComplexPolynomial {
    ComplexPolynomial {
        re: &x.re + &y.re,
        im: &x.im + &y.im,
    }
}

// x y at precision p, with three real polynomial products.
//
// With n the larger number of coefficients and w the size of the largest one, the time is O(M(n (w
// + log n))) for the three products (Kronecker substitution) and O(n w) for the rounding; the
// memory is O(n w).
pub fn complex_poly_mul(x: &ComplexPolynomial, y: &ComplexPolynomial, p: u64) -> ComplexPolynomial {
    let rr = &x.re * &y.re;
    let ii = &x.im * &y.im;
    let ss = (&x.re + &x.im) * (&y.re + &y.im);
    let im = ss - &rr - &ii;
    ComplexPolynomial {
        re: poly_shr_round(rr - ii, p),
        im: poly_shr_round(im, p),
    }
}

// prod (x - y_k) over the ys, at precision p, by a product tree.
// With no ys, the result is 1.
//
// With k ys, and w the size of the coefficients of the product, the time is O(M(k w) log k) and the
// memory O(k w).
pub fn complex_poly_product_roots(ys: &[GaussianInteger], p: u64) -> ComplexPolynomial {
    match ys.len() {
        0 => ComplexPolynomial::constant(&GaussianInteger {
            real: Integer::power_of_2(p),
            imaginary: Integer::ZERO,
        }),
        1 => ComplexPolynomial::x_minus(&ys[0], p),
        n => {
            let mid = n >> 1;
            complex_poly_mul(
                &complex_poly_product_roots(&ys[..mid], p),
                &complex_poly_product_roots(&ys[mid..], p),
                p,
            )
        }
    }
}

// f rounded to a polynomial with integer coefficients, or None if a coefficient is not within
// 2^-MARGIN_BITS of an integer.
//
// Panics if p < MARGIN_BITS. The time is O(n w), with n the number of coefficients and w the size
// of the largest one.
//
// This is equivalent to `_acb_poly_get_fmpz_poly` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn complex_poly_round_to_integer(f: &ComplexPolynomial, p: u64) -> Option<IntegerPolynomial> {
    assert!(p >= MARGIN_BITS);
    let mut coefficients = Vec::new();
    for i in 0..f.coefficient_count() {
        // the imaginary part is within 2^-MARGIN_BITS of 0
        if f.im.coefficient(i).unsigned_abs_ref().significant_bits() > p - MARGIN_BITS {
            return None;
        }
        coefficients.push(real_round_to_integer(f.re.coefficient(i), p, MARGIN_BITS)?);
    }
    Some(IntegerPolynomial::from_coefficients_asc(coefficients))
}

// f, with coefficients (u_i + v_i sqrt(d)) / 2 in the ring of integers of Q(sqrt(d)), d < 0,
// rounded to the integer polynomials u and v; or None if a coefficient is not identified.
// `sqrt_abs_d` is sqrt(|d|) at precision p.
//
// Panics if p < MARGIN_BITS or `sqrt_abs_d` is 0, when f has a coefficient. The time is O(n M(w)),
// with n the number of coefficients and w the size of the largest one, for the divisions by
// sqrt(|d|).
//
// This is equivalent to `_acb_poly_get_K_poly` from `ecpp/tower.c`, FLINT 3.7.0-dev.
pub fn complex_poly_round_to_k(
    f: &ComplexPolynomial,
    sqrt_abs_d: &Integer,
    p: u64,
) -> Option<(IntegerPolynomial, IntegerPolynomial)> {
    let mut us = Vec::new();
    let mut vs = Vec::new();
    for i in 0..f.coefficient_count() {
        us.push(real_round_to_integer(
            &(f.re.coefficient(i) << 1u32),
            p,
            MARGIN_BITS,
        )?);
        let v = real_div(f.im.coefficient(i), sqrt_abs_d, p);
        vs.push(real_round_to_integer(&(v << 1u32), p, MARGIN_BITS)?);
    }
    Some((
        IntegerPolynomial::from_coefficients_asc(us),
        IntegerPolynomial::from_coefficients_asc(vs),
    ))
}

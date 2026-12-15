// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2013 Sebastian Pancratz
//
//      Copyright © 2015 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer::Integer;
use crate::integer_matrix::IntegerMatrix;
use crate::integer_matrix::arithmetic::mul::multi_mod::next_prime;
use crate::integer_matrix::modular::crt::balanced_crt_elements;
use crate::integer_polynomial::IntegerPolynomial;
use crate::integer_vector::IntegerVector;
use crate::natural::{LIMB_HIGH_BIT, Natural};
use alloc::vec;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::{AddMulAssign, CeilingSqrt, SqrtRem, Square};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::polynomial::Polynomial;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_base::unsigned_matrix::linear_algebra::mod_minimal_polynomial::mod_minpoly_with_gens;

// The minimal polynomial of a 0 by 0 or 1 by 1 matrix.
//
// This is equivalent to `_fmpz_mat_minpoly_small` from `fmpz_mat/minpoly_modular.c`, FLINT
// 3.7.0-dev.
fn minpoly_small(a: &IntegerMatrix) -> Vec<Integer> {
    if a.height == 0 {
        vec![Integer::ONE]
    } else {
        vec![-&a.elements[0], Integer::ONE]
    }
}

// A bound on the spectral radius of $B = |A|^T|A|$, where $A$ is the n by n matrix `a`, from the
// ovals of Cassini: every eigenvalue of $B$ lies in an oval $|z - b_{ii}||z - b_{jj}| \leq r_i r_j$
// with $i \neq j$, where $r_i$ is the sum of the off-diagonal elements of row $i$ of $B$, so the
// spectral radius of $B$ is at most $\max_i b_{ii} + \sqrt{r r'}$, where $r$ and $r'$ are the two
// largest $r_i$.
//
// This is equivalent to `_fmpz_mat_bound_ovals_of_cassini` from `fmpz_mat/minpoly_modular.c`, FLINT
// 3.7.0-dev, except that FLINT computes $b_{ii}$ as $\sum_{j=1}^{n-1} a_{ij}^2$, which is neither
// the diagonal of $B$ nor a bound for it; for the matrix with 2^100 in its upper left corner and
// zeros elsewhere, FLINT's bound is 1, and its minimal polynomial is wrong.
fn bound_ovals_of_cassini(a: &IntegerMatrix) -> Natural {
    let n = a.height;
    let xs = &a.elements;
    // |A| [1, 1, ..., 1]^T
    let v1: Vec<Natural> = (0..n)
        .map(|i| {
            xs[i * n..(i + 1) * n]
                .iter()
                .map(Integer::unsigned_abs_ref)
                .sum()
        })
        .collect();
    // |A|^T |A| [1, 1, ..., 1]^T
    let v2: Vec<Natural> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| xs[j * n + i].unsigned_abs_ref() * &v1[j])
                .sum()
        })
        .collect();
    let mut q = Natural::ZERO;
    let mut r1 = Natural::ZERO;
    let mut r2 = Natural::ZERO;
    for i in 0..n {
        // b_ii
        let mut t: Natural = (0..n)
            .map(|j| xs[j * n + i].unsigned_abs_ref().square())
            .sum();
        if t > q {
            q.clone_from(&t);
        }
        // r_i
        t = &v2[i] - t;
        if t > r2 {
            core::mem::swap(&mut t, &mut r2);
            if r2 > r1 {
                core::mem::swap(&mut r2, &mut r1);
            }
        }
    }
    let (mut b, rem) = (r1 * r2).sqrt_rem();
    if rem != 0u32 {
        b += Natural::ONE;
    }
    b + q
}

// log_2(x 2^exp)
fn log_2_e(x: f64, exp: i64) -> f64 {
    libm::log(x) * core::f64::consts::LOG2_E + exp as f64
}

// A bound on the number of bits of the coefficients of the minimal polynomial of the n by n matrix
// `a`, for n at least 2. If the spectral radius is at most $b$, the coefficients of the minimal
// polynomial of degree $d$ have at most $\lceil d\log_2 b \rceil$ bits if $d \leq b$, and otherwise
// at most $\min(\lceil (d/2)\log_2(bd) \rceil, \lceil d\log_2(2b) \rceil)$; see Lemma 3.1 in Dumas,
// "Bounds on the coefficients of the characteristic and minimal polynomials", 2007.
//
// This is equivalent to `_fmpz_mat_minpoly_bound_bits` from `fmpz_mat/minpoly_modular.c`, FLINT
// 3.7.0-dev, except for the square root in the bound on the spectral radius.
fn minpoly_bound_bits(a: &IntegerMatrix) -> u64 {
    let n = a.height;
    // The spectral radius of A is at most the square root of that of A^T A, which is at most that
    // of |A|^T |A|, since the absolute values of the elements of A^T A are at most those of |A|^T
    // |A|. FLINT uses the bound for |A|^T |A| itself, which has about twice as many bits.
    let mut b = bound_ovals_of_cassini(a).ceiling_sqrt();
    if b == 0u32 {
        b = Natural::ONE;
    }
    // FLINT's fmpz_get_d_2exp: b = bb 2^exp with 1/2 <= bb < 1, bb rounded down
    let (mantissa, exponent, _) = b.sci_mantissa_and_exponent_round::<f64>(Floor).unwrap();
    let bb = mantissa / 2.0;
    let exp = i64::exact_from(exponent) + 1;
    let nf = n as f64;
    let b1 = if b >= u64::exact_from(n) {
        log_2_e(bb, exp)
    } else {
        let b1 = log_2_e(bb * nf, exp) * 0.5;
        let b2 = log_2_e(bb * 2.0, exp);
        b1.min(b2)
    };
    libm::ceil(nf * b1 * (1.0 + 1e-10)) as u64
}

// Whether f(A) e_i = 0, where f has coefficients `f`, from the constant coefficient up.
fn annihilates_basis_vector(a: &IntegerMatrix, f: &[Integer], i: usize) -> bool {
    let n = a.height;
    // A^j e_i
    let mut power = IntegerVector {
        elements: vec![Integer::ZERO; n],
    };
    power.elements[i] = Integer::ONE;
    let mut sum = vec![Integer::ZERO; n];
    let (last, rest) = f.split_last().unwrap();
    for c in rest {
        for (y, x) in sum.iter_mut().zip(&power.elements) {
            y.add_mul_assign(c, x);
        }
        power = a * &power;
    }
    sum.iter_mut().zip(&power.elements).all(|(y, x)| {
        y.add_mul_assign(last, x);
        *y == 0u32
    })
}

// The coefficients of the minimal polynomial of the square matrix `a`, from the constant
// coefficient up, computed modulo word-sized primes and recovered by the Chinese remainder theorem.
// The process stops when the product of the primes exceeds twice a bound on the coefficients, or
// earlier, when the recovered polynomial stops changing and annihilates every vector used to
// generate the minimal polynomials modulo the primes.
//
// This is equivalent to `_fmpz_mat_minpoly_modular` from `fmpz_mat/minpoly_modular.c`, FLINT
// 3.7.0-dev, with two fixes besides the one to the bound. FLINT leaves the length of the polynomial
// from the earlier primes at 0 instead of recording it from the first prime, so a prime modulo
// which the degree drops is never detected; and when the last prime is skipped for this reason,
// FLINT returns the length from that prime.
fn minpoly_modular(a: &IntegerMatrix) -> Vec<Integer> {
    let n = a.height;
    if n < 2 {
        return minpoly_small(a);
    }
    if a.elements.iter().all(|x| *x == 0u32) {
        return vec![Integer::ZERO, Integer::ONE];
    }
    // Allow for signs
    let bound = minpoly_bound_bits(a) + 1;
    let mut p = LIMB_HIGH_BIT;
    // The basis vectors starting the Krylov sequences modulo the current prime, and modulo all the
    // primes combined so far.
    let mut flags = vec![false; n << 1];
    let (generators, all_generators) = flags.split_at_mut(n);
    let mut rop = vec![Integer::ZERO; n + 1];
    // The coefficients after the previous prime
    let mut rold: Vec<Integer> = Vec::with_capacity(n + 1);
    let mut m = Natural::ONE;
    let mut oldlen = 0;
    while m.significant_bits() <= bound {
        p = next_prime(p);
        let a_mod = a.multi_mod(&[p]).pop().unwrap();
        generators.fill(false);
        let mut poly = mod_minpoly_with_gens(a_mod.elements_ref(), n, p, Some(&mut *generators));
        let len = poly.len();
        if len > oldlen {
            if oldlen != 0 {
                // All previous primes were bad; discard them
                m = Natural::ONE;
                rop.fill(Integer::ZERO);
                all_generators.fill(false);
            }
            oldlen = len;
        } else if len < oldlen {
            // This prime was bad; skip it
            continue;
        }
        for (q, &g) in all_generators.iter_mut().zip(generators.iter()) {
            *q |= g;
        }
        poly.resize(n + 1, 0);
        rop = balanced_crt_elements(rop.into_iter(), &m, &poly, p).unwrap();
        m *= Natural::from(p);
        // Check whether the coefficients have stabilized
        let stabilized = rold.len() == len && rop[..len] == rold[..];
        rold.clear();
        rold.extend_from_slice(&rop[..len]);
        // If f(A)v = 0 for all generators v, we are done
        if stabilized
            && all_generators
                .iter()
                .enumerate()
                .all(|(i, &g)| !g || annihilates_basis_vector(a, &rop[..len], i))
        {
            break;
        }
    }
    rop.truncate(oldlen);
    rop
}

impl MinimalPolynomial for IntegerMatrix {
    type Output = IntegerPolynomial;

    /// Computes the minimal polynomial of a square [`IntegerMatrix`], taking it by value.
    ///
    /// The minimal polynomial of an $n \times n$ matrix $A$ is the monic polynomial of least degree
    /// that annihilates $A$. Every polynomial $p$ with $p(A) = 0$ is a multiple of it, so it
    /// divides the characteristic polynomial and has degree at most $n$; that of the $0 \times 0$
    /// matrix is 1.
    ///
    /// $$
    /// f(A) = \mu_A, \quad \text{where } \mu_A(A) = 0 \text{ and } \mu_A \mid p \text{ whenever }
    /// p(A) = 0.
    /// $$
    ///
    /// The polynomial is computed modulo word-sized primes, each with the Krylov method: the
    /// sequences $e_i, Ae_i, A^2e_i, \ldots$ of standard basis vectors are reduced until they
    /// become dependent, and the least common multiple of the minimal polynomials of the vectors is
    /// that of $A$. The results are combined with the Chinese remainder theorem until the product
    /// of the primes exceeds twice a bound on the coefficients, from a bound on the spectral radius
    /// of $A$ by the ovals of Cassini and Lemma 3.1 of Dumas, "Bounds on the coefficients of the
    /// characteristic and minimal polynomials"; or earlier, once the combined polynomial stops
    /// changing and annihilates each basis vector used as a starting point. A prime modulo which
    /// the degree drops is skipped, and the earlier primes are discarded if a later prime gives a
    /// larger degree.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^3 m^2 + n^5 (m + \log n) \log (nm) \log\log (nm))$
    ///
    /// $M(n, m) = O(n^2 (m + \log n))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $m$ is
    /// the largest number of significant bits of its elements: the coefficients have $O(n(m + \log
    /// n))$ bits, so that many primes are needed, each costing $O(n^2 m + n^3)$; the final check
    /// multiplies the matrix by $O(n^2)$ vectors whose elements have $O(n(m + \log n))$ bits.
    ///
    /// # Panics
    /// Panics if the matrix is not square.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let a = IntegerMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x^2-4*x+4");
    ///
    /// let a = IntegerMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x-3");
    ///
    /// let a = IntegerMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x^3-1");
    ///
    /// let a = IntegerMatrix::from_str("[]_{0,0}").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "1");
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_minpoly` from `fmpz_mat.h`, FLINT 3.7.0-dev, which calls
    /// `_fmpz_mat_minpoly_modular` from `fmpz_mat/minpoly_modular.c`, except for the bound on the
    /// coefficients and the handling of primes modulo which the degree drops.
    #[inline]
    fn minimal_polynomial(self) -> IntegerPolynomial {
        (&self).minimal_polynomial()
    }
}

impl MinimalPolynomial for &IntegerMatrix {
    type Output = IntegerPolynomial;

    /// Computes the minimal polynomial of a square [`IntegerMatrix`], taking it by reference.
    ///
    /// The minimal polynomial of an $n \times n$ matrix $A$ is the monic polynomial of least degree
    /// that annihilates $A$. Every polynomial $p$ with $p(A) = 0$ is a multiple of it, so it
    /// divides the characteristic polynomial and has degree at most $n$; that of the $0 \times 0$
    /// matrix is 1.
    ///
    /// $$
    /// f(A) = \mu_A, \quad \text{where } \mu_A(A) = 0 \text{ and } \mu_A \mid p \text{ whenever }
    /// p(A) = 0.
    /// $$
    ///
    /// The polynomial is computed modulo word-sized primes, each with the Krylov method: the
    /// sequences $e_i, Ae_i, A^2e_i, \ldots$ of standard basis vectors are reduced until they
    /// become dependent, and the least common multiple of the minimal polynomials of the vectors is
    /// that of $A$. The results are combined with the Chinese remainder theorem until the product
    /// of the primes exceeds twice a bound on the coefficients, from a bound on the spectral radius
    /// of $A$ by the ovals of Cassini and Lemma 3.1 of Dumas, "Bounds on the coefficients of the
    /// characteristic and minimal polynomials"; or earlier, once the combined polynomial stops
    /// changing and annihilates each basis vector used as a starting point. A prime modulo which
    /// the degree drops is skipped, and the earlier primes are discarded if a later prime gives a
    /// larger degree.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^3 m^2 + n^5 (m + \log n) \log (nm) \log\log (nm))$
    ///
    /// $M(n, m) = O(n^2 (m + \log n))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $m$ is
    /// the largest number of significant bits of its elements: the coefficients have $O(n(m + \log
    /// n))$ bits, so that many primes are needed, each costing $O(n^2 m + n^3)$; the final check
    /// multiplies the matrix by $O(n^2)$ vectors whose elements have $O(n(m + \log n))$ bits.
    ///
    /// # Panics
    /// Panics if the matrix is not square.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
    /// use malachite_nz::integer_matrix::IntegerMatrix;
    ///
    /// let a = IntegerMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x^2-4*x+4");
    ///
    /// let a = IntegerMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x-3");
    ///
    /// let a = IntegerMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x^3-1");
    ///
    /// let a = IntegerMatrix::from_str("[]_{0,0}").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "1");
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_minpoly` from `fmpz_mat.h`, FLINT 3.7.0-dev, which calls
    /// `_fmpz_mat_minpoly_modular` from `fmpz_mat/minpoly_modular.c`, except for the bound on the
    /// coefficients and the handling of primes modulo which the degree drops.
    fn minimal_polynomial(self) -> IntegerPolynomial {
        assert_eq!(self.height, self.width, "the matrix must be square");
        IntegerPolynomial::from_coefficients_asc(minpoly_modular(self))
    }
}

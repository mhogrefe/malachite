// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::integer_matrix::IntegerMatrix;
use crate::integer_polynomial::IntegerPolynomial;
use crate::natural_matrix::NaturalMatrix;
use malachite_base::num::linear_algebra::traits::MinimalPolynomial;

impl MinimalPolynomial for NaturalMatrix {
    type Output = IntegerPolynomial;

    /// Computes the minimal polynomial of a square [`NaturalMatrix`], taking it by value.
    ///
    /// The minimal polynomial of an $n \times n$ matrix $A$ is the monic polynomial of least degree
    /// that annihilates $A$. Every polynomial $p$ with $p(A) = 0$ is a multiple of it, so it
    /// divides the characteristic polynomial and has degree at most $n$; that of the $0 \times 0$
    /// matrix is 1.
    ///
    /// The matrix is converted to an [`IntegerMatrix`](crate::integer_matrix::IntegerMatrix), and
    /// the result is an [`IntegerPolynomial`], since the coefficients may be negative.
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
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x^2-4*x+4");
    ///
    /// let a = NaturalMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x-3");
    ///
    /// let a = NaturalMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x^3-1");
    ///
    /// let a = NaturalMatrix::from_str("[]_{0,0}").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "1");
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_minpoly` from `fmpz_mat.h`, FLINT 3.7.0-dev, which calls
    /// `_fmpz_mat_minpoly_modular` from `fmpz_mat/minpoly_modular.c`, except for the bound on the
    /// coefficients and the handling of primes modulo which the degree drops.
    #[inline]
    fn minimal_polynomial(self) -> IntegerPolynomial {
        IntegerMatrix::from(self).minimal_polynomial()
    }
}

impl MinimalPolynomial for &NaturalMatrix {
    type Output = IntegerPolynomial;

    /// Computes the minimal polynomial of a square [`NaturalMatrix`], taking it by reference.
    ///
    /// The minimal polynomial of an $n \times n$ matrix $A$ is the monic polynomial of least degree
    /// that annihilates $A$. Every polynomial $p$ with $p(A) = 0$ is a multiple of it, so it
    /// divides the characteristic polynomial and has degree at most $n$; that of the $0 \times 0$
    /// matrix is 1.
    ///
    /// The matrix is converted to an [`IntegerMatrix`](crate::integer_matrix::IntegerMatrix), and
    /// the result is an [`IntegerPolynomial`], since the coefficients may be negative.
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
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x^2-4*x+4");
    ///
    /// let a = NaturalMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x-3");
    ///
    /// let a = NaturalMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x^3-1");
    ///
    /// let a = NaturalMatrix::from_str("[]_{0,0}").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "1");
    /// ```
    ///
    /// This is equivalent to `fmpz_mat_minpoly` from `fmpz_mat.h`, FLINT 3.7.0-dev, which calls
    /// `_fmpz_mat_minpoly_modular` from `fmpz_mat/minpoly_modular.c`, except for the bound on the
    /// coefficients and the handling of primes modulo which the degree drops.
    #[inline]
    fn minimal_polynomial(self) -> IntegerPolynomial {
        IntegerMatrix::from(self).minimal_polynomial()
    }
}

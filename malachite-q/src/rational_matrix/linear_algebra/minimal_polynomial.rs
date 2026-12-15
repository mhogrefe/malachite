// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adapted from the FLINT Library.
//
//      Copyright © 2015 William Hart
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::rational_matrix::RationalMatrix;
use crate::rational_polynomial::RationalPolynomial;
use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
use malachite_base::polynomial::Polynomial;
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::natural::Natural;

// The minimal polynomial of the square matrix $N/d$, where $N$ is `numerators`: that of $N$ with
// its coefficient of $x^k$ multiplied by $d^k$, over $d^m$, where $m$ is its degree, since a
// polynomial $f$ of degree $m$ annihilates $N$ exactly when $d^{-m} f(dx)$ annihilates $N/d$.
//
// This is equivalent to `_fmpq_mat_minpoly` from `fmpq_mat/minpoly.c`, FLINT 3.7.0-dev, followed by
// `fmpq_poly_canonicalise`.
fn minpoly_helper(numerators: &IntegerMatrix, d: &Natural) -> RationalPolynomial {
    let mut coefficients = numerators.minimal_polynomial().into_coefficients_asc();
    if *d == 1u32 || coefficients.len() == 1 {
        return RationalPolynomial::from(IntegerPolynomial::from_coefficients_asc(coefficients));
    }
    let mut power = d.clone();
    let m = coefficients.len() - 1;
    for (k, c) in coefficients.iter_mut().enumerate().skip(1) {
        *c *= Integer::from(&power);
        if k < m {
            power *= d;
        }
    }
    RationalPolynomial::from_numerator_and_denominator(
        IntegerPolynomial::from_coefficients_asc(coefficients),
        power,
    )
}

impl MinimalPolynomial for RationalMatrix {
    type Output = RationalPolynomial;

    /// Computes the minimal polynomial of a square [`RationalMatrix`], taking it by value.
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
    /// The matrix is written as $N/d$, where $N$ is an integer matrix and $d$ the least common
    /// multiple of the denominators of its elements; if the minimal polynomial of $N$ is
    /// $\sum_{k=0}^m c_k x^k$, that of $A$ is $\sum_{k=0}^m c_k d^{k-m} x^k$. The minimal
    /// polynomial of $N$ is computed as for an
    /// [`IntegerMatrix`](malachite_nz::integer_matrix::IntegerMatrix).
    ///
    /// # Worst-case complexity
    /// $T(n, b) = O(n^7 b^2 + n^7 b \log (nb) \log\log (nb))$
    ///
    /// $M(n, b) = O(n^4 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $b$ is
    /// the maximum number of significant bits of the numerators and denominators of its elements:
    /// clearing the denominators gives integer elements of $O(n^2 b)$ bits.
    ///
    /// # Panics
    /// Panics if the matrix is not square.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, 1; 0, 1/2]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x^2-x+1/4");
    ///
    /// let a = RationalMatrix::from_str("[1/2, 0; 0, 1/2]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x-1/2");
    ///
    /// let a = RationalMatrix::from_str("[1/2, 0; 0, 1/3]").unwrap();
    /// assert_eq!(a.minimal_polynomial().to_string(), "x^2-5/6*x+1/6");
    /// ```
    ///
    /// This is equivalent to `fmpq_mat_minpoly` from `fmpq_mat/minpoly.c`, FLINT 3.7.0-dev, except
    /// for the differences in the minimal polynomial of the integer matrix.
    fn minimal_polynomial(self) -> RationalPolynomial {
        assert_eq!(self.height, self.width, "the matrix must be square");
        let (numerators, d) = self.into_numerators_and_denominator();
        minpoly_helper(&numerators, &d)
    }
}

impl MinimalPolynomial for &RationalMatrix {
    type Output = RationalPolynomial;

    /// Computes the minimal polynomial of a square [`RationalMatrix`], taking it by reference.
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
    /// The matrix is written as $N/d$, where $N$ is an integer matrix and $d$ the least common
    /// multiple of the denominators of its elements; if the minimal polynomial of $N$ is
    /// $\sum_{k=0}^m c_k x^k$, that of $A$ is $\sum_{k=0}^m c_k d^{k-m} x^k$. The minimal
    /// polynomial of $N$ is computed as for an
    /// [`IntegerMatrix`](malachite_nz::integer_matrix::IntegerMatrix).
    ///
    /// # Worst-case complexity
    /// $T(n, b) = O(n^7 b^2 + n^7 b \log (nb) \log\log (nb))$
    ///
    /// $M(n, b) = O(n^4 b)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $b$ is
    /// the maximum number of significant bits of the numerators and denominators of its elements:
    /// clearing the denominators gives integer elements of $O(n^2 b)$ bits.
    ///
    /// # Panics
    /// Panics if the matrix is not square.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::MinimalPolynomial;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, 1; 0, 1/2]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x^2-x+1/4");
    ///
    /// let a = RationalMatrix::from_str("[1/2, 0; 0, 1/2]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x-1/2");
    ///
    /// let a = RationalMatrix::from_str("[1/2, 0; 0, 1/3]").unwrap();
    /// assert_eq!((&a).minimal_polynomial().to_string(), "x^2-5/6*x+1/6");
    /// ```
    ///
    /// This is equivalent to `fmpq_mat_minpoly` from `fmpq_mat/minpoly.c`, FLINT 3.7.0-dev, except
    /// for the differences in the minimal polynomial of the integer matrix.
    fn minimal_polynomial(self) -> RationalPolynomial {
        assert_eq!(self.height, self.width, "the matrix must be square");
        let (numerators, d) = self.to_numerators_and_denominator();
        minpoly_helper(&numerators, &d)
    }
}

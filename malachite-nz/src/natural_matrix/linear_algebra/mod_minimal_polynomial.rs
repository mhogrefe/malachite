// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::InnerNatural::Small;
use crate::natural::{Natural, TWICE_WIDTH};
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::linear_algebra::mod_lu_decomposition::assert_reduced;
use crate::natural_matrix::linear_algebra::mod_strong_echelon_form::to_limb_matrix;
use crate::natural_polynomial::NaturalPolynomial;
use crate::platform::DoubleLimb;
use alloc::vec::Vec;
use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::AddMulAssign;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::{ModInverse, ModMul, ModNeg};
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::{ModDivExact, ModGcd};
use malachite_base::unsigned_matrix::linear_algebra::minpoly_over_ring::{
    MinpolyField, minpoly_over_field,
};
use malachite_base::unsigned_matrix::linear_algebra::mod_minimal_polynomial::mod_minpoly_with_gens;

// The field of integers modulo a prime `Natural`. Sums of products are accumulated without
// reduction and reduced once.
struct NaturalMinpolyField<'a> {
    p: &'a Natural,
}

fn polynomial(xs: &[Natural]) -> NaturalPolynomial {
    NaturalPolynomial::from_coefficients_asc(xs.to_vec())
}

impl MinpolyField for NaturalMinpolyField<'_> {
    type Element = Natural;
    type Accumulator = Natural;

    #[inline]
    fn zero(&self) -> Natural {
        Natural::ZERO
    }

    #[inline]
    fn one(&self) -> Natural {
        Natural::ONE
    }

    #[inline]
    fn is_zero(&self, x: &Natural) -> bool {
        *x == 0u32
    }

    #[inline]
    fn neg(&self, x: &Natural) -> Natural {
        x.mod_neg(self.p)
    }

    #[inline]
    fn inverse(&self, x: &Natural) -> Natural {
        x.mod_inverse(self.p).unwrap()
    }

    #[inline]
    fn mul(&self, x: &Natural, y: &Natural) -> Natural {
        let mut z = x * y;
        z %= self.p;
        z
    }

    #[inline]
    fn accumulator(&self, x: &Natural) -> Natural {
        x.clone()
    }

    #[inline]
    fn add_mul(&self, acc: &mut Natural, x: &Natural, y: &Natural) {
        acc.add_mul_assign(x, y);
    }

    #[inline]
    fn reduce(&self, acc: &Natural) -> Natural {
        acc % self.p
    }

    #[inline]
    fn mul_vector(&self, xs: &[Natural], n: usize, v: &[Natural]) -> Vec<Natural> {
        xs.chunks_exact(n)
            .map(|row| {
                let mut sum = Natural::ZERO;
                for (x, y) in row.iter().zip(v) {
                    sum.add_mul_assign(x, y);
                }
                sum %= self.p;
                sum
            })
            .collect()
    }

    #[inline]
    fn monic_gcd(&self, xs: &[Natural], ys: &[Natural]) -> Vec<Natural> {
        polynomial(xs)
            .mod_gcd(polynomial(ys), self.p)
            .into_coefficients_asc()
    }

    #[inline]
    fn mul_polynomials(&self, xs: &[Natural], ys: &[Natural]) -> Vec<Natural> {
        polynomial(xs)
            .mod_mul(polynomial(ys), self.p)
            .into_coefficients_asc()
    }

    #[inline]
    fn div_exact_polynomials(&self, xs: &[Natural], ys: &[Natural]) -> Vec<Natural> {
        polynomial(xs)
            .mod_div_exact(polynomial(ys), self.p)
            .into_coefficients_asc()
    }
}

fn mod_minimal_polynomial_helper(a: &NaturalMatrix, p: &Natural) -> NaturalPolynomial {
    assert!(p.is_prime(), "the modulus must be prime, but it is {p}");
    assert_reduced(a, p);
    assert_eq!(a.height, a.width, "the matrix must be square");
    let n = a.height;
    let coefficients = if let Natural(Small(small_p)) = *p {
        mod_minpoly_with_gens(to_limb_matrix(a).elements_ref(), n, small_p, None)
            .into_iter()
            .map(Natural::from)
            .collect()
    } else if p.significant_bits() <= TWICE_WIDTH {
        let elements: Vec<DoubleLimb> = a.elements.iter().map(DoubleLimb::exact_from).collect();
        mod_minpoly_with_gens(&elements, n, DoubleLimb::exact_from(p), None)
            .into_iter()
            .map(Natural::from)
            .collect()
    } else {
        minpoly_over_field(&NaturalMinpolyField { p }, &a.elements, n, None)
    };
    NaturalPolynomial::from_coefficients_asc(coefficients)
}

impl ModMinimalPolynomial<Natural> for NaturalMatrix {
    type Output = NaturalPolynomial;

    /// Computes the minimal polynomial of a square [`NaturalMatrix`] modulo a prime $p$, taking the
    /// matrix by value and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $p$, which must be prime, so that
    /// the integers modulo $p$ form a field. The minimal polynomial of an $n \times n$ matrix $A$
    /// over this field is the monic polynomial of least degree that annihilates $A$; every
    /// polynomial $q$ with $q(A) = 0$ is a multiple of it, so it divides the characteristic
    /// polynomial and has degree at most $n$, and that of the $0 \times 0$ matrix is 1. It can have
    /// smaller degree than the minimal polynomial of the integer matrix, reduced modulo $p$.
    ///
    /// $$
    /// f(A, p) = \mu_A, \quad \text{where } \mu_A(A) = 0 \text{ and } \mu_A \mid q \text{
    /// whenever } q(A) = 0, \text{ over } \mathbb{Z}/p\mathbb{Z}.
    /// $$
    ///
    /// The Krylov method is used: the sequences $e_i, Ae_i, A^2e_i, \ldots$ of standard basis
    /// vectors are reduced until they become dependent, each sequence starting at a basis vector
    /// outside the span of the earlier ones, and the least common multiple of the minimal
    /// polynomials of the starting vectors is that of $A$.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^3 k \log k \log\log k) + k^{O(\log\log k)}$
    ///
    /// $M(n, k) = O(n^2 k) + k^{O(\log\log k)}$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $k$ is
    /// `p.significant_bits()`: the second terms are the cost of proving that the modulus is prime.
    ///
    /// # Panics
    /// Panics if the matrix is not square, if $p$ is not prime, or if any element is not reduced
    /// modulo $p$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_minimal_polynomial(Natural::from(7u32)).to_string(),
    ///     "x^2+3*x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(
    ///     a.mod_minimal_polynomial(Natural::from(7u32)).to_string(),
    ///     "x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(
    ///     a.mod_minimal_polynomial(Natural::from(3u32)).to_string(),
    ///     "x^3+2"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_minpoly` from `fmpz_mod_mat/minpoly.c`, FLINT 3.7.0-dev,
    /// except that Malachite checks that the modulus is prime and uses the algorithm of
    /// `nmod_mat_minpoly` from `nmod_mat/minpoly.c` rather than `gr_mat_minpoly_field`.
    #[inline]
    fn mod_minimal_polynomial(self, p: Natural) -> NaturalPolynomial {
        mod_minimal_polynomial_helper(&self, &p)
    }
}

impl ModMinimalPolynomial<&Natural> for NaturalMatrix {
    type Output = NaturalPolynomial;

    /// Computes the minimal polynomial of a square [`NaturalMatrix`] modulo a prime $p$, taking the
    /// matrix by value and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $p$, which must be prime, so that
    /// the integers modulo $p$ form a field. The minimal polynomial of an $n \times n$ matrix $A$
    /// over this field is the monic polynomial of least degree that annihilates $A$; every
    /// polynomial $q$ with $q(A) = 0$ is a multiple of it, so it divides the characteristic
    /// polynomial and has degree at most $n$, and that of the $0 \times 0$ matrix is 1. It can have
    /// smaller degree than the minimal polynomial of the integer matrix, reduced modulo $p$.
    ///
    /// $$
    /// f(A, p) = \mu_A, \quad \text{where } \mu_A(A) = 0 \text{ and } \mu_A \mid q \text{
    /// whenever } q(A) = 0, \text{ over } \mathbb{Z}/p\mathbb{Z}.
    /// $$
    ///
    /// The Krylov method is used: the sequences $e_i, Ae_i, A^2e_i, \ldots$ of standard basis
    /// vectors are reduced until they become dependent, each sequence starting at a basis vector
    /// outside the span of the earlier ones, and the least common multiple of the minimal
    /// polynomials of the starting vectors is that of $A$.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^3 k \log k \log\log k) + k^{O(\log\log k)}$
    ///
    /// $M(n, k) = O(n^2 k) + k^{O(\log\log k)}$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $k$ is
    /// `p.significant_bits()`: the second terms are the cost of proving that the modulus is prime.
    ///
    /// # Panics
    /// Panics if the matrix is not square, if $p$ is not prime, or if any element is not reduced
    /// modulo $p$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(
    ///     a.mod_minimal_polynomial(&Natural::from(7u32)).to_string(),
    ///     "x^2+3*x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(
    ///     a.mod_minimal_polynomial(&Natural::from(7u32)).to_string(),
    ///     "x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(
    ///     a.mod_minimal_polynomial(&Natural::from(3u32)).to_string(),
    ///     "x^3+2"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_minpoly` from `fmpz_mod_mat/minpoly.c`, FLINT 3.7.0-dev,
    /// except that Malachite checks that the modulus is prime and uses the algorithm of
    /// `nmod_mat_minpoly` from `nmod_mat/minpoly.c` rather than `gr_mat_minpoly_field`.
    #[inline]
    fn mod_minimal_polynomial(self, p: &Natural) -> NaturalPolynomial {
        mod_minimal_polynomial_helper(&self, p)
    }
}

impl ModMinimalPolynomial<Natural> for &NaturalMatrix {
    type Output = NaturalPolynomial;

    /// Computes the minimal polynomial of a square [`NaturalMatrix`] modulo a prime $p$, taking the
    /// matrix by reference and the modulus by value.
    ///
    /// The elements of the matrix must already be reduced modulo $p$, which must be prime, so that
    /// the integers modulo $p$ form a field. The minimal polynomial of an $n \times n$ matrix $A$
    /// over this field is the monic polynomial of least degree that annihilates $A$; every
    /// polynomial $q$ with $q(A) = 0$ is a multiple of it, so it divides the characteristic
    /// polynomial and has degree at most $n$, and that of the $0 \times 0$ matrix is 1. It can have
    /// smaller degree than the minimal polynomial of the integer matrix, reduced modulo $p$.
    ///
    /// $$
    /// f(A, p) = \mu_A, \quad \text{where } \mu_A(A) = 0 \text{ and } \mu_A \mid q \text{
    /// whenever } q(A) = 0, \text{ over } \mathbb{Z}/p\mathbb{Z}.
    /// $$
    ///
    /// The Krylov method is used: the sequences $e_i, Ae_i, A^2e_i, \ldots$ of standard basis
    /// vectors are reduced until they become dependent, each sequence starting at a basis vector
    /// outside the span of the earlier ones, and the least common multiple of the minimal
    /// polynomials of the starting vectors is that of $A$.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^3 k \log k \log\log k) + k^{O(\log\log k)}$
    ///
    /// $M(n, k) = O(n^2 k) + k^{O(\log\log k)}$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $k$ is
    /// `p.significant_bits()`: the second terms are the cost of proving that the modulus is prime.
    ///
    /// # Panics
    /// Panics if the matrix is not square, if $p$ is not prime, or if any element is not reduced
    /// modulo $p$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_minimal_polynomial(Natural::from(7u32)).to_string(),
    ///     "x^2+3*x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_minimal_polynomial(Natural::from(7u32)).to_string(),
    ///     "x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_minimal_polynomial(Natural::from(3u32)).to_string(),
    ///     "x^3+2"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_minpoly` from `fmpz_mod_mat/minpoly.c`, FLINT 3.7.0-dev,
    /// except that Malachite checks that the modulus is prime and uses the algorithm of
    /// `nmod_mat_minpoly` from `nmod_mat/minpoly.c` rather than `gr_mat_minpoly_field`.
    #[inline]
    fn mod_minimal_polynomial(self, p: Natural) -> NaturalPolynomial {
        mod_minimal_polynomial_helper(self, &p)
    }
}

impl ModMinimalPolynomial<&Natural> for &NaturalMatrix {
    type Output = NaturalPolynomial;

    /// Computes the minimal polynomial of a square [`NaturalMatrix`] modulo a prime $p$, taking the
    /// matrix by reference and the modulus by reference.
    ///
    /// The elements of the matrix must already be reduced modulo $p$, which must be prime, so that
    /// the integers modulo $p$ form a field. The minimal polynomial of an $n \times n$ matrix $A$
    /// over this field is the monic polynomial of least degree that annihilates $A$; every
    /// polynomial $q$ with $q(A) = 0$ is a multiple of it, so it divides the characteristic
    /// polynomial and has degree at most $n$, and that of the $0 \times 0$ matrix is 1. It can have
    /// smaller degree than the minimal polynomial of the integer matrix, reduced modulo $p$.
    ///
    /// $$
    /// f(A, p) = \mu_A, \quad \text{where } \mu_A(A) = 0 \text{ and } \mu_A \mid q \text{
    /// whenever } q(A) = 0, \text{ over } \mathbb{Z}/p\mathbb{Z}.
    /// $$
    ///
    /// The Krylov method is used: the sequences $e_i, Ae_i, A^2e_i, \ldots$ of standard basis
    /// vectors are reduced until they become dependent, each sequence starting at a basis vector
    /// outside the span of the earlier ones, and the least common multiple of the minimal
    /// polynomials of the starting vectors is that of $A$.
    ///
    /// # Worst-case complexity
    /// $T(n, k) = O(n^3 k \log k \log\log k) + k^{O(\log\log k)}$
    ///
    /// $M(n, k) = O(n^2 k) + k^{O(\log\log k)}$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the dimension of the matrix, and $k$ is
    /// `p.significant_bits()`: the second terms are the cost of proving that the modulus is prime.
    ///
    /// # Panics
    /// Panics if the matrix is not square, if $p$ is not prime, or if any element is not reduced
    /// modulo $p$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let a = NaturalMatrix::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_minimal_polynomial(&Natural::from(7u32))
    ///         .to_string(),
    ///     "x^2+3*x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_minimal_polynomial(&Natural::from(7u32))
    ///         .to_string(),
    ///     "x+4"
    /// );
    ///
    /// let a = NaturalMatrix::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(
    ///     (&a).mod_minimal_polynomial(&Natural::from(3u32))
    ///         .to_string(),
    ///     "x^3+2"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_minpoly` from `fmpz_mod_mat/minpoly.c`, FLINT 3.7.0-dev,
    /// except that Malachite checks that the modulus is prime and uses the algorithm of
    /// `nmod_mat_minpoly` from `nmod_mat/minpoly.c` rather than `gr_mat_minpoly_field`.
    #[inline]
    fn mod_minimal_polynomial(self, p: &Natural) -> NaturalPolynomial {
        mod_minimal_polynomial_helper(self, p)
    }
}

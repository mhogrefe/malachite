// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::factorization::traits::IsPrime;
use crate::num::linear_algebra::traits::ModMinimalPolynomial;
use crate::polynomial::Polynomial;
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::linear_algebra::minpoly_over_ring::{
    WordMinpolyField, minpoly_over_field,
};
use crate::unsigned_matrix::linear_algebra::mod_lu_decomposition::assert_reduced;
use crate::unsigned_polynomial::UnsignedPolynomial;
use alloc::vec::Vec;

/// The coefficients of the minimal polynomial of the n by n matrix with elements `xs` modulo the
/// prime `p`, from the constant coefficient up; see `minpoly_over_field` for `generators`.
///
/// This is not part of the public API; it is public so that `malachite-nz` can compute minimal
/// polynomials of `IntegerMatrix`s.
#[doc(hidden)]
#[inline]
pub fn mod_minpoly_with_gens<T: PrimitiveUnsigned>(
    xs: &[T],
    n: usize,
    p: T,
    generators: Option<&mut [bool]>,
) -> Vec<T> {
    minpoly_over_field(&WordMinpolyField::new(p, n), xs, n, generators)
}

fn mod_minimal_polynomial_helper<T: PrimitiveUnsigned + IsPrime>(
    a: &UnsignedMatrix<T>,
    p: T,
) -> UnsignedPolynomial<T> {
    assert!(p.is_prime(), "the modulus must be prime, but it is {p}");
    assert_reduced(a, p);
    assert_eq!(a.height, a.width, "the matrix must be square");
    UnsignedPolynomial::from_coefficients_asc(mod_minpoly_with_gens(&a.elements, a.height, p, None))
}

impl<T: PrimitiveUnsigned + IsPrime> ModMinimalPolynomial<T> for UnsignedMatrix<T> {
    type Output = UnsignedPolynomial<T>;

    /// Computes the minimal polynomial of a square [`UnsignedMatrix`] modulo a prime $p$, taking
    /// the matrix by value.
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
    /// $T(n) = O(n^3)$
    ///
    /// $M(n) = O(n^2)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the dimension of the matrix.
    ///
    /// # Panics
    /// Panics if the matrix is not square, if $p$ is not prime, or if any element is not reduced
    /// modulo $p$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!(a.mod_minimal_polynomial(7).to_string(), "x^2+3*x+4");
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!(a.mod_minimal_polynomial(7).to_string(), "x+4");
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!(a.mod_minimal_polynomial(2).to_string(), "x^3+1");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_minpoly` from `nmod_mat/minpoly.c`, FLINT 3.7.0-dev, except
    /// that Malachite checks that the modulus is prime.
    #[inline]
    fn mod_minimal_polynomial(self, p: T) -> UnsignedPolynomial<T> {
        mod_minimal_polynomial_helper(&self, p)
    }
}

impl<T: PrimitiveUnsigned + IsPrime> ModMinimalPolynomial<T> for &UnsignedMatrix<T> {
    type Output = UnsignedPolynomial<T>;

    /// Computes the minimal polynomial of a square [`UnsignedMatrix`] modulo a prime $p$, taking
    /// the matrix by reference.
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
    /// $T(n) = O(n^3)$
    ///
    /// $M(n) = O(n^2)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the dimension of the matrix.
    ///
    /// # Panics
    /// Panics if the matrix is not square, if $p$ is not prime, or if any element is not reduced
    /// modulo $p$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::linear_algebra::traits::ModMinimalPolynomial;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[2, 1; 0, 2]").unwrap();
    /// assert_eq!((&a).mod_minimal_polynomial(7).to_string(), "x^2+3*x+4");
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[3, 0; 0, 3]").unwrap();
    /// assert_eq!((&a).mod_minimal_polynomial(7).to_string(), "x+4");
    ///
    /// let a = UnsignedMatrix::<u64>::from_str("[0, 1, 0; 0, 0, 1; 1, 0, 0]").unwrap();
    /// assert_eq!((&a).mod_minimal_polynomial(2).to_string(), "x^3+1");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_minpoly` from `nmod_mat/minpoly.c`, FLINT 3.7.0-dev, except
    /// that Malachite checks that the modulus is prime.
    #[inline]
    fn mod_minimal_polynomial(self, p: T) -> UnsignedPolynomial<T> {
        mod_minimal_polynomial_helper(self, p)
    }
}

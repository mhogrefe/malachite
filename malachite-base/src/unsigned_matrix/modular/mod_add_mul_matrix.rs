// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::modular::traits::{ModAddMul, ModAddMulAssign};
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::modular::mod_mul_matrix::{ModMulOp, mod_add_or_sub_mul_matrix_assign};

impl<T: PrimitiveUnsigned> ModAddMul<Self, Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, taking
    /// `self`, `a`, and `b` by value. The elements of all three matrices must already be reduced
    /// modulo $m$.
    ///
    /// If $A$ is an $h \times k$ matrix and $B$ is a $k \times w$ matrix, then $C$ must be an $h
    /// \times w$ matrix, and
    ///
    /// $$
    /// f(C, A, B, m) = (C + AB) \bmod m.
    /// $$
    ///
    /// Below the cutoff for Strassen's algorithm, each dot product is added as it is computed;
    /// otherwise the product is computed first and then added.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!(c.mod_add_mul(a, b, 7).to_string(), "[6, 3; 4, 5]");
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(c.mod_add_mul(a, b, 10).to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul(mut self, a: Self, b: Self, m: T) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Add, &a, &b, m);
        self
    }
}

impl<T: PrimitiveUnsigned> ModAddMul<Self, &Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, taking
    /// `self` by value, `a` by value, and `b` by reference. The elements of all three matrices must
    /// already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!(c.mod_add_mul(a, &b, 7).to_string(), "[6, 3; 4, 5]");
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(c.mod_add_mul(a, &b, 10).to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul(mut self, a: Self, b: &Self, m: T) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Add, &a, b, m);
        self
    }
}

impl<T: PrimitiveUnsigned> ModAddMul<&Self, Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, taking
    /// `self` by value, `a` by reference, and `b` by value. The elements of all three matrices must
    /// already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!(c.mod_add_mul(&a, b, 7).to_string(), "[6, 3; 4, 5]");
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(c.mod_add_mul(&a, b, 10).to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul(mut self, a: &Self, b: Self, m: T) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Add, a, &b, m);
        self
    }
}

impl<T: PrimitiveUnsigned> ModAddMul<&Self, &Self, T> for UnsignedMatrix<T> {
    type Output = Self;

    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, taking
    /// `self` by value, `a` by reference, and `b` by reference. The elements of all three matrices
    /// must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!(c.mod_add_mul(&a, &b, 7).to_string(), "[6, 3; 4, 5]");
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(c.mod_add_mul(&a, &b, 10).to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul(mut self, a: &Self, b: &Self, m: T) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Add, a, b, m);
        self
    }
}

impl<T: PrimitiveUnsigned> ModAddMul<&UnsignedMatrix<T>, &UnsignedMatrix<T>, T>
    for &UnsignedMatrix<T>
{
    type Output = UnsignedMatrix<T>;

    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, taking
    /// `self`, `a`, and `b` by reference. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// assert_eq!((&c).mod_add_mul(&a, &b, 7).to_string(), "[6, 3; 4, 5]");
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!((&c).mod_add_mul(&a, &b, 10).to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    fn mod_add_mul(self, a: &UnsignedMatrix<T>, b: &UnsignedMatrix<T>, m: T) -> UnsignedMatrix<T> {
        let mut c = self.clone();
        mod_add_or_sub_mul_matrix_assign(&mut c, ModMulOp::Add, a, b, m);
        c
    }
}

impl<T: PrimitiveUnsigned> ModAddMulAssign<Self, Self, T> for UnsignedMatrix<T> {
    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, in place,
    /// taking `a` and `b` by value. The elements of all three matrices must already be reduced
    /// modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// c.mod_add_mul_assign(a, b, 7);
    /// assert_eq!(c.to_string(), "[6, 3; 4, 5]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_add_mul_assign(a, b, 10);
    /// assert_eq!(c.to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul_assign(&mut self, a: Self, b: Self, m: T) {
        mod_add_or_sub_mul_matrix_assign(self, ModMulOp::Add, &a, &b, m);
    }
}

impl<T: PrimitiveUnsigned> ModAddMulAssign<Self, &Self, T> for UnsignedMatrix<T> {
    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, in place,
    /// taking `a` by value and `b` by reference. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// c.mod_add_mul_assign(a, &b, 7);
    /// assert_eq!(c.to_string(), "[6, 3; 4, 5]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_add_mul_assign(a, &b, 10);
    /// assert_eq!(c.to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul_assign(&mut self, a: Self, b: &Self, m: T) {
        mod_add_or_sub_mul_matrix_assign(self, ModMulOp::Add, &a, b, m);
    }
}

impl<T: PrimitiveUnsigned> ModAddMulAssign<&Self, Self, T> for UnsignedMatrix<T> {
    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, in place,
    /// taking `a` by reference and `b` by value. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// c.mod_add_mul_assign(&a, b, 7);
    /// assert_eq!(c.to_string(), "[6, 3; 4, 5]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_add_mul_assign(&a, b, 10);
    /// assert_eq!(c.to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul_assign(&mut self, a: &Self, b: Self, m: T) {
        mod_add_or_sub_mul_matrix_assign(self, ModMulOp::Add, a, &b, m);
    }
}

impl<T: PrimitiveUnsigned> ModAddMulAssign<&Self, &Self, T> for UnsignedMatrix<T> {
    /// Adds the product of two [`UnsignedMatrix`]es to an [`UnsignedMatrix`] modulo $m$, in place,
    /// taking `a` and `b` by reference. The elements of all three matrices must already be reduced
    /// modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, k, w) = O(hkw)$
    ///
    /// $M(h, k, w) = O(hk + kw + hw)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $k$ is its width, and
    /// $w$ is the width of `b`.
    ///
    /// # Panics
    /// Panics if `m` is zero, if the width of `a` is not the height of `b`, if `self` does not have
    /// the height of `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater
    /// than or equal to `m`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModAddMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 1]").unwrap();
    /// c.mod_add_mul_assign(&a, &b, 7);
    /// assert_eq!(c.to_string(), "[6, 3; 4, 5]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_add_mul_assign(&a, &b, 10);
    /// assert_eq!(c.to_string(), "[6, 2; 6, 5]");
    /// ```
    ///
    /// This is equivalent to `nmod_mat_addmul` from `nmod_mat/addmul.c`, FLINT 3.6.0, with one
    /// thread.
    #[inline]
    fn mod_add_mul_assign(&mut self, a: &Self, b: &Self, m: T) {
        mod_add_or_sub_mul_matrix_assign(self, ModMulOp::Add, a, b, m);
    }
}

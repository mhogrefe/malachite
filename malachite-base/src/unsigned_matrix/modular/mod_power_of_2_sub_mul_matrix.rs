// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::modular::traits::{ModPowerOf2SubMul, ModPowerOf2SubMulAssign};
use crate::unsigned_matrix::UnsignedMatrix;
use crate::unsigned_matrix::modular::mod_mul_matrix::ModMulOp;
use crate::unsigned_matrix::modular::mod_power_of_2_mul_matrix::*;

impl<T: PrimitiveUnsigned> ModPowerOf2SubMul<Self, Self> for UnsignedMatrix<T> {
    type Output = Self;

    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// taking `self`, `a`, and `b` by value. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// If $A$ is an $h \times k$ matrix and $B$ is a $k \times w$ matrix, then $C$ must be an $h
    /// \times w$ matrix, and
    ///
    /// $$
    /// f(C, A, B, k) = (C - AB) \bmod 2^k.
    /// $$
    ///
    /// The product is accumulated in wrapping arithmetic and reduced once at the end.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, b, 4).to_string(),
    ///     "[12, 6; 4, 11]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: Self, b: Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Sub, &a, &b, pow);
        self
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMul<Self, &Self> for UnsignedMatrix<T> {
    type Output = Self;

    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// taking `self` by value, `a` by value, and `b` by reference. The elements of all three
    /// matrices must already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, &b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, &b, 4).to_string(),
    ///     "[12, 6; 4, 11]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: Self, b: &Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Sub, &a, b, pow);
        self
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMul<&Self, Self> for UnsignedMatrix<T> {
    type Output = Self;

    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// taking `self` by value, `a` by reference, and `b` by value. The elements of all three
    /// matrices must already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, b, 4).to_string(),
    ///     "[12, 6; 4, 11]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: &Self, b: Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Sub, a, &b, pow);
        self
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMul<&Self, &Self> for UnsignedMatrix<T> {
    type Output = Self;

    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// taking `self` by value, `a` by reference, and `b` by reference. The elements of all three
    /// matrices must already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, &b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, &b, 4).to_string(),
    ///     "[12, 6; 4, 11]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: &Self, b: &Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, ModMulOp::Sub, a, b, pow);
        self
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMul<&UnsignedMatrix<T>, &UnsignedMatrix<T>>
    for &UnsignedMatrix<T>
{
    type Output = UnsignedMatrix<T>;

    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// taking `self`, `a`, and `b` by reference. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     (&c).mod_power_of_2_sub_mul(&a, &b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// assert_eq!(
    ///     (&c).mod_power_of_2_sub_mul(&a, &b, 4).to_string(),
    ///     "[12, 6; 4, 11]"
    /// );
    /// ```
    fn mod_power_of_2_sub_mul(
        self,
        a: &UnsignedMatrix<T>,
        b: &UnsignedMatrix<T>,
        pow: u64,
    ) -> UnsignedMatrix<T> {
        let mut c = self.clone();
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut c, ModMulOp::Sub, a, b, pow);
        c
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMulAssign<Self, Self> for UnsignedMatrix<T> {
    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// in place, taking `a` and `b` by value. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, b, 4);
    /// assert_eq!(c.to_string(), "[12, 6; 4, 11]");
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: Self, b: Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, ModMulOp::Sub, &a, &b, pow);
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMulAssign<Self, &Self> for UnsignedMatrix<T> {
    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// in place, taking `a` by value and `b` by reference. The elements of all three matrices must
    /// already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, &b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, &b, 4);
    /// assert_eq!(c.to_string(), "[12, 6; 4, 11]");
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: Self, b: &Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, ModMulOp::Sub, &a, b, pow);
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMulAssign<&Self, Self> for UnsignedMatrix<T> {
    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// in place, taking `a` by reference and `b` by value. The elements of all three matrices must
    /// already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, b, 4);
    /// assert_eq!(c.to_string(), "[12, 6; 4, 11]");
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: &Self, b: Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, ModMulOp::Sub, a, &b, pow);
    }
}

impl<T: PrimitiveUnsigned> ModPowerOf2SubMulAssign<&Self, &Self> for UnsignedMatrix<T> {
    /// Subtracts the product of two [`UnsignedMatrix`]es from an [`UnsignedMatrix`] modulo $2^k$,
    /// in place, taking `a` and `b` by reference. The elements of all three matrices must already
    /// be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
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
    /// Panics if `pow` is greater than `T::WIDTH`, if the width of `a` is not the height of `b`, if
    /// `self` does not have the height of `a` and the width of `b`, or if any element of `self`,
    /// `a`, or `b` is greater than or equal to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_base::unsigned_matrix::UnsignedMatrix;
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, &b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = UnsignedMatrix::<u8>::from_str("[1, 1; 2, 2]").unwrap();
    /// let a = UnsignedMatrix::<u8>::from_str("[1, 2, 3; 4, 5, 6]").unwrap();
    /// let b = UnsignedMatrix::<u8>::from_str("[1, 0; 2, 1; 0, 3]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, &b, 4);
    /// assert_eq!(c.to_string(), "[12, 6; 4, 11]");
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: &Self, b: &Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, ModMulOp::Sub, a, b, pow);
    }
}

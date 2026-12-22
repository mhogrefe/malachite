// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::modular::mod_power_of_2_mul_matrix::*;
use malachite_base::num::modular::traits::{ModPowerOf2SubMul, ModPowerOf2SubMulAssign};

impl ModPowerOf2SubMul<Self, Self> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$,
    /// taking `self`, `a`, and `b` by value. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// If $A$ is an $h \times n$ matrix and $B$ is a $n \times w$ matrix, then $C$ must be an $h
    /// \times w$ matrix, and
    ///
    /// $$
    /// f(C, A, B, k) = (C - AB) \bmod 2^k.
    /// $$
    ///
    /// When $k$ is at most the width of a limb, the matrices are handled as
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es; otherwise the exact
    /// product is computed, as by [`Mul`](core::ops::Mul), and each of its elements reduced once
    /// and then subtracted.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, b, 100).to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: Self, b: Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, true, &a, &b, pow);
        self
    }
}

impl ModPowerOf2SubMul<Self, &Self> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$,
    /// taking `self` by value, `a` by value, and `b` by reference. The elements of all three
    /// matrices must already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, &b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(a, &b, 100).to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: Self, b: &Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, true, &a, b, pow);
        self
    }
}

impl ModPowerOf2SubMul<&Self, Self> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$,
    /// taking `self` by value, `a` by reference, and `b` by value. The elements of all three
    /// matrices must already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, b, 100).to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: &Self, b: Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, true, a, &b, pow);
        self
    }
}

impl ModPowerOf2SubMul<&Self, &Self> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$,
    /// taking `self` by value, `a` by reference, and `b` by reference. The elements of all three
    /// matrices must already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, &b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// assert_eq!(
    ///     c.mod_power_of_2_sub_mul(&a, &b, 100).to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul(mut self, a: &Self, b: &Self, pow: u64) -> Self {
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut self, true, a, b, pow);
        self
    }
}

impl ModPowerOf2SubMul<&NaturalMatrix, &NaturalMatrix> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$,
    /// taking `self`, `a`, and `b` by reference. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMul;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// assert_eq!(
    ///     (&c).mod_power_of_2_sub_mul(&a, &b, 3).to_string(),
    ///     "[4, 6; 4, 6]"
    /// );
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// assert_eq!(
    ///     (&c).mod_power_of_2_sub_mul(&a, &b, 100).to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    fn mod_power_of_2_sub_mul(
        self,
        a: &NaturalMatrix,
        b: &NaturalMatrix,
        pow: u64,
    ) -> NaturalMatrix {
        let mut c = self.clone();
        mod_power_of_2_add_or_sub_mul_matrix_assign(&mut c, true, a, b, pow);
        c
    }
}

impl ModPowerOf2SubMulAssign<Self, Self> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$, in
    /// place, taking `a` and `b` by value. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, b, 100);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: Self, b: Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, true, &a, &b, pow);
    }
}

impl ModPowerOf2SubMulAssign<Self, &Self> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$, in
    /// place, taking `a` by value and `b` by reference. The elements of all three matrices must
    /// already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, &b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(a, &b, 100);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: Self, b: &Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, true, &a, b, pow);
    }
}

impl ModPowerOf2SubMulAssign<&Self, Self> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$, in
    /// place, taking `a` by reference and `b` by value. The elements of all three matrices must
    /// already be reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, b, 100);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: &Self, b: Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, true, a, &b, pow);
    }
}

impl ModPowerOf2SubMulAssign<&Self, &Self> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $2^k$, in
    /// place, taking `a` and `b` by reference. The elements of all three matrices must already be
    /// reduced modulo $2^k$.
    ///
    /// See the documentation for the [`ModPowerOf2SubMul`] implementation that takes everything by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `pow`.
    ///
    /// # Panics
    /// Panics if the width of `a` is not the height of `b`, if `self` does not have the height of
    /// `a` and the width of `b`, or if any element of `self`, `a`, or `b` is greater than or equal
    /// to $2^k$.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::modular::traits::ModPowerOf2SubMulAssign;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 0, 7]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, &b, 3);
    /// assert_eq!(c.to_string(), "[4, 6; 4, 6]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// c.mod_power_of_2_sub_mul_assign(&a, &b, 100);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[1267650600099102192980736344068, 1267650600154442425201864998903]"
    /// );
    /// ```
    #[inline]
    fn mod_power_of_2_sub_mul_assign(&mut self, a: &Self, b: &Self, pow: u64) {
        mod_power_of_2_add_or_sub_mul_matrix_assign(self, true, a, b, pow);
    }
}

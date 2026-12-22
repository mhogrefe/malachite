// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural_matrix::NaturalMatrix;
use crate::natural_matrix::modular::mod_mul_matrix::mod_add_or_sub_mul_matrix_assign;
use malachite_base::num::modular::traits::{ModAddMul, ModAddMulAssign};

impl ModAddMul<Self, Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking
    /// `self`, `a`, `b`, and `m` by value. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// If $A$ is an $h \times n$ matrix and $B$ is a $n \times w$ matrix, then $C$ must be an $h
    /// \times w$ matrix, and
    ///
    /// $$
    /// f(C, A, B, m) = (C + AB) \bmod m.
    /// $$
    ///
    /// When $m$ fits in a limb, the matrices are handled as
    /// [`UnsignedMatrix`](malachite_base::unsigned_matrix::UnsignedMatrix)es; otherwise the exact
    /// product is computed, as by [`Mul`](core::ops::Mul), and each of its elements reduced once
    /// and then added.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(a, b, m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(a, b, m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: Self, b: Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, &a, &b, &m);
        self
    }
}

impl ModAddMul<Self, Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by value, `b` by value, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(a, b, &m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(a, b, &m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: Self, b: Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, &a, &b, m);
        self
    }
}

impl ModAddMul<Self, &Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by value, `b` by reference, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(a, &b, m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(a, &b, m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: Self, b: &Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, &a, b, &m);
        self
    }
}

impl ModAddMul<Self, &Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by value, `b` by reference, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(a, &b, &m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(a, &b, &m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: Self, b: &Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, &a, b, m);
        self
    }
}

impl ModAddMul<&Self, Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by reference, `b` by value, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(&a, b, m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(&a, b, m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: &Self, b: Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, a, &b, &m);
        self
    }
}

impl ModAddMul<&Self, Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by reference, `b` by value, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(&a, b, &m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(&a, b, &m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: &Self, b: Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, a, &b, m);
        self
    }
}

impl ModAddMul<&Self, &Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by reference, `b` by reference, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(&a, &b, m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(&a, &b, m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: &Self, b: &Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, a, b, &m);
        self
    }
}

impl ModAddMul<&Self, &Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking `self`
    /// by value, `a` by reference, `b` by reference, and `m` by reference. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_add_mul(&a, &b, &m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_add_mul(&a, &b, &m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul(mut self, a: &Self, b: &Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, false, a, b, m);
        self
    }
}

impl ModAddMul<&NaturalMatrix, &NaturalMatrix, &Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, taking
    /// `self`, `a`, `b`, and `m` by reference. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!((&c).mod_add_mul(&a, &b, &m).to_string(), "[2, 6; 1, 0]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     (&c).mod_add_mul(&a, &b, &m).to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    fn mod_add_mul(self, a: &NaturalMatrix, b: &NaturalMatrix, m: &Natural) -> NaturalMatrix {
        let mut c = self.clone();
        mod_add_or_sub_mul_matrix_assign(&mut c, false, a, b, m);
        c
    }
}

impl ModAddMulAssign<Self, Self, Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a`, `b`, and `m` by value. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(a, b, m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(a, b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: Self, b: Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, &a, &b, &m);
    }
}

impl ModAddMulAssign<Self, Self, &Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a` by value, `b` by value, and `m` by reference. The elements of all three matrices
    /// must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(a, b, &m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(a, b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: Self, b: Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, &a, &b, m);
    }
}

impl ModAddMulAssign<Self, &Self, Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a` by value, `b` by reference, and `m` by value. The elements of all three matrices
    /// must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(a, &b, m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(a, &b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: Self, b: &Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, &a, b, &m);
    }
}

impl ModAddMulAssign<Self, &Self, &Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a` by value, `b` by reference, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(a, &b, &m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(a, &b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: Self, b: &Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, &a, b, m);
    }
}

impl ModAddMulAssign<&Self, Self, Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a` by reference, `b` by value, and `m` by value. The elements of all three matrices
    /// must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(&a, b, m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(&a, b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: &Self, b: Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, a, &b, &m);
    }
}

impl ModAddMulAssign<&Self, Self, &Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a` by reference, `b` by value, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(&a, b, &m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(&a, b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: &Self, b: Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, a, &b, m);
    }
}

impl ModAddMulAssign<&Self, &Self, Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a` by reference, `b` by reference, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(&a, &b, m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(&a, &b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: &Self, b: &Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, a, b, &m);
    }
}

impl ModAddMulAssign<&Self, &Self, &Natural> for NaturalMatrix {
    /// Adds the product of two [`NaturalMatrix`]es to a [`NaturalMatrix`] modulo $m$, in place,
    /// taking `a`, `b`, and `m` by reference. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModAddMul`] implementation that takes everything by value
    /// for details.
    ///
    /// # Worst-case complexity
    /// $T(h, n, w, m) = O(hnwm \log m \log\log m)$
    ///
    /// $M(h, w, m) = O(hwm)$
    ///
    /// where $T$ is time, $M$ is additional memory, $h$ is the height of `a`, $n$ is its width, $w$
    /// is the width of `b`, and $m$ is `m.significant_bits()`.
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
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_add_mul_assign(&a, &b, &m);
    /// assert_eq!(c.to_string(), "[2, 6; 1, 0]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_add_mul_assign(&a, &b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[129127208515966861310, 110680464442257309705]"
    /// );
    /// ```
    #[inline]
    fn mod_add_mul_assign(&mut self, a: &Self, b: &Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, false, a, b, m);
    }
}

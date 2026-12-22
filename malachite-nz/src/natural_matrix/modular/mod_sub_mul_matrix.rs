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
use malachite_base::num::modular::traits::{ModSubMul, ModSubMulAssign};

impl ModSubMul<Self, Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self`, `a`, `b`, and `m` by value. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// If $A$ is an $h \times n$ matrix and $B$ is a $n \times w$ matrix, then $C$ must be an $h
    /// \times w$ matrix, and
    ///
    /// $$
    /// f(C, A, B, m) = (C - AB) \bmod m.
    /// $$
    ///
    /// When $m$ fits in a limb, the matrices are handled as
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(a, b, m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(a, b, m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: Self, b: Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, &a, &b, &m);
        self
    }
}

impl ModSubMul<Self, Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by value, `b` by value, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(a, b, &m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(a, b, &m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: Self, b: Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, &a, &b, m);
        self
    }
}

impl ModSubMul<Self, &Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by value, `b` by reference, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(a, &b, m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(a, &b, m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: Self, b: &Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, &a, b, &m);
        self
    }
}

impl ModSubMul<Self, &Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by value, `b` by reference, and `m` by reference. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(a, &b, &m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(a, &b, &m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: Self, b: &Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, &a, b, m);
        self
    }
}

impl ModSubMul<&Self, Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by reference, `b` by value, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(&a, b, m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(&a, b, m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: &Self, b: Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, a, &b, &m);
        self
    }
}

impl ModSubMul<&Self, Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by reference, `b` by value, and `m` by reference. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(&a, b, &m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(&a, b, &m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: &Self, b: Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, a, &b, m);
        self
    }
}

impl ModSubMul<&Self, &Self, Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by reference, `b` by reference, and `m` by value. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(&a, &b, m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(&a, &b, m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: &Self, b: &Self, m: Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, a, b, &m);
        self
    }
}

impl ModSubMul<&Self, &Self, &Natural> for NaturalMatrix {
    type Output = Self;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self` by value, `a` by reference, `b` by reference, and `m` by reference. The elements of
    /// all three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!(c.mod_sub_mul(&a, &b, &m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     c.mod_sub_mul(&a, &b, &m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul(mut self, a: &Self, b: &Self, m: &Natural) -> Self {
        mod_add_or_sub_mul_matrix_assign(&mut self, true, a, b, m);
        self
    }
}

impl ModSubMul<&NaturalMatrix, &NaturalMatrix, &Natural> for &NaturalMatrix {
    type Output = NaturalMatrix;

    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, taking
    /// `self`, `a`, `b`, and `m` by reference. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMul;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// assert_eq!((&c).mod_sub_mul(&a, &b, &m).to_string(), "[0, 7; 5, 8]");
    ///
    /// let c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// assert_eq!(
    ///     (&c).mod_sub_mul(&a, &b, &m).to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    fn mod_sub_mul(self, a: &NaturalMatrix, b: &NaturalMatrix, m: &Natural) -> NaturalMatrix {
        let mut c = self.clone();
        mod_add_or_sub_mul_matrix_assign(&mut c, true, a, b, m);
        c
    }
}

impl ModSubMulAssign<Self, Self, Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a`, `b`, and `m` by value. The elements of all three matrices must already be
    /// reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(a, b, m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(a, b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: Self, b: Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, &a, &b, &m);
    }
}

impl ModSubMulAssign<Self, Self, &Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a` by value, `b` by value, and `m` by reference. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(a, b, &m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(a, b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: Self, b: Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, &a, &b, m);
    }
}

impl ModSubMulAssign<Self, &Self, Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a` by value, `b` by reference, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(a, &b, m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(a, &b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: Self, b: &Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, &a, b, &m);
    }
}

impl ModSubMulAssign<Self, &Self, &Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a` by value, `b` by reference, and `m` by reference. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(a, &b, &m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(a, &b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: Self, b: &Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, &a, b, m);
    }
}

impl ModSubMulAssign<&Self, Self, Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a` by reference, `b` by value, and `m` by value. The elements of all three
    /// matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(&a, b, m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(&a, b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: &Self, b: Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, a, &b, &m);
    }
}

impl ModSubMulAssign<&Self, Self, &Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a` by reference, `b` by value, and `m` by reference. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(&a, b, &m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(&a, b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: &Self, b: Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, a, &b, m);
    }
}

impl ModSubMulAssign<&Self, &Self, Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a` by reference, `b` by reference, and `m` by value. The elements of all
    /// three matrices must already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(&a, &b, m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(&a, &b, m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: &Self, b: &Self, m: Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, a, b, &m);
    }
}

impl ModSubMulAssign<&Self, &Self, &Natural> for NaturalMatrix {
    /// Subtracts the product of two [`NaturalMatrix`]es from a [`NaturalMatrix`] modulo $m$, in
    /// place, taking `a`, `b`, and `m` by reference. The elements of all three matrices must
    /// already be reduced modulo $m$.
    ///
    /// See the documentation for the [`ModSubMul`] implementation that takes everything by value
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
    /// use malachite_base::num::modular::traits::ModSubMulAssign;
    /// use malachite_nz::natural::Natural;
    /// use malachite_nz::natural_matrix::NaturalMatrix;
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let a = NaturalMatrix::from_str("[1, 2; 3, 4]").unwrap();
    /// let b = NaturalMatrix::from_str("[5, 6; 7, 8]").unwrap();
    /// let m = Natural::from(9u32);
    /// c.mod_sub_mul_assign(&a, &b, &m);
    /// assert_eq!(c.to_string(), "[0, 7; 5, 8]");
    ///
    /// let mut c = NaturalMatrix::from_str("[1, 18446744073709551616]").unwrap();
    /// let a = NaturalMatrix::from_str("[3, 18446744073709551616]").unwrap();
    /// let b = NaturalMatrix::from_str("[18446744073709551615, 3; 4, 5]").unwrap();
    /// let m = Natural::from_str("1000000000000000000000000000057").unwrap();
    /// c.mod_sub_mul_assign(&a, &b, &m);
    /// assert_eq!(
    ///     c.to_string(),
    ///     "[999999999870872791484033138749, 999999999926213023705161793584]"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_mod_mat_submul` from `fmpz_mod_mat/submul.c`, FLINT 3.6.0.
    #[inline]
    fn mod_sub_mul_assign(&mut self, a: &Self, b: &Self, m: &Natural) {
        mod_add_or_sub_mul_matrix_assign(self, true, a, b, m);
    }
}

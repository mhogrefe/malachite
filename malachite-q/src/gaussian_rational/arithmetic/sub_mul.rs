// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::GaussianRational;
use malachite_base::num::arithmetic::traits::{SubMul, SubMulAssign};

// The product and the difference each put their result in lowest terms, as in the `Rational`
// `sub_mul`: the intermediate product is smaller than the unreduced numerator and denominator of
// the whole result would be.

impl SubMul<Self, Self> for GaussianRational {
    type Output = Self;

    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], taking
    /// all three by value.
    ///
    /// $$
    /// f(x, y, z) = x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// assert_eq!(x.sub_mul(y, z).to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul(self, y: Self, z: Self) -> Self {
        self - y * z
    }
}

impl SubMul<Self, &Self> for GaussianRational {
    type Output = Self;

    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], taking
    /// $x$ and $y$ by value and $z$ by reference.
    ///
    /// $$
    /// f(x, y, z) = x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// assert_eq!(x.sub_mul(y, &z).to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul(self, y: Self, z: &Self) -> Self {
        self - y * z
    }
}

impl SubMul<&Self, Self> for GaussianRational {
    type Output = Self;

    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], taking
    /// $x$ and $z$ by value and $y$ by reference.
    ///
    /// $$
    /// f(x, y, z) = x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// assert_eq!(x.sub_mul(&y, z).to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul(self, y: &Self, z: Self) -> Self {
        self - y * z
    }
}

impl SubMul<&Self, &Self> for GaussianRational {
    type Output = Self;

    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], taking
    /// $x$ by value and $y$ and $z$ by reference.
    ///
    /// $$
    /// f(x, y, z) = x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// assert_eq!(x.sub_mul(&y, &z).to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul(self, y: &Self, z: &Self) -> Self {
        self - y * z
    }
}

impl SubMul<&GaussianRational, &GaussianRational> for &GaussianRational {
    type Output = GaussianRational;

    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], taking
    /// all three by reference.
    ///
    /// $$
    /// f(x, y, z) = x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// assert_eq!((&x).sub_mul(&y, &z).to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul(self, y: &GaussianRational, z: &GaussianRational) -> GaussianRational {
        self - y * z
    }
}

impl SubMulAssign<Self, Self> for GaussianRational {
    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], in
    /// place, taking both arguments by value.
    ///
    /// $$
    /// x \gets x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// x.sub_mul_assign(y, z);
    /// assert_eq!(x.to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: Self, z: Self) {
        *self -= y * z;
    }
}

impl SubMulAssign<Self, &Self> for GaussianRational {
    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], in
    /// place, taking $y$ by value and $z$ by reference.
    ///
    /// $$
    /// x \gets x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// x.sub_mul_assign(y, &z);
    /// assert_eq!(x.to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: Self, z: &Self) {
        *self -= y * z;
    }
}

impl SubMulAssign<&Self, Self> for GaussianRational {
    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], in
    /// place, taking $z$ by value and $y$ by reference.
    ///
    /// $$
    /// x \gets x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// x.sub_mul_assign(&y, z);
    /// assert_eq!(x.to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: &Self, z: Self) {
        *self -= y * z;
    }
}

impl SubMulAssign<&Self, &Self> for GaussianRational {
    /// Subtracts the product of two other [`GaussianRational`]s from a [`GaussianRational`], in
    /// place, taking both arguments by reference.
    ///
    /// $$
    /// x \gets x - yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("1/2+i/2").unwrap();
    /// let y = GaussianRational::from_str("2/3-5i/6").unwrap();
    /// let z = GaussianRational::from_str("3-i/4").unwrap();
    /// x.sub_mul_assign(&y, &z);
    /// assert_eq!(x.to_string(), "-31/24+19i/6");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: &Self, z: &Self) {
        *self -= y * z;
    }
}

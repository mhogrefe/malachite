// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use malachite_base::num::arithmetic::traits::{MulSubMul, MulSubMulAssign, SubMul, SubMulAssign};

impl MulSubMul<Self, Self, Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking all four by value.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(y, z, w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: Self, w: Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<Self, Self, &Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$, $y$, and $z$ by value and $w$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(y, z, &w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: Self, w: &Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<Self, &Self, Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$, $y$, and $w$ by value and $z$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(y, &z, w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: &Self, w: Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<Self, &Self, &Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$ and $y$ by value and $z$ and $w$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(y, &z, &w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: &Self, w: &Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<&Self, Self, Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$, $z$, and $w$ by value and $y$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(&y, z, w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: Self, w: Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<&Self, Self, &Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$ and $z$ by value and $y$ and $w$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(&y, z, &w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: Self, w: &Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<&Self, &Self, Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$ and $w$ by value and $y$ and $z$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(&y, &z, w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: &Self, w: Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<&Self, &Self, &Self> for GaussianInteger {
    type Output = Self;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking $x$ by value and $y$, $z$, and $w$ by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!(x.mul_sub_mul(&y, &z, &w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: &Self, w: &Self) -> Self {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMul<&GaussianInteger, &GaussianInteger, &GaussianInteger> for &GaussianInteger {
    type Output = GaussianInteger;

    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// taking all four by reference.
    ///
    /// $$
    /// f(x, y, z, w) = xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// assert_eq!((&x).mul_sub_mul(&y, &z, &w).to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul(
        self,
        y: &GaussianInteger,
        z: &GaussianInteger,
        w: &GaussianInteger,
    ) -> GaussianInteger {
        (self * y).sub_mul(z, w)
    }
}

impl MulSubMulAssign<Self, Self, Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking all three arguments by value.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(y, z, w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: Self, w: Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<Self, Self, &Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking $y$ and $z$ by value and $w$ by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(y, z, &w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: Self, w: &Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<Self, &Self, Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking $y$ and $w$ by value and $z$ by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(y, &z, w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: &Self, w: Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<Self, &Self, &Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking $y$ by value and $z$ and $w$ by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(y, &z, &w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: &Self, w: &Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<&Self, Self, Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking $z$ and $w$ by value and $y$ by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(&y, z, w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: Self, w: Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<&Self, Self, &Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking $z$ by value and $y$ and $w$ by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(&y, z, &w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: Self, w: &Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<&Self, &Self, Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking $w$ by value and $y$ and $z$ by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(&y, &z, w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: &Self, w: Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

impl MulSubMulAssign<&Self, &Self, &Self> for GaussianInteger {
    /// Subtracts the product of one pair of [`GaussianInteger`]s from the product of another pair,
    /// in place, taking all three arguments by reference.
    ///
    /// $$
    /// x \gets xy - zw.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// let w = GaussianInteger::from_str("1-i").unwrap();
    /// x.mul_sub_mul_assign(&y, &z, &w);
    /// assert_eq!(x.to_string(), "3+14i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: &Self, w: &Self) {
        *self *= y;
        self.sub_mul_assign(z, w);
    }
}

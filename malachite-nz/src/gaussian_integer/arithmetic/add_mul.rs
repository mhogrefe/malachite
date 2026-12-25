// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::gaussian_integer::arithmetic::mul::{MulAlgorithm, choose_algorithm, mul_double_word};
use malachite_base::num::arithmetic::traits::{AddMul, AddMulAssign, SubMul, SubMulAssign};

// `x + yz`, computed with the method that suits `yz`. When that is the four products of the parts,
// they are accumulated in `x`, and `yz` is never formed.
fn add_mul_assign_helper(x: &mut GaussianInteger, y: &GaussianInteger, z: &GaussianInteger) {
    match choose_algorithm(y, z) {
        MulAlgorithm::DoubleWord(a, b, c, d) => *x += mul_double_word(a, b, c, d),
        // Aliased operands are left to the multiplication, which squares them.
        MulAlgorithm::Fused if !core::ptr::eq(y, z) => {
            x.real.add_mul_assign(&y.real, &z.real);
            x.real.sub_mul_assign(&y.imaginary, &z.imaginary);
            x.imaginary.add_mul_assign(&y.real, &z.imaginary);
            x.imaginary.add_mul_assign(&y.imaginary, &z.real);
        }
        _ => *x += y * z,
    }
}

fn add_mul_helper(
    x: &GaussianInteger,
    y: &GaussianInteger,
    z: &GaussianInteger,
) -> GaussianInteger {
    match choose_algorithm(y, z) {
        MulAlgorithm::DoubleWord(a, b, c, d) => x + mul_double_word(a, b, c, d),
        MulAlgorithm::Fused if !core::ptr::eq(y, z) => GaussianInteger {
            real: (&x.real)
                .add_mul(&y.real, &z.real)
                .sub_mul(&y.imaginary, &z.imaginary),
            imaginary: (&x.imaginary)
                .add_mul(&y.real, &z.imaginary)
                .add_mul(&y.imaginary, &z.real),
        },
        _ => x + y * z,
    }
}

impl AddMul<Self, Self> for GaussianInteger {
    type Output = Self;

    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, taking all
    /// three by value.
    ///
    /// $$
    /// f(x, y, z) = x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// assert_eq!(x.add_mul(y, z).to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul(mut self, y: Self, z: Self) -> Self {
        add_mul_assign_helper(&mut self, &y, &z);
        self
    }
}

impl AddMul<Self, &Self> for GaussianInteger {
    type Output = Self;

    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, taking $x$ and
    /// $y$ by value and $z$ by reference.
    ///
    /// $$
    /// f(x, y, z) = x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// assert_eq!(x.add_mul(y, &z).to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul(mut self, y: Self, z: &Self) -> Self {
        add_mul_assign_helper(&mut self, &y, z);
        self
    }
}

impl AddMul<&Self, Self> for GaussianInteger {
    type Output = Self;

    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, taking $x$ and
    /// $z$ by value and $y$ by reference.
    ///
    /// $$
    /// f(x, y, z) = x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// assert_eq!(x.add_mul(&y, z).to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul(mut self, y: &Self, z: Self) -> Self {
        add_mul_assign_helper(&mut self, y, &z);
        self
    }
}

impl AddMul<&Self, &Self> for GaussianInteger {
    type Output = Self;

    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, taking $x$ by
    /// value and $y$ and $z$ by reference.
    ///
    /// $$
    /// f(x, y, z) = x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// assert_eq!(x.add_mul(&y, &z).to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul(mut self, y: &Self, z: &Self) -> Self {
        add_mul_assign_helper(&mut self, y, z);
        self
    }
}

impl AddMul<&GaussianInteger, &GaussianInteger> for &GaussianInteger {
    type Output = GaussianInteger;

    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, taking all
    /// three by reference.
    ///
    /// $$
    /// f(x, y, z) = x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// assert_eq!((&x).add_mul(&y, &z).to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul(self, y: &GaussianInteger, z: &GaussianInteger) -> GaussianInteger {
        add_mul_helper(self, y, z)
    }
}

impl AddMulAssign<Self, Self> for GaussianInteger {
    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, in place,
    /// taking both arguments by value.
    ///
    /// $$
    /// x \gets x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// x.add_mul_assign(y, z);
    /// assert_eq!(x.to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: Self, z: Self) {
        add_mul_assign_helper(self, &y, &z);
    }
}

impl AddMulAssign<Self, &Self> for GaussianInteger {
    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, in place,
    /// taking $y$ by value and $z$ by reference.
    ///
    /// $$
    /// x \gets x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// x.add_mul_assign(y, &z);
    /// assert_eq!(x.to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: Self, z: &Self) {
        add_mul_assign_helper(self, &y, z);
    }
}

impl AddMulAssign<&Self, Self> for GaussianInteger {
    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, in place,
    /// taking $z$ by value and $y$ by reference.
    ///
    /// $$
    /// x \gets x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// x.add_mul_assign(&y, z);
    /// assert_eq!(x.to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: &Self, z: Self) {
        add_mul_assign_helper(self, y, &z);
    }
}

impl AddMulAssign<&Self, &Self> for GaussianInteger {
    /// Adds a [`GaussianInteger`] and the product of two other [`GaussianInteger`]s, in place,
    /// taking both arguments by reference.
    ///
    /// $$
    /// x \gets x + yz.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_nz::gaussian_integer::GaussianInteger;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianInteger::from_str("2-3i").unwrap();
    /// let y = GaussianInteger::from_str("-1+4i").unwrap();
    /// let z = GaussianInteger::from_str("5+2i").unwrap();
    /// x.add_mul_assign(&y, &z);
    /// assert_eq!(x.to_string(), "-11+15i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: &Self, z: &Self) {
        add_mul_assign_helper(self, y, z);
    }
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::rational_matrix::RationalMatrix;
use core::ops::{Div, DivAssign};
use malachite_base::matrix::Matrix;

impl Div<Rational> for RationalMatrix {
    type Output = Self;

    /// Divides every element of a [`RationalMatrix`] by a [`Rational`], taking the matrix by value
    /// and the scalar by value.
    ///
    /// The quotient is taken element by element, so the result has the same shape as the matrix.
    ///
    /// $$
    /// f(A, c) = \frac{1}{c}A, \quad \text{where} \quad \left(\frac{1}{c}A\right)_{ij} =
    /// \frac{A_{ij}}{c}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements and of the scalar.
    ///
    /// # Panics
    /// Panics if `c` is zero, even if the matrix has no elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 3, 0]").unwrap();
    /// let c = Rational::from_signeds(3, 4);
    /// assert_eq!((a / c).to_string(), "[2/3, -8/9; 4, 0]");
    /// ```
    #[inline]
    fn div(mut self, c: Rational) -> Self {
        self /= &c;
        self
    }
}

impl Div<&Rational> for RationalMatrix {
    type Output = Self;

    /// Divides every element of a [`RationalMatrix`] by a [`Rational`], taking the matrix by value
    /// and the scalar by reference.
    ///
    /// See the documentation for the [`Div`] implementation that takes the matrix and the scalar by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements and of the scalar.
    ///
    /// # Panics
    /// Panics if `c` is zero, even if the matrix has no elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 3, 0]").unwrap();
    /// let c = Rational::from_signeds(3, 4);
    /// assert_eq!((a / &c).to_string(), "[2/3, -8/9; 4, 0]");
    /// ```
    #[inline]
    fn div(mut self, c: &Rational) -> Self {
        self /= c;
        self
    }
}

impl Div<Rational> for &RationalMatrix {
    type Output = RationalMatrix;

    /// Divides every element of a [`RationalMatrix`] by a [`Rational`], taking the matrix by
    /// reference and the scalar by value.
    ///
    /// See the documentation for the [`Div`] implementation that takes the matrix and the scalar by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements and of the scalar.
    ///
    /// # Panics
    /// Panics if `c` is zero, even if the matrix has no elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 3, 0]").unwrap();
    /// let c = Rational::from_signeds(3, 4);
    /// assert_eq!((&a / c).to_string(), "[2/3, -8/9; 4, 0]");
    /// ```
    #[inline]
    fn div(self, c: Rational) -> RationalMatrix {
        self / &c
    }
}

impl Div<&Rational> for &RationalMatrix {
    type Output = RationalMatrix;

    /// Divides every element of a [`RationalMatrix`] by a [`Rational`], taking the matrix by
    /// reference and the scalar by reference.
    ///
    /// See the documentation for the [`Div`] implementation that takes the matrix and the scalar by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements and of the scalar.
    ///
    /// # Panics
    /// Panics if `c` is zero, even if the matrix has no elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let a = RationalMatrix::from_str("[1/2, -2/3; 3, 0]").unwrap();
    /// let c = Rational::from_signeds(3, 4);
    /// assert_eq!((&a / &c).to_string(), "[2/3, -8/9; 4, 0]");
    /// ```
    fn div(self, c: &Rational) -> RationalMatrix {
        assert_ne!(*c, 0u32, "division by zero");
        RationalMatrix::from_owned_elements(
            self.height(),
            self.width(),
            if *c == 1u32 {
                self.elements.clone()
            } else {
                // Each quotient is reduced by the cross-cancellation of `Rational`'s `Div`.
                self.elements.iter().map(|x| x / c).collect()
            },
        )
    }
}

impl DivAssign<Rational> for RationalMatrix {
    /// Divides every element of a [`RationalMatrix`] by a [`Rational`] in place, taking the scalar
    /// by value.
    ///
    /// See the documentation for the [`Div`] implementation that takes the matrix and the scalar by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements and of the scalar.
    ///
    /// # Panics
    /// Panics if `c` is zero, even if the matrix has no elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let mut a = RationalMatrix::from_str("[1/2, -2/3; 3, 0]").unwrap();
    /// a /= Rational::from_signeds(3, 4);
    /// assert_eq!(a.to_string(), "[2/3, -8/9; 4, 0]");
    /// ```
    #[inline]
    fn div_assign(&mut self, c: Rational) {
        *self /= &c;
    }
}

impl DivAssign<&Rational> for RationalMatrix {
    /// Divides every element of a [`RationalMatrix`] by a [`Rational`] in place, taking the scalar
    /// by reference.
    ///
    /// See the documentation for the [`Div`] implementation that takes the matrix and the scalar by
    /// value for details.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of bits of the
    /// elements and of the scalar.
    ///
    /// # Panics
    /// Panics if `c` is zero, even if the matrix has no elements.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_q::Rational;
    /// use malachite_q::rational_matrix::RationalMatrix;
    ///
    /// let mut a = RationalMatrix::from_str("[1/2, -2/3; 3, 0]").unwrap();
    /// a /= &Rational::from_signeds(3, 4);
    /// assert_eq!(a.to_string(), "[2/3, -8/9; 4, 0]");
    /// ```
    fn div_assign(&mut self, c: &Rational) {
        assert_ne!(*c, 0u32, "division by zero");
        if *c != 1u32 {
            for x in &mut self.elements {
                *x /= c;
            }
        }
    }
}

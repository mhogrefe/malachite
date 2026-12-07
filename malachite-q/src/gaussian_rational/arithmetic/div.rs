// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::GaussianRational;
use crate::gaussian_rational::arithmetic::add::scale;
use crate::gaussian_rational::reduce;
use core::ops::{Div, DivAssign};
use malachite_base::num::arithmetic::traits::{AbsSquared, CheckedDiv, UnsignedAbs};
use malachite_nz::gaussian_integer::GaussianInteger;

// x / y = x.n conj(y.n) y.d / (x.d |y.n|^2), reduced once. A purely real divisor needs no conjugate
// product: x / y = x.n y.d / (x.d y.n), with the sign of y.n moved to the numerator.
fn div_ref_ref(x: &GaussianRational, y: &GaussianRational) -> GaussianRational {
    let (c, d) = (&y.numerator.real, &y.numerator.imaginary);
    assert!(*c != 0u32 || *d != 0u32, "division by zero");
    if *d == 0u32 {
        let n = scale(&x.numerator, &y.denominator);
        let n = if *c > 0u32 {
            n
        } else {
            GaussianInteger {
                real: -n.real,
                imaginary: -n.imaginary,
            }
        };
        return reduce(n, &x.denominator * c.unsigned_abs_ref());
    }
    let conjugate = GaussianInteger {
        real: c.clone(),
        imaginary: -d,
    };
    reduce(
        scale(&(&x.numerator * conjugate), &y.denominator),
        &x.denominator * (&y.numerator).abs_squared().unsigned_abs(),
    )
}

impl Div<Self> for GaussianRational {
    type Output = Self;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking both by value.
    ///
    /// $$
    /// f(x, y) = \frac{x}{y}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if the second [`GaussianRational`] is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!((x / y).to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!((x / y).to_string(), "480/91-138i/91");
    /// ```
    #[inline]
    fn div(self, other: Self) -> Self {
        div_ref_ref(&self, &other)
    }
}

impl Div<&Self> for GaussianRational {
    type Output = Self;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking the first by value
    /// and the second by reference.
    ///
    /// $$
    /// f(x, y) = \frac{x}{y}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if the second [`GaussianRational`] is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!((x / &y).to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!((x / &y).to_string(), "480/91-138i/91");
    /// ```
    #[inline]
    fn div(self, other: &Self) -> Self {
        div_ref_ref(&self, other)
    }
}

impl Div<GaussianRational> for &GaussianRational {
    type Output = GaussianRational;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking the first by
    /// reference and the second by value.
    ///
    /// $$
    /// f(x, y) = \frac{x}{y}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if the second [`GaussianRational`] is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!((&x / y).to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!((&x / y).to_string(), "480/91-138i/91");
    /// ```
    #[inline]
    fn div(self, other: GaussianRational) -> GaussianRational {
        div_ref_ref(self, &other)
    }
}

impl Div<&GaussianRational> for &GaussianRational {
    type Output = GaussianRational;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking both by reference.
    ///
    /// $$
    /// f(x, y) = \frac{x}{y}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if the second [`GaussianRational`] is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!((&x / &y).to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!((&x / &y).to_string(), "480/91-138i/91");
    /// ```
    #[inline]
    fn div(self, other: &GaussianRational) -> GaussianRational {
        div_ref_ref(self, other)
    }
}

impl DivAssign<Self> for GaussianRational {
    /// Divides a [`GaussianRational`] by another [`GaussianRational`] in place, taking the
    /// [`GaussianRational`] on the right-hand side by value.
    ///
    /// $$
    /// x \gets \frac{x}{y}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if the second [`GaussianRational`] is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("22/7+i").unwrap();
    /// x /= GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!(x.to_string(), "480/91-138i/91");
    /// ```
    #[inline]
    fn div_assign(&mut self, other: Self) {
        *self = div_ref_ref(self, &other);
    }
}

impl DivAssign<&Self> for GaussianRational {
    /// Divides a [`GaussianRational`] by another [`GaussianRational`] in place, taking the
    /// [`GaussianRational`] on the right-hand side by reference.
    ///
    /// $$
    /// x \gets \frac{x}{y}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if the second [`GaussianRational`] is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let mut x = GaussianRational::from_str("22/7+i").unwrap();
    /// x /= &GaussianRational::from_str("1/2+i/3").unwrap();
    /// assert_eq!(x.to_string(), "480/91-138i/91");
    /// ```
    #[inline]
    fn div_assign(&mut self, other: &Self) {
        *self = div_ref_ref(self, other);
    }
}

impl CheckedDiv<Self> for GaussianRational {
    type Output = Self;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking both by value.
    /// Returns `None` when the second [`GaussianRational`] is zero, `Some` otherwise.
    ///
    /// $$
    /// f(x, y) = \begin{cases}
    ///     \operatorname{Some}\left ( \frac{x}{y} \right ) & \text{if} \\quad y \neq 0 \\\\
    ///     \text{None} & \text{otherwise}
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::CheckedDiv;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!((x.checked_div(y)).unwrap().to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::ZERO;
    /// assert_eq!(x.checked_div(y), None);
    /// ```
    #[inline]
    fn checked_div(self, other: Self) -> Option<Self> {
        if other.numerator == 0u32 {
            None
        } else {
            Some(div_ref_ref(&self, &other))
        }
    }
}

impl CheckedDiv<&Self> for GaussianRational {
    type Output = Self;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking the first by value
    /// and the second by reference. Returns `None` when the second [`GaussianRational`] is zero,
    /// `Some` otherwise.
    ///
    /// $$
    /// f(x, y) = \begin{cases}
    ///     \operatorname{Some}\left ( \frac{x}{y} \right ) & \text{if} \\quad y \neq 0 \\\\
    ///     \text{None} & \text{otherwise}
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::CheckedDiv;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!((x.checked_div(&y)).unwrap().to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::ZERO;
    /// assert_eq!(x.checked_div(&y), None);
    /// ```
    #[inline]
    fn checked_div(self, other: &Self) -> Option<Self> {
        if other.numerator == 0u32 {
            None
        } else {
            Some(div_ref_ref(&self, other))
        }
    }
}

impl CheckedDiv<GaussianRational> for &GaussianRational {
    type Output = GaussianRational;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking the first by
    /// reference and the second by value. Returns `None` when the second [`GaussianRational`] is
    /// zero, `Some` otherwise.
    ///
    /// $$
    /// f(x, y) = \begin{cases}
    ///     \operatorname{Some}\left ( \frac{x}{y} \right ) & \text{if} \\quad y \neq 0 \\\\
    ///     \text{None} & \text{otherwise}
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::CheckedDiv;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!(((&x).checked_div(y)).unwrap().to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::ZERO;
    /// assert_eq!((&x).checked_div(y), None);
    /// ```
    #[inline]
    fn checked_div(self, other: GaussianRational) -> Option<GaussianRational> {
        if other.numerator == 0u32 {
            None
        } else {
            Some(div_ref_ref(self, &other))
        }
    }
}

impl CheckedDiv<&GaussianRational> for &GaussianRational {
    type Output = GaussianRational;

    /// Divides a [`GaussianRational`] by another [`GaussianRational`], taking both by reference.
    /// Returns `None` when the second [`GaussianRational`] is zero, `Some` otherwise.
    ///
    /// $$
    /// f(x, y) = \begin{cases}
    ///     \operatorname{Some}\left ( \frac{x}{y} \right ) & \text{if} \\quad y \neq 0 \\\\
    ///     \text{None} & \text{otherwise}
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::arithmetic::traits::CheckedDiv;
    /// use malachite_base::num::basic::traits::Zero;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::str::FromStr;
    ///
    /// let x = GaussianRational::from_str("1+i").unwrap();
    /// let y = GaussianRational::from_str("1-i").unwrap();
    /// assert_eq!(((&x).checked_div(&y)).unwrap().to_string(), "i");
    /// let x = GaussianRational::from_str("22/7+i").unwrap();
    /// let y = GaussianRational::ZERO;
    /// assert_eq!((&x).checked_div(&y), None);
    /// ```
    #[inline]
    fn checked_div(self, other: &GaussianRational) -> Option<GaussianRational> {
        if other.numerator == 0u32 {
            None
        } else {
            Some(div_ref_ref(self, other))
        }
    }
}

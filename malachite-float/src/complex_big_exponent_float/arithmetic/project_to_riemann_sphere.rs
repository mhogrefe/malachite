// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use malachite_base::num::arithmetic::traits::{
    ProjectToRiemannSphere, ProjectToRiemannSphereAssign,
};
use malachite_base::num::basic::traits::{Infinity, Zero};

impl ProjectToRiemannSphere for ComplexBigExponentFloat {
    type Output = Self;

    /// Projects a [`ComplexBigExponentFloat`] onto the Riemann sphere, taking it by value.
    ///
    /// The Riemann sphere has only one point at infinity. If either part is infinite, even if the
    /// other part is NaN, the result has real part $\infty$ and an imaginary part of zero. Any
    /// other value is unchanged.
    ///
    /// $$
    /// f(z) = \begin{cases}
    ///     \infty & \text{if} \quad |z|=\infty, \\\\
    ///     z & \text{otherwise}.
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ProjectToRiemannSphere;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let project = |s| {
    ///     ComplexBigExponentFloat::from_str(s)
    ///         .unwrap()
    ///         .project_to_riemann_sphere()
    ///         .to_string()
    /// };
    /// assert_eq!(project("1.5-2.0i"), "1.5-2.0i");
    /// assert_eq!(project("-Infinity-2.0i"), "Infinity");
    /// assert_eq!(project("NaN+Infinity*i"), "Infinity");
    /// ```
    #[inline]
    fn project_to_riemann_sphere(mut self) -> Self {
        self.project_to_riemann_sphere_assign();
        self
    }
}

impl ProjectToRiemannSphere for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Projects a [`ComplexBigExponentFloat`] onto the Riemann sphere, taking it by reference.
    ///
    /// The Riemann sphere has only one point at infinity. If either part is infinite, even if the
    /// other part is NaN, the result has real part $\infty$ and an imaginary part of zero. Any
    /// other value is unchanged.
    ///
    /// $$
    /// f(z) = \begin{cases}
    ///     \infty & \text{if} \quad |z|=\infty, \\\\
    ///     z & \text{otherwise}.
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ProjectToRiemannSphere;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let project = |s| {
    ///     let z = ComplexBigExponentFloat::from_str(s).unwrap();
    ///     (&z).project_to_riemann_sphere().to_string()
    /// };
    /// assert_eq!(project("1.5-2.0i"), "1.5-2.0i");
    /// assert_eq!(project("-Infinity-2.0i"), "Infinity");
    /// assert_eq!(project("NaN+Infinity*i"), "Infinity");
    /// ```
    fn project_to_riemann_sphere(self) -> ComplexBigExponentFloat {
        if abs_is_infinite(&self.real, &self.imaginary) {
            ComplexBigExponentFloat {
                real: BigExponentFloat::INFINITY,
                imaginary: BigExponentFloat::ZERO,
            }
        } else {
            self.clone()
        }
    }
}

impl ProjectToRiemannSphereAssign for ComplexBigExponentFloat {
    /// Projects a [`ComplexBigExponentFloat`] onto the Riemann sphere, in place.
    ///
    /// The Riemann sphere has only one point at infinity. If either part is infinite, even if the
    /// other part is NaN, the result has real part $\infty$ and an imaginary part of zero. Any
    /// other value is unchanged.
    ///
    /// $$
    /// z \gets \begin{cases}
    ///     \infty & \text{if} \quad |z|=\infty, \\\\
    ///     z & \text{otherwise}.
    /// \end{cases}
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ProjectToRiemannSphereAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut z = ComplexBigExponentFloat::from_str("-Infinity-2.0i").unwrap();
    /// z.project_to_riemann_sphere_assign();
    /// assert_eq!(z.to_string(), "Infinity");
    /// ```
    fn project_to_riemann_sphere_assign(&mut self) {
        if abs_is_infinite(&self.real, &self.imaginary) {
            self.real = BigExponentFloat::INFINITY;
            self.imaginary = BigExponentFloat::ZERO;
        }
    }
}

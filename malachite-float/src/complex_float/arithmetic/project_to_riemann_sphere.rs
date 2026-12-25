// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use crate::{ComplexFloat, Float};
use malachite_base::num::arithmetic::traits::{
    ProjectToRiemannSphere, ProjectToRiemannSphereAssign,
};
use malachite_base::num::basic::traits::{Infinity, NegativeZero, Zero};

// The imaginary part of the projection of an infinite value.
const fn projected_imaginary(x: &Float) -> Float {
    if x.is_sign_negative() {
        Float::NEGATIVE_ZERO
    } else {
        Float::ZERO
    }
}

impl ProjectToRiemannSphere for ComplexFloat {
    type Output = Self;

    /// Projects a [`ComplexFloat`] onto the Riemann sphere, taking it by value.
    ///
    /// The Riemann sphere has only one point at infinity. If either part is infinite, even if the
    /// other part is NaN, the result has real part $\infty$ and an imaginary part of zero. The sign
    /// of the zero is that of the imaginary part, or positive if the imaginary part is NaN. Any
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let project = |s| {
    ///     ComplexFloat::from_str(s)
    ///         .unwrap()
    ///         .project_to_riemann_sphere()
    ///         .to_string()
    /// };
    /// assert_eq!(project("1.5-2.0i"), "1.5-2.0i");
    /// assert_eq!(project("-Infinity-2.0i"), "Infinity-0.0i");
    /// assert_eq!(project("NaN+Infinity*i"), "Infinity");
    /// ```
    #[inline]
    fn project_to_riemann_sphere(mut self) -> Self {
        self.project_to_riemann_sphere_assign();
        self
    }
}

impl ProjectToRiemannSphere for &ComplexFloat {
    type Output = ComplexFloat;

    /// Projects a [`ComplexFloat`] onto the Riemann sphere, taking it by reference.
    ///
    /// The Riemann sphere has only one point at infinity. If either part is infinite, even if the
    /// other part is NaN, the result has real part $\infty$ and an imaginary part of zero. The sign
    /// of the zero is that of the imaginary part, or positive if the imaginary part is NaN. Any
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let project = |s| {
    ///     let z = ComplexFloat::from_str(s).unwrap();
    ///     (&z).project_to_riemann_sphere().to_string()
    /// };
    /// assert_eq!(project("1.5-2.0i"), "1.5-2.0i");
    /// assert_eq!(project("-Infinity-2.0i"), "Infinity-0.0i");
    /// assert_eq!(project("NaN+Infinity*i"), "Infinity");
    /// ```
    fn project_to_riemann_sphere(self) -> ComplexFloat {
        if abs_is_infinite(&self.real, &self.imaginary) {
            ComplexFloat {
                real: Float::INFINITY,
                imaginary: projected_imaginary(&self.imaginary),
            }
        } else {
            self.clone()
        }
    }
}

impl ProjectToRiemannSphereAssign for ComplexFloat {
    /// Projects a [`ComplexFloat`] onto the Riemann sphere, in place.
    ///
    /// The Riemann sphere has only one point at infinity. If either part is infinite, even if the
    /// other part is NaN, the result has real part $\infty$ and an imaginary part of zero. The sign
    /// of the zero is that of the imaginary part, or positive if the imaginary part is NaN. Any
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
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut z = ComplexFloat::from_str("-Infinity-2.0i").unwrap();
    /// z.project_to_riemann_sphere_assign();
    /// assert_eq!(z.to_string(), "Infinity-0.0i");
    /// ```
    fn project_to_riemann_sphere_assign(&mut self) {
        if abs_is_infinite(&self.real, &self.imaginary) {
            self.real = Float::INFINITY;
            self.imaginary = projected_imaginary(&self.imaginary);
        }
    }
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::{
    GaussianInteger, PolarComparableGaussianInteger, PolarComparableGaussianIntegerRef,
};
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::AbsSquared;

// The class of the argument of a nonzero a + bi in (-pi, pi]: 0 for (-pi, -pi/2), 1 for [-pi/2, 0),
// 2 for [0, pi/2), and 3 for [pi/2, pi]. On a circle centered at 0, the argument within a class is
// increasing in a for classes 0 and 1, increasing in b for class 2, and decreasing in a for class
// 3.
fn argument_class(x: &GaussianInteger) -> u8 {
    match (x.imaginary < 0u32, x.real > 0u32) {
        (true, false) => 0,
        (true, true) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

fn polar_cmp(x: &GaussianInteger, y: &GaussianInteger) -> Ordering {
    x.abs_squared().cmp(&y.abs_squared()).then_with(|| {
        let class = argument_class(x);
        class.cmp(&argument_class(y)).then_with(|| match class {
            0 | 1 => x.real.cmp(&y.real),
            2 => x.imaginary.cmp(&y.imaginary),
            _ => y.real.cmp(&x.real),
        })
    })
}

impl Ord for PolarComparableGaussianIntegerRef<'_> {
    /// Compares two [`PolarComparableGaussianIntegerRef`]s.
    ///
    /// Values are compared first by norm, the square of the absolute value, and values with the
    /// same norm by argument, taken in $(-\pi, \pi]$. The arguments are compared exactly, without
    /// being computed: on a circle centered at 0, the argument determines which of the four ranges
    /// $(-\pi, -\pi/2)$, $[-\pi/2, 0)$, $[0, \pi/2)$, and $[\pi/2, \pi]$ a value lies in, and
    /// within each range it is monotonic in one of the parts. This is a total order, and its
    /// equality agrees with [`GaussianInteger`] equality.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_nz::gaussian_integer::{GaussianInteger, PolarComparableGaussianIntegerRef};
    /// use std::str::FromStr;
    ///
    /// let mut xs: Vec<GaussianInteger> = ["i", "-1", "2+i", "0", "-1-i", "1", "2-i", "-i", "2"]
    ///     .iter()
    ///     .map(|s| GaussianInteger::from_str(s).unwrap())
    ///     .collect();
    /// xs.sort_by(|x, y| {
    ///     PolarComparableGaussianIntegerRef(x).cmp(&PolarComparableGaussianIntegerRef(y))
    /// });
    /// // norms 0, 1, 1, 1, 1, 2, 4, 5, and 5; equal norms are in order of argument
    /// assert_eq!(
    ///     xs.iter().map(ToString::to_string).collect::<Vec<_>>(),
    ///     ["0", "-i", "1", "i", "-1", "-1-i", "2", "2-i", "2+i"]
    /// );
    /// ```
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        polar_cmp(self.0, other.0)
    }
}

impl PartialOrd for PolarComparableGaussianIntegerRef<'_> {
    /// Compares two [`PolarComparableGaussianIntegerRef`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &PolarComparableGaussianIntegerRef) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PolarComparableGaussianInteger {
    /// Compares two [`PolarComparableGaussianInteger`]s.
    ///
    /// See the documentation for the [`Ord`] implementation of
    /// [`PolarComparableGaussianIntegerRef`].
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        polar_cmp(&self.0, &other.0)
    }
}

#[allow(clippy::non_canonical_partial_ord_impl)]
impl PartialOrd for PolarComparableGaussianInteger {
    /// Compares two [`PolarComparableGaussianInteger`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(polar_cmp(&self.0, &other.0))
    }
}

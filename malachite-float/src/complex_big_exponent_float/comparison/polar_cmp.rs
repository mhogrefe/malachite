// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::{
    ComparableComplexBigExponentFloatRef, PolarComparableComplexBigExponentFloat,
    PolarComparableComplexBigExponentFloatRef,
};
use crate::complex_float::comparison::polar_cmp::polar_cmp_parts;
use core::cmp::Ordering;
use core::fmt::{Debug, Formatter, Result};
use core::hash::{Hash, Hasher};

impl PartialEq for PolarComparableComplexBigExponentFloatRef<'_> {
    /// Compares two [`PolarComparableComplexBigExponentFloatRef`]s for equality, as
    /// [`ComparableComplexBigExponentFloatRef`]s are compared.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, NaN};
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::PolarComparableComplexBigExponentFloatRef;
    ///
    /// let i = ComplexBigExponentFloat::I;
    /// let nan = ComplexBigExponentFloat::NAN;
    /// assert_eq!(
    ///     PolarComparableComplexBigExponentFloatRef(&i),
    ///     PolarComparableComplexBigExponentFloatRef(&i)
    /// );
    /// assert_eq!(
    ///     PolarComparableComplexBigExponentFloatRef(&nan),
    ///     PolarComparableComplexBigExponentFloatRef(&nan)
    /// );
    /// assert_ne!(
    ///     PolarComparableComplexBigExponentFloatRef(&i),
    ///     PolarComparableComplexBigExponentFloatRef(&nan)
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ComparableComplexBigExponentFloatRef(self.0)
            == ComparableComplexBigExponentFloatRef(other.0)
    }
}

impl Eq for PolarComparableComplexBigExponentFloatRef<'_> {}

impl Hash for PolarComparableComplexBigExponentFloatRef<'_> {
    /// Computes a hash of a [`PolarComparableComplexBigExponentFloatRef`], compatible with its
    /// equality.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        ComparableComplexBigExponentFloatRef(self.0).hash(state);
    }
}

impl Debug for PolarComparableComplexBigExponentFloatRef<'_> {
    /// Converts a [`PolarComparableComplexBigExponentFloatRef`] to a [`String`], as
    /// [`ComparableComplexBigExponentFloatRef`]'s [`Debug`] does.
    ///
    /// # Worst-case complexity
    /// Same as that of [`ComparableComplexBigExponentFloatRef`]'s [`Debug`].
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(&ComparableComplexBigExponentFloatRef(self.0), f)
    }
}

impl Ord for PolarComparableComplexBigExponentFloatRef<'_> {
    /// Compares two [`PolarComparableComplexBigExponentFloatRef`]s.
    ///
    /// Values are ordered first by absolute value and then by argument. The argument is in $(-\pi,
    /// \pi]$, so among the values with absolute value 1, $-1$ is the greatest. Values with the same
    /// absolute value and argument are ordered as [`ComparableComplexBigExponentFloatRef`]s are.
    ///
    /// A value with an infinite part has an infinite absolute value; if both parts are infinite,
    /// its argument is an odd multiple of $\pi/4$. Values whose absolute value is NaN come first,
    /// and values with an infinite part and a NaN part come first among the infinite ones.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::PolarComparableComplexBigExponentFloatRef;
    ///
    /// let mut xs = ["i", "-1.0", "2.0+1.0i", "0.0", "-1.0-1.0i", "1.0", "NaN", "-i"]
    ///     .map(|s| ComplexBigExponentFloat::from_str(s).unwrap());
    /// xs.sort_by(|x, y| {
    ///     PolarComparableComplexBigExponentFloatRef(x)
    ///         .cmp(&PolarComparableComplexBigExponentFloatRef(y))
    /// });
    /// assert_eq!(
    ///     xs.map(|x| x.to_string()),
    ///     ["NaN", "0.0", "-1.0i", "1.0", "1.0i", "-1.0", "-1.0-1.0i", "2.0+1.0i"]
    /// );
    /// ```
    fn cmp(&self, other: &Self) -> Ordering {
        let (x, y) = (self.0, other.0);
        polar_cmp_parts(&x.real, &x.imaginary, &y.real, &y.imaginary).then_with(|| {
            ComparableComplexBigExponentFloatRef(x).cmp(&ComparableComplexBigExponentFloatRef(y))
        })
    }
}

impl PartialOrd for PolarComparableComplexBigExponentFloatRef<'_> {
    /// Compares two [`PolarComparableComplexBigExponentFloatRef`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PolarComparableComplexBigExponentFloat {
    /// Compares two [`PolarComparableComplexBigExponentFloat`]s for equality, as
    /// [`ComparableComplexBigExponentFloatRef`]s are compared.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{I, NaN};
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::PolarComparableComplexBigExponentFloat;
    ///
    /// let i = ComplexBigExponentFloat::I;
    /// let nan = ComplexBigExponentFloat::NAN;
    /// assert_eq!(
    ///     PolarComparableComplexBigExponentFloat(i.clone()),
    ///     PolarComparableComplexBigExponentFloat(i.clone())
    /// );
    /// assert_eq!(
    ///     PolarComparableComplexBigExponentFloat(nan.clone()),
    ///     PolarComparableComplexBigExponentFloat(nan.clone())
    /// );
    /// assert_ne!(
    ///     PolarComparableComplexBigExponentFloat(i.clone()),
    ///     PolarComparableComplexBigExponentFloat(nan.clone())
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ComparableComplexBigExponentFloatRef(&self.0)
            == ComparableComplexBigExponentFloatRef(&other.0)
    }
}

impl Eq for PolarComparableComplexBigExponentFloat {}

impl Hash for PolarComparableComplexBigExponentFloat {
    /// Computes a hash of a [`PolarComparableComplexBigExponentFloat`], compatible with its
    /// equality.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        ComparableComplexBigExponentFloatRef(&self.0).hash(state);
    }
}

impl Debug for PolarComparableComplexBigExponentFloat {
    /// Converts a [`PolarComparableComplexBigExponentFloat`] to a [`String`], as
    /// [`ComparableComplexBigExponentFloatRef`]'s [`Debug`] does.
    ///
    /// # Worst-case complexity
    /// Same as that of [`ComparableComplexBigExponentFloatRef`]'s [`Debug`].
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(&ComparableComplexBigExponentFloatRef(&self.0), f)
    }
}

impl Ord for PolarComparableComplexBigExponentFloat {
    /// Compares two [`PolarComparableComplexBigExponentFloat`]s.
    ///
    /// Values are ordered first by absolute value and then by argument. The argument is in $(-\pi,
    /// \pi]$, so among the values with absolute value 1, $-1$ is the greatest. Values with the same
    /// absolute value and argument are ordered as [`ComparableComplexBigExponentFloatRef`]s are.
    ///
    /// A value with an infinite part has an infinite absolute value; if both parts are infinite,
    /// its argument is an odd multiple of $\pi/4$. Values whose absolute value is NaN come first,
    /// and values with an infinite part and a NaN part come first among the infinite ones.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_float::complex_big_exponent_float::PolarComparableComplexBigExponentFloat;
    ///
    /// let mut xs = ["i", "-1.0", "2.0+1.0i", "0.0", "-1.0-1.0i", "1.0", "NaN", "-i"].map(|s| {
    ///     PolarComparableComplexBigExponentFloat(ComplexBigExponentFloat::from_str(s).unwrap())
    /// });
    /// xs.sort();
    /// assert_eq!(
    ///     xs.map(|x| x.0.to_string()),
    ///     ["NaN", "0.0", "-1.0i", "1.0", "1.0i", "-1.0", "-1.0-1.0i", "2.0+1.0i"]
    /// );
    /// ```
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_ref().cmp(&other.as_ref())
    }
}

impl PartialOrd for PolarComparableComplexBigExponentFloat {
    /// Compares two [`PolarComparableComplexBigExponentFloat`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

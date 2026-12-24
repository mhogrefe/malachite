// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComparableComplexFloat, ComparableComplexFloatRef, ComplexFloat};
use core::cmp::Ordering::*;
use malachite_base::num::comparison::traits::{EqAbs, OrdAbs, PartialOrdAbs};

impl EqAbs for ComplexFloat {
    /// Determines whether the absolute values of two [`ComplexFloat`]s are equal.
    ///
    /// The absolute value of a complex number is its distance from the origin. A complex value with
    /// an infinite part is infinite, even if its other part is NaN, and all infinities have the
    /// same absolute value. Otherwise, a value with a NaN part is not equal in absolute value to
    /// anything.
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
    /// use malachite_base::num::comparison::traits::EqAbs;
    /// use malachite_float::ComplexFloat;
    ///
    /// // |3.0+4.0i| = 5
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexFloat::from_str("4.0-3.0i").unwrap();
    /// let z = ComplexFloat::from_str("4.0-4.0i").unwrap();
    /// assert!(x.eq_abs(&y));
    /// assert!(x.ne_abs(&z));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &Self) -> bool {
        self.partial_cmp_abs(other) == Some(Equal)
    }
}

impl EqAbs for ComparableComplexFloatRef<'_> {
    /// Determines whether the absolute values of two [`ComparableComplexFloatRef`]s are equal.
    ///
    /// Values whose absolute value is NaN are equal to each other in absolute value. Precisions are
    /// ignored.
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
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::comparison::traits::EqAbs;
    /// use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
    ///
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexFloat::NAN;
    /// assert!(ComparableComplexFloatRef(&x).eq_abs(&ComparableComplexFloatRef(&y)));
    /// assert!(ComparableComplexFloatRef(&x).ne_abs(&ComparableComplexFloatRef(&z)));
    /// assert!(ComparableComplexFloatRef(&z).eq_abs(&ComparableComplexFloatRef(&z)));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &Self) -> bool {
        self.cmp_abs(other) == Equal
    }
}

impl EqAbs for ComparableComplexFloat {
    /// Determines whether the absolute values of two [`ComparableComplexFloat`]s are equal.
    ///
    /// Values whose absolute value is NaN are equal to each other in absolute value. Precisions are
    /// ignored.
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
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::num::comparison::traits::EqAbs;
    /// use malachite_float::{ComparableComplexFloat, ComplexFloat};
    ///
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let y = ComplexFloat::from_str("-5.0i").unwrap();
    /// let z = ComplexFloat::NAN;
    /// let (x, y, z) = (
    ///     ComparableComplexFloat(x),
    ///     ComparableComplexFloat(y),
    ///     ComparableComplexFloat(z),
    /// );
    /// assert!(x.eq_abs(&y));
    /// assert!(x.ne_abs(&z));
    /// assert!(z.eq_abs(&z));
    /// ```
    #[inline]
    fn eq_abs(&self, other: &Self) -> bool {
        self.cmp_abs(other) == Equal
    }
}

// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::comparison::cmp_abs::{
    ComplexPart, abs_is_infinite, abs_is_nan, partial_cmp_abs_parts,
};
use crate::{
    ComparableComplexFloatRef, PolarComparableComplexFloat, PolarComparableComplexFloatRef,
};
use core::cmp::Ordering::{self, *};
use core::fmt::{Debug, Formatter, Result};
use core::hash::{Hash, Hasher};

// The position of the argument of a zero or infinite a + bi among the possible ones, which are
// multiples of pi/4, following the C function `atan2`: a zero part has a sign, so that -0 is a
// different argument from 0, and -pi from pi.
fn special_argument<T: ComplexPart>(a: &T, b: &T) -> i8 {
    if a.part_is_nan() || b.part_is_nan() {
        return i8::MIN;
    }
    let abs = match (
        b.part_is_infinite(),
        a.part_is_infinite(),
        a.part_is_negative(),
    ) {
        (false, _, false) => 0,
        (true, true, false) => 1,
        (true, false, _) => 2,
        (true, true, true) => 3,
        (false, _, true) => 4,
    };
    if b.part_is_negative() { -1 - abs } else { abs }
}

// The class of the argument of a finite nonzero a + bi: 0 for [-pi, -pi/2], 1 for (-pi/2, 0), and
// also for a negative zero, 2 for [0, pi/2), and 3 for [pi/2, pi]. On a circle centered at 0, the
// argument within a class is increasing in a for classes 0 and 1, increasing in b for class 2, and
// decreasing in a for class 3.
fn argument_class<T: ComplexPart>(a: &T, b: &T) -> u8 {
    let a_positive = !a.part_is_zero() && !a.part_is_negative();
    match (b.part_is_negative(), a_positive) {
        (true, false) => 0,
        (true, true) => 1,
        (false, true) => 2,
        (false, false) => 3,
    }
}

// Compares a + bi with c + di by absolute value and then by argument. NaN absolute values come
// first, and among infinities, NaN arguments do.
pub(crate) fn polar_cmp_parts<T: ComplexPart>(a: &T, b: &T, c: &T, d: &T) -> Ordering {
    match partial_cmp_abs_parts(a, b, c, d) {
        None => abs_is_nan(c, d).cmp(&abs_is_nan(a, b)),
        Some(Equal) => {
            if abs_is_infinite(a, b) || a.part_is_zero() && b.part_is_zero() {
                special_argument(a, b).cmp(&special_argument(c, d))
            } else {
                let class = argument_class(a, b);
                class.cmp(&argument_class(c, d)).then_with(|| {
                    match class {
                        0 | 1 => a.partial_cmp(c),
                        2 => b.partial_cmp(d),
                        _ => c.partial_cmp(a),
                    }
                    .unwrap()
                })
            }
        }
        Some(o) => o,
    }
}

impl PartialEq for PolarComparableComplexFloatRef<'_> {
    /// Compares two [`PolarComparableComplexFloatRef`]s for equality, as
    /// [`ComparableComplexFloatRef`]s are compared.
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
    /// use malachite_float::{ComplexFloat, PolarComparableComplexFloatRef};
    ///
    /// let i = ComplexFloat::I;
    /// let nan = ComplexFloat::NAN;
    /// assert_eq!(
    ///     PolarComparableComplexFloatRef(&i),
    ///     PolarComparableComplexFloatRef(&i)
    /// );
    /// assert_eq!(
    ///     PolarComparableComplexFloatRef(&nan),
    ///     PolarComparableComplexFloatRef(&nan)
    /// );
    /// assert_ne!(
    ///     PolarComparableComplexFloatRef(&i),
    ///     PolarComparableComplexFloatRef(&nan)
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ComparableComplexFloatRef(self.0) == ComparableComplexFloatRef(other.0)
    }
}

impl Eq for PolarComparableComplexFloatRef<'_> {}

impl Hash for PolarComparableComplexFloatRef<'_> {
    /// Computes a hash of a [`PolarComparableComplexFloatRef`], compatible with its equality.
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
        ComparableComplexFloatRef(self.0).hash(state);
    }
}

impl Debug for PolarComparableComplexFloatRef<'_> {
    /// Converts a [`PolarComparableComplexFloatRef`] to a [`String`], as
    /// [`ComparableComplexFloatRef`]'s [`Debug`] does.
    ///
    /// # Worst-case complexity
    /// Same as that of [`ComparableComplexFloatRef`]'s [`Debug`].
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(&ComparableComplexFloatRef(self.0), f)
    }
}

impl Ord for PolarComparableComplexFloatRef<'_> {
    /// Compares two [`PolarComparableComplexFloatRef`]s.
    ///
    /// Values are ordered first by absolute value and then by argument. The argument is that of the
    /// C function `atan2`: since a zero has a sign, it is in $[-\pi, \pi]$, so $-1-0i$, with
    /// argument $-\pi$, is the least value with absolute value 1, and $-1+0i$, with argument $\pi$,
    /// the greatest. Values with the same absolute value and argument are ordered as
    /// [`ComparableComplexFloatRef`]s are.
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
    /// use malachite_float::{ComplexFloat, PolarComparableComplexFloatRef};
    ///
    /// let mut xs = ["i", "-1.0", "2.0+1.0i", "0.0", "-1.0-1.0i", "1.0", "NaN", "-i"]
    ///     .map(|s| ComplexFloat::from_str(s).unwrap());
    /// xs.sort_by(|x, y| {
    ///     PolarComparableComplexFloatRef(x).cmp(&PolarComparableComplexFloatRef(y))
    /// });
    /// assert_eq!(
    ///     xs.map(|x| x.to_string()),
    ///     ["NaN", "0.0", "-1.0i", "1.0", "1.0i", "-1.0", "-1.0-1.0i", "2.0+1.0i"]
    /// );
    /// ```
    fn cmp(&self, other: &Self) -> Ordering {
        let (x, y) = (self.0, other.0);
        polar_cmp_parts(&x.real, &x.imaginary, &y.real, &y.imaginary)
            .then_with(|| ComparableComplexFloatRef(x).cmp(&ComparableComplexFloatRef(y)))
    }
}

impl PartialOrd for PolarComparableComplexFloatRef<'_> {
    /// Compares two [`PolarComparableComplexFloatRef`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PolarComparableComplexFloat {
    /// Compares two [`PolarComparableComplexFloat`]s for equality, as
    /// [`ComparableComplexFloatRef`]s are compared.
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
    /// use malachite_float::{ComplexFloat, PolarComparableComplexFloat};
    ///
    /// let i = ComplexFloat::I;
    /// let nan = ComplexFloat::NAN;
    /// assert_eq!(
    ///     PolarComparableComplexFloat(i.clone()),
    ///     PolarComparableComplexFloat(i.clone())
    /// );
    /// assert_eq!(
    ///     PolarComparableComplexFloat(nan.clone()),
    ///     PolarComparableComplexFloat(nan.clone())
    /// );
    /// assert_ne!(
    ///     PolarComparableComplexFloat(i.clone()),
    ///     PolarComparableComplexFloat(nan.clone())
    /// );
    /// ```
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ComparableComplexFloatRef(&self.0) == ComparableComplexFloatRef(&other.0)
    }
}

impl Eq for PolarComparableComplexFloat {}

impl Hash for PolarComparableComplexFloat {
    /// Computes a hash of a [`PolarComparableComplexFloat`], compatible with its equality.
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
        ComparableComplexFloatRef(&self.0).hash(state);
    }
}

impl Debug for PolarComparableComplexFloat {
    /// Converts a [`PolarComparableComplexFloat`] to a [`String`], as
    /// [`ComparableComplexFloatRef`]'s [`Debug`] does.
    ///
    /// # Worst-case complexity
    /// Same as that of [`ComparableComplexFloatRef`]'s [`Debug`].
    #[inline]
    fn fmt(&self, f: &mut Formatter) -> Result {
        Debug::fmt(&ComparableComplexFloatRef(&self.0), f)
    }
}

impl Ord for PolarComparableComplexFloat {
    /// Compares two [`PolarComparableComplexFloat`]s.
    ///
    /// Values are ordered first by absolute value and then by argument. The argument is that of the
    /// C function `atan2`: since a zero has a sign, it is in $[-\pi, \pi]$, so $-1-0i$, with
    /// argument $-\pi$, is the least value with absolute value 1, and $-1+0i$, with argument $\pi$,
    /// the greatest. Values with the same absolute value and argument are ordered as
    /// [`ComparableComplexFloatRef`]s are.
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
    /// use malachite_float::{ComplexFloat, PolarComparableComplexFloat};
    ///
    /// let mut xs = ["i", "-1.0", "2.0+1.0i", "0.0", "-1.0-1.0i", "1.0", "NaN", "-i"]
    ///     .map(|s| PolarComparableComplexFloat(ComplexFloat::from_str(s).unwrap()));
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

impl PartialOrd for PolarComparableComplexFloat {
    /// Compares two [`PolarComparableComplexFloat`]s.
    ///
    /// See the documentation for the [`Ord`] implementation.
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

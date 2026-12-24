// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::cmp::Ordering::*;
use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};

macro_rules! impl_eq_abs_unsigned {
    ($t: ident) => {
        impl EqAbs<$t> for ComplexBigExponentFloat {
            /// Determines whether the absolute values of a [`ComplexBigExponentFloat`] and an
            /// unsigned primitive integer are equal.
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// equal in absolute value to anything.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the parts of `self`.
            ///
            /// # Examples
            /// See [here](super::eq_abs_primitive_int#eq_abs).
            #[inline]
            fn eq_abs(&self, other: &$t) -> bool {
                self.partial_cmp_abs(other) == Some(Equal)
            }
        }

        impl EqAbs<ComplexBigExponentFloat> for $t {
            /// Determines whether the absolute values of an unsigned primitive integer and a
            /// [`ComplexBigExponentFloat`] are equal.
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// equal in absolute value to anything.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the parts of `other`.
            ///
            /// # Examples
            /// See [here](super::eq_abs_primitive_int#eq_abs).
            #[inline]
            fn eq_abs(&self, other: &ComplexBigExponentFloat) -> bool {
                other.eq_abs(self)
            }
        }
    };
}
apply_to_unsigneds!(impl_eq_abs_unsigned);

macro_rules! impl_eq_abs_signed {
    ($t: ident) => {
        impl EqAbs<$t> for ComplexBigExponentFloat {
            /// Determines whether the absolute values of a [`ComplexBigExponentFloat`] and a signed
            /// primitive integer are equal.
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// equal in absolute value to anything.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the parts of `self`.
            ///
            /// # Examples
            /// See [here](super::eq_abs_primitive_int#eq_abs).
            #[inline]
            fn eq_abs(&self, other: &$t) -> bool {
                self.partial_cmp_abs(other) == Some(Equal)
            }
        }

        impl EqAbs<ComplexBigExponentFloat> for $t {
            /// Determines whether the absolute values of a signed primitive integer and a
            /// [`ComplexBigExponentFloat`] are equal.
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// equal in absolute value to anything.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the parts of `other`.
            ///
            /// # Examples
            /// See [here](super::eq_abs_primitive_int#eq_abs).
            #[inline]
            fn eq_abs(&self, other: &ComplexBigExponentFloat) -> bool {
                other.eq_abs(self)
            }
        }
    };
}
apply_to_signeds!(impl_eq_abs_signed);

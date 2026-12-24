// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat};
use core::cmp::Ordering;
use malachite_base::num::comparison::traits::PartialOrdAbs;

macro_rules! impl_partial_cmp_abs_unsigned {
    ($t: ident) => {
        impl PartialOrdAbs<$t> for ComplexBigExponentFloat {
            /// Compares the absolute values of a [`ComplexBigExponentFloat`] and an unsigned
            /// primitive integer.
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// comparable to anything.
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
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            #[inline]
            fn partial_cmp_abs(&self, other: &$t) -> Option<Ordering> {
                self.partial_cmp_abs(&BigExponentFloat::from(*other))
            }
        }

        impl PartialOrdAbs<ComplexBigExponentFloat> for $t {
            /// Compares the absolute values of an unsigned primitive integer and a
            /// [`ComplexBigExponentFloat`].
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// comparable to anything.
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
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            #[inline]
            fn partial_cmp_abs(&self, other: &ComplexBigExponentFloat) -> Option<Ordering> {
                other.partial_cmp_abs(self).map(Ordering::reverse)
            }
        }
    };
}
apply_to_unsigneds!(impl_partial_cmp_abs_unsigned);

macro_rules! impl_partial_cmp_abs_signed {
    ($t: ident) => {
        impl PartialOrdAbs<$t> for ComplexBigExponentFloat {
            /// Compares the absolute values of a [`ComplexBigExponentFloat`] and a signed primitive
            /// integer.
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// comparable to anything.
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
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            #[inline]
            fn partial_cmp_abs(&self, other: &$t) -> Option<Ordering> {
                self.partial_cmp_abs(&BigExponentFloat::from(*other))
            }
        }

        impl PartialOrdAbs<ComplexBigExponentFloat> for $t {
            /// Compares the absolute values of a signed primitive integer and a
            /// [`ComplexBigExponentFloat`].
            ///
            /// The absolute value of a complex number is its distance from the origin. A complex
            /// value with an infinite part is infinite, even if its other part is NaN, and all
            /// infinities have the same absolute value. Otherwise, a value with a NaN part is not
            /// comparable to anything.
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
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            #[inline]
            fn partial_cmp_abs(&self, other: &ComplexBigExponentFloat) -> Option<Ordering> {
                other.partial_cmp_abs(self).map(Ordering::reverse)
            }
        }
    };
}
apply_to_signeds!(impl_partial_cmp_abs_signed);

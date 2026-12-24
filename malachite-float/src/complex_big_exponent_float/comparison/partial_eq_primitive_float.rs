// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;

macro_rules! impl_partial_eq_primitive_float {
    ($t: ident) => {
        impl PartialEq<$t> for ComplexBigExponentFloat {
            /// Determines whether a [`ComplexBigExponentFloat`] is equal to a primitive float.
            ///
            /// They are equal when the imaginary part of the [`ComplexBigExponentFloat`] is zero
            /// and its real part is equal to the primitive float. A value with a NaN part is not
            /// equal to anything, and neither is a NaN primitive float. Zeros of either sign are
            /// equal.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the parts of `self`.
            ///
            /// # Examples
            /// See [here](super::partial_eq_primitive_float#partial_eq).
            #[inline]
            fn eq(&self, other: &$t) -> bool {
                self.imaginary == 0u32 && self.real == *other
            }
        }

        impl PartialEq<ComplexBigExponentFloat> for $t {
            /// Determines whether a primitive float is equal to a [`ComplexBigExponentFloat`].
            ///
            /// They are equal when the imaginary part of the [`ComplexBigExponentFloat`] is zero
            /// and its real part is equal to the primitive float. A value with a NaN part is not
            /// equal to anything, and neither is a NaN primitive float. Zeros of either sign are
            /// equal.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the parts of `other`.
            ///
            /// # Examples
            /// See [here](super::partial_eq_primitive_float#partial_eq).
            #[inline]
            fn eq(&self, other: &ComplexBigExponentFloat) -> bool {
                *other == *self
            }
        }
    };
}
apply_to_primitive_floats!(impl_partial_eq_primitive_float);

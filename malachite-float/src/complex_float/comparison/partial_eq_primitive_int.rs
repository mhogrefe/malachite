// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;

macro_rules! impl_partial_eq_unsigned {
    ($t: ident) => {
        impl PartialEq<$t> for ComplexFloat {
            /// Determines whether a [`ComplexFloat`] is equal to an unsigned primitive integer.
            ///
            /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real
            /// part is equal to the integer. A value with a NaN or infinite part is not equal to
            /// any integer. Zeros of either sign are equal.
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
            /// See [here](super::partial_eq_primitive_int#partial_eq).
            #[inline]
            fn eq(&self, other: &$t) -> bool {
                self.imaginary == 0u32 && self.real == *other
            }
        }

        impl PartialEq<ComplexFloat> for $t {
            /// Determines whether an unsigned primitive integer is equal to a [`ComplexFloat`].
            ///
            /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real
            /// part is equal to the integer. A value with a NaN or infinite part is not equal to
            /// any integer. Zeros of either sign are equal.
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
            /// See [here](super::partial_eq_primitive_int#partial_eq).
            #[inline]
            fn eq(&self, other: &ComplexFloat) -> bool {
                *other == *self
            }
        }
    };
}
apply_to_unsigneds!(impl_partial_eq_unsigned);

macro_rules! impl_partial_eq_signed {
    ($t: ident) => {
        impl PartialEq<$t> for ComplexFloat {
            /// Determines whether a [`ComplexFloat`] is equal to a signed primitive integer.
            ///
            /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real
            /// part is equal to the integer. A value with a NaN or infinite part is not equal to
            /// any integer. Zeros of either sign are equal.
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
            /// See [here](super::partial_eq_primitive_int#partial_eq).
            #[inline]
            fn eq(&self, other: &$t) -> bool {
                self.imaginary == 0u32 && self.real == *other
            }
        }

        impl PartialEq<ComplexFloat> for $t {
            /// Determines whether a signed primitive integer is equal to a [`ComplexFloat`].
            ///
            /// They are equal when the imaginary part of the [`ComplexFloat`] is zero and its real
            /// part is equal to the integer. A value with a NaN or infinite part is not equal to
            /// any integer. Zeros of either sign are equal.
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
            /// See [here](super::partial_eq_primitive_int#partial_eq).
            #[inline]
            fn eq(&self, other: &ComplexFloat) -> bool {
                *other == *self
            }
        }
    };
}
apply_to_signeds!(impl_partial_eq_signed);

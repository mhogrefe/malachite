// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::gaussian_rational::GaussianRational;
use core::cmp::Ordering::{self, Greater};
use malachite_base::num::arithmetic::traits::AbsSquared;
use malachite_base::num::comparison::traits::PartialOrdAbs;

macro_rules! impl_unsigned {
    ($t: ident) => {
        impl PartialOrdAbs<$t> for GaussianRational {
            /// Compares the absolute values of a [`GaussianRational`] and an unsigned primitive
            /// integer.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`.
            ///
            /// # Examples
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            fn partial_cmp_abs(&self, other: &$t) -> Option<Ordering> {
                if self.numerator.imaginary == 0u32 {
                    self.real().partial_cmp_abs(other)
                } else if self.numerator.real == 0u32 {
                    self.imaginary().partial_cmp_abs(other)
                } else if !self.real().lt_abs(other) || !self.imaginary().lt_abs(other) {
                    Some(Greater)
                } else {
                    Some(
                        self.abs_squared()
                            .cmp(&Rational::from(*other).abs_squared()),
                    )
                }
            }
        }

        impl PartialOrdAbs<GaussianRational> for $t {
            /// Compares the absolute values of an unsigned primitive integer and a
            /// [`GaussianRational`].
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `other`.
            ///
            /// # Examples
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            #[inline]
            fn partial_cmp_abs(&self, other: &GaussianRational) -> Option<Ordering> {
                other.partial_cmp_abs(self).map(Ordering::reverse)
            }
        }
    };
}
apply_to_unsigneds!(impl_unsigned);

macro_rules! impl_signed {
    ($t: ident) => {
        impl PartialOrdAbs<$t> for GaussianRational {
            /// Compares the absolute values of a [`GaussianRational`] and a signed primitive
            /// integer.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`.
            ///
            /// # Examples
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            fn partial_cmp_abs(&self, other: &$t) -> Option<Ordering> {
                if self.numerator.imaginary == 0u32 {
                    self.real().partial_cmp_abs(other)
                } else if self.numerator.real == 0u32 {
                    self.imaginary().partial_cmp_abs(other)
                } else if !self.real().lt_abs(other) || !self.imaginary().lt_abs(other) {
                    Some(Greater)
                } else {
                    Some(
                        self.abs_squared()
                            .cmp(&Rational::from(*other).abs_squared()),
                    )
                }
            }
        }

        impl PartialOrdAbs<GaussianRational> for $t {
            /// Compares the absolute values of a signed primitive integer and a
            /// [`GaussianRational`].
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n \log n \log\log n)$
            ///
            /// $M(n) = O(n \log n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `other`.
            ///
            /// # Examples
            /// See [here](super::partial_cmp_abs_primitive_int#partial_cmp_abs).
            #[inline]
            fn partial_cmp_abs(&self, other: &GaussianRational) -> Option<Ordering> {
                other.partial_cmp_abs(self).map(Ordering::reverse)
            }
        }
    };
}
apply_to_signeds!(impl_signed);

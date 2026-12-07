// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::GaussianRational;
use core::cmp::min;
use core::mem::take;
use core::ops::{Shl, ShlAssign};
use malachite_base::num::conversion::traits::ExactFrom;

// x * 2^k: twos cancel against the denominator's first, and the rest go to the numerator. The
// result is reduced: if any twos go to the numerator, the denominator has become odd.
pub(crate) fn shl_unsigned<T>(x: GaussianRational, k: T) -> GaussianRational
where
    u64: TryFrom<T>,
{
    if x.numerator == 0u32 {
        return x;
    }
    let k = u64::exact_from(k);
    let GaussianRational {
        mut numerator,
        mut denominator,
    } = x;
    let t = min(k, denominator.trailing_zeros().unwrap());
    denominator >>= t;
    if k != t {
        numerator.real <<= k - t;
        numerator.imaginary <<= k - t;
    }
    GaussianRational {
        numerator,
        denominator,
    }
}

// x / 2^k: twos cancel against those common to both parts of the numerator first, and the rest go
// to the denominator. The result is reduced: if any twos go to the denominator, a part of the
// numerator has become odd.
pub(crate) fn shr_unsigned<T>(x: GaussianRational, k: T) -> GaussianRational
where
    u64: TryFrom<T>,
{
    if x.numerator == 0u32 {
        return x;
    }
    let k = u64::exact_from(k);
    let GaussianRational {
        mut numerator,
        mut denominator,
    } = x;
    let t = [Some(k), numerator.real.trailing_zeros(), numerator.imaginary.trailing_zeros()]
        .into_iter()
        .flatten()
        .min()
        .unwrap();
    if t != 0 {
        numerator.real >>= t;
        numerator.imaginary >>= t;
    }
    denominator <<= k - t;
    GaussianRational {
        numerator,
        denominator,
    }
}

macro_rules! impl_shl_unsigned {
    ($t:ident) => {
        impl Shl<$t> for GaussianRational {
            type Output = GaussianRational;

            /// Left-shifts a [`GaussianRational`] (multiplies it by a power of 2), taking it by
            /// value. Both parts are shifted.
            ///
            /// $$
            /// f(x, k) = x2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n, m) = O(n + m)$
            ///
            /// $M(n, m) = O(n + m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`, and $m$ is `bits`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> GaussianRational {
                shl_unsigned(self, bits)
            }
        }

        impl Shl<$t> for &GaussianRational {
            type Output = GaussianRational;

            /// Left-shifts a [`GaussianRational`] (multiplies it by a power of 2), taking it by
            /// reference. Both parts are shifted.
            ///
            /// $$
            /// f(x, k) = x2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n, m) = O(n + m)$
            ///
            /// $M(n, m) = O(n + m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`, and $m$ is `bits`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> GaussianRational {
                shl_unsigned(self.clone(), bits)
            }
        }

        impl ShlAssign<$t> for GaussianRational {
            /// Left-shifts a [`GaussianRational`] (multiplies it by a power of 2), in place. Both
            /// parts are shifted.
            ///
            /// $$
            /// x \gets x2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n, m) = O(n + m)$
            ///
            /// $M(n, m) = O(n + m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`, and $m$ is `bits`.
            ///
            /// # Examples
            /// See [here](super::shl#shl_assign).
            #[inline]
            fn shl_assign(&mut self, bits: $t) {
                *self = shl_unsigned(take(self), bits);
            }
        }
    };
}
apply_to_unsigneds!(impl_shl_unsigned);

macro_rules! impl_shl_signed {
    ($t:ident) => {
        impl Shl<$t> for GaussianRational {
            type Output = GaussianRational;

            /// Left-shifts a [`GaussianRational`] (multiplies it or divides it by a power of 2),
            /// taking it by value. Both parts are shifted.
            ///
            /// $$
            /// f(x, k) = x2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n, m) = O(n + m)$
            ///
            /// $M(n, m) = O(n + m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`, and $m$ is `max(bits,
            /// 0)`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> GaussianRational {
                if bits >= 0 {
                    shl_unsigned(self, bits.unsigned_abs())
                } else {
                    shr_unsigned(self, bits.unsigned_abs())
                }
            }
        }

        impl Shl<$t> for &GaussianRational {
            type Output = GaussianRational;

            /// Left-shifts a [`GaussianRational`] (multiplies it or divides it by a power of 2),
            /// taking it by reference. Both parts are shifted.
            ///
            /// $$
            /// f(x, k) = x2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n, m) = O(n + m)$
            ///
            /// $M(n, m) = O(n + m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`, and $m$ is `max(bits,
            /// 0)`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> GaussianRational {
                if bits >= 0 {
                    shl_unsigned(self.clone(), bits.unsigned_abs())
                } else {
                    shr_unsigned(self.clone(), bits.unsigned_abs())
                }
            }
        }

        impl ShlAssign<$t> for GaussianRational {
            /// Left-shifts a [`GaussianRational`] (multiplies it or divides it by a power of 2), in
            /// place. Both parts are shifted.
            ///
            /// $$
            /// x \gets x2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n, m) = O(n + m)$
            ///
            /// $M(n, m) = O(n + m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of
            /// significant bits of the real and imaginary parts of `self`, and $m$ is `max(bits,
            /// 0)`.
            ///
            /// # Examples
            /// See [here](super::shl#shl_assign).
            #[inline]
            fn shl_assign(&mut self, bits: $t) {
                let x = take(self);
                *self = if bits >= 0 {
                    shl_unsigned(x, bits.unsigned_abs())
                } else {
                    shr_unsigned(x, bits.unsigned_abs())
                };
            }
        }
    };
}
apply_to_signeds!(impl_shl_signed);

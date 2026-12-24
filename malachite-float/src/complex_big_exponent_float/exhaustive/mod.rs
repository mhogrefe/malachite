// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::exhaustive::{
    ExhaustiveBigExponentFloats, exhaustive_big_exponent_floats,
    exhaustive_finite_big_exponent_floats,
};
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use core::iter::Map;
use malachite_base::num::conversion::traits::ImaginaryFrom;
use malachite_base::tuples::exhaustive::{ExhaustivePairs1Input, exhaustive_pairs_from_single};

#[doc(hidden)]
pub type ExhaustiveComplexBigExponentFloatsFromSingle =
    Map<ExhaustiveBigExponentFloats, fn(BigExponentFloat) -> ComplexBigExponentFloat>;

#[doc(hidden)]
pub type ExhaustiveComplexBigExponentFloatsFromPairs = Map<
    ExhaustivePairs1Input<ExhaustiveBigExponentFloats>,
    fn((BigExponentFloat, BigExponentFloat)) -> ComplexBigExponentFloat,
>;

/// Generates all [`ComplexBigExponentFloat`]s whose imaginary part is zero, with the real parts in
/// the order of [`exhaustive_big_exponent_floats`]. The real part may be NaN or infinite.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n) = O(n)$
///
/// $M(n) = O(n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts of
/// the output.
///
/// # Examples
/// ```
/// use itertools::Itertools;
/// use malachite_base::strings::ToDebugString;
/// use malachite_float::complex_big_exponent_float::exhaustive::*;
///
/// // The values are written exactly, in hexadecimal.
/// assert_eq!(
///     exhaustive_real_complex_big_exponent_floats()
///         .take(10)
///         .map(|z| z.to_debug_string())
///         .collect_vec(),
///     &[
///         "NaN",
///         "Infinity",
///         "-Infinity",
///         "0x0.0",
///         "0x1.0",
///         "-0x1.0",
///         "0x2.0",
///         "-0x2.0",
///         "0x1.8",
///         "-0x1.8",
///     ]
/// );
/// ```
#[inline]
pub fn exhaustive_real_complex_big_exponent_floats() -> ExhaustiveComplexBigExponentFloatsFromSingle
{
    exhaustive_big_exponent_floats().map(ComplexBigExponentFloat::from)
}

/// Generates all [`ComplexBigExponentFloat`]s whose real part is zero, with the imaginary parts in
/// the order of [`exhaustive_big_exponent_floats`]. The imaginary part may be NaN or infinite.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n) = O(n)$
///
/// $M(n) = O(n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts of
/// the output.
///
/// # Examples
/// ```
/// use itertools::Itertools;
/// use malachite_base::strings::ToDebugString;
/// use malachite_float::complex_big_exponent_float::exhaustive::*;
///
/// // The values are written exactly, in hexadecimal.
/// assert_eq!(
///     exhaustive_imaginary_complex_big_exponent_floats()
///         .take(10)
///         .map(|z| z.to_debug_string())
///         .collect_vec(),
///     &[
///         "NaN*i",
///         "Infinity*i",
///         "-Infinity*i",
///         "0x0.0",
///         "0x1.0i",
///         "-0x1.0i",
///         "0x2.0i",
///         "-0x2.0i",
///         "0x1.8i",
///         "-0x1.8i",
///     ]
/// );
/// ```
#[inline]
pub fn exhaustive_imaginary_complex_big_exponent_floats()
-> ExhaustiveComplexBigExponentFloatsFromSingle {
    exhaustive_big_exponent_floats().map(ComplexBigExponentFloat::imaginary_from)
}

pub(crate) fn complex_big_exponent_float_from_pair(
    (imaginary, real): (BigExponentFloat, BigExponentFloat),
) -> ComplexBigExponentFloat {
    ComplexBigExponentFloat { real, imaginary }
}

/// Generates all [`ComplexBigExponentFloat`]s whose real and imaginary parts are both finite. The
/// parts are generated roughly in the order of [`exhaustive_finite_big_exponent_floats`],
/// interleaved fairly by a bit distributor.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n) = O(n)$
///
/// $M(n) = O(n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts of
/// the output.
///
/// # Examples
/// ```
/// use itertools::Itertools;
/// use malachite_base::strings::ToDebugString;
/// use malachite_float::complex_big_exponent_float::exhaustive::*;
///
/// // The values are written exactly, in hexadecimal.
/// assert_eq!(
///     exhaustive_finite_complex_big_exponent_floats()
///         .take(10)
///         .map(|z| z.to_debug_string())
///         .collect_vec(),
///     &[
///         "0x0.0",
///         "0x1.0",
///         "0x1.0i",
///         "0x1.0+0x1.0i",
///         "-0x1.0",
///         "0x2.0",
///         "-0x1.0+0x1.0i",
///         "0x2.0+0x1.0i",
///         "-0x1.0i",
///         "0x1.0-0x1.0i",
///     ]
/// );
/// ```
#[inline]
#[cfg_attr(dylint_lib = "malachite_lints", expect(long_lines))]
pub fn exhaustive_finite_complex_big_exponent_floats() -> ExhaustiveComplexBigExponentFloatsFromPairs
{
    exhaustive_pairs_from_single(exhaustive_finite_big_exponent_floats())
        .map(complex_big_exponent_float_from_pair)
}

/// Generates all [`ComplexBigExponentFloat`]s. The real and imaginary parts are generated roughly
/// in the order of [`exhaustive_big_exponent_floats`], interleaved fairly by a bit distributor.
///
/// The output length is infinite.
///
/// # Worst-case complexity per iteration
/// $T(n) = O(n)$
///
/// $M(n) = O(n)$
///
/// where $T$ is time, $M$ is additional memory, and $n$ is the maximum complexity of the parts of
/// the output.
///
/// # Examples
/// ```
/// use itertools::Itertools;
/// use malachite_base::strings::ToDebugString;
/// use malachite_float::complex_big_exponent_float::exhaustive::*;
///
/// // The values are written exactly, in hexadecimal.
/// assert_eq!(
///     exhaustive_complex_big_exponent_floats()
///         .take(10)
///         .map(|z| z.to_debug_string())
///         .collect_vec(),
///     &[
///         "NaN+NaN*i",
///         "Infinity+NaN*i",
///         "NaN+Infinity*i",
///         "Infinity+Infinity*i",
///         "-Infinity+NaN*i",
///         "NaN*i",
///         "-Infinity+Infinity*i",
///         "Infinity*i",
///         "NaN-Infinity*i",
///         "Infinity-Infinity*i",
///     ]
/// );
/// ```
#[inline]
pub fn exhaustive_complex_big_exponent_floats() -> ExhaustiveComplexBigExponentFloatsFromPairs {
    exhaustive_pairs_from_single(exhaustive_big_exponent_floats())
        .map(complex_big_exponent_float_from_pair)
}

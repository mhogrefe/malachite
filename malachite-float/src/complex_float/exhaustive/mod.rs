// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::float::exhaustive::{ExhaustiveFloats, exhaustive_finite_floats, exhaustive_floats};
use crate::{ComplexFloat, Float};
use core::iter::Map;
use malachite_base::num::conversion::traits::ImaginaryFrom;
use malachite_base::tuples::exhaustive::{ExhaustivePairs1Input, exhaustive_pairs_from_single};

#[doc(hidden)]
pub type ExhaustiveComplexFloatsFromSingle = Map<ExhaustiveFloats, fn(Float) -> ComplexFloat>;

#[doc(hidden)]
pub type ExhaustiveComplexFloatsFromPairs =
    Map<ExhaustivePairs1Input<ExhaustiveFloats>, fn((Float, Float)) -> ComplexFloat>;

/// Generates all [`ComplexFloat`]s whose imaginary part is positive zero, with the real parts in
/// the order of [`exhaustive_floats`]. The real part may be NaN or infinite.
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
/// use malachite_float::ComparableComplexFloat;
/// use malachite_float::complex_float::exhaustive::exhaustive_real_complex_floats;
///
/// // The number after each `#` is a precision.
/// assert_eq!(
///     exhaustive_real_complex_floats()
///         .take(10)
///         .map(|z| ComparableComplexFloat(z).to_string())
///         .collect_vec(),
///     &[
///         "NaN",
///         "Infinity",
///         "-Infinity",
///         "0.0",
///         "-0.0",
///         "1.0#1",
///         "-1.0#1",
///         "2.0#1",
///         "-2.0#1",
///         "1.0#2",
///     ]
/// );
/// ```
#[inline]
pub fn exhaustive_real_complex_floats() -> ExhaustiveComplexFloatsFromSingle {
    exhaustive_floats().map(ComplexFloat::from)
}

/// Generates all [`ComplexFloat`]s whose real part is positive zero, with the imaginary parts in
/// the order of [`exhaustive_floats`]. The imaginary part may be NaN or infinite.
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
/// use malachite_float::ComparableComplexFloat;
/// use malachite_float::complex_float::exhaustive::exhaustive_imaginary_complex_floats;
///
/// // The number after each `#` is a precision.
/// assert_eq!(
///     exhaustive_imaginary_complex_floats()
///         .take(10)
///         .map(|z| ComparableComplexFloat(z).to_string())
///         .collect_vec(),
///     &[
///         "NaN*i",
///         "Infinity*i",
///         "-Infinity*i",
///         "0.0",
///         "-0.0i",
///         "1.0#1i",
///         "-1.0#1i",
///         "2.0#1i",
///         "-2.0#1i",
///         "1.0#2i",
///     ]
/// );
/// ```
#[inline]
pub fn exhaustive_imaginary_complex_floats() -> ExhaustiveComplexFloatsFromSingle {
    exhaustive_floats().map(ComplexFloat::imaginary_from)
}

pub(crate) fn complex_float_from_pair((imaginary, real): (Float, Float)) -> ComplexFloat {
    ComplexFloat { real, imaginary }
}

/// Generates all [`ComplexFloat`]s whose real and imaginary parts are both finite. The parts are
/// generated roughly in the order of [`exhaustive_finite_floats`], interleaved fairly by a bit
/// distributor.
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
/// use malachite_float::ComparableComplexFloat;
/// use malachite_float::complex_float::exhaustive::exhaustive_finite_complex_floats;
///
/// // The number after each `#` is a precision.
/// assert_eq!(
///     exhaustive_finite_complex_floats()
///         .take(10)
///         .map(|z| ComparableComplexFloat(z).to_string())
///         .collect_vec(),
///     &[
///         "0.0",
///         "-0.0",
///         "-0.0i",
///         "-0.0-0.0i",
///         "1.0#1",
///         "-1.0#1",
///         "1.0#1-0.0i",
///         "-1.0#1-0.0i",
///         "1.0#1i",
///         "-0.0+1.0#1i",
///     ]
/// );
/// ```
#[inline]
pub fn exhaustive_finite_complex_floats() -> ExhaustiveComplexFloatsFromPairs {
    exhaustive_pairs_from_single(exhaustive_finite_floats()).map(complex_float_from_pair)
}

/// Generates all [`ComplexFloat`]s. The real and imaginary parts are generated roughly in the order
/// of [`exhaustive_floats`], interleaved fairly by a bit distributor.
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
/// use malachite_float::ComparableComplexFloat;
/// use malachite_float::complex_float::exhaustive::exhaustive_complex_floats;
///
/// // The number after each `#` is a precision.
/// assert_eq!(
///     exhaustive_complex_floats()
///         .take(10)
///         .map(|z| ComparableComplexFloat(z).to_string())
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
pub fn exhaustive_complex_floats() -> ExhaustiveComplexFloatsFromPairs {
    exhaustive_pairs_from_single(exhaustive_floats()).map(complex_float_from_pair)
}

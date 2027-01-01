// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Taking the AGM (arithmetic-geometric mean) of two
/// [`ComplexBigExponentFloat`](super::ComplexBigExponentFloat)s.
pub mod agm;
/// Taking the AGM (arithmetic-geometric mean) of two
/// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, returning a
/// [`ComplexBigExponentFloat`](super::ComplexBigExponentFloat).
pub mod agm_gaussian_rational;
pub(crate) mod agm_parts;

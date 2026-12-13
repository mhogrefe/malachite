// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// An implementation of [`Factor`](malachite_base::num::factorization::traits::Factor) for
/// [`GaussianInteger`](crate::gaussian_integer::GaussianInteger), and
/// [`GaussianIntegerFactors`](factor::GaussianIntegerFactors), the factorizations it returns.
pub mod factor;
/// An implementation of [`IsPrime`](malachite_base::num::factorization::traits::IsPrime) for
/// [`GaussianInteger`](crate::gaussian_integer::GaussianInteger).
pub mod is_prime;
/// An implementation of
/// [`IsProbablePrime`](malachite_base::num::factorization::traits::IsProbablePrime) for
/// [`GaussianInteger`](crate::gaussian_integer::GaussianInteger).
pub mod is_probable_prime;
/// Functions for removing the largest power of $1 + i$, the prime above 2, from a
/// [`GaussianInteger`](crate::gaussian_integer::GaussianInteger).
pub mod remove_one_plus_i;

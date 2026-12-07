// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_rational::{GaussianRational, SerdeGaussianRational};
use alloc::string::{String, ToString};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::number_theory::traits::{CoprimeWith, Gcd};

impl From<GaussianRational> for SerdeGaussianRational {
    #[inline]
    fn from(x: GaussianRational) -> Self {
        Self {
            numerator: x.numerator,
            denominator: x.denominator,
        }
    }
}

impl TryFrom<SerdeGaussianRational> for GaussianRational {
    type Error = String;

    // The conditions are the ones `GaussianRational::is_valid` checks. They are spelled out here
    // rather than deferring to it because that function is only built for testing. The numerator
    // needs no checking of its own: it arrives as a `GaussianInteger`, which has already been
    // through its own validation.
    fn try_from(x: SerdeGaussianRational) -> Result<Self, String> {
        if x.denominator == 0u32 {
            return Err("Denominator is zero".to_string());
        }
        if x.numerator == 0u32 {
            return if x.denominator == 1u32 {
                Ok(Self::ZERO)
            } else {
                Err("Zero's denominator is not 1".to_string())
            };
        }
        if !(&x.denominator)
            .gcd(x.numerator.real.unsigned_abs_ref())
            .coprime_with(x.numerator.imaginary.unsigned_abs_ref())
        {
            return Err("Numerator and denominator are not relatively prime".to_string());
        }
        Ok(Self {
            numerator: x.numerator,
            denominator: x.denominator,
        })
    }
}

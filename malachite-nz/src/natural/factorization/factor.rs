// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2008, 2009 William Hart
//
//      Copyright © 2010 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::{Natural, WIDTH_MINUS_2};
use crate::platform::Limb;
use alloc::vec::Vec;
use malachite_base::num::factorization::traits::Factor;
use malachite_base::num::logic::traits::SignificantBits;

crate_test_struct! {
// A list of factors of a `Natural`, each with an exponent: the factors need not be prime, sorted,
// or distinct, but the product of the factors raised to their exponents is the number being
// factored.
//
// This is fmpz_factor_t from fmpz_factor.h, FLINT 3.7.0-dev, without the sign.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
NaturalFactors {
    pub factors: Vec<(Natural, u64)>,
}}

impl NaturalFactors {
    // Appends the factor p with exponent `exp`.
    //
    // This is _fmpz_factor_append from fmpz_factor/append.c, FLINT 3.7.0-dev.
    #[inline]
    pub(crate) fn append(&mut self, p: Natural, exp: u64) {
        self.factors.push((p, exp));
    }

    // Appends the prime factorization of the nonzero limb `n`.
    //
    // This is _fmpz_factor_extend_factor_ui from fmpz_factor/extend_factor_ui.c, FLINT 3.7.0-dev,
    // for nonzero `n`.
    pub(crate) fn extend_factor_limb(&mut self, n: Limb) {
        assert_ne!(n, 0);
        for (p, e) in n.factor() {
            self.append(Natural::from(p), u64::from(e));
        }
    }
}

// Whether FLINT holds `n` inline in an fmpz, rather than as a multi-limb integer: |n| is at most
// COEFF_MAX = 2^(FLINT_BITS - 2) - 1. Such values are factored completely, even by the partial
// factoring functions.
#[inline]
pub(crate) fn fits_in_fmpz_coefficient(n: &Natural) -> bool {
    n.significant_bits() <= WIDTH_MINUS_2
}

// The prime factorization of the nonzero `n`, which fits in a limb.
//
// This is fmpz_factor_si from fmpz_factor/factor_si.c, FLINT 3.7.0-dev, for positive `n`.
pub(crate) fn factor_limb(n: Limb) -> NaturalFactors {
    let mut factors = NaturalFactors::default();
    factors.extend_factor_limb(n);
    factors
}

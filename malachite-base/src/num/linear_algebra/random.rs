// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::arithmetic::traits::CeilingSqrt;
use crate::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use crate::num::linear_algebra::lll::LllParams;
use crate::num::random::VariableRangeGenerator;
use crate::random::Seed;

/// Uniformly generates random valid [`LllParams`].
///
/// This `struct` is created by [`random_lll_params`]; see its documentation for more.
#[derive(Clone, Debug)]
pub struct RandomLllParams {
    ranges: VariableRangeGenerator,
}

// Every f64 in [1/2, 1) is a multiple of 2^-53, and every multiple of 2^-53 in [1/4, 1) is an f64.
const SCALE: u64 = 53;
// delta = d / 2^53 is in (1/4, 1) when MIN_D <= d < D_LIMIT.
const MIN_D: u64 = (1 << (SCALE - 2)) + 1;
const D_LIMIT: u64 = 1 << SCALE;
// eta = e / 2^53 is at least 1/2 when e >= MIN_E.
const MIN_E: u64 = 1 << (SCALE - 1);

impl Iterator for RandomLllParams {
    type Item = LllParams;

    fn next(&mut self) -> Option<LllParams> {
        let d = self.ranges.next_in_range(MIN_D, D_LIMIT);
        // eta^2 < delta is equivalent to e^2 < 2^53 * d
        let e_limit = u64::exact_from((u128::from(d) << SCALE).ceiling_sqrt());
        let e = self.ranges.next_in_range(MIN_E, e_limit);
        let to_f64 =
            |x| f64::from_integer_mantissa_and_exponent(x, const { -(SCALE as i64) }).unwrap();
        Some(LllParams::new(to_f64(d), to_f64(e)))
    }
}

/// Generates random valid [`LllParams`].
///
/// $\delta$ is chosen uniformly from the multiples of $2^{-53}$ in $(1/4, 1)$, and then $\eta$ is
/// chosen uniformly from the multiples of $2^{-53}$ in $[1/2, \sqrt{\delta})$. This is close to
/// choosing real numbers uniformly: the probability that $\delta$ lies in a subinterval of $(1/4,
/// 1)$ is nearly proportional to the subinterval's length.
///
/// The output length is infinite.
///
/// # Expected complexity per iteration
/// Constant time and additional memory.
///
/// # Examples
/// ```
/// use malachite_base::num::linear_algebra::random::random_lll_params;
/// use malachite_base::random::EXAMPLE_SEED;
///
/// let params: Vec<(f64, f64)> = random_lll_params(EXAMPLE_SEED)
///     .take(5)
///     .map(|p| (p.delta(), p.eta()))
///     .collect();
/// assert_eq!(
///     params,
///     &[
///         (0.525743686171593, 0.6839120108833484),
///         (0.8620340189543508, 0.8930274523785874),
///         (0.36143080293288854, 0.5554185551683473),
///         (0.8140216738386671, 0.5647832682613817),
///         (0.48659294068897596, 0.5886536799566603),
///     ]
/// );
/// ```
///
/// This is equivalent to `fmpz_lll_randtest` from `fmpz_lll/randtest.c`, FLINT 3.7.0-dev, except
/// that the distribution is different (FLINT's $\delta$ is always at least $5/8$) and that no
/// representation or Gram type is chosen.
pub fn random_lll_params(seed: Seed) -> RandomLllParams {
    RandomLllParams {
        ranges: VariableRangeGenerator::new(seed),
    }
}

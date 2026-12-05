// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use malachite_base::num::arithmetic::traits::DivRound;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::{BitBlockAccess, SignificantBits};
use malachite_base::rounding_modes::RoundingMode::*;

// The base-2^`log_base` digits of `n`, in ascending order, read off one bit block at a time.
pub fn to_power_of_2_digits_asc_naive<T: for<'a> TryFrom<&'a Natural> + PrimitiveUnsigned>(
    n: &Natural,
    log_base: u64,
) -> Vec<T> {
    assert_ne!(log_base, 0);
    assert!(
        log_base <= T::WIDTH,
        "type {:?} is too small for a digit of width {}",
        T::NAME,
        log_base
    );
    let digit_len = n.significant_bits().div_round(log_base, Ceiling).0;
    let mut digits = Vec::with_capacity(usize::exact_from(digit_len));
    let mut previous_index = 0;
    for _ in 0..digit_len {
        let index = previous_index + log_base;
        digits.push(T::exact_from(&n.get_bits(previous_index, index)));
        previous_index = index;
    }
    digits
}

// The `Natural` with the base-2^`log_base` digits `digits`, in ascending order, assembled one bit
// block at a time, or `None` if some digit is too large.
pub fn from_power_of_2_digits_asc_naive<T: PrimitiveUnsigned, I: Iterator<Item = T>>(
    log_base: u64,
    digits: I,
) -> Option<Natural>
where
    Natural: From<T>,
{
    assert_ne!(log_base, 0);
    assert!(
        log_base <= T::WIDTH,
        "type {:?} is too small for a digit of width {}",
        T::NAME,
        log_base
    );
    let mut n = Natural::ZERO;
    let mut previous_index = 0;
    for digit in digits {
        if digit.significant_bits() > log_base {
            return None;
        }
        let index = previous_index + log_base;
        n.assign_bits(previous_index, index, &Natural::from(digit));
        previous_index = index;
    }
    Some(n)
}

// The base-2^`log_base` digits of `n` as `Natural`s, in ascending order, read off one bit block at
// a time.
pub fn to_power_of_2_digits_asc_natural_naive(n: &Natural, log_base: u64) -> Vec<Natural> {
    assert_ne!(log_base, 0);
    let digit_len = n.significant_bits().div_round(log_base, Ceiling).0;
    let mut digits = Vec::with_capacity(usize::exact_from(digit_len));
    let mut previous_index = 0;
    for _ in 0..digit_len {
        let index = previous_index + log_base;
        digits.push(n.get_bits(previous_index, index));
        previous_index = index;
    }
    digits
}

// The `Natural` with the base-2^`log_base` digits `digits`, `Natural`s in ascending order,
// assembled one bit block at a time, or `None` if some digit is too large.
pub fn from_power_of_2_digits_asc_natural_naive<I: Iterator<Item = Natural>>(
    log_base: u64,
    digits: I,
) -> Option<Natural> {
    assert_ne!(log_base, 0);
    let mut n = Natural::ZERO;
    let mut previous_index = 0;
    for digit in digits {
        if digit.significant_bits() > log_base {
            return None;
        }
        let index = previous_index + log_base;
        n.assign_bits(previous_index, index, &digit);
        previous_index = index;
    }
    Some(n)
}

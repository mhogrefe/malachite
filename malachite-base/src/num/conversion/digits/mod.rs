// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// [`FactoradicDigits`](super::traits::FactoradicDigits), a trait for expressing numbers in the
/// factorial number system and constructing numbers from such digits.
///
/// # to_factoradic_digits_asc
/// ```
/// use malachite_base::num::conversion::traits::FactoradicDigits;
///
/// assert!(0u8.to_factoradic_digits_asc().is_empty());
/// assert_eq!(23u8.to_factoradic_digits_asc(), &[1, 2, 3]);
/// assert_eq!(463u32.to_factoradic_digits_asc(), &[1, 0, 1, 4, 3]);
/// ```
///
/// # to_factoradic_digits_desc
/// ```
/// use malachite_base::num::conversion::traits::FactoradicDigits;
///
/// assert!(0u8.to_factoradic_digits_desc().is_empty());
/// assert_eq!(23u8.to_factoradic_digits_desc(), &[3, 2, 1]);
/// assert_eq!(463u32.to_factoradic_digits_desc(), &[3, 4, 1, 0, 1]);
/// ```
///
/// # from_factoradic_digits_asc
/// ```
/// use malachite_base::num::conversion::traits::FactoradicDigits;
///
/// assert_eq!(
///     u8::from_factoradic_digits_asc([1, 2, 3].into_iter()),
///     Some(23)
/// );
/// assert_eq!(
///     u32::from_factoradic_digits_asc([1, 0, 1, 4, 3, 0, 0].into_iter()),
///     Some(463)
/// );
///
/// // The coefficient of 1! must be at most 1
/// assert!(u8::from_factoradic_digits_asc([2].into_iter()).is_none());
/// // 6! = 720 doesn't fit in a u8
/// assert!(u8::from_factoradic_digits_asc([0, 0, 0, 0, 0, 1].into_iter()).is_none());
/// ```
///
/// # from_factoradic_digits_desc
/// ```
/// use malachite_base::num::conversion::traits::FactoradicDigits;
///
/// assert_eq!(
///     u8::from_factoradic_digits_desc([3, 2, 1].into_iter()),
///     Some(23)
/// );
/// assert_eq!(
///     u32::from_factoradic_digits_desc([0, 0, 3, 4, 1, 0, 1].into_iter()),
///     Some(463)
/// );
///
/// // The coefficient of 1! must be at most 1
/// assert!(u8::from_factoradic_digits_desc([2].into_iter()).is_none());
/// // 6! = 720 doesn't fit in a u8
/// assert!(u8::from_factoradic_digits_desc([1, 0, 0, 0, 0, 0].into_iter()).is_none());
/// ```
pub mod factoradic_digits;
/// [`Digits`](super::traits::Digits), a trait for extracting digits from numbers and constructing
/// numbers from digits.
///
/// # to_digits_asc
/// ```
/// use malachite_base::num::conversion::traits::Digits;
///
/// assert!(0u8.to_digits_asc(&6u64).is_empty());
/// assert_eq!(2u16.to_digits_asc(&6u32), &[2]);
/// assert_eq!(
///     123456u32.to_digits_asc(&3u16),
///     &[0, 1, 1, 0, 0, 1, 1, 2, 0, 0, 2]
/// );
/// // A base greater than the value's type's maximum gives a single digit.
/// assert_eq!(100u8.to_digits_asc(&1000u16), &[100]);
/// ```
///
/// # to_digits_desc
/// ```
/// use malachite_base::num::conversion::traits::Digits;
///
/// assert!(0u8.to_digits_desc(&6u64).is_empty());
/// assert_eq!(2u16.to_digits_desc(&6u32), &[2]);
/// assert_eq!(
///     123456u32.to_digits_desc(&3u16),
///     &[2, 0, 0, 2, 1, 1, 0, 0, 1, 1, 0]
/// );
/// // A base greater than the value's type's maximum gives a single digit.
/// assert_eq!(100u8.to_digits_desc(&1000u16), &[100]);
/// ```
///
/// # from_digits_asc
/// ```
/// use malachite_base::num::conversion::traits::Digits;
///
/// assert_eq!(u8::from_digits_asc(&64, [0u64, 0, 0].into_iter()), Some(0));
/// assert_eq!(
///     u32::from_digits_asc(&3, [0u64, 1, 1, 0, 0, 1, 1, 2, 0, 0, 2].into_iter()),
///     Some(123456)
/// );
/// assert_eq!(
///     u32::from_digits_asc(&8, [3u16, 7, 1].into_iter()),
///     Some(123)
/// );
///
/// assert!(u64::from_digits_asc(&64, [1u8; 1000].into_iter()).is_none());
/// assert!(u64::from_digits_asc(&2, [2u8].into_iter()).is_none());
/// assert!(u8::from_digits_asc(&1000, [1u16, 2, 3].into_iter()).is_none());
/// ```
///
/// # from_digits_desc
/// ```
/// use malachite_base::num::conversion::traits::Digits;
///
/// assert_eq!(u8::from_digits_desc(&64, [0u64, 0, 0].into_iter()), Some(0));
/// assert_eq!(
///     u32::from_digits_desc(&3, [2u64, 0, 0, 2, 1, 1, 0, 0, 1, 1, 0].into_iter()),
///     Some(123456)
/// );
/// assert_eq!(
///     u32::from_digits_desc(&8, [1u16, 7, 3].into_iter()),
///     Some(123)
/// );
///
/// assert!(u64::from_digits_desc(&64, [1u8; 1000].into_iter()).is_none());
/// assert!(u64::from_digits_desc(&2, [2u8].into_iter()).is_none());
/// assert!(u8::from_digits_desc(&1000, [1u16, 2, 3].into_iter()).is_none());
/// ```
pub mod general_digits;
/// [`PowerOf2DigitIterable`](super::traits::PowerOf2DigitIterable), a trait for producing
/// [`PrimitivePowerOf2DigitIterator`](power_of_2_digit_iterable::PrimitivePowerOf2DigitIterator), a
/// double-ended iterator for iterating over a number's base-$2^k$ digits.
///
/// # power_of_2_digits
/// ```
/// use itertools::Itertools;
/// use malachite_base::num::conversion::traits::PowerOf2DigitIterable;
///
/// let mut digits = PowerOf2DigitIterable::<u8>::power_of_2_digits(0u8, 2);
/// assert!(digits.next().is_none());
///
/// // 107 = 1101011b
/// let digits = PowerOf2DigitIterable::<u8>::power_of_2_digits(107u32, 2);
/// assert_eq!(digits.collect_vec(), &[3, 2, 2, 1]);
///
/// let mut digits = PowerOf2DigitIterable::<u8>::power_of_2_digits(0u8, 2);
/// assert!(digits.next_back().is_none());
///
/// // 107 = 1101011b
/// let digits = PowerOf2DigitIterable::<u8>::power_of_2_digits(107u32, 2);
/// assert_eq!(digits.rev().collect_vec(), &[1, 2, 2, 3]);
/// ```
pub mod power_of_2_digit_iterable;
/// [`PowerOf2Digits`](super::traits::PowerOf2Digits), a trait for extracting base-$2^k$ $digits
/// from numbers and constructing numbers from digits.
///
/// # to_power_of_2_digits_asc
/// ```
/// use malachite_base::num::conversion::traits::PowerOf2Digits;
///
/// assert!(PowerOf2Digits::<u64>::to_power_of_2_digits_asc(&0u8, 6).is_empty());
/// assert_eq!(
///     PowerOf2Digits::<u64>::to_power_of_2_digits_asc(&2u16, 6),
///     &[2]
/// );
/// // 123_10 = 173_8
/// assert_eq!(
///     PowerOf2Digits::<u16>::to_power_of_2_digits_asc(&123u32, 3),
///     &[3, 7, 1]
/// );
/// ```
///
/// # to_power_of_2_digits_desc
/// ```
/// use malachite_base::num::conversion::traits::PowerOf2Digits;
///
/// assert!(PowerOf2Digits::<u64>::to_power_of_2_digits_desc(&0u8, 6).is_empty());
/// assert_eq!(
///     PowerOf2Digits::<u64>::to_power_of_2_digits_desc(&2u16, 6),
///     &[2]
/// );
/// // 123_10 = 173_8
/// assert_eq!(
///     PowerOf2Digits::<u16>::to_power_of_2_digits_desc(&123u32, 3),
///     &[1, 7, 3]
/// );
/// ```
///
/// # from_power_of_2_digits_asc
/// ```
/// use malachite_base::num::conversion::traits::PowerOf2Digits;
///
/// assert_eq!(
///     u8::from_power_of_2_digits_asc(6, [0u64, 0, 0].into_iter()),
///     Some(0)
/// );
/// assert_eq!(
///     u16::from_power_of_2_digits_asc(6, [2u64, 0].into_iter()),
///     Some(2)
/// );
/// assert_eq!(
///     u32::from_power_of_2_digits_asc(3, [3u16, 7, 1].into_iter()),
///     Some(123)
/// );
///
/// assert!(u8::from_power_of_2_digits_asc(4, [1u64; 100].into_iter()).is_none());
/// assert!(u8::from_power_of_2_digits_asc(1, [2u64].into_iter()).is_none());
/// ```
///
/// # from_power_of_2_digits_desc
/// ```
/// use malachite_base::num::conversion::traits::PowerOf2Digits;
///
/// assert_eq!(
///     u8::from_power_of_2_digits_desc(6, [0u64, 0, 0].into_iter()),
///     Some(0)
/// );
/// assert_eq!(
///     u16::from_power_of_2_digits_desc(6, [0u64, 2].into_iter()),
///     Some(2)
/// );
/// assert_eq!(
///     u32::from_power_of_2_digits_desc(3, [1u16, 7, 3].into_iter()),
///     Some(123)
/// );
///
/// assert!(u8::from_power_of_2_digits_desc(4, [1u64; 100].into_iter()).is_none());
/// assert!(u8::from_power_of_2_digits_desc(1, [2u64].into_iter()).is_none());
/// ```
pub mod power_of_2_digits;

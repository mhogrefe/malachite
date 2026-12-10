// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::integers::PrimitiveInt;

// Twice the width of a `u64`, in bits (128). Shared by the double-limb square-residue mask
// (`is_square`) and the prime sieve.
pub(crate) const TWICE_U64_WIDTH: u64 = u64::WIDTH << 1;

/// [`CheckedNextPrime`](traits::CheckedNextPrime), a trait for finding the next prime, if it is
/// representable.
///
/// # checked_next_prime
/// ```
/// use malachite_base::num::factorization::traits::CheckedNextPrime;
///
/// assert_eq!(0u8.checked_next_prime(), Some(2));
/// assert_eq!(89u8.checked_next_prime(), Some(97));
/// assert_eq!(251u8.checked_next_prime(), None);
/// assert_eq!(32749u16.checked_next_prime(), Some(32771));
/// assert_eq!(4294967291u32.checked_next_prime(), None);
/// assert_eq!(4294967291u64.checked_next_prime(), Some(4294967311));
/// assert_eq!(18446744073709551557u64.checked_next_prime(), None);
/// assert_eq!(
///     18446744073709551557u128.checked_next_prime(),
///     Some(18446744073709551629)
/// );
/// ```
pub mod checked_next_prime;
/// [`CheckedNextProbablePrime`](traits::CheckedNextProbablePrime), a trait for finding the next
/// probable prime, if it is representable.
///
/// # checked_next_probable_prime
/// ```
/// use malachite_base::num::factorization::traits::CheckedNextProbablePrime;
///
/// assert_eq!(89u8.checked_next_probable_prime(), Some(97));
/// assert_eq!(251u8.checked_next_probable_prime(), None);
/// assert_eq!(18446744073709551557u64.checked_next_probable_prime(), None);
/// assert_eq!(
///     18446744073709551557u128.checked_next_probable_prime(),
///     Some(18446744073709551629)
/// );
/// assert_eq!(
///     340282366920938463463374607431768211297u128.checked_next_probable_prime(),
///     None
/// );
/// ```
pub mod checked_next_probable_prime;
/// [`Factor`](traits::Factor), a trait for computing the prime factorization of a number.
pub mod factor;
/// The elliptic curve method of factorization, as used in factorization.
#[doc(hidden)]
pub mod factor_ecm;
/// [`IsLucasProbablePrime`](traits::IsLucasProbablePrime), a trait for testing whether a number is
/// a Lucas probable prime.
///
/// # is_lucas_probable_prime
/// ```
/// use malachite_base::num::factorization::traits::IsLucasProbablePrime;
///
/// assert!(97u32.is_lucas_probable_prime());
/// // 323 = 17 * 19 is the smallest Lucas pseudoprime.
/// assert!(323u32.is_lucas_probable_prime());
/// assert!(!15u32.is_lucas_probable_prime());
/// assert!(170141183460469231731687303715884105727u128.is_lucas_probable_prime());
/// assert!(!3317044064679887385961981u128.is_lucas_probable_prime());
/// ```
#[doc(hidden)]
pub mod is_lucas_probable_prime;
/// [`IsPower`](traits::IsPower) and [`ExpressAsPower`](traits::ExpressAsPower), traits for testing
/// if a number is a perfect power and, if it is, expressing it as such.
///
/// # is_power
/// ```
/// use malachite_base::num::factorization::traits::IsPower;
///
/// assert!(0u8.is_power());
/// assert!(1u16.is_power());
/// assert!(36u32.is_power());
/// assert!(64u32.is_power());
/// assert!(100u64.is_power());
/// assert!(1728u64.is_power());
///
/// assert!(0u8.is_power());
/// assert!(1u16.is_power());
/// assert!(!2u64.is_power());
/// assert!(!3u64.is_power());
/// ```
///
/// # express_as_power
/// ```
/// use malachite_base::num::factorization::traits::ExpressAsPower;
///
/// assert_eq!(0u8.express_as_power().unwrap(), (0, 2));
/// assert_eq!(1u16.express_as_power().unwrap(), (1, 2));
/// assert_eq!(36u32.express_as_power().unwrap(), (6, 2));
/// assert_eq!(64u32.express_as_power().unwrap(), (2, 6));
/// assert_eq!(100u64.express_as_power().unwrap(), (10, 2));
/// assert_eq!(1728u64.express_as_power().unwrap(), (12, 3));
///
/// assert!(0u8.express_as_power().is_some());
/// assert!(1u16.express_as_power().is_some());
/// assert!(2u64.express_as_power().is_none());
/// assert!(3u64.express_as_power().is_none());
/// ```
pub mod is_power;
/// [`IsPrime`](traits::IsPrime), a trait for testing a number for primality.
pub mod is_prime;
#[doc(hidden)]
pub mod is_prime_aprcl;
#[doc(hidden)]
pub mod is_prime_n_pm_1;
pub(crate) mod is_prime_tables;
/// [`IsProbablePrime`](traits::IsProbablePrime), a trait for testing whether a number is a probable
/// prime.
///
/// # is_probable_prime
/// ```
/// use malachite_base::num::factorization::traits::IsProbablePrime;
///
/// assert!(5u64.is_probable_prime());
/// assert!(!6u64.is_probable_prime());
/// assert!(170141183460469231731687303715884105727u128.is_probable_prime());
/// assert!(!3317044064679887385961981u128.is_probable_prime());
/// ```
pub mod is_probable_prime;
/// [`IsSquare`](traits::IsSquare), a trait for testing if a number if a perfect square.
///
/// # is_square
/// ```
/// use malachite_base::num::factorization::traits::IsSquare;
///
/// assert!(0u8.is_square());
/// assert!(1u16.is_square());
/// assert!(4u32.is_square());
/// assert!(256u64.is_square());
///
/// assert!(!2u8.is_square());
/// assert!(!5u16.is_square());
/// assert!(!8u32.is_square());
/// assert!(!128u64.is_square());
/// ```
pub mod is_square;
/// [`IsStrongProbablePrime`](traits::IsStrongProbablePrime), a trait for testing whether a number
/// is a strong probable prime to a given base.
///
/// # is_strong_probable_prime
/// ```
/// use malachite_base::num::factorization::traits::IsStrongProbablePrime;
///
/// assert!(97u8.is_strong_probable_prime(5));
/// // 2047 = 23 * 89 is the smallest strong pseudoprime to base 2.
/// assert!(2047u64.is_strong_probable_prime(2));
/// assert!(!2047u64.is_strong_probable_prime(3));
/// // A strong pseudoprime to each of the first 13 prime bases
/// assert!(3317044064679887385961981u128.is_strong_probable_prime(41));
/// ```
#[doc(hidden)]
pub mod is_strong_probable_prime;
/// The implementation of [`ToLatex`](crate::strings::latex::ToLatex) for a prime factorization.
pub mod latex;
/// [`NextPrime`](traits::NextPrime) and [`NextPrimeAssign`](traits::NextPrimeAssign), traits for
/// finding the next prime.
///
/// # next_prime
/// ```
/// use malachite_base::num::factorization::traits::NextPrime;
///
/// assert_eq!(0u8.next_prime(), 2);
/// assert_eq!(89u32.next_prime(), 97);
/// assert_eq!(65521u32.next_prime(), 65537);
/// assert_eq!(4294967291u64.next_prime(), 4294967311);
/// assert_eq!(
///     170141183460469231731687303715884105726u128.next_prime(),
///     170141183460469231731687303715884105727
/// );
/// ```
///
/// # next_prime_assign
/// ```
/// use malachite_base::num::factorization::traits::NextPrimeAssign;
///
/// let mut x = 89u8;
/// x.next_prime_assign();
/// assert_eq!(x, 97);
///
/// let mut x = 4294967291u64;
/// x.next_prime_assign();
/// assert_eq!(x, 4294967311);
/// ```
pub mod next_prime;
/// [`NextProbablePrime`](traits::NextProbablePrime) and
/// [`NextProbablePrimeAssign`](traits::NextProbablePrimeAssign), traits for finding the next
/// probable prime.
///
/// # next_probable_prime
/// ```
/// use malachite_base::num::factorization::traits::NextProbablePrime;
///
/// assert_eq!(0u8.next_probable_prime(), 2);
/// assert_eq!(89u32.next_probable_prime(), 97);
/// assert_eq!(4294967291u64.next_probable_prime(), 4294967311);
/// assert_eq!(
///     18446744073709551557u128.next_probable_prime(),
///     18446744073709551629
/// );
/// ```
///
/// # next_probable_prime_assign
/// ```
/// use malachite_base::num::factorization::traits::NextProbablePrimeAssign;
///
/// let mut x = 89u8;
/// x.next_probable_prime_assign();
/// assert_eq!(x, 97);
///
/// let mut x = 18446744073709551557u128;
/// x.next_probable_prime_assign();
/// assert_eq!(x, 18446744073709551629);
/// ```
pub mod next_probable_prime;
/// An efficient prime sieve.
pub mod prime_sieve;
/// [`Primes`](traits::Primes), a trait for generating prime numbers.
///
/// # primes_less_than
/// ```
/// use itertools::Itertools;
/// use malachite_base::num::factorization::traits::Primes;
///
/// assert_eq!(u8::primes_less_than(&10).collect_vec(), &[2, 3, 5, 7]);
/// assert_eq!(u16::primes_less_than(&11).collect_vec(), &[2, 3, 5, 7]);
/// assert_eq!(
///     u32::primes_less_than(&100).collect_vec(),
///     &[
///         2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
///         89, 97
///     ]
/// );
/// ```
///
/// # primes_less_than_or_equal_to
/// ```
/// use itertools::Itertools;
/// use malachite_base::num::factorization::traits::Primes;
///
/// assert_eq!(
///     u8::primes_less_than_or_equal_to(&10).collect_vec(),
///     &[2, 3, 5, 7]
/// );
/// assert_eq!(
///     u16::primes_less_than_or_equal_to(&11).collect_vec(),
///     &[2, 3, 5, 7, 11]
/// );
/// assert_eq!(
///     u32::primes_less_than_or_equal_to(&100).collect_vec(),
///     &[
///         2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
///         89, 97
///     ]
/// );
/// ```
///
/// # primes
/// ```
/// use itertools::Itertools;
/// use malachite_base::num::factorization::traits::Primes;
///
/// assert_eq!(
///     u8::primes().collect_vec(),
///     &[
///         2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
///         89, 97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179,
///         181, 191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251
///     ]
/// );
/// ```
pub mod primes;
/// [`PrimitiveRootPrime`](traits::PrimitiveRootPrime), a trait for finding a primitive root modulo
/// a prime number.
///
/// # primitive_root_prime
/// ```
/// use malachite_base::num::factorization::traits::PrimitiveRootPrime;
///
/// assert_eq!(5u32.primitive_root_prime(), 2);
/// assert_eq!(191u32.primitive_root_prime(), 19);
/// assert_eq!(4294967291u32.primitive_root_prime(), 2);
/// ```
pub mod primitive_root_prime;
#[doc(hidden)]
pub mod qsieve;
/// [`RemovePower`](traits::RemovePower) and [`RemovePowerAssign`](traits::RemovePowerAssign),
/// traits for dividing out the largest power of a factor.
///
/// # remove_power
/// ```
/// use malachite_base::num::factorization::traits::RemovePower;
///
/// assert_eq!(12u32.remove_power(2), (3, 2));
/// // the factor need not be prime
/// assert_eq!(1000u32.remove_power(10), (1, 3));
/// // a factor that does not divide at all is removed zero times
/// assert_eq!(7u32.remove_power(3), (7, 0));
/// // zero is left alone
/// assert_eq!(0u32.remove_power(3), (0, 0));
///
/// // for signed types the quotient is the exact division by the signed power
/// assert_eq!((-12i32).remove_power(2), (-3, 2));
/// assert_eq!((-8i32).remove_power(-2), (1, 3));
/// ```
///
/// # remove_power_assign
/// ```
/// use malachite_base::num::factorization::traits::RemovePowerAssign;
///
/// let mut x = 12u32;
/// assert_eq!(x.remove_power_assign(2), 2);
/// assert_eq!(x, 3);
///
/// let mut x = -8i32;
/// assert_eq!(x.remove_power_assign(-2), 3);
/// assert_eq!(x, 1);
/// ```
pub mod remove_power;
/// Various traits for generating primes, primality testing, and factorization.
pub mod traits;
/// The implementation of [`ToTypst`](crate::strings::typst::ToTypst) for a prime factorization.
pub mod typst;

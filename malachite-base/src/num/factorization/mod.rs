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
/// [`CheckedDivisorSigma`](traits::CheckedDivisorSigma) and [`DivisorSigma`](traits::DivisorSigma),
/// traits for computing the sum of the $k$th powers of the divisors of a number.
///
/// # checked_divisor_sigma
/// ```
/// use malachite_base::num::factorization::traits::CheckedDivisorSigma;
///
/// assert_eq!(0u8.checked_divisor_sigma(1), Some(0));
/// assert_eq!(12u8.checked_divisor_sigma(2), Some(210));
/// assert_eq!(12u8.checked_divisor_sigma(3), None);
/// assert_eq!(255u8.checked_divisor_sigma(1), None);
/// assert_eq!(97u64.checked_divisor_sigma(3), Some(912674));
/// assert_eq!(97u64.checked_divisor_sigma(10), None);
/// ```
///
/// # divisor_sigma
/// ```
/// use malachite_base::num::factorization::traits::DivisorSigma;
///
/// assert_eq!(0u8.divisor_sigma(0), 0);
/// assert_eq!(12u8.divisor_sigma(0), 6);
/// assert_eq!(12u16.divisor_sigma(1), 28);
/// assert_eq!(12u32.divisor_sigma(2), 210);
/// assert_eq!(97u64.divisor_sigma(3), 912674);
/// // 2^64 + 1 = 274177 * 67280421310721
/// assert_eq!(
///     18446744073709551617u128.divisor_sigma(1),
///     18446811354131136516
/// );
/// ```
pub mod divisor_sigma;
/// [`Divisors`](traits::Divisors) and [`UnorderedDivisors`](traits::UnorderedDivisors), traits for
/// listing the divisors of a number.
///
/// # divisors
/// ```
/// use malachite_base::num::factorization::traits::Divisors;
///
/// assert!(0u8.divisors().is_empty());
/// assert_eq!(1u8.divisors(), &[1]);
/// assert_eq!(12u8.divisors(), &[1, 2, 3, 4, 6, 12]);
/// assert_eq!(97u32.divisors(), &[1, 97]);
/// assert_eq!(
///     360u64.divisors(),
///     &[
///         1, 2, 3, 4, 5, 6, 8, 9, 10, 12, 15, 18, 20, 24, 30, 36, 40, 45, 60, 72, 90, 120, 180,
///         360
///     ]
/// );
/// // 2^64 + 1 = 274177 * 67280421310721
/// assert_eq!(
///     18446744073709551617u128.divisors(),
///     &[1, 274177, 67280421310721, 18446744073709551617]
/// );
/// ```
///
/// # unordered_divisors
/// ```
/// use malachite_base::num::factorization::traits::UnorderedDivisors;
///
/// assert_eq!(0u8.unordered_divisors().count(), 0);
///
/// let mut divisors: Vec<u8> = 12u8.unordered_divisors().collect();
/// divisors.sort_unstable();
/// assert_eq!(divisors, &[1, 2, 3, 4, 6, 12]);
///
/// let mut divisors: Vec<u128> = 18446744073709551617u128.unordered_divisors().collect();
/// divisors.sort_unstable();
/// assert_eq!(divisors, &[1, 274177, 67280421310721, 18446744073709551617]);
/// ```
pub mod divisors;
/// [`EulerPhi`](traits::EulerPhi), a trait for computing Euler's totient function.
///
/// # euler_phi
/// ```
/// use malachite_base::num::factorization::traits::EulerPhi;
///
/// assert_eq!(0u8.euler_phi(), 0);
/// assert_eq!(1u16.euler_phi(), 1);
/// assert_eq!(36u32.euler_phi(), 12);
/// assert_eq!(97u64.euler_phi(), 96);
/// // 2^64 + 1 = 274177 * 67280421310721
/// assert_eq!(18446744073709551617u128.euler_phi(), 18446676793287966720);
/// ```
pub mod euler_phi;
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
/// [`IsSquarefree`](traits::IsSquarefree), a trait for determining whether a number is squarefree.
///
/// # is_squarefree
/// ```
/// use malachite_base::num::factorization::traits::IsSquarefree;
///
/// assert!(!0u8.is_squarefree());
/// assert!(1u8.is_squarefree());
/// assert!(30u16.is_squarefree());
/// assert!(!36u32.is_squarefree());
/// assert!(u64::MAX.is_squarefree());
/// assert!(!(1u128 << 100).is_squarefree());
/// ```
pub mod is_squarefree;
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
/// [`MoebiusMu`](traits::MoebiusMu), a trait for computing the Möbius function.
///
/// # moebius_mu
/// ```
/// use malachite_base::num::factorization::traits::MoebiusMu;
///
/// assert_eq!(0u8.moebius_mu(), 0);
/// assert_eq!(1u8.moebius_mu(), 1);
/// assert_eq!(30u16.moebius_mu(), -1);
/// assert_eq!(36u32.moebius_mu(), 0);
/// assert_eq!(210u64.moebius_mu(), 1);
/// // 2^64 + 1 = 274177 * 67280421310721
/// assert_eq!(18446744073709551617u128.moebius_mu(), 1);
/// ```
pub mod moebius_mu;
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
/// assert_eq!(221360928884514619393u128.primitive_root_prime(), 10);
/// ```
pub mod primitive_root_prime;
#[doc(hidden)]
pub mod qsieve;
/// [`Radical`](traits::Radical), a trait for computing the radical of a number: the product of its
/// distinct prime factors.
///
/// # radical
/// ```
/// use malachite_base::num::factorization::traits::Radical;
///
/// assert_eq!(0u8.radical(), 1);
/// assert_eq!(1u16.radical(), 1);
/// assert_eq!(720u32.radical(), 30);
/// assert_eq!(97u64.radical(), 97);
/// assert_eq!((1u128 << 64).radical(), 2);
/// ```
pub mod radical;
/// [`CheckedRamanujanTau`](traits::CheckedRamanujanTau), a trait for computing the Ramanujan tau
/// function, if it is representable.
///
/// # checked_ramanujan_tau
/// ```
/// use malachite_base::num::factorization::traits::CheckedRamanujanTau;
///
/// assert_eq!(0u8.checked_ramanujan_tau(), Some(0));
/// assert_eq!(1u8.checked_ramanujan_tau(), Some(1));
/// assert_eq!(2u8.checked_ramanujan_tau(), Some(-24));
/// assert_eq!(3u8.checked_ramanujan_tau(), None);
/// assert_eq!(3u16.checked_ramanujan_tau(), Some(252));
/// assert_eq!(12u32.checked_ramanujan_tau(), Some(-370944));
/// assert_eq!(23u64.checked_ramanujan_tau(), Some(18643272));
/// // 2^22
/// assert_eq!(
///     4194304u128.checked_ramanujan_tau(),
///     Some(-2740320347741930331209895302263734272)
/// );
/// // tau(2^24) has 132 bits
/// assert_eq!(16777216u128.checked_ramanujan_tau(), None);
/// ```
pub mod ramanujan_tau;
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
/// [`SquarefreePart`](traits::SquarefreePart), a trait for computing the squarefree part of a
/// number: the unique squarefree $s$ such that the number is $s m^2$ for some $m$.
///
/// # squarefree_part
/// ```
/// use malachite_base::num::factorization::traits::SquarefreePart;
///
/// assert_eq!(0u8.squarefree_part(), 0);
/// assert_eq!(12u16.squarefree_part(), 3);
/// assert_eq!(720u32.squarefree_part(), 5);
/// assert_eq!(97u64.squarefree_part(), 97);
/// assert_eq!((1u128 << 64).squarefree_part(), 1);
/// ```
pub mod squarefree_part;
/// [`CheckedSumOfSquaresCount`](traits::CheckedSumOfSquaresCount), a trait for counting the ways of
/// writing a number as a sum of squares, if the count is representable.
///
/// # checked_sum_of_squares_count
/// ```
/// use malachite_base::num::factorization::traits::CheckedSumOfSquaresCount;
///
/// assert_eq!(0u8.checked_sum_of_squares_count(0), Some(1));
/// assert_eq!(1u8.checked_sum_of_squares_count(1), Some(2));
/// // 5 = (±1)^2 + (±2)^2 = (±2)^2 + (±1)^2
/// assert_eq!(5u8.checked_sum_of_squares_count(2), Some(8));
/// assert_eq!(3u8.checked_sum_of_squares_count(2), Some(0));
/// assert_eq!(25u16.checked_sum_of_squares_count(3), Some(30));
/// assert_eq!(255u8.checked_sum_of_squares_count(4), None);
/// assert_eq!(255u16.checked_sum_of_squares_count(4), Some(3456));
/// assert_eq!(100u32.checked_sum_of_squares_count(8), Some(17893136));
/// assert_eq!(100u32.checked_sum_of_squares_count(12), None);
/// assert_eq!(100u64.checked_sum_of_squares_count(12), Some(77602957944));
/// // 2^64 + 1 = 274177 * 67280421310721
/// assert_eq!(
///     18446744073709551617u128.checked_sum_of_squares_count(2),
///     Some(16)
/// );
/// ```
pub mod sum_of_squares_count;
/// Various traits for generating primes, primality testing, and factorization.
pub mod traits;
/// The implementation of [`ToTypst`](crate::strings::typst::ToTypst) for a prime factorization.
pub mod typst;

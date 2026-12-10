// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Elliptic curve primality certificates: [`EcppCertificate`](ecpp::EcppCertificate), a proof that
/// a number is prime, its steps, and functions for checking, printing, and reading them.
pub mod ecpp;
/// Prime factorization of [`Natural`](crate::natural::Natural)s.
#[doc(hidden)]
pub mod factor;
/// The elliptic curve method of factorization, as used in factorization.
#[doc(hidden)]
pub mod factor_ecm;
/// Pollard's rho method with Brent's cycle detection, as used in factorization.
#[doc(hidden)]
pub mod factor_pollard_brent;
/// Factor refinement: turning a factorization into one with pairwise coprime bases.
#[doc(hidden)]
pub mod factor_refine;
/// Trial division by small primes, as used in factorization.
#[doc(hidden)]
pub mod factor_trial;
/// An implementation of
/// [`IsLucasProbablePrime`](malachite_base::num::factorization::traits::IsLucasProbablePrime), a
/// trait for testing whether a number is a Lucas probable prime.
#[doc(hidden)]
pub mod is_lucas_probable_prime;
/// Implementations of [`IsPower`](malachite_base::num::factorization::traits::IsPower) and
/// [`ExpressAsPower`](malachite_base::num::factorization::traits::ExpressAsPower), traits for
/// testing if a number is a perfect power and, if it is, expressing it as such.
pub mod is_power;
/// An implementation of [`IsPrime`](malachite_base::num::factorization::traits::IsPrime), a trait
/// for testing a number for primality.
pub mod is_prime;
#[doc(hidden)]
pub mod is_prime_aprcl;
#[doc(hidden)]
pub mod is_prime_n_pm_1;
/// An implementation of
/// [`IsProbablePrime`](malachite_base::num::factorization::traits::IsProbablePrime), a trait for
/// testing whether a number is a probable prime.
pub mod is_probable_prime;
/// An implementation of [`IsSquare`](malachite_base::num::factorization::traits::IsSquare), a trait
/// for testing if a number if a perfect square.
pub mod is_square;
/// Implementations of
/// [`IsStrongProbablePrime`](malachite_base::num::factorization::traits::IsStrongProbablePrime), a
/// trait for testing whether a number is a strong probable prime to a given base.
#[doc(hidden)]
pub mod is_strong_probable_prime;
/// Implementations of [`NextPrime`](malachite_base::num::factorization::traits::NextPrime) and
/// [`NextPrimeAssign`](malachite_base::num::factorization::traits::NextPrimeAssign), traits for
/// finding the next prime.
pub mod next_prime;
/// Implementations of
/// [`NextProbablePrime`](malachite_base::num::factorization::traits::NextProbablePrime) and
/// `NextProbablePrimeAssign`, traits for finding the next probable prime.
pub mod next_probable_prime;
/// An implementation of [`Primes`](malachite_base::num::factorization::traits::Primes), a trait for
/// generating prime numbers.
pub mod primes;
/// The self-initializing quadratic sieve, as used in factorization.
#[doc(hidden)]
pub mod qsieve;
#[doc(hidden)]
pub mod remove_power;
#[doc(hidden)]
pub mod trial_divide;

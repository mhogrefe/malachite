// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Implementations of [`DivisorSigma`](malachite_base::num::factorization::traits::DivisorSigma), a
/// trait for computing the sum of the $k$th powers of the divisors of a number, and of
/// [`NaturalFactors::divisor_sigma`](factor::NaturalFactors::divisor_sigma).
pub mod divisor_sigma;
/// Implementations of [`Divisors`](malachite_base::num::factorization::traits::Divisors) and
/// [`UnorderedDivisors`](malachite_base::num::factorization::traits::UnorderedDivisors), traits for
/// listing the divisors of a number, and of
/// [`NaturalFactors::divisors`](factor::NaturalFactors::divisors) and
/// [`NaturalFactors::unordered_divisors`](factor::NaturalFactors::unordered_divisors).
pub mod divisors;
/// Elliptic curve primality certificates: [`EcppCertificate`](ecpp::EcppCertificate), a proof that
/// a number is prime, its steps, and functions for checking, printing, and reading them.
pub mod ecpp;
/// An implementation of [`EulerPhi`](malachite_base::num::factorization::traits::EulerPhi), a trait
/// for computing Euler's totient function, and of
/// [`NaturalFactors::euler_phi`](factor::NaturalFactors::euler_phi).
pub mod euler_phi;
/// Prime factorization of [`Natural`](crate::natural::Natural)s.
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
/// [`InverseEulerPhi`](malachite_base::num::factorization::traits::InverseEulerPhi), a trait for
/// inverting Euler's totient function, and of
/// [`NaturalFactors::inverse_euler_phi`](factor::NaturalFactors::inverse_euler_phi).
pub mod inverse_euler_phi;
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
/// An implementation of [`IsSquarefree`](malachite_base::num::factorization::traits::IsSquarefree),
/// a trait for determining whether a number is squarefree, and of
/// [`NaturalFactors::is_squarefree`](factor::NaturalFactors::is_squarefree).
pub mod is_squarefree;
/// Implementations of
/// [`IsStrongProbablePrime`](malachite_base::num::factorization::traits::IsStrongProbablePrime), a
/// trait for testing whether a number is a strong probable prime to a given base.
#[doc(hidden)]
pub mod is_strong_probable_prime;
/// An implementation of [`MoebiusMu`](malachite_base::num::factorization::traits::MoebiusMu), a
/// trait for computing the Möbius function, and of
/// [`NaturalFactors::moebius_mu`](factor::NaturalFactors::moebius_mu).
pub mod moebius_mu;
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
/// An implementation of [`Radical`](malachite_base::num::factorization::traits::Radical), a trait
/// for computing the radical of a number, and of
/// [`NaturalFactors::radical`](factor::NaturalFactors::radical).
pub mod radical;
/// An implementation of [`RamanujanTau`](malachite_base::num::factorization::traits::RamanujanTau),
/// a trait for computing the Ramanujan tau function, and of
/// [`NaturalFactors::ramanujan_tau`](factor::NaturalFactors::ramanujan_tau).
pub mod ramanujan_tau;
#[doc(hidden)]
pub mod remove_power;
/// An implementation of
/// [`SquarefreePart`](malachite_base::num::factorization::traits::SquarefreePart), a trait for
/// computing the squarefree part of a number, and of
/// [`NaturalFactors::squarefree_part`](factor::NaturalFactors::squarefree_part).
pub mod squarefree_part;
/// An implementation of [`SumOfSquaresCount`](
/// malachite_base::num::factorization::traits::SumOfSquaresCount), a trait for counting the ways of
/// writing a number as a sum of squares.
pub mod sum_of_squares_count;
#[doc(hidden)]
pub mod trial_divide;

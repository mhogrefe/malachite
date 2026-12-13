// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use alloc::vec::Vec;

/// A trait for testing whether a number is prime.
pub trait IsPrime {
    fn is_prime(&self) -> bool;
}

/// A trait for testing whether a number is a probable prime, by the Baillie–PSW test: a strong
/// probable prime test to base 2 followed by a Lucas probable prime test. No composite number is
/// known to pass it. Where a proof of primality is cheap, as it is for primitive integers up to 64
/// bits wide, implementations may decide primality exactly instead.
pub trait IsProbablePrime {
    fn is_probable_prime(&self) -> bool;
}

/// A trait for testing whether a number is a strong probable prime (one that passes the
/// Miller–Rabin test) to a given base.
///
/// This is internal: it is public only so that other Malachite crates can implement and test it.
/// [`IsPrime`] and [`IsProbablePrime`] are the public primality tests.
#[doc(hidden)]
pub trait IsStrongProbablePrime<B = Self> {
    fn is_strong_probable_prime(&self, base: B) -> bool;
}

/// A trait for testing whether a number is a Lucas probable prime, with Selfridge's choice of
/// parameters.
///
/// This is internal: it is public only so that other Malachite crates can implement and test it.
/// [`IsPrime`] and [`IsProbablePrime`] are the public primality tests.
#[doc(hidden)]
pub trait IsLucasProbablePrime {
    fn is_lucas_probable_prime(&self) -> bool;
}

/// A trait for testing whether a number is a square.
pub trait IsSquare {
    fn is_square(&self) -> bool;
}

/// A trait for testing whether a number is a perfect power.
pub trait IsPower {
    fn is_power(&self) -> bool;
}

/// A trait for expessing as number as the power of some number raised to an exponent greater than
/// 1, if such a representation exists.
pub trait ExpressAsPower: Sized {
    fn express_as_power(&self) -> Option<(Self, u64)>;
}

/// A trait for removing the largest power of a factor from a number, returning the reduced number
/// and how many times the factor was removed.
pub trait RemovePower<RHS = Self> {
    type Output;

    fn remove_power(self, other: RHS) -> (Self::Output, u64);
}

/// A trait for replacing a number with itself divided by the largest power of a factor, returning
/// how many times the factor was removed.
pub trait RemovePowerAssign<RHS = Self> {
    fn remove_power_assign(&mut self, other: RHS) -> u64;
}

/// A trait for finding the prime factorization of a number.
pub trait Factor {
    type FACTORS;

    fn factor(&self) -> Self::FACTORS;
}

/// A trait for producing iterators of primes.
pub trait Primes {
    type I: Iterator<Item = Self>;
    type LI: Iterator<Item = Self>;

    fn primes_less_than(n: &Self) -> Self::LI;

    fn primes_less_than_or_equal_to(n: &Self) -> Self::LI;

    fn primes() -> Self::I;
}

/// Finds the smallest prime greater than a number.
pub trait NextPrime {
    type Output;

    fn next_prime(self) -> Self::Output;
}

/// Replaces a number with the smallest prime greater than it.
pub trait NextPrimeAssign {
    fn next_prime_assign(&mut self);
}

/// Finds the smallest prime greater than a number, returning `None` if it is not representable.
pub trait CheckedNextPrime {
    type Output;

    fn checked_next_prime(self) -> Option<Self::Output>;
}

/// Finds the smallest probable prime greater than a number, by the test of [`IsProbablePrime`].
pub trait NextProbablePrime {
    type Output;

    fn next_probable_prime(self) -> Self::Output;
}

/// Replaces a number with the smallest probable prime greater than it, by the test of
/// [`IsProbablePrime`].
pub trait NextProbablePrimeAssign {
    fn next_probable_prime_assign(&mut self);
}

/// Finds the smallest probable prime greater than a number, by the test of [`IsProbablePrime`],
/// returning `None` if it is not representable.
pub trait CheckedNextProbablePrime {
    type Output;

    fn checked_next_probable_prime(self) -> Option<Self::Output>;
}

/// A trait for finding a primitive root modulo a prime.
pub trait PrimitiveRootPrime {
    type Output;

    fn primitive_root_prime(&self) -> Self::Output;
}

/// A trait for computing Euler's totient function $\varphi(n)$: the number of integers in $[1, n]$
/// that are coprime to $n$.
pub trait EulerPhi {
    type Output;

    fn euler_phi(&self) -> Self::Output;
}

/// A trait for computing the Möbius function $\mu(n)$.
pub trait MoebiusMu {
    fn moebius_mu(&self) -> i8;
}

/// A trait for determining whether a number is squarefree: whether no square of a prime divides it.
pub trait IsSquarefree {
    fn is_squarefree(&self) -> bool;
}

/// A trait for inverting Euler's totient function: listing, in ascending order, every $m$ with
/// $\varphi(m) = n$.
pub trait InverseEulerPhi: Sized {
    fn inverse_euler_phi(&self) -> Vec<Self>;
}

/// A trait for computing the radical of a number: the product of its distinct prime factors, which
/// is its largest squarefree divisor.
pub trait Radical {
    type Output;

    fn radical(&self) -> Self::Output;
}

/// A trait for computing the squarefree part of a number: the unique squarefree $s$ such that the
/// number is $s m^2$ for some $m$, which is the product of the primes dividing the number to an odd
/// power.
pub trait SquarefreePart {
    type Output;

    fn squarefree_part(&self) -> Self::Output;
}

/// A trait for computing the divisor function $\sigma_k(n)$: the sum of the $k$th powers of the
/// divisors of $n$.
pub trait DivisorSigma {
    type Output;

    fn divisor_sigma(&self, k: u64) -> Self::Output;
}

/// A trait for computing the divisor function $\sigma_k(n)$, returning `None` if the result is not
/// representable.
pub trait CheckedDivisorSigma {
    type Output;

    fn checked_divisor_sigma(&self, k: u64) -> Option<Self::Output>;
}

/// A trait for listing the positive divisors of a number in ascending order.
pub trait Divisors: Sized {
    fn divisors(&self) -> Vec<Self>;
}

/// A trait for iterating over the positive divisors of a number, in an unspecified order.
pub trait UnorderedDivisors {
    type I: Iterator<Item = Self>;

    fn unordered_divisors(&self) -> Self::I;
}

/// A trait for computing the Ramanujan tau function $\tau(n)$.
pub trait RamanujanTau {
    type Output;

    fn ramanujan_tau(&self) -> Self::Output;
}

/// A trait for computing the Ramanujan tau function $\tau(n)$, returning `None` if the result is
/// not representable.
pub trait CheckedRamanujanTau {
    type Output;

    fn checked_ramanujan_tau(&self) -> Option<Self::Output>;
}

/// A trait for computing $r_k(n)$, the number of ways of writing $n$ as a sum of $k$ squares of
/// integers, counting order and signs.
pub trait SumOfSquaresCount {
    type Output;

    fn sum_of_squares_count(&self, k: u64) -> Self::Output;
}

/// A trait for computing $r_k(n)$, the number of ways of writing $n$ as a sum of $k$ squares of
/// integers, counting order and signs, returning `None` if the result is not representable.
pub trait CheckedSumOfSquaresCount {
    type Output;

    fn checked_sum_of_squares_count(&self, k: u64) -> Option<Self::Output>;
}

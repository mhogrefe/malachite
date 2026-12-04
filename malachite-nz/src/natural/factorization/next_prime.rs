// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2015 Daniel S. Roche
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::next_probable_prime::natural_next_probable_prime;
use malachite_base::num::factorization::traits::{IsPrime, NextPrime, NextPrimeAssign};

// The smallest prime greater than n: the next probable prime, proven prime, or else the next one
// after it.
//
// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with `proved`
// true.
pub(crate) fn natural_next_prime(n: &Natural) -> Natural {
    let mut p = natural_next_probable_prime(n);
    while !p.is_prime() {
        p = natural_next_probable_prime(&p);
    }
    p
}

impl NextPrime for Natural {
    type Output = Self;

    /// Finds the smallest prime greater than a [`Natural`], taking the [`Natural`] by value.
    ///
    /// $f(x) = p$, where $p$ is the smallest prime greater than $x$.
    ///
    /// The next probable prime, found by the search of `next_probable_prime`, is proven prime with
    /// [`is_prime`](IsPrime::is_prime); if it were composite, the search would continue after it.
    ///
    /// # Expected complexity
    /// $T(n) = n^{O(\log\log n)}$
    ///
    /// $M(n) = n^{O(\log\log n)}$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::NextPrime;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::from_str("89").unwrap();
    /// assert_eq!(n.next_prime().to_string(), "97");
    ///
    /// // the largest prime less than 2^64
    /// let n = Natural::from_str("18446744073709551557").unwrap();
    /// assert_eq!(n.next_prime().to_string(), "18446744073709551629");
    ///
    /// // 2^127 - 2
    /// let n = Natural::from_str("170141183460469231731687303715884105726").unwrap();
    /// assert_eq!(
    ///     n.next_prime().to_string(),
    ///     "170141183460469231731687303715884105727"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with
    /// `proved` true.
    #[inline]
    fn next_prime(self) -> Self {
        natural_next_prime(&self)
    }
}

impl NextPrime for &Natural {
    type Output = Natural;

    /// Finds the smallest prime greater than a [`Natural`], taking the [`Natural`] by reference.
    ///
    /// $f(x) = p$, where $p$ is the smallest prime greater than $x$.
    ///
    /// The next probable prime, found by the search of `next_probable_prime`, is proven prime with
    /// [`is_prime`](IsPrime::is_prime); if it were composite, the search would continue after it.
    ///
    /// # Expected complexity
    /// $T(n) = n^{O(\log\log n)}$
    ///
    /// $M(n) = n^{O(\log\log n)}$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::NextPrime;
    /// use malachite_nz::natural::Natural;
    ///
    /// let n = Natural::from_str("89").unwrap();
    /// assert_eq!((&n).next_prime().to_string(), "97");
    ///
    /// // the largest prime less than 2^64
    /// let n = Natural::from_str("18446744073709551557").unwrap();
    /// assert_eq!((&n).next_prime().to_string(), "18446744073709551629");
    ///
    /// // 2^127 - 2
    /// let n = Natural::from_str("170141183460469231731687303715884105726").unwrap();
    /// assert_eq!(
    ///     (&n).next_prime().to_string(),
    ///     "170141183460469231731687303715884105727"
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with
    /// `proved` true.
    #[inline]
    fn next_prime(self) -> Natural {
        natural_next_prime(self)
    }
}

impl NextPrimeAssign for Natural {
    /// Replaces a [`Natural`] with the smallest prime greater than it.
    ///
    /// $x \gets p$, where $p$ is the smallest prime greater than $x$.
    ///
    /// The next probable prime, found by the search of `next_probable_prime`, is proven prime with
    /// [`is_prime`](IsPrime::is_prime); if it were composite, the search would continue after it.
    ///
    /// # Expected complexity
    /// $T(n) = n^{O(\log\log n)}$
    ///
    /// $M(n) = n^{O(\log\log n)}$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::factorization::traits::NextPrimeAssign;
    /// use malachite_nz::natural::Natural;
    ///
    /// let mut n = Natural::from_str("89").unwrap();
    /// n.next_prime_assign();
    /// assert_eq!(n.to_string(), "97");
    ///
    /// // the largest prime less than 2^64
    /// let mut n = Natural::from_str("18446744073709551557").unwrap();
    /// n.next_prime_assign();
    /// assert_eq!(n.to_string(), "18446744073709551629");
    ///
    /// // 2^127 - 2
    /// let mut n = Natural::from_str("170141183460469231731687303715884105726").unwrap();
    /// n.next_prime_assign();
    /// assert_eq!(n.to_string(), "170141183460469231731687303715884105727");
    /// ```
    ///
    /// This is equivalent to `fmpz_nextprime` from `fmpz/nextprime.c`, FLINT 3.7.0-dev, with
    /// `proved` true.
    #[inline]
    fn next_prime_assign(&mut self) {
        *self = natural_next_prime(self);
    }
}

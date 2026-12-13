// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2008, 2009, 2016 William Hart
//
//      Copyright © 2010, 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::factorization::factor_ecm::natural_factor_ecm;
use crate::natural::factorization::factor_trial::{
    limbs_factor_trial, limbs_remove_2exp, remove_found_prime, remove_trial_tree_primes,
};
use crate::natural::factorization::qsieve::factor::natural_qsieve_factor;
use crate::natural::{Natural, WIDTH_MINUS_2};
use crate::platform::Limb;
use alloc::vec::Vec;
use core::cmp::min;
use core::fmt::{self, Display, Formatter, Write};
use malachite_base::num::basic::traits::Two;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::factorization::factor::{
    FlintRandomState, u128_factor_ecm, u128_factor_pollard_brent, u128_factor_squfof,
};
use malachite_base::num::factorization::traits::{
    ExpressAsPower, Factor, IsPrime, IsProbablePrime, RemovePower, RemovePowerAssign,
};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::CoprimeWith;

crate_test_struct! {
// A list of factors of a `Natural`, each with an exponent: the factors need not be prime, sorted,
// or distinct, but the product of the factors raised to their exponents is the number being
// factored.
//
// This is fmpz_factor_t from fmpz_factor.h, FLINT 3.7.0-dev, without the sign.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
FactorList {
    pub factors: Vec<(Natural, u64)>,
}}

impl FactorList {
    // Appends the factor p with exponent `exp`.
    //
    // This is _fmpz_factor_append from fmpz_factor/append.c, FLINT 3.7.0-dev.
    #[inline]
    pub(crate) fn append(&mut self, p: Natural, exp: u64) {
        self.factors.push((p, exp));
    }

    // Appends the factors of `other`, with their exponents multiplied by `exp`.
    //
    // This is _fmpz_factor_concat from fmpz_factor/concat.c, FLINT 3.7.0-dev.
    pub(crate) fn concat(&mut self, other: Self, exp: u64) {
        self.factors
            .extend(other.factors.into_iter().map(|(p, e)| (p, e * exp)));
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
pub(crate) fn factor_limb(n: Limb) -> FactorList {
    let mut factors = FactorList::default();
    factors.extend_factor_limb(n);
    factors
}

// For each number of bits b from 1 to 15, the number of primes to trial divide by when looking for
// factors of up to b bits.
//
// This is trial_cutoff from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev.
const TRIAL_CUTOFF: [usize; 15] = [4, 4, 4, 6, 11, 18, 31, 54, 97, 172, 309, 564, 1028, 1900, 3512];

// Tuning values to give a roughly 1/3 chance of finding a factor of the given number of bits.
// Parameters are {bits, B1, curves}. B2 should be taken to be 100 * B1. Tuning values are a bit
// rough from 62 bits on.
//
// This is ecm_tuning from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev.
const ECM_TUNING: [[u64; 3]; 51] = [
    [0, 0, 0],
    [2, 1, 1],
    [4, 3, 1],
    [6, 5, 1],
    [8, 7, 1],
    [10, 9, 2],
    [12, 11, 2],
    [14, 13, 2],
    [16, 15, 2],
    [18, 17, 2],
    [20, 19, 5],
    [22, 25, 8],
    [24, 32, 10],
    [26, 47, 11],
    [28, 67, 13],
    [30, 102, 13],
    [32, 126, 13],
    [34, 207, 15],
    [36, 293, 16],
    [38, 415, 17],
    [40, 610, 18],
    [42, 920, 18],
    [44, 1270, 20],
    [46, 1800, 20],
    [48, 2650, 20],
    [50, 3850, 21],
    [52, 5300, 22],
    [54, 8500, 22],
    [56, 10000, 26],
    [58, 12000, 33],
    [60, 14000, 42],
    [62, 15000, 57],
    [64, 16500, 72],
    [66, 18000, 87],
    [68, 22000, 102],
    [70, 26000, 117],
    [72, 30000, 131],
    [74, 40000, 146],
    [76, 50000, 161],
    [78, 60000, 175],
    [80, 70000, 190],
    [82, 80000, 205],
    [84, 100000, 220],
    [86, 140000, 240],
    [88, 190000, 255],
    [90, 240000, 291],
    [92, 280000, 318],
    [94, 320000, 345],
    [96, 370000, 372],
    [98, 420000, 400],
    [100, 470000, 430],
];

crate_test_enum! {
// How `factor_smooth_helper` tests a cofactor for primality: the cofactor left after trial
// division, and the one left after each factor that ECM finds. This is the `proved` argument of
// FLINT's _fmpz_factor_smooth.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
CofactorPrimality {
    // With a primality proof (FLINT's 1).
    Proven,
    // With BPSW (FLINT's 0).
    Probable,
    // Not at all after trial division, and with a primality proof after each ECM factor (FLINT's
    // -1, which counts as true in its later tests).
    ProvenAfterEcm,
}}

// Whether `n` is prime, with a primality proof unless `primality` is `Probable`.
//
// This is _is_prime from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev.
fn is_prime_with(n: &Natural, primality: CofactorPrimality) -> bool {
    if primality == CofactorPrimality::Probable {
        n.is_probable_prime()
    } else {
        n.is_prime()
    }
}

// Divides `n` by its factor `f`, appends the prime factorization of `f` to `factors`, and removes
// every power of those primes from `n`, adding the number removed to their exponents.
//
// This is remove_found_factors from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev.
fn remove_found_factors(factors: &mut FactorList, n: &mut Natural, f: &Natural) {
    *n /= f;
    let mut fac = FactorList::default();
    natural_factor_no_trial(&mut fac, f);
    for (p, e) in &mut fac.factors {
        *e += n.remove_power_assign(&*p);
    }
    factors.concat(fac, 1);
}

// The smoothness bound which `natural_factor_no_trial` uses for a cofactor of the given number of
// bits before switching to the quadratic sieve.
//
// This is _fmpz_factor_qsieve_bound from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev.
const fn qsieve_bound(bits: u64) -> u64 {
    let b = (bits / 3).saturating_sub(17);
    if b < 2 { 2 } else { b }
}

// Factors the nonzero `n` by looking for factors of up to about `bits` bits: by trial division,
// then by ECM with increasing parameters. Returns the factors found and whether the factorization
// is complete; if it is not, the last factor is the remaining cofactor (possibly to a power), which
// is composite unless `primality` is `ProvenAfterEcm` and ECM found nothing. The cofactors are
// tested for primality as `primality` says. Values that FLINT holds inline (less than 2^62 with
// 64-bit limbs, and 2^30 with 32-bit limbs), and single-limb values, are factored completely. In
// adaptive mode, the bound is lowered as factors are found, to the point where the quadratic sieve
// is expected to be cheaper.
//
// This is _fmpz_factor_smooth from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev, for positive `n`,
// except in one case: when the cofactor left after trial division is a perfect power whose root is
// not factored completely, FLINT reports the factorization as complete, so that its fmpz_factor can
// return a composite factor; here the result is incomplete, with the root's remaining cofactor
// (raised to the power) last.
fn factor_smooth_helper(
    n: &Natural,
    mut bits: u64,
    primality: CofactorPrimality,
    adaptive: bool,
) -> (FactorList, bool) {
    assert_ne!(*n, 0u32);
    if fits_in_fmpz_coefficient(n) {
        return (factor_limb(Limb::exact_from(n)), true);
    }
    let mut factors = FactorList::default();
    let mut xs = n.to_limbs_asc();
    // just a single limb
    if let [x] = xs[..] {
        factors.extend_factor_limb(x);
        return (factors, true);
    }
    // factor out powers of two
    let exp = limbs_remove_2exp(&mut xs);
    if exp != 0 {
        factors.append(Natural::TWO, exp);
    }
    assert_ne!(bits, 0, "Number of bits must be at least 1");
    let trial_stop = if bits <= 15 {
        TRIAL_CUTOFF[usize::exact_from(bits - 1)]
    } else {
        3512
    };
    remove_trial_tree_primes(&mut factors, &mut xs, trial_stop);
    if let [x] = xs[..] {
        // any single-limb factor left?
        if x != 1 {
            factors.extend_factor_limb(x);
        }
        return (factors, true);
    }
    let mut n2 = Natural::from_owned_limbs_asc(xs);
    // trial division may have made the number much smaller
    if adaptive {
        bits = min(bits, qsieve_bound(n2.significant_bits()));
    }
    if primality != CofactorPrimality::ProvenAfterEcm && is_prime_with(&n2, primality) {
        factors.append(n2, 1);
        return (factors, true);
    }
    if let Some((root, exp)) = n2.express_as_power() {
        let (fac, root_done) = factor_smooth_helper(&root, bits, primality, adaptive);
        factors.concat(fac, exp);
        // FLINT sets the result to 1 here, whatever the recursive call returned
        return (factors, root_done);
    }
    if bits >= 16 {
        // trial factored already up to 15 bits
        let mut state = FlintRandomState::new();
        // currently only tuning values up to factors of 100 bits
        bits = min(bits, 100);
        let mut bits2 = (bits + 1) >> 1;
        // tuning is in increments of 2 bits; start with 18-22 bits, advance by 6 bits at a time
        const STRIDE: u64 = 3;
        let mut i = 9 + bits2 % 3;
        while i <= bits2 {
            let [_, b1, curves] = ECM_TUNING[usize::exact_from(i)];
            if let Some((f, _)) = natural_factor_ecm(&mut state, &n2, curves, b1, b1 * 100) {
                // make sure all prime divisors in factor are removed from n2
                remove_found_factors(&mut factors, &mut n2, &f);
                if n2 == 1u32 {
                    return (factors, true);
                }
                // if what remains is below the bound, just factor it
                if n2.significant_bits() < bits {
                    natural_factor_no_trial(&mut factors, &n2);
                    return (factors, true);
                }
                if is_prime_with(&n2, primality) {
                    factors.append(n2, 1);
                    return (factors, true);
                }
                // In adaptive mode, only look for factors as long as that is expected to be cheaper
                // than finishing the remaining cofactor with the quadratic sieve.
                if adaptive {
                    bits = min(bits, qsieve_bound(n2.significant_bits()));
                    bits2 = (bits + 1) >> 1;
                }
                // redo with the same parameters if factor found
            } else {
                i += STRIDE;
            }
        }
    }
    // place cofactor in factor struct
    factors.append(n2, 1);
    (factors, false)
}

crate_test_fn! {
// Factors the nonzero `n` by looking for factors of up to about `bits` bits. See
// `factor_smooth_helper`.
//
// This is fmpz_factor_smooth from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev, for positive `n`.
natural_factor_smooth(
    n: &Natural,
    bits: u64,
    primality: CofactorPrimality,
) -> (FactorList, bool) {
    factor_smooth_helper(n, bits, primality, false)
}}

crate_test_fn! {
// Like `natural_factor_smooth`, but in adaptive mode. See `factor_smooth_helper`.
//
// This is _fmpz_factor_smooth from fmpz_factor/factor_smooth.c, FLINT 3.7.0-dev, for positive `n`,
// with `adaptive` set.
natural_factor_smooth_adaptive(
    n: &Natural,
    bits: u64,
    primality: CofactorPrimality,
) -> (FactorList, bool) {
    factor_smooth_helper(n, bits, primality, true)
}}

// Appends f^e and t = n / f^e to `factors`, where e is the multiplicity of the factor f of n, if f
// and t are coprime, and returns whether it did. The parts are handed to `natural_factor_no_trial`
// later, so they have to be pairwise coprime: the factor list does not merge equal primes, and a
// composite factor can share a prime with its cofactor even after every power of it has been
// removed, for instance f = 21 and t = 35 for n = 735.
fn append_coprime_split(factors: &mut FactorList, n: &Natural, f: Natural) -> bool {
    let (t, expf) = n.remove_power(&f);
    assert_ne!(expf, 0);
    if (&f).coprime_with(&t) {
        factors.append(f, expf);
        if t != 1u32 {
            factors.append(t, 1);
        }
        true
    } else {
        false
    }
}

// Splits the composite `n`, which is not a perfect power and has no small factors, into factors
// whose product is `n`; the factors need not be prime. Cofactors of at most two 64-bit words are
// first tried with Pollard-Brent rho, then ECM with 4 curves (from 118 bits), then SQUFOF (up to 72
// bits); otherwise, or if these fail, the quadratic sieve is used.
//
// This is the part of fmpz_factor_no_trial from fmpz_factor/factor_no_trial.c, FLINT 3.7.0-dev,
// that splits the cofactor left by _fmpz_factor_smooth, with FLINT_BITS == 64 whatever the limb
// width: FLINT with 32-bit limbs uses the quadratic sieve for every cofactor.
fn split_cofactor(factors: &mut FactorList, n: &Natural) {
    let bits = n.significant_bits();
    if bits <= 128 {
        let m = u128::exact_from(n);
        let rho_iters = if bits <= 72 { 2048 } else { 8192 };
        let mut f = u128_factor_pollard_brent(m, 1, rho_iters);
        // Rho only reaches factors of around 25 bits. Above ~118 bits the sieve is expensive enough
        // that a few ECM curves pay for themselves on any cofactor whose smallest factor is in the
        // 26-45 bit range.
        if f.is_none() && bits >= 118 {
            f = u128_factor_ecm(m, 4, 1000, 100000, &mut FlintRandomState::new());
        }
        if let Some(f) = f
            && append_coprime_split(factors, n, Natural::from(f))
        {
            return;
        }
        if bits <= 72 {
            let squfof_iters = if bits <= 69 { 50000 } else { 150000 };
            let f = u128_factor_squfof(m, squfof_iters);
            // SQUFOF has a small chance of failing with a fixed number of iterations, so the
            // quadratic sieve is needed as a fallback.
            if f != 0 && append_coprime_split(factors, n, Natural::from(f)) {
                return;
            }
        }
    }
    factors.factors.extend(natural_qsieve_factor(n));
}

crate_test_fn! {
// Appends the prime factorization of `n`, which is greater than 1, to `factors`, without first
// trial dividing `n`. The primes need not be sorted or distinct.
//
// This is fmpz_factor_no_trial from fmpz_factor/factor_no_trial.c, FLINT 3.7.0-dev, for positive
// `n`.
natural_factor_no_trial(factors: &mut FactorList, n: &Natural) {
    if n.is_prime() {
        factors.append(n.clone(), 1);
        return;
    }
    if let Some((root, exp)) = n.express_as_power() {
        let mut fac = FactorList::default();
        natural_factor_no_trial(&mut fac, &root);
        factors.concat(fac, exp);
        return;
    }
    // lower the bound as factors are found; see `factor_smooth_helper`
    let (mut fac3, done) =
        factor_smooth_helper(
        n,
        qsieve_bound(n.significant_bits()),
        CofactorPrimality::Proven,
        true,
    );
    if !done {
        // take out cofactor and factor it
        let (n2, exp) = fac3.factors.pop().unwrap();
        let mut fac = FactorList::default();
        // the quadratic sieve can't factor perfect powers
        if let Some((root, exp2)) = n2.express_as_power() {
            fac.append(root, exp2);
        } else {
            split_cofactor(&mut fac, &n2);
        }
        for (p, e) in fac.factors {
            let mut fac2 = FactorList::default();
            natural_factor_no_trial(&mut fac2, &p);
            fac3.concat(fac2, exp * e);
        }
    }
    factors.concat(fac3, 1);
}}

crate_test_fn! {
// The prime factorization of the nonzero `n`. The primes need not be sorted, but they are distinct.
//
// This is fmpz_factor from fmpz_factor/factor.c, FLINT 3.7.0-dev, for positive `n`.
natural_factor_flint(n: &Natural) -> FactorList {
    assert_ne!(*n, 0u32);
    if fits_in_fmpz_coefficient(n) {
        return factor_limb(Limb::exact_from(n));
    }
    let mut factors = FactorList::default();
    let mut xs = n.to_limbs_asc();
    // just a single limb
    if let [x] = xs[..] {
        factors.extend_factor_limb(x);
        return factors;
    }
    // factor out powers of two
    let exp = limbs_remove_2exp(&mut xs);
    if exp != 0 {
        factors.append(Natural::TWO, exp);
    }
    let mut trial_start = 1;
    let mut trial_stop = 1000;
    while xs.len() > 1 {
        if let Some((found, p)) = limbs_factor_trial(&xs, trial_start, trial_stop) {
            let exp = remove_found_prime(&mut xs, Limb::exact_from(p));
            factors.append(Natural::from(p), exp);
            // Continue using only trial division whilst it is successful. This allows quickly
            // factoring huge highly composite numbers such as factorials, which can arise in some
            // applications.
            trial_start = found + 1;
            trial_stop = trial_start + 1000;
        } else {
            natural_factor_no_trial(&mut factors, &Natural::from_owned_limbs_asc(xs));
            return factors;
        }
    }
    // any single-limb factor left?
    if xs[0] != 1 {
        factors.extend_factor_limb(xs[0]);
    }
    factors
}}

/// The prime factorization of a [`Natural`], as returned by [`Factor::factor`] and
/// [`Natural::factor_smooth`]: pairs $(p, e)$, where $p$ is prime and $e$ is the positive exponent
/// of $p$, with the primes in ascending order.
///
/// It is iterated over, by value or by reference, as pairs `(Natural, u64)`, and displayed as
/// `p^e×q×...`.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct NaturalFactors(Vec<(Natural, u64)>);

impl IntoIterator for NaturalFactors {
    type IntoIter = alloc::vec::IntoIter<(Natural, u64)>;
    type Item = (Natural, u64);

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a NaturalFactors {
    type IntoIter = core::slice::Iter<'a, (Natural, u64)>;
    type Item = &'a (Natural, u64);

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl NaturalFactors {
    // The factorization of the largest divisor whose primes all satisfy `f`.
    pub(crate) fn filter_primes<F: FnMut(&Natural) -> bool>(&self, mut f: F) -> Self {
        Self(self.0.iter().filter(|(p, _)| f(p)).cloned().collect())
    }

    // Sorts the distinct primes of a factor list.
    fn from_factor_list(factors: FactorList) -> Self {
        let mut factors = factors.factors;
        factors.sort_unstable_by(|x, y| x.0.cmp(&y.0));
        debug_assert!(factors.windows(2).all(|w| w[0].0 < w[1].0));
        Self(factors)
    }

    /// Returns the number of distinct primes.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ONE.factor().len(), 0);
    /// assert_eq!(Natural::from(360u32).factor().len(), 3);
    /// ```
    #[inline]
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns whether there are no primes, which is the case only for the factorization of 1.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert!(Natural::ONE.factor().is_empty());
    /// assert!(!Natural::from(360u32).factor().is_empty());
    /// ```
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns an iterator over references to the pairs $(p, e)$, with the primes in ascending
    /// order.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// let factors = Natural::from(360u32).factor();
    /// let pairs: Vec<(String, u64)> = factors.iter().map(|(p, e)| (p.to_string(), *e)).collect();
    /// assert_eq!(
    ///     pairs,
    ///     &[("2".to_string(), 3), ("3".to_string(), 2), ("5".to_string(), 1)]
    /// );
    /// ```
    #[inline]
    pub fn iter(&self) -> core::slice::Iter<'_, (Natural, u64)> {
        self.0.iter()
    }
}

impl Display for NaturalFactors {
    /// Writes the factorization as `p^e×q×...`, with the primes in ascending order and exponents
    /// of 1 omitted, or as `1` if there are no primes.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the total number of significant bits
    /// of the primes.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ONE.factor().to_string(), "1");
    /// assert_eq!(Natural::from(360u32).factor().to_string(), "2^3×3^2×5");
    /// ```
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str("1");
        }
        for (i, (p, e)) in self.0.iter().enumerate() {
            if i != 0 {
                f.write_char('×')?;
            }
            if *e == 1 {
                write!(f, "{p}")?;
            } else {
                write!(f, "{p}^{e}")?;
            }
        }
        Ok(())
    }
}

impl Factor for Natural {
    type FACTORS = NaturalFactors;

    /// Returns the prime factorization of a [`Natural`]. The [`Natural`] is taken by reference.
    ///
    /// The result is a [`NaturalFactors`], which iterates over pairs $(p, e)$ of type `(Natural,
    /// u64)`, where $p$ is prime and $e$ is the exponent of $p$, with the primes in ascending
    /// order. Every prime is proven prime.
    ///
    /// Factors of 2 are removed, and then trial division is tried with the odd primes in windows of
    /// 1000, moving on to the next window while the last one yielded a prime. Once a window yields
    /// none, what remains is factored without further trial division: it is tested for primality
    /// and for being a perfect power, and then factors of up to about a third of its bits are
    /// sought with trial division by primes less than $2^{15}$ and with the elliptic curve method,
    /// with the bound lowered as factors are found. A composite cofactor left by that, if it is not
    /// a perfect power, is split by the self-initializing quadratic sieve; one of at most 128 bits
    /// is first tried with Pollard–Brent rho, the elliptic curve method (from 118 bits), and
    /// SQUFOF (up to 72 bits). The parts found are factored in the same way.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`. The
    /// quadratic sieve's (heuristic) running time on an input $x$ is at most $\exp((1 +
    /// \varepsilon)\sqrt{\ln x \ln \ln x})$ for every positive $\varepsilon$ and large enough $x$;
    /// in terms of $n$, that is $\exp((\sqrt{\ln 2} + \varepsilon)\sqrt{n \ln n})$. Its memory,
    /// taken by the factor base, the relations, and the matrix, is around the square root of that.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::One;
    /// use malachite_base::num::factorization::traits::Factor;
    /// use malachite_nz::natural::Natural;
    ///
    /// assert_eq!(Natural::ONE.factor().to_string(), "1");
    /// assert_eq!(Natural::from(360u32).factor().to_string(), "2^3×3^2×5");
    ///
    /// // 2^128 + 1
    /// let n = Natural::from_str("340282366920938463463374607431768211457").unwrap();
    /// assert_eq!(
    ///     n.factor().to_string(),
    ///     "59649589127497217×5704689200685129054721"
    /// );
    ///
    /// // 50!
    /// let n =
    ///     Natural::from_str("30414093201713378043612608166064768844377641568960512000000000000")
    ///         .unwrap();
    /// assert_eq!(
    ///     n.factor().to_string(),
    ///     "2^47×3^22×5^12×7^8×11^4×13^3×17^2×19^2×23^2×29×31×37×41×43×47"
    /// );
    ///
    /// let n = Natural::from_str("11761118835872066140072258839150893311127").unwrap();
    /// let factors: Vec<(String, u64)> = n
    ///     .factor()
    ///     .into_iter()
    ///     .map(|(p, e)| (p.to_string(), e))
    ///     .collect();
    /// assert_eq!(
    ///     factors,
    ///     &[
    ///         ("10007".to_string(), 1),
    ///         ("863573771".to_string(), 2),
    ///         ("1255373411".to_string(), 2)
    ///     ]
    /// );
    /// ```
    ///
    /// This is equivalent to `fmpz_factor` from `fmpz_factor.h`, FLINT 3.7.0-dev, with one thread,
    /// except that FLINT can return a composite factor when the part of the input left after trial
    /// division is a perfect power whose root it does not factor completely (for instance,
    /// $10007(pq)^2$ for primes $p$ and $q$ of around 60 bits), and that cofactors of at most 128
    /// bits are not handed directly to the quadratic sieve when limbs have 32 bits.
    #[inline]
    fn factor(&self) -> NaturalFactors {
        NaturalFactors::from_factor_list(natural_factor_flint(self))
    }
}

impl Natural {
    /// Looks for the prime factors of a [`Natural`] of up to about `bits` bits, with trial division
    /// and the elliptic curve method. Returns the primes found, as a [`NaturalFactors`], and the
    /// unfactored part, if any.
    ///
    /// The search is heuristic: `bits` is a target, not a bound. Trial division finds every prime
    /// factor less than $2^{\min(b, 15)}$, where $b$ is `bits`, but above that the elliptic curve
    /// method is run with parameters that give it roughly a one-in-three chance of finding a factor
    /// of each size it targets, so a prime factor of fewer than `bits` bits may be missed, and a
    /// larger one may be found. To find every prime factor, use [`Factor::factor`]. What is
    /// guaranteed is that the result is exact: the primes found, raised to their exponents, times
    /// $c^e$ (see below), equal `self`. The result is deterministic: the elliptic curve method uses
    /// a fixed seed, so the same input always gives the same output.
    ///
    /// The unfactored part is returned as a pair $(c, e)$, where $c$ is composite and $c^e$ is the
    /// part of `self` left over; it is `None` if the factorization is complete. Inputs of at most
    /// 62 bits (30 bits with 32-bit limbs), inputs that fit in a limb, and inputs whose cofactor
    /// after trial division fits in a limb are always factored completely. Every prime returned is
    /// proven prime, and $c$ is proven composite.
    ///
    /// Factors of 2 are removed, and then trial division is done with the primes less than
    /// $2^{\min(b, 15)}$ (and at least with 3, 5, and 7). If what remains is neither prime nor a
    /// perfect power (whose root is then factored in the same way), and `bits` is at least 16, the
    /// elliptic curve method is run with parameters tuned for factors of 18 to 22 bits, increasing
    /// in steps of 6 bits up to `bits` (or 100 bits, if `bits` is larger); after a factor is found,
    /// the same parameters are tried again. A factor found is factored completely, and the
    /// factorization is completed when the remaining part has fewer than `bits` bits.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{O(\log\log n)} + \exp(O(\sqrt{m \log m})) n^2)$
    ///
    /// $M(n, m) = O(n^{O(\log\log n)})$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `self.significant_bits()`, and $m$ is
    /// `bits`. The first term is the primality proofs, and the second the elliptic curve method,
    /// whose number of curves and stage bounds grow subexponentially with the size of the factors
    /// it looks for. The time bound assumes that the factors found are not themselves split by the
    /// quadratic sieve, which happens only when a factor found by the elliptic curve method is a
    /// product of primes of more than `bits` bits.
    ///
    /// # Panics
    /// Panics if `self` is 0, or if `bits` is 0 and `self` has more than one limb.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_nz::natural::Natural;
    ///
    /// let (factors, cofactor) = Natural::from(360u32).factor_smooth(10);
    /// assert_eq!(factors.to_string(), "2^3×3^2×5");
    /// assert_eq!(cofactor, None);
    ///
    /// let n =
    ///     Natural::from_str("1001629690871122944391428166844025028835686424679790567026076409")
    ///         .unwrap();
    /// let (factors, cofactor) = n.factor_smooth(16);
    /// assert_eq!(factors.to_string(), "19141×30871");
    /// assert_eq!(
    ///     cofactor.unwrap().0.to_string(),
    ///     "1695086513910046121675244225717942551432942595398122019"
    /// );
    ///
    /// let n = Natural::from_str("14541067507260256125587695783128302193909160900795607").unwrap();
    /// let (factors, cofactor) = n.factor_smooth(16);
    /// assert_eq!(factors.to_string(), "10007");
    /// let (c, e) = cofactor.unwrap();
    /// assert_eq!(c.to_string(), "1205441656827245837690401");
    /// assert_eq!(e, 2);
    /// ```
    ///
    /// This is equivalent to `fmpz_factor_smooth` from `fmpz_factor.h`, FLINT 3.7.0-dev, with
    /// `proved` set to 1, except that FLINT reports the factorization as complete when the part
    /// left after trial division is a perfect power whose root it does not factor completely,
    /// leaving that root's composite part among the factors.
    pub fn factor_smooth(&self, bits: u64) -> (NaturalFactors, Option<(Self, u64)>) {
        let (mut factors, complete) =
            factor_smooth_helper(self, bits, CofactorPrimality::Proven, false);
        let cofactor = if complete {
            None
        } else {
            factors.factors.pop()
        };
        (NaturalFactors::from_factor_list(factors), cofactor)
    }
}

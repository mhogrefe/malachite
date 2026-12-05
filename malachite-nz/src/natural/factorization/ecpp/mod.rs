// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use alloc::vec::Vec;

/// One step of an elliptic curve primality certificate.
///
/// The step concerns the elliptic curve $y^2 = x^3 + ax + b$ over $\mathbb{Z}/n\mathbb{Z}$ and a
/// point $P = (x, y)$ on it. It shows that $n$ is prime, provided that $q$ is prime, where $q$ is a
/// factor of $m$ with $q > (n^{1/4} + 1)^2$. The step is valid when $mP$ is the point at infinity
/// and $(m/q)P$ is not, with every inverse taken along the way existing modulo $n$. If $q$ were
/// prime and $n$ had a prime factor $p \leq \sqrt{n}$, the order of $P$ modulo $p$ would be a
/// multiple of $q$, but would be at most $(\sqrt{p} + 1)^2 < q$ by Hasse's theorem, which is
/// impossible. This is the theorem of Goldwasser and Kilian, in the form that Atkin and Morain use.
///
/// The fields $a$, $b$, $x$, and $y$ need not be reduced modulo $n$; [`EcppStep::verify`] reduces
/// them. The discriminant $D$ of the curve's complex multiplication is recorded for information
/// only, and is not checked.
///
/// This is equivalent to `ecpp_step_struct` from `ecpp.h`, FLINT 3.7.0-dev.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct EcppStep {
    /// The number that the step proves prime, provided that $q$ is prime.
    pub n: Natural,
    /// The discriminant $D$ of the curve, or 0 when it is unknown, as it is for a certificate read
    /// from the PARI/GP format.
    pub d: i64,
    /// The coefficient $a$ of the curve $y^2 = x^3 + ax + b$.
    pub a: Natural,
    /// The coefficient $b$ of the curve $y^2 = x^3 + ax + b$.
    pub b: Natural,
    /// The order of the curve modulo $n$, a multiple of $q$.
    pub m: Natural,
    /// The number whose primality the step depends on; the next step proves it prime.
    pub q: Natural,
    /// The $x$-coordinate of the point $P$.
    pub x: Natural,
    /// The $y$-coordinate of the point $P$.
    pub y: Natural,
}

/// An elliptic curve primality certificate: a proof that a number is prime, made by elliptic curve
/// primality proving (ECPP).
///
/// A certificate for $n$ is a chain of [`EcppStep`]s. The first step's $n$ is $n$, each later
/// step's $n$ is the $q$ of the step before it, and the last step's $q$ is less than $2^{64}$, so
/// that its primality can be checked directly. Each step shows that its $n$ is prime provided that
/// its $q$ is, so together they show that $n$ is prime. A certificate for a prime less than
/// $2^{64}$ has no steps.
///
/// [`EcppCertificate::prove`] finds a certificate. Checking one, with [`EcppCertificate::verify`],
/// is much faster than finding it.
///
/// A certificate is written in one of two text formats: FLINT's own, a labelled list of the steps'
/// fields that [`Display`](core::fmt::Display) produces, and the `primecert` format of PARI/GP,
/// which [`EcppCertificate::to_pari_string`] produces. [`FromStr`](core::str::FromStr) reads
/// either.
///
/// This is equivalent to `ecpp_cert_struct` from `ecpp.h`, FLINT 3.7.0-dev.
///
/// # Examples
/// ```
/// use core::str::FromStr;
/// use malachite_nz::natural::Natural;
/// use malachite_nz::natural::factorization::ecpp::EcppCertificate;
///
/// let cert = EcppCertificate::from_str(
///     "[[18446744073709551629, 4649078064, 89474922, 4837558977367648749, [7685973744855724010, \
///     12593611317027034729]]]",
/// )
/// .unwrap();
/// assert_eq!(cert.steps.len(), 1);
/// assert_eq!(cert.steps[0].n.to_string(), "18446744073709551629");
/// assert_eq!(cert.steps[0].q.to_string(), "206166640403");
/// assert!(cert.verify(&Natural::from_str("18446744073709551629").unwrap()));
/// ```
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct EcppCertificate {
    /// The steps of the certificate, starting with the step for the number being proven prime.
    pub steps: Vec<EcppStep>,
}

/// The outcome of [`EcppCertificate::prove`].
///
/// This corresponds to the return values 1, 0, and $-1$ of `ecpp_prove` from `ecpp/prove.c`,
/// FLINT 3.7.0-dev, with the certificate held by the `Prime` variant.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum EcppProof {
    /// The number is prime, as the certificate proves.
    Prime(EcppCertificate),
    /// The number was found to be composite, or is $0$ or $1$.
    Composite,
    /// No proof was found.
    GaveUp,
}

crate_test_mod! {
    /// The candidate struct of the ECPP prover, and the outcome of its searches. Internal
    /// machinery, public only under `test_build`.
    candidate
}
crate_test_mod! {
    /// Cube roots modulo n, for the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    cbrt_mod
}
crate_test_mod! {
    /// A series of subgroups of prime index in the class group, for the class field tower of the
    /// ECPP prover. Internal machinery, public only under `test_build`.
    class_group_series
}
crate_test_mod! {
    /// A root modulo n of the Hilbert class polynomial of a candidate, for the ECPP prover.
    /// Internal machinery, public only under `test_build`.
    class_poly_root
}
crate_test_mod! {
    /// A root modulo n of the Hilbert class polynomial by the class field tower, for the ECPP
    /// prover. Internal machinery, public only under `test_build`.
    class_poly_tower
}
crate_test_mod! {
    /// Polynomials with fixed-point complex coefficients, for the class field tower of the ECPP
    /// prover. Internal machinery, public only under `test_build`.
    complex_poly
}
crate_test_mod! {
    /// The state of one run of the ECPP prover. Internal machinery, public only under `test_build`.
    context
}
crate_test_mod! {
    /// Cornacchia's algorithm, which finds the candidate curve orders of a step of the ECPP prover.
    /// Internal machinery, public only under `test_build`.
    cornacchia
}
crate_test_mod! {
    /// The curve with a given j-invariant modulo n, for the ECPP prover. Internal machinery, public
    /// only under `test_build`.
    curve_from_j
}
crate_test_mod! {
    /// The discriminants that the ECPP prover tries. Internal machinery, public only under
    /// `test_build`.
    disc
}
crate_test_mod! {
    /// The estimated cost of a step of the ECPP prover with a given discriminant. Internal
    /// machinery, public only under `test_build`.
    disc_cost
}
crate_test_mod! {
    /// The pool of discriminants that the ECPP prover tries, with their class numbers, sorted by
    /// estimated cost. Internal machinery, public only under `test_build`.
    disc_table
}
crate_test_mod! {
    /// Whether the ECPP prover builds a class field tower for a discriminant. Internal machinery,
    /// public only under `test_build`.
    disc_use_tower
}
crate_test_mod! {
    /// The Dedekind eta function at CM points, for the ECPP prover. Internal machinery, public only
    /// under `test_build`.
    eta
}
crate_test_mod! {
    /// A point of the right order on a candidate curve modulo n, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    find_point
}
crate_test_mod! {
    /// Fixed-point complex arithmetic for the class polynomial numerics of the ECPP prover.
    /// Internal machinery, public only under `test_build`.
    fixed
}
crate_test_mod! {
    /// The fixed-point complex exponential, for the ECPP prover. Internal machinery, public only
    /// under `test_build`.
    fixed_exp
}
crate_test_mod! {
    /// Limb-aligned fixed-point arithmetic for the class polynomial numerics of the ECPP prover.
    /// Internal machinery, public only under `test_build`.
    fixed_limbs
}
crate_test_mod! {
    /// Pi in fixed point, for the ECPP prover. Internal machinery, public only under `test_build`.
    fixed_pi
}
crate_test_mod! {
    /// Arithmetic in the field with n^2 elements, for the ECPP prover. Internal machinery, public
    /// only under `test_build`.
    fn2
}
crate_test_mod! {
    /// Cube roots in the field with n^2 elements, for the ECPP prover. Internal machinery, public
    /// only under `test_build`.
    fn2_cbrt
}
crate_test_mod! {
    /// Composition of binary quadratic forms, for the ECPP prover. Internal machinery, public only
    /// under `test_build`.
    form_compose
}
crate_test_mod! {
    /// Powers of binary quadratic forms, for the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    form_pow
}
/// Reading an [`EcppCertificate`] from a string, in either of its formats.
pub mod from_string;
crate_test_mod! {
    /// The factor of the Hilbert class polynomial over the genus field, modulo n, for the ECPP
    /// prover. Internal machinery, public only under `test_build`.
    genus_poly
}
crate_test_mod! {
    /// The subproduct tree of the Hecke numerators of a level of the class field tower, for the
    /// ECPP prover. Internal machinery, public only under `test_build`.
    hecke_tree
}
crate_test_mod! {
    /// Hilbert class polynomials, for the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    hilbert_class_poly
}
crate_test_mod! {
    /// The j-invariant at CM points, for the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    j_invariant
}
crate_test_mod! {
    /// The Kummer descent through a level of the class field tower, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    kummer_descent
}
crate_test_mod! {
    /// The Kummer descent through a level of the class field tower in the field with n^2 elements,
    /// for the ECPP prover. Internal machinery, public only under `test_build`.
    kummer_descent_fn2
}
crate_test_mod! {
    /// The Kummer data of a level of the class field tower, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    kummer_values
}
crate_test_mod! {
    /// Helpers for arithmetic modulo n, for the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    mod_n
}
crate_test_mod! {
    /// Elliptic curve point arithmetic modulo a number that might not be prime. Internal machinery
    /// for [`EcppStep::verify`], public only under `test_build`.
    point
}
crate_test_mod! {
    /// Roots modulo n of polynomials that split completely, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    poly_root
}
/// Proving that a [`Natural`] is prime with an [`EcppCertificate`].
pub mod prove;
crate_test_mod! {
    /// A random point on an elliptic curve modulo n, for the ECPP prover. Internal machinery,
    /// public only under `test_build`.
    random_point
}
crate_test_mod! {
    /// The curve and point of a candidate step, for the ECPP prover. Internal machinery, public
    /// only under `test_build`.
    realise
}
crate_test_mod! {
    /// The reduced binary quadratic forms of a discriminant, in FLINT's order, for the ECPP prover.
    /// Internal machinery, public only under `test_build`.
    reduced_forms
}
crate_test_mod! {
    /// Powers of polynomials modulo a polynomial, with coefficients modulo n, for the ECPP prover.
    /// Internal machinery, public only under `test_build`.
    pow_mod_polynomial
}
crate_test_mod! {
    /// A number modulo many moduli by a remainder tree, for the ECPP prover. Internal machinery,
    /// public only under `test_build`.
    remainder_tree
}
crate_test_mod! {
    /// The pseudorandom generator of the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    rng
}
crate_test_mod! {
    /// Roots modulo n of cubic polynomials, by radicals, for the ECPP prover. Internal machinery,
    /// public only under `test_build`.
    root_cubic
}
crate_test_mod! {
    /// Prime-order roots modulo n, for the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    root_mod_p
}
crate_test_mod! {
    /// Roots modulo n of quadratic polynomials, for the ECPP prover. Internal machinery, public
    /// only under `test_build`.
    root_quadratic
}
crate_test_mod! {
    /// Roots modulo n of quartic polynomials, by radicals, for the ECPP prover. Internal machinery,
    /// public only under `test_build`.
    root_quartic
}
crate_test_mod! {
    /// Roots modulo n of polynomials of degree 2 to 4, by radicals, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    root_radicals
}
crate_test_mod! {
    /// The state of the discriminant search of the ECPP prover for one n. Internal machinery,
    /// public only under `test_build`.
    scan
}
crate_test_mod! {
    /// The next batch of curve orders of the discriminant search of the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    scan_fill_batch
}
crate_test_mod! {
    /// The next candidate step of the discriminant search of the ECPP prover. Internal machinery,
    /// public only under `test_build`.
    scan_next_candidate
}
crate_test_mod! {
    /// sqrt(D) modulo n from cached roots, for the ECPP prover. Internal machinery, public only
    /// under `test_build`.
    scan_sqrt_disc
}
crate_test_mod! {
    /// The square roots modulo n needed by a set of discriminants, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    scan_sqrt_prefetch
}
crate_test_mod! {
    /// Square roots modulo n with shared Tonelli-Shanks data, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    sqrt_mod_shared
}
/// Converting an [`EcppCertificate`] to a string, in either of its formats.
pub mod to_string;
crate_test_mod! {
    /// The numerical data of the class field tower, for the ECPP prover. Internal machinery, public
    /// only under `test_build`.
    tower_numerics
}
crate_test_mod! {
    /// The size dependent parameters of the ECPP prover. Internal machinery, public only under
    /// `test_build`.
    tune
}
/// Checking an [`EcppCertificate`] or an [`EcppStep`].
pub mod verify;
crate_test_mod! {
    /// The j-invariant from a root of the Weber class polynomial, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    weber_to_j
}
crate_test_mod! {
    /// Weber class invariants at the classes of a discriminant, for the ECPP prover. Internal
    /// machinery, public only under `test_build`.
    weber_value
}

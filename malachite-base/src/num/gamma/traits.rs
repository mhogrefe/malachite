// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Computes $G(x)$, the Barnes G-function, of a number. It satisfies $G(1) = 1$ and $G(x+1) =
/// \Gamma(x) G(x)$, where $\Gamma$ is the gamma function.
pub trait BarnesG {
    type Output;

    fn barnes_g(self) -> Self::Output;
}

/// Replaces a number $x$ with $G(x)$, its Barnes G-function.
pub trait BarnesGAssign {
    fn barnes_g_assign(&mut self);
}

/// Computes the beta function $\mathrm{B}(x,y) = \Gamma(x)\Gamma(y)/\Gamma(x+y)$ of two numbers.
pub trait Beta<RHS = Self> {
    type Output;

    fn beta(self, other: RHS) -> Self::Output;
}

/// Replaces a number $x$ with $\mathrm{B}(x,y)$, the beta function of it and another number.
pub trait BetaAssign<RHS = Self> {
    fn beta_assign(&mut self, other: RHS);
}

/// Computes the digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$ of a number.
pub trait Digamma {
    type Output;

    fn digamma(self) -> Self::Output;
}

/// Replaces a number $x$ with $\psi(x)$, its digamma function.
pub trait DigammaAssign {
    fn digamma_assign(&mut self);
}

/// Computes the gamma function $\Gamma(x)$ of a number.
pub trait Gamma {
    type Output;

    fn gamma(self) -> Self::Output;
}

/// Replaces a number $x$ with $\Gamma(x)$, its gamma function.
pub trait GammaAssign {
    fn gamma_assign(&mut self);
}

/// Computes the generalized Pochhammer symbol $(x)_y = \Gamma(x+y)/\Gamma(x)$ of two numbers.
pub trait GeneralizedPochhammer<RHS = Self> {
    type Output;

    fn generalized_pochhammer(self, other: RHS) -> Self::Output;
}

/// Replaces a number $x$ with $(x)_y = \Gamma(x+y)/\Gamma(x)$, the generalized Pochhammer symbol of
/// it and another number.
pub trait GeneralizedPochhammerAssign<RHS = Self> {
    fn generalized_pochhammer_assign(&mut self, other: RHS);
}

/// Computes $\ln |\mathrm{B}(x,y)|$, the logarithm of the absolute value of the beta function of
/// two numbers, along with the sign of $\mathrm{B}(x,y)$: `true` if it is positive.
pub trait LnAbsBeta<RHS = Self> {
    type Output;

    fn ln_abs_beta(self, other: RHS) -> (Self::Output, bool);
}

/// Replaces a number $x$ with $\ln |\mathrm{B}(x,y)|$, the logarithm of the absolute value of the
/// beta function of it and another number, and returns the sign of $\mathrm{B}(x,y)$: `true` if it
/// is positive.
pub trait LnAbsBetaAssign<RHS = Self> {
    fn ln_abs_beta_assign(&mut self, other: RHS) -> bool;
}

/// Computes $\ln |\Gamma(x)|$, the logarithm of the absolute value of the gamma function of a
/// number, along with the sign of $\Gamma(x)$: `true` if it is positive.
pub trait LnAbsGamma {
    type Output;

    fn ln_abs_gamma(self) -> (Self::Output, bool);
}

/// Replaces a number $x$ with $\ln |\Gamma(x)|$, the logarithm of the absolute value of its gamma
/// function, and returns the sign of $\Gamma(x)$: `true` if it is positive.
pub trait LnAbsGammaAssign {
    fn ln_abs_gamma_assign(&mut self) -> bool;
}

/// Computes $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of two numbers.
pub trait LnBeta<RHS = Self> {
    type Output;

    fn ln_beta(self, other: RHS) -> Self::Output;
}

/// Replaces a number $x$ with $\ln \mathrm{B}(x,y)$, the logarithm of the beta function of it and
/// another number.
pub trait LnBetaAssign<RHS = Self> {
    fn ln_beta_assign(&mut self, other: RHS);
}

/// Computes $\ln \Gamma(x)$, the logarithm of the gamma function of a number.
pub trait LnGamma {
    type Output;

    fn ln_gamma(self) -> Self::Output;
}

/// Replaces a number $x$ with $\ln \Gamma(x)$, the logarithm of its gamma function.
pub trait LnGammaAssign {
    fn ln_gamma_assign(&mut self);
}

/// Computes Pochhammer's symbol, also called the rising factorial, $(x)_n = x(x+1)\cdots(x+n-1)$,
/// of two numbers.
pub trait Pochhammer<RHS = Self> {
    type Output;

    fn pochhammer(self, n: RHS) -> Self::Output;
}

/// Replaces a number $x$ with $(x)_n = x(x+1)\cdots(x+n-1)$, Pochhammer's symbol of it and another
/// number.
pub trait PochhammerAssign<RHS = Self> {
    fn pochhammer_assign(&mut self, n: RHS);
}

/// Computes the polygamma function $\psi^{(n)}(x)$, the $n$th derivative of the digamma function, of
/// two numbers $x$ and $n$.
pub trait Polygamma<N = Self> {
    type Output;

    fn polygamma(self, n: N) -> Self::Output;
}

/// Replaces a number $x$ with $\psi^{(n)}(x)$, the $n$th derivative of the digamma function at $x$,
/// where $n$ is another number.
pub trait PolygammaAssign<N = Self> {
    fn polygamma_assign(&mut self, n: N);
}

/// Computes the reciprocal gamma function $1/\Gamma(x)$ of a number.
pub trait ReciprocalGamma {
    type Output;

    fn reciprocal_gamma(self) -> Self::Output;
}

/// Replaces a number $x$ with $1/\Gamma(x)$, its reciprocal gamma function.
pub trait ReciprocalGammaAssign {
    fn reciprocal_gamma_assign(&mut self);
}

/// Computes the trigamma function $\psi'(x)$, the derivative of the digamma function, of a number.
pub trait Trigamma {
    type Output;

    fn trigamma(self) -> Self::Output;
}

/// Replaces a number $x$ with $\psi'(x)$, the derivative of the digamma function at $x$.
pub trait TrigammaAssign {
    fn trigamma_assign(&mut self);
}

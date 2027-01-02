// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Functions for computing the Barnes G-function of [`BigExponentFloat`](super::BigExponentFloat)s
/// and [`Rational`](malachite_q::Rational)s.
pub mod barnes_g;
/// Functions for computing the beta function of [`BigExponentFloat`](super::BigExponentFloat)s and
/// [`Rational`](malachite_q::Rational)s.
pub mod beta;
/// Functions for computing the digamma function of [`BigExponentFloat`](super::BigExponentFloat)s
/// and [`Rational`](malachite_q::Rational)s.
pub mod digamma;
/// Functions for computing the zeros of the digamma function as
/// [`BigExponentFloat`](super::BigExponentFloat)s.
pub mod digamma_zero;
/// Functions for computing the gamma function of [`BigExponentFloat`](super::BigExponentFloat)s and
/// [`Rational`](malachite_q::Rational)s, and the implementation shared by the functions related to
/// it.
#[allow(clippy::module_inception)]
pub mod gamma;
/// Functions for computing the local extrema of the gamma function as
/// [`BigExponentFloat`](super::BigExponentFloat)s.
pub mod gamma_extremum;
pub(crate) mod gamma_special;
/// Functions for computing the generalized Pochhammer symbol of two
/// [`BigExponentFloat`](super::BigExponentFloat)s or two [`Rational`](malachite_q::Rational)s.
pub mod generalized_pochhammer;
/// The logarithm of the absolute value of the beta function, along with the sign of the beta
/// function, of two [`BigExponentFloat`](crate::BigExponentFloat)s, two
/// [`Rational`](malachite_q::Rational)s, or one of each.
pub mod ln_abs_beta;
/// Functions for computing the logarithm of the absolute value of the gamma function of
/// [`BigExponentFloat`](super::BigExponentFloat)s and [`Rational`](malachite_q::Rational)s.
pub mod ln_abs_gamma;
/// The logarithm of the beta function of two [`BigExponentFloat`](crate::BigExponentFloat)s, two
/// [`Rational`](malachite_q::Rational)s, or one of each.
pub mod ln_beta;
/// Functions for computing the logarithm of the gamma function of
/// [`BigExponentFloat`](super::BigExponentFloat)s and [`Rational`](malachite_q::Rational)s.
pub mod ln_gamma;
/// Functions for computing Pochhammer's symbol, also called the rising factorial, of
/// [`BigExponentFloat`](super::BigExponentFloat)s and [`Rational`](malachite_q::Rational)s.
pub mod pochhammer;
/// Functions for computing the polygamma functions of
/// [`BigExponentFloat`](super::BigExponentFloat)s and [`Rational`](malachite_q::Rational)s.
pub mod polygamma;
/// Functions for computing the reciprocal gamma function of
/// [`BigExponentFloat`](super::BigExponentFloat)s and [`Rational`](malachite_q::Rational)s.
pub mod reciprocal_gamma;
/// Functions for computing the trigamma function of [`BigExponentFloat`](super::BigExponentFloat)s
/// and [`Rational`](malachite_q::Rational)s.
pub mod trigamma;

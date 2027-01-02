// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

/// Implementations of [`BarnesG`](malachite_base::num::gamma::traits::BarnesG) and
/// [`BarnesGAssign`](malachite_base::num::gamma::traits::BarnesGAssign), traits for computing the
/// Barnes G-function of [`Float`](super::Float)s.
pub mod barnes_g;
/// Implementations of [`Beta`](malachite_base::num::gamma::traits::Beta) and
/// [`BetaAssign`](malachite_base::num::gamma::traits::BetaAssign), traits for computing the beta
/// function of two [`Float`](super::Float)s, or of a [`Float`](super::Float) and a
/// [`Rational`](malachite_q::Rational).
pub mod beta;
/// Functions for computing the digamma function of [`Float`](super::Float)s and
/// [`Rational`](malachite_q::Rational)s.
pub mod digamma;
/// Functions for computing the zeros of the digamma function as [`Float`](super::Float)s.
pub mod digamma_zero;
/// Implementations of [`Gamma`](malachite_base::num::gamma::traits::Gamma) and
/// [`GammaAssign`](malachite_base::num::gamma::traits::GammaAssign), traits for computing the gamma
/// function of [`Float`](super::Float)s.
#[allow(clippy::module_inception)]
pub mod gamma;
/// Functions for computing the local extrema of the gamma function as [`Float`](super::Float)s.
pub mod gamma_extremum;
/// Implementations of
/// [`GeneralizedPochhammer`](malachite_base::num::gamma::traits::GeneralizedPochhammer) and
/// [`GeneralizedPochhammerAssign`](malachite_base::num::gamma::traits::GeneralizedPochhammerAssign),
/// traits for computing the generalized Pochhammer symbol of two [`Float`](super::Float)s.
pub mod generalized_pochhammer;
/// The logarithm of the absolute value of the beta function, along with the sign of the beta
/// function, of two [`Float`](crate::Float)s, two [`Rational`](malachite_q::Rational)s, or one of
/// each.
pub mod ln_abs_beta;
/// Implementations of [`LnAbsGamma`](malachite_base::num::gamma::traits::LnAbsGamma) and
/// [`LnAbsGammaAssign`](malachite_base::num::gamma::traits::LnAbsGammaAssign), traits for computing
/// the logarithm of the absolute value of the gamma function of [`Float`](super::Float)s.
pub mod ln_abs_gamma;
/// The logarithm of the beta function of two [`Float`](crate::Float)s, two
/// [`Rational`](malachite_q::Rational)s, or one of each.
pub mod ln_beta;
/// Implementations of [`LnGamma`](malachite_base::num::gamma::traits::LnGamma) and
/// [`LnGammaAssign`](malachite_base::num::gamma::traits::LnGammaAssign), traits for computing the
/// logarithm of the gamma function of [`Float`](super::Float)s.
pub mod ln_gamma;
/// Implementations of [`Pochhammer`](malachite_base::num::gamma::traits::Pochhammer) and
/// [`PochhammerAssign`](malachite_base::num::gamma::traits::PochhammerAssign), traits for computing
/// Pochhammer's symbol, also called the rising factorial, of a [`Float`](super::Float) and a
/// [`Natural`](malachite_nz::natural::Natural).
pub mod pochhammer;
/// Implementations of [`Polygamma`](malachite_base::num::gamma::traits::Polygamma) and
/// [`PolygammaAssign`](malachite_base::num::gamma::traits::PolygammaAssign), traits for computing
/// the polygamma functions of [`Float`](super::Float)s.
pub mod polygamma;
/// Implementations of [`ReciprocalGamma`](malachite_base::num::gamma::traits::ReciprocalGamma) and
/// [`ReciprocalGammaAssign`](malachite_base::num::gamma::traits::ReciprocalGammaAssign), traits for
/// computing the reciprocal gamma function of [`Float`](super::Float)s.
pub mod reciprocal_gamma;
/// Implementations of [`Trigamma`](malachite_base::num::gamma::traits::Trigamma) and
/// [`TrigammaAssign`](malachite_base::num::gamma::traits::TrigammaAssign), traits for computing the
/// trigamma function of [`Float`](super::Float)s.
pub mod trigamma;

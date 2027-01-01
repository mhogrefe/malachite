// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow::*;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::pow_integer::{direction, signed_zero};
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow, PowAssign, Sign};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

// A base or an exponent of a power
pub(crate) enum ComplexOperand<'a> {
    Float(&'a ComplexFloat),
    Rational(&'a GaussianRational),
}

fn kind(x: &Float) -> Kind {
    Kind::new(x.partial_cmp(&0u32), x.is_finite())
}

// The sign of a zero, or 0 if x isn't zero.
fn zero_sign(x: &Float) -> i32 {
    if *x != 0u32 {
        0
    } else if x.is_sign_negative() {
        -1
    } else {
        1
    }
}

// What a power z^w depends on, for the base z
struct BaseProperties {
    // The kinds of the parts
    kinds: (Kind, Kind),
    // A finite nonzero number with the argument t of z, if no part of z is NaN; z itself, if it is
    // finite and nonzero
    direction: PowOperand<'static>,
    // Whether t is -pi or -0.0, rather than pi or 0.0
    is_conjugate: bool,
    // The signs of t and dt. See `zero_part_signs`. They are 0 if a part of z is NaN.
    t: i32,
    dt: i32,
}

impl BaseProperties {
    fn new(z: &ComplexOperand) -> Self {
        match z {
            ComplexOperand::Float(z) => {
                let kinds = (kind(&z.real), kind(&z.imaginary));
                let is_nan = kinds.0 == Kind::NaN || kinds.1 == Kind::NaN;
                let is_moderate = z.real.is_finite()
                    && z.imaginary.is_finite()
                    && (z.real != 0u32 || z.imaginary != 0u32);
                let direction = if is_moderate || is_nan {
                    (*z).clone()
                } else {
                    direction(z)
                };
                let (a, b) = (&direction.real, &direction.imaginary);
                let sign_a = kind(a).sign();
                let sign_b = kind(b).sign();
                let (t, dt) = if is_nan {
                    (0, 0)
                } else if *b == 0u32 {
                    (
                        if sign_a > 0 { 0 } else { zero_sign(b) },
                        sign_a * zero_sign(b),
                    )
                } else {
                    (sign_b, -sign_b * zero_sign(a))
                };
                Self {
                    kinds,
                    is_conjugate: zero_sign(b) < 0,
                    direction: PowOperand::Float(Cow::Owned(ComplexBigExponentFloat::from(
                        &direction,
                    ))),
                    t,
                    dt,
                }
            }
            ComplexOperand::Rational(z) => {
                let (a, b) = PowOperand::of_gaussian_rational(z).parts();
                let kinds = (a.kind(), b.kind());
                Self {
                    kinds,
                    direction: if **z == 0u32 {
                        PowOperand::Float(Cow::Owned(ComplexBigExponentFloat::ONE))
                    } else {
                        PowOperand::of_gaussian_rational(z).into_owned()
                    },
                    is_conjugate: false,
                    t: if kinds.1 == Kind::Zero {
                        i32::from(kinds.0.sign() < 0)
                    } else {
                        kinds.1.sign()
                    },
                    dt: 0,
                }
            }
        }
    }
}

// The zeros with the signs of the zero parts of z^w, where w = u + vi. (The other part, if there is
// only one, is to be ignored.) l is the kind of ln|z|, and `signs` contains numbers with the signs
// of the parts of the power, or 0 for the zero parts.
//
// If every zero among the parts of w and a number with the argument t of z is replaced by a tiny
// number with the same sign, the argument ut + vl of the power changes by d = u dt + t du + l dv.
// This determines the sign of the part that is 0. If the terms have different signs, or if all of
// them are 0, the sign is positive. A zero part of a `GaussianRational` is exact, so it isn't
// replaced.
fn zero_part_signs(
    z: &BaseProperties,
    w: &ComplexOperand,
    l: Kind,
    signs: &ComplexBigExponentFloat,
) -> ComplexFloat {
    let terms = match w {
        ComplexOperand::Float(w) => [
            kind(&w.real).sign() * z.dt,
            z.t * zero_sign(&w.real),
            l.sign() * zero_sign(&w.imaginary),
        ],
        ComplexOperand::Rational(w) => [w.numerator_ref().real.sign() as i32 * z.dt, 0, 0],
    };
    let d = if terms.iter().all(|x| *x >= 0) || terms.iter().all(|x| *x <= 0) {
        terms.iter().sum::<i32>().signum()
    } else {
        0
    };
    ComplexFloat {
        real: signed_zero(signs.imaginary.sign() as i32 * d > 0),
        imaginary: signed_zero(signs.real.sign() as i32 * d < 0),
    }
}

pub(crate) fn pow_helper(
    z: &ComplexOperand,
    w: &ComplexOperand,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let big_float_w;
    let big_w = match w {
        ComplexOperand::Float(w) => {
            big_float_w = ComplexBigExponentFloat::from(*w);
            PowOperand::of_float(&big_float_w)
        }
        ComplexOperand::Rational(w) => PowOperand::of_gaussian_rational(w),
    };
    let base = BaseProperties::new(z);
    let (a, b) = base.kinds;
    let is_moderate = |x: Kind| matches!(x, Kind::Zero | Kind::Finite { .. });
    let z_is_zero = a == Kind::Zero && b == Kind::Zero;
    let z_is_moderate = is_moderate(a) && is_moderate(b) && !z_is_zero;
    let l = ln_abs_kind(a, b, || base.direction.cmp_abs_with_1());
    // The power of a number with the argument t. The sign of a zero imaginary part determines that
    // of the argument.
    let pow = |w: &PowOperand, precs| {
        if base.is_conjugate {
            unrounded_general_pow(&base.direction, &w.conjugate(), precs, true).conjugate()
        } else {
            unrounded_general_pow(&base.direction, w, precs, true)
        }
    };
    let power = if big_w.is_zero() || z_is_moderate && base.direction.is_one() {
        ComplexBigExponentFloat::ONE
    } else if z_is_moderate && big_w.is_finite() {
        pow(&big_w, (prec_re, prec_im))
    } else {
        let t = if a == Kind::NaN || b == Kind::NaN {
            Kind::NaN
        } else if base.t == 0 {
            Kind::Zero
        } else {
            Kind::Finite {
                is_positive: base.t > 0,
            }
        };
        let (u, v) = big_w.parts();
        let (real, imaginary) = match special_pow(l, t, u.kind(), v.kind()) {
            SpecialPow::NoDirection(Kind::Zero) => (Float::ZERO, Float::ZERO),
            SpecialPow::NoDirection(Kind::Infinite { .. }) => (Float::INFINITY, Float::NAN),
            SpecialPow::NoDirection(_) => (Float::NAN, Float::NAN),
            SpecialPow::Direction(r) => {
                let signs = pow(&direction_exponent(&big_w, z_is_moderate), (1, 1));
                let zeros = zero_part_signs(&base, w, l, &signs);
                let part = |x: BigExponentFloat, zero| match (x.sign(), r) {
                    (Equal, _) => zero,
                    (o, Kind::Zero) => signed_zero(o == Less),
                    (Greater, Kind::Infinite { .. }) => Float::INFINITY,
                    (Less, Kind::Infinite { .. }) => Float::NEGATIVE_INFINITY,
                    _ => Float::NAN,
                };
                (
                    part(signs.real, zeros.real),
                    part(signs.imaginary, zeros.imaginary),
                )
            }
        };
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    };
    let zeros = zero_part_signs(&base, w, l, &power);
    round_with_signed_zeros(power, zeros, (prec_re, prec_im), rms)
}

impl ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite, even if the
    /// other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is 0, even if
    /// the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    ///
    /// If a part of the power is zero because the modulus is, it has the sign of its cosine or
    /// sine, or a positive sign if $ut+vl$ is infinite or NaN. If a part is zero because its cosine
    /// or sine is, its sign doesn't depend on the rounding mode. It is the sign that the part would
    /// have if every zero part of $x$ and $y$, and every finite part of an infinite $x$, were
    /// replaced by a tiny number with the same sign. If these changes would have opposite effects,
    /// or there are no such parts, the zero is positive.
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`Float::pow_prec_round`](crate::Float::pow_prec_round). But $(-2)^\infty$ is
    /// $\infty+\text{NaN}i$, since its direction is unknown, while the function for real numbers
    /// treats the exponent as an even integer.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::pow_round`] instead. If both of
    /// these things are true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Float(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by value and the second by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite, even if the
    /// other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is 0, even if
    /// the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    ///
    /// If a part of the power is zero because the modulus is, it has the sign of its cosine or
    /// sine, or a positive sign if $ut+vl$ is infinite or NaN. If a part is zero because its cosine
    /// or sine is, its sign doesn't depend on the rounding mode. It is the sign that the part would
    /// have if every zero part of $x$ and $y$, and every finite part of an infinite $x$, were
    /// replaced by a tiny number with the same sign. If these changes would have opposite effects,
    /// or there are no such parts, the zero is positive.
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`Float::pow_prec_round`](crate::Float::pow_prec_round). But $(-2)^\infty$ is
    /// $\infty+\text{NaN}i$, since its direction is unknown, while the function for real numbers
    /// treats the exponent as an even integer.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_prec_val_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::pow_round_val_ref`]
    /// instead. If both of these things are true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Float(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by reference and the second by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite, even if the
    /// other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is 0, even if
    /// the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    ///
    /// If a part of the power is zero because the modulus is, it has the sign of its cosine or
    /// sine, or a positive sign if $ut+vl$ is infinite or NaN. If a part is zero because its cosine
    /// or sine is, its sign doesn't depend on the rounding mode. It is the sign that the part would
    /// have if every zero part of $x$ and $y$, and every finite part of an infinite $x$, were
    /// replaced by a tiny number with the same sign. If these changes would have opposite effects,
    /// or there are no such parts, the zero is positive.
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`Float::pow_prec_round`](crate::Float::pow_prec_round). But $(-2)^\infty$ is
    /// $\infty+\text{NaN}i$, since its direction is unknown, while the function for real numbers
    /// treats the exponent as an even integer.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_prec_ref_val`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::pow_round_ref_val`]
    /// instead. If both of these things are true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite, even if the
    /// other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is 0, even if
    /// the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    ///
    /// If a part of the power is zero because the modulus is, it has the sign of its cosine or
    /// sine, or a positive sign if $ut+vl$ is infinite or NaN. If a part is zero because its cosine
    /// or sine is, its sign doesn't depend on the rounding mode. It is the sign that the part would
    /// have if every zero part of $x$ and $y$, and every finite part of an infinite $x$, were
    /// replaced by a tiny number with the same sign. If these changes would have opposite effects,
    /// or there are no such parts, the zero is positive.
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`Float::pow_prec_round`](crate::Float::pow_prec_round). But $(-2)^\infty$ is
    /// $\infty+\text{NaN}i$, since its direction is unknown, while the function for real numbers
    /// treats the exponent as an even integer.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_prec_ref_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::pow_round_ref_ref`]
    /// instead. If both of these things are true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The second number is taken by value. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::pow_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The second number is taken by reference. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_prec_assign_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::pow_round_assign_ref`] instead. If both of these things are true, consider
    /// using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Float(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by value and the second by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_prec_round_val_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Float(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by reference and the second by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_prec_round_ref_val`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_prec_round_ref_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The second number is taken by value. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The second number is taken by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_prec_round_assign_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.92098808-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.9209879860-9.306476474i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_round(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209879786-9.306476593i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(&other));
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Float(&other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. The first number is taken by
    /// value and the second by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_round_val_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.9209879860-9.306476474i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_round_val_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209879786-9.306476593i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(other));
        pow_helper(
            &ComplexOperand::Float(&self),
            &ComplexOperand::Float(other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_round_ref_val`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.9209879860-9.306476474i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_round_ref_val(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209879786-9.306476593i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(&other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_round_ref_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.9209879860-9.306476474i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_round_ref_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209879786-9.306476593i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(other),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding the
    /// real part of the result with `rm_re` and the imaginary part with `rm_im`. The second number
    /// is taken by value. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_round_assign(y.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.9209879860-9.306476474i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_round_assign(y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.9209879786-9.306476593i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(&other),
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding the
    /// real part of the result with `rm_re` and the imaginary part with `rm_im`. The second number
    /// is taken by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $m_i$ in place of $\Re(x^y)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_round_assign_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_round_assign_ref(&y, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.9209879860-9.306476474i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_round_assign_ref(&y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.9209879786-9.306476593i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        let (z, o_re, o_im) = pow_helper(
            &ComplexOperand::Float(self),
            &ComplexOperand::Float(other),
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }
}

impl Pow<Self> for ComplexFloat {
    type Output = Self;

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding both parts of
    /// the result to the nearest value. Both numbers are taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::pow_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::pow_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-0.9209879786-9.306476593i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-2.000")
    ///         .unwrap()
    ///         .pow(ComplexFloat::from_str("0.5000").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(ComplexFloat::from_str("1.000i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .pow(ComplexFloat::from_str("2.0-1.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: Self) -> Self {
        self.pow_round(other, Nearest, Nearest).0
    }
}

impl Pow<&Self> for ComplexFloat {
    type Output = Self;

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding both parts of
    /// the result to the nearest value. The first number is taken by value and the second by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::pow_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::pow_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-0.9209879786-9.306476593i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-2.000")
    ///         .unwrap()
    ///         .pow(&ComplexFloat::from_str("0.5000").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(&ComplexFloat::from_str("1.000i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .pow(&ComplexFloat::from_str("2.0-1.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: &Self) -> Self {
        self.pow_round_val_ref(other, Nearest, Nearest).0
    }
}

impl Pow<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding both parts of
    /// the result to the nearest value. The first number is taken by reference and the second by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::pow_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::pow_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-0.9209879786-9.306476593i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-2.000").unwrap())
    ///         .pow(ComplexFloat::from_str("0.5000").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .pow(ComplexFloat::from_str("1.000i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .pow(ComplexFloat::from_str("2.0-1.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: ComplexFloat) -> ComplexFloat {
        self.pow_round_ref_val(other, Nearest, Nearest).0
    }
}

impl Pow<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`], rounding both parts of
    /// the result to the nearest value. Both numbers are taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::pow_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::pow_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "-0.9209879786-9.306476593i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-2.000").unwrap())
    ///         .pow(&ComplexFloat::from_str("0.5000").unwrap())
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .pow(&ComplexFloat::from_str("1.000i").unwrap())
    ///         .to_string(),
    ///     "0.25"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .pow(&ComplexFloat::from_str("2.0-1.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn pow(self, other: &ComplexFloat) -> ComplexFloat {
        self.pow_round_ref_ref(other, Nearest, Nearest).0
    }
}

impl PowAssign<Self> for ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding both
    /// parts of the result to the nearest value. The second number is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::pow_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "-0.9209879786-9.306476593i");
    /// ```
    #[inline]
    fn pow_assign(&mut self, other: Self) {
        self.pow_round_assign(other, Nearest, Nearest);
    }
}

impl PowAssign<&Self> for ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of another [`ComplexFloat`] in place, rounding both
    /// parts of the result to the nearest value. The second number is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ in place of $\Re(x^y)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::pow_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self` and `other`, and $e$ is the maximum of the exponents of the parts of
    /// $y\ln x$ (0 if they are negative).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(&ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "-0.9209879786-9.306476593i");
    /// ```
    #[inline]
    fn pow_assign(&mut self, other: &Self) {
        self.pow_round_assign_ref(other, Nearest, Nearest);
    }
}

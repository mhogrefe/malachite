// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_rational::shift_finite;
use crate::big_exponent_float::arithmetic::pow::{PowBase, PowExponent, pow_general_helper};
use crate::big_exponent_float::arithmetic::round_to_integer::finite_is_integer;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow_integer::*;
use crate::complex_big_exponent_float::arithmetic::sparse::*;
use crate::complex_big_exponent_float::exponential::ln::unrounded_ln_abs_of_parts;
use crate::complex_big_exponent_float::exponential::power_of_2_x_minus_1::PowerAndDifference;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::{beside, refine, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::cos_and_sin;
use alloc::borrow::Cow;
use alloc::vec;
use core::cmp::Ordering::{self, *};
use core::cmp::{max, min};
use malachite_base::num::arithmetic::traits::*;
use malachite_base::num::basic::traits::*;
use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
use malachite_base::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::*;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// If the real part of a logarithm of the result is greater than 2^40 in absolute value, the parts
// of the result are far out of the range of `Float`.
const LOG_LIMIT: u64 = 40;

// The largest exponent of an integer n such that z^n is computed by binary exponentiation.
const MAX_POW_BITS: u32 = 1024;

// A base or an exponent of a power: a `ComplexBigExponentFloat`, or a `GaussianRational` that can't
// be converted to one.
#[derive(Clone)]
pub(crate) enum PowOperand<'a> {
    Float(Cow<'a, ComplexBigExponentFloat>),
    Rational(Cow<'a, GaussianRational>),
}

impl<'a> PowOperand<'a> {
    pub(crate) const fn of_float(x: &'a ComplexBigExponentFloat) -> Self {
        Self::Float(Cow::Borrowed(x))
    }

    pub(crate) fn of_gaussian_rational(x: &'a GaussianRational) -> Self {
        ComplexBigExponentFloat::try_from(x).map_or(Self::Rational(Cow::Borrowed(x)), |x| {
            Self::Float(Cow::Owned(x))
        })
    }

    pub(crate) fn into_owned(self) -> PowOperand<'static> {
        match self {
            Self::Float(x) => PowOperand::Float(Cow::Owned(x.into_owned())),
            Self::Rational(x) => PowOperand::Rational(Cow::Owned(x.into_owned())),
        }
    }

    pub(crate) fn conjugate(&self) -> PowOperand<'static> {
        match self {
            Self::Float(x) => PowOperand::Float(Cow::Owned(x.as_ref().conjugate())),
            Self::Rational(x) => PowOperand::Rational(Cow::Owned(x.as_ref().conjugate())),
        }
    }

    // The real and imaginary parts
    pub(crate) fn parts(&self) -> (RealOperand, RealOperand) {
        match self {
            Self::Float(x) => (
                RealOperand::Float(x.real.clone()),
                RealOperand::Float(x.imaginary.clone()),
            ),
            Self::Rational(x) => (
                RealOperand::of_rational(x.real()),
                RealOperand::of_rational(x.imaginary()),
            ),
        }
    }

    pub(crate) fn is_finite(&self) -> bool {
        match self {
            Self::Float(x) => x.real.is_finite() && x.imaginary.is_finite(),
            Self::Rational(_) => true,
        }
    }

    pub(crate) fn is_zero(&self) -> bool {
        matches!(self, Self::Float(x) if x.real == 0u32 && x.imaginary == 0u32)
    }

    pub(crate) fn is_one(&self) -> bool {
        matches!(self, Self::Float(x) if **x == ComplexBigExponentFloat::ONE)
    }

    // How the absolute value of a finite number compares with 1
    pub(crate) fn cmp_abs_with_1(&self) -> Ordering {
        match self {
            Self::Float(x) => cmp_abs_with_1(x),
            Self::Rational(x) => x.as_ref().abs_squared().partial_cmp(&1u32).unwrap(),
        }
    }

    // If the argument of a finite nonzero number is k pi/4 for an integer k, where -4 < k <= 4,
    // returns k.
    fn octant(&self) -> Option<i32> {
        let (a, b, is_diagonal) = match self {
            Self::Float(x) => (
                x.real.sign(),
                x.imaginary.sign(),
                x.real.eq_abs(&x.imaginary),
            ),
            Self::Rational(x) => {
                let x = x.numerator_ref();
                (
                    x.real.sign(),
                    x.imaginary.sign(),
                    x.real.eq_abs(&x.imaginary),
                )
            }
        };
        match (a, b) {
            (Greater, Equal) => Some(0),
            (Less, Equal) => Some(4),
            (Equal, _) => Some(if b == Greater { 2 } else { -2 }),
            _ if is_diagonal => {
                let k = if a == Greater { 1 } else { 3 };
                Some(if b == Greater { k } else { -k })
            }
            _ => None,
        }
    }

    // A number that rounds to `prec` bits, with any rounding mode, in the same way as ln|x|. x is
    // finite and nonzero.
    fn unrounded_ln_abs(&self, prec: u64) -> BigExponentFloat {
        match self {
            Self::Float(x) => unrounded_ln_abs_of_parts(&x.real, &x.imaginary, prec),
            Self::Rational(x) => {
                unrounded_real(prec, |p| {
                    BigExponentFloat::ln_rational_prec_round(x.as_ref().abs_squared(), p, Down)
                }) >> 1u32
            }
        }
    }

    // The argument of a finite nonzero number, rounded to `prec` bits
    fn arg_prec(&self, prec: u64) -> BigExponentFloat {
        match self {
            Self::Float(x) => x.imaginary.atan2_prec_ref_ref(&x.real, prec).0,
            Self::Rational(x) => {
                BigExponentFloat::atan2_rational_prec(x.imaginary(), x.real(), prec).0
            }
        }
    }

    // An e such that |ln|x|| < 2^e, for a finite nonzero x
    fn ln_abs_exponent(&self) -> u64 {
        let bits = match self {
            Self::Float(x) => max(x.real.get_exponent(), x.imaginary.get_exponent())
                .unwrap()
                .significant_bits(),
            Self::Rational(x) => x
                .as_ref()
                .abs_squared()
                .floor_log_base_2_abs()
                .significant_bits(),
        };
        bits + 2
    }
}

// A part of a `PowOperand`: a `BigExponentFloat`, or a `Rational` that can't be converted to one.
pub(crate) enum RealOperand {
    Float(BigExponentFloat),
    Rational(Rational),
}

impl RealOperand {
    fn of_rational(x: Rational) -> Self {
        BigExponentFloat::try_from(&x).map_or(Self::Rational(x), Self::Float)
    }

    fn is_zero(&self) -> bool {
        matches!(self, Self::Float(x) if *x == 0u32)
    }

    pub(crate) fn kind(&self) -> Kind {
        match self {
            Self::Float(x) => Kind::new(x.partial_cmp(&0u32), x.is_finite()),
            Self::Rational(x) => Kind::new(x.partial_cmp(&0u32), true),
        }
    }

    // An approximation of a finite number with a relative error of at most 2^-`prec`. A
    // `BigExponentFloat` isn't rounded.
    fn approximation(&self, prec: u64) -> BigExponentFloat {
        match self {
            Self::Float(x) => x.clone(),
            Self::Rational(x) => BigExponentFloat::from_rational_prec_ref(x, prec).0,
        }
    }

    // An e such that 2^(e - 1) <= |x| < 2^e, for a finite x, or `None` if x is 0
    fn get_exponent(&self) -> Option<Integer> {
        match self {
            Self::Float(x) => x.get_exponent().cloned(),
            Self::Rational(x) => Some(Integer::from(x.floor_log_base_2_abs() + 1)),
        }
    }

    // If uk / 2 is an integer, returns its remainder mod 4. (cos(uk pi/4) + i sin(uk pi/4) is then
    // i to this power.) u is finite.
    fn quarter_turns(&self, k: i32) -> Option<u64> {
        if k == 0 {
            return Some(0);
        }
        match self {
            Self::Float(u) => mod_4(&(u * (BigExponentFloat::from(k) >> 1u32))),
            Self::Rational(u) => Integer::try_from(u * Rational::from_signeds(k, 2))
                .ok()
                .map(|n| u64::exact_from(&n.mod_power_of_2(2))),
        }
    }
}

// The base of an exact power: a complex number divided by a positive integer.
struct ExactBase {
    numerator: ComplexBigExponentFloat,
    denominator: BigExponentFloat,
}

impl ExactBase {
    const fn of_float(numerator: ComplexBigExponentFloat) -> Self {
        Self {
            numerator,
            denominator: BigExponentFloat::ONE,
        }
    }

    fn of_gaussian_rational(x: &GaussianRational) -> Self {
        Self {
            numerator: ComplexBigExponentFloat::from(x.numerator_ref()),
            denominator: BigExponentFloat::from(x.denominator_ref()),
        }
    }

    // x * 2^`shift`, where x > 0
    fn of_rational(x: &Rational, shift: &Integer) -> Self {
        Self {
            numerator: ComplexBigExponentFloat::from(shift_finite(
                BigExponentFloat::from(x.numerator_ref()),
                shift,
            )),
            denominator: BigExponentFloat::from(x.denominator_ref()),
        }
    }
}

// (k, s, t), where a + bi = i^k (s + ti), s >= |t|, and the argument of a + bi is k pi/2 plus that
// of s + ti.
fn axis_rotation(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
) -> (i32, BigExponentFloat, BigExponentFloat) {
    if a.ge_abs(b) {
        if *a > 0u32 {
            (0, a.clone(), b.clone())
        } else {
            (if *b < 0u32 { -2 } else { 2 }, -a, -b)
        }
    } else if *b > 0u32 {
        (1, b.clone(), -a)
    } else {
        (-1, -b, a.clone())
    }
}

// x mod 4, if x is an integer.
fn mod_4(x: &BigExponentFloat) -> Option<u64> {
    if *x == 0u32 {
        return Some(0);
    } else if !finite_is_integer(x) {
        return None;
    }
    // x may have an enormous exponent.
    Some(if lowest_bit(x) >= 2u32 {
        0
    } else {
        u64::exact_from(&Integer::exact_from(x).mod_power_of_2(2))
    })
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as |z|^u. The
// argument of z is a multiple of pi/4, and both numbers are finite and nonzero.
fn unrounded_abs_pow(z: &PowOperand, u: &RealOperand, prec: u64) -> BigExponentFloat {
    // If z is on a diagonal, |z|^u = (2a^2)^(u / 2).
    let u_over_2;
    let real_base;
    let rational_base;
    let (base, is_diagonal) = match z {
        PowOperand::Float(z) => {
            let is_diagonal = z.real != 0u32 && z.imaginary != 0u32;
            real_base = if is_diagonal {
                (&z.real).square() << 1u32
            } else if z.imaginary == 0u32 {
                (&z.real).abs()
            } else {
                (&z.imaginary).abs()
            };
            (
                PowBase::BigExponentFloat(Cow::Borrowed(&real_base)),
                is_diagonal,
            )
        }
        PowOperand::Rational(z) => {
            let (a, b) = (z.real(), z.imaginary());
            let is_diagonal = a != 0u32 && b != 0u32;
            rational_base = if is_diagonal {
                a.square() << 1u32
            } else if b == 0u32 {
                a.abs()
            } else {
                b.abs()
            };
            (PowBase::of_rational(&rational_base), is_diagonal)
        }
    };
    let u = if is_diagonal {
        u_over_2 = match u {
            RealOperand::Float(u) => RealOperand::Float(u >> 1u32),
            RealOperand::Rational(u) => RealOperand::Rational(u >> 1u32),
        };
        &u_over_2
    } else {
        u
    };
    let exponent = match u {
        RealOperand::Float(u) => PowExponent::BigExponentFloat(Cow::Borrowed(u)),
        RealOperand::Rational(u) => PowExponent::Rational(u),
    };
    unrounded_real(prec, |p| {
        pow_general_helper(&base, &exponent, false, p, Down, true)
    })
}

// The principal square root of z, if it can be represented exactly. z is finite and nonzero.
fn exact_sqrt(z: &ComplexBigExponentFloat) -> Option<ComplexBigExponentFloat> {
    // The parts of the square root have at most as many bits as the longest part of z.
    let prec = max(z.real.get_prec(), z.imaginary.get_prec()).unwrap();
    let (z, o_re, o_im) = z.sqrt_prec_round_ref(prec, prec, Down, Down);
    (o_re == Equal && o_im == Equal).then_some(z)
}

// (r, n), where n is a nonzero integer and r^n = z^u, if u is an integer with a moderate exponent
// or if there is such an r in Q(i), except if z is a float and u a rational; see `exact_root`.
// Otherwise, u is not an integer, and no part of z^u is rational, unless z is on an axis or a
// diagonal. z is finite and nonzero, and u is finite.
fn exact_pow_base(z: &PowOperand, u: &RealOperand) -> Option<(ExactBase, Integer)> {
    if u.is_zero() || z.is_one() {
        return Some((
            ExactBase::of_float(ComplexBigExponentFloat::ONE),
            Integer::ONE,
        ));
    }
    let u = match (z, u) {
        (_, RealOperand::Float(u)) => u,
        (PowOperand::Float(_), RealOperand::Rational(_)) => return None,
        (PowOperand::Rational(z), RealOperand::Rational(u)) => {
            let r = principal_root(z, u.denominator_ref())?;
            let n = Integer::from_sign_and_abs_ref(*u > 0u32, u.numerator_ref());
            return Some((ExactBase::of_gaussian_rational(&r), n));
        }
    };
    let low = lowest_bit(u);
    if *u.get_exponent().unwrap() > MAX_POW_BITS && low != 0u32 {
        return None;
    }
    // This fails soon if u has many bits after the point, because every root has fewer bits, or an
    // exponent that is half as large, and it is never 1.
    let mut k = low.clone();
    let r = match z {
        PowOperand::Float(z) => {
            let mut r = z.as_ref().clone();
            while k < 0u32 {
                r = exact_sqrt(&r)?;
                k += Integer::ONE;
            }
            ExactBase::of_float(r)
        }
        PowOperand::Rational(z) => {
            let mut r = z.as_ref().clone();
            while k < 0u32 {
                r = r.checked_sqrt()?;
                k += Integer::ONE;
            }
            ExactBase::of_gaussian_rational(&r)
        }
    };
    let n = if low >= 0u32 {
        Integer::exact_from(u)
    } else {
        Integer::exact_from(&shift_finite(u.clone(), &-low))
    };
    Some((r, n))
}

// The principal n-th root of z, if it is in Q(i). z is not dyadic, and n is not a power of 2.
fn principal_root(z: &GaussianRational, n: &Natural) -> Option<GaussianRational> {
    // In lowest terms, the numerator or the denominator of the root is not a unit, so its n-th
    // power has a norm of at least 2^n.
    let bits = z.numerator_ref().abs_squared().significant_bits()
        + (z.denominator_ref().significant_bits() << 1);
    let n = u64::try_from(n).ok().filter(|n| *n <= bits)?;
    let r = z.checked_root(n)?;
    // Let g = gcd(n, 4). The argument of r is greater than -pi/g and at most pi/g, and the other
    // n-th roots in Q(i) are its multiples by powers of i^(4 / g). So r is the principal root if
    // its argument is greater than -pi/n and at most pi/n, and otherwise that root isn't in Q(i).
    // The argument is only pi/n if z is negative, but then n = 2, and here n isn't a power of 2.
    let prec = n.significant_bits() + 10;
    let limit = BigExponentFloat::pi_prec(prec)
        .0
        .div_prec(BigExponentFloat::from(n), prec)
        .0;
    BigExponentFloat::atan2_rational_prec(r.imaginary(), r.real(), prec)
        .0
        .lt_abs(&limit)
        .then_some(r)
}

// The greatest e such that both parts of z are multiples of 2^e, and whether neither of them is a
// multiple of 2^(e + 1). z is finite and nonzero.
fn lowest_bit_of_parts(z: &ComplexBigExponentFloat) -> (Integer, bool) {
    if z.real == 0u32 {
        (lowest_bit(&z.imaginary), false)
    } else if z.imaginary == 0u32 {
        (lowest_bit(&z.real), false)
    } else {
        let a = lowest_bit(&z.real);
        let b = lowest_bit(&z.imaginary);
        let both = a == b;
        (min(a, b), both)
    }
}

// The principal n-th root of z, if it can be represented exactly and w, the working precision, is
// high enough to find it. z is finite and not positive, and n > 1.
fn exact_root(z: &ComplexBigExponentFloat, n: &Natural, w: u64) -> Option<ComplexBigExponentFloat> {
    let operand = PowOperand::of_float(z);
    let prec = w + operand.ln_abs_exponent() + 6;
    let n_float = BigExponentFloat::from(n);
    let abs = operand
        .unrounded_ln_abs(prec)
        .div_prec_val_ref(&n_float, prec)
        .0
        .exp_prec(w)
        .0;
    let arg = operand.arg_prec(prec).div_prec(n_float, prec).0;
    let [(cos, _), (sin, _)] = cos_and_sin(&arg, None, w);
    // If a part of the root has at most w / 2 bits, it is the approximation rounded to that
    // precision.
    let part = |mut x: BigExponentFloat| {
        x.mul_prec_assign_ref(&abs, w);
        let rounded = x.round_to_prec_ref(w >> 1).0;
        let difference = x.sub_prec_ref_ref(&rounded, 1).0;
        difference
            .get_exponent()
            .is_none_or(|e| *e < x.get_exponent().unwrap() - Integer::from(w - 5))
            .then_some(rounded)
    };
    let root = ComplexBigExponentFloat {
        real: part(cos)?,
        imaginary: part(sin)?,
    };
    // Check whether root^n = z, first by looking at the lowest bits, and then approximately. The
    // exact power may be too long to fit in memory if n is large, but then its lowest bit or one of
    // its largest terms isn't right, because z does fit.
    //
    // Let root = 2^k h, where the parts of h are integers that are not both even. If only one of
    // them is odd, the same is true for h^n. Otherwise h is 1 + i times such a number, and (1 +
    // i)^2 = 2i, so the parts of h^n are multiples of 2^floor(n / 2), but not both of twice that.
    let z_low = lowest_bit_of_parts(z).0;
    let (root_low, both_odd) = lowest_bit_of_parts(&root);
    let n_integer = Integer::from(n);
    let mut power_low = root_low * &n_integer;
    if both_odd {
        power_low += n_integer >> 1u32;
    }
    if power_low != z_low {
        return None;
    }
    let sparse_root = SparseComplex::new(&root);
    let limits = SparseLimits {
        terms: 4,
        prec: Some(w),
    };
    for limits in [limits, EXACT] {
        let power = pow_by_squaring(&sparse_root, n, |x, y| x.mul(y, limits));
        let may_equal = |x: &SparseReal, y: &BigExponentFloat| {
            let o = x.add(&SparseReal::new(y).neg(), limits).sign();
            o.is_none_or(|o| o == Equal)
        };
        if !may_equal(&power.real, &z.real) || !may_equal(&power.imaginary, &z.imaginary) {
            return None;
        }
    }
    Some(root)
}

// A power z^u, where the argument of z is k pi/4 and u is rational, that has at least one part that
// is rational and nonzero. This is r * t^n times the number with the argument `sixths` * pi/6 whose
// rational part is 1 or -1. The other part of that number is 0, sqrt(3), or 1 / sqrt(3), or the
// negative of one of these.
struct DirectedPow {
    t: ExactBase,
    n: Integer,
    r: ExactBase,
    sixths: u64,
    // Whether the square of the cosine or sine for the rational part is 1/4, rather than 3/4 or 1
    is_half: bool,
}

// |z|^2, as a `Rational` whose numerator and denominator are odd, or as one times 2^0, and an
// exponent of 2
fn abs_squared_and_shift(z: &PowOperand, octant: i32) -> (Rational, Integer) {
    match z {
        PowOperand::Float(z) => {
            let x = if z.real == 0u32 {
                &z.imaginary
            } else {
                &z.real
            };
            let (m, e): (Natural, Integer) = x.integer_mantissa_and_exponent();
            let e = e << 1u32;
            (
                Rational::from(m.square()),
                if octant.odd() { e + Integer::ONE } else { e },
            )
        }
        PowOperand::Rational(z) => (z.as_ref().abs_squared(), Integer::ZERO),
    }
}

// Let u = m / n in lowest terms, and let s = |z|^2. A part of z^u is |z|^u c, where c is a cosine
// or sine of uk pi/4. If it is rational and nonzero, then so is c^2, so it is 1/4, 1/2, 3/4, or 1,
// by Niven's theorem; and s = t^n for a rational t, and t^m c^2 is a square. The converse is also
// true.
//
// This function returns `None` if c^2 = 1/2. Then both parts are rational or neither is, and
// `principal_root` or `exact_root` finds the root of z.
fn directed_pow((s, shift): &(Rational, Integer), k: i32, u: &Rational) -> Option<DirectedPow> {
    let sixths = Integer::try_from(u * Rational::from_signeds(3 * k, 2)).ok()?;
    let sixths = u64::exact_from(&sixths.mod_op(const { Integer::const_from_unsigned(12) }));
    let n = u.denominator_ref();
    let m = Integer::from_sign_and_abs_ref(*u > 0u32, u.numerator_ref());
    let t = if *s == 1u32 {
        Rational::ONE
    } else {
        let bits = s.significant_bits();
        s.checked_root(u64::try_from(n).ok().filter(|n| *n <= bits)?)?
    };
    let (t_shift, remainder) = shift.div_mod(Integer::from(n));
    if remainder != 0u32 {
        return None;
    }
    let is_on_axis = sixths.divisible_by(3);
    let (r, r_shift, is_half) = if m.even() {
        // t^(m / 2) c is rational, so c is.
        let r = if is_on_axis {
            Rational::ONE
        } else {
            Rational::ONE_HALF
        };
        (r, Integer::ZERO, !is_on_axis)
    } else {
        // t^((m - 1) / 2) sqrt(t c^2)
        if t_shift.odd() {
            return None;
        }
        let r_shift = &t_shift >> 1u32;
        if is_on_axis {
            ((&t).checked_sqrt()?, r_shift, false)
        } else if let Some(r) = (&t).checked_sqrt() {
            (r >> 1u32, r_shift, true)
        } else {
            (
                (&t * const { Rational::const_from_unsigned(3) }).checked_sqrt()? >> 1u32,
                r_shift,
                false,
            )
        }
    };
    Some(DirectedPow {
        t: ExactBase::of_rational(&t, &t_shift),
        n: m >> 1u32,
        r: ExactBase::of_rational(&r, &r_shift),
        sixths,
        is_half,
    })
}

impl DirectedPow {
    fn to_quotient(&self, limits: SparseLimits, w: u64) -> SparseQuotient {
        let power = SparseQuotient::pow(&self.r, &Integer::ONE, limits);
        let power = if self.n == 0u32 {
            power
        } else {
            power.mul(SparseQuotient::pow(&self.t, &self.n, limits), limits)
        };
        if self.sixths.divisible_by(3) {
            return power.mul_i_pow(self.sixths / 3, limits);
        }
        let with_sign = |x: SparseReal, is_positive| if is_positive { x } else { x.neg() };
        // sqrt(3), whose error is less than 2^(1 - w)
        let irrational = SparseReal::from_terms(
            vec![
                const { BigExponentFloat::const_from_unsigned(3) }
                    .sqrt_prec(w)
                    .0,
            ],
            Some(Integer::ONE - Integer::from(w)),
            limits,
        );
        // 1 + sqrt(3) i, or (3 + sqrt(3) i) / 3, or these with the parts exchanged
        let rational = if self.is_half {
            const { BigExponentFloat::ONE }
        } else {
            const { BigExponentFloat::const_from_unsigned(3) }
        };
        let denominator = (!self.is_half).then(|| SparseReal::new(&rational));
        let rational = SparseReal::new(&rational);
        // The square of the cosine is 1/4 if `sixths` is even, and 3/4 if it is odd.
        let (real, imaginary) = if self.sixths.even() == self.is_half {
            (rational, irrational)
        } else {
            (irrational, rational)
        };
        power.mul(
            SparseQuotient {
                numerator: SparseComplex {
                    real: with_sign(real, !(4..9).contains(&self.sixths)),
                    imaginary: with_sign(imaginary, self.sixths < 6),
                },
                denominator,
            },
            limits,
        )
    }
}

// A real number, and an e such that its error is less than 2^e, or `None` if it is exact.
type Approximation = (BigExponentFloat, Option<Integer>);

// x * f + y * g, or x * f - y * g if `subtract` is true, where the relative errors of f and g are
// less than 2^(2 - `prec`).
fn linear_combination(
    x: &BigExponentFloat,
    f: &BigExponentFloat,
    y: &BigExponentFloat,
    g: &BigExponentFloat,
    subtract: bool,
    prec: u64,
) -> Approximation {
    let xf = x.mul_prec_ref_ref(f, prec).0;
    let yg = y.mul_prec_ref_ref(g, prec).0;
    // The error of each product is less than 2^(e + 3 - `prec`), and that of the sum, which is less
    // than 2^(e + 1), is less than 2^(e + 1 - `prec`).
    let error_exponent = max(xf.get_exponent(), yg.get_exponent())
        .map(|e| e + const { Integer::const_from_unsigned(5) } - Integer::from(prec));
    let value = if subtract {
        xf.sub_prec_val_ref(&yg, prec).0
    } else {
        xf.add_prec_val_ref(&yg, prec).0
    };
    (value, error_exponent)
}

// e^(a + bi), computed with a precision of w bits. If the relative errors of a and b are small, so
// are those of the parts. If also |a| < 1/4, the real part is given as 1 + (e^a cos(b) - 1), where
// the relative error of the second term is small. Returns `None` if a or b isn't known accurately
// enough.
fn sparse_exp(
    (a, a_error): &Approximation,
    (b, b_error): &Approximation,
    limits: SparseLimits,
    w: u64,
) -> Option<SparseComplex> {
    let is_accurate = |x: &BigExponentFloat, e: &Option<Integer>| {
        e.as_ref().is_none_or(|e| *x != 0u32 && *e < 0u32)
    };
    if !is_accurate(a, a_error) || !is_accurate(b, b_error) {
        return None;
    }
    let w_integer = Integer::from(w);
    let is_near_0 = a.get_exponent().is_none_or(|e| *e < -1i32);
    // The terms of the real part without the cosine, and an exponent of their error
    let (power, mut real, mut real_error) = if is_near_0 {
        let r = PowerAndDifference::from_difference(a.exp_x_minus_1_prec_ref(w).0, w);
        (
            r.power,
            vec![BigExponentFloat::ONE, r.difference],
            r.error_exponent,
        )
    } else {
        let power = a.exp_prec_ref(w).0;
        let error_exponent = power.get_exponent().unwrap() - &w_integer;
        (power.clone(), vec![power], Some(error_exponent))
    };
    let r_exponent = power.get_exponent().unwrap();
    // Changing a by less than 2^e, where e < 0, changes e^a by less than 2^(e + 1) e^a.
    let a_error = a_error.as_ref().map(|e| e + Integer::ONE);
    real_error = max(real_error, a_error.as_ref().map(|e| r_exponent + e));
    let imaginary = if *b == 0u32 {
        SparseReal::new(&BigExponentFloat::ZERO)
    } else {
        let [(cos, _), (mut sin, _)] = cos_and_sin(b, None, w);
        let r_sin = power.mul_prec_ref_ref(&sin, w).0;
        let sin_exponent = sin.get_exponent().unwrap().clone();
        if is_near_0 {
            // v = 1 - cos(b) = sin(b)^2 / (1 + cos(b)). See `real_part` in
            // `power_of_2_x_minus_1.rs`.
            let v = if cos > 0u32 {
                sin.square_prec_assign(w);
                sin.div_prec(cos.add_prec(BigExponentFloat::ONE, w).0, w).0
            } else {
                BigExponentFloat::ONE.sub_prec(cos, w).0
            };
            real.push(-v.mul_prec_val_ref(&power, w).0);
        } else {
            real[0].mul_prec_assign(cos, w);
        }
        // The relative error of the last term is less than 2^(4 - w).
        real_error = max(
            real_error,
            Some(
                real.last().unwrap().get_exponent().unwrap()
                    + const { Integer::const_from_unsigned(4) }
                    - &w_integer,
            ),
        );
        let r_sin_exponent = r_sin.get_exponent().unwrap();
        let mut imaginary_error =
            r_sin_exponent + const { Integer::const_from_unsigned(3) } - &w_integer;
        if let Some(e) = &a_error {
            imaginary_error = max(imaginary_error, r_sin_exponent + e);
        }
        if let Some(e) = b_error {
            // Changing b by less than 2^e changes cos(b) by less than 2^(e + 1) max(|sin(b)|, 2^e),
            // and sin(b) by less than 2^e.
            real_error = max(
                real_error,
                Some(max(&sin_exponent, e) + e + r_exponent + Integer::ONE),
            );
            imaginary_error = max(imaginary_error, r_exponent + e);
        }
        SparseReal::from_terms(vec![r_sin], Some(imaginary_error + Integer::TWO), limits)
    };
    Some(SparseComplex {
        // There are up to four errors.
        real: SparseReal::from_terms(real, real_error.map(|e| e + Integer::TWO), limits),
        imaginary,
    })
}

// A complex number, given as a numerator and a positive denominator. The denominator is `None` if
// it is 1.
struct SparseQuotient {
    numerator: SparseComplex,
    denominator: Option<SparseReal>,
}

impl SparseQuotient {
    // r^n, where r is nonzero, and n is nonzero
    fn pow(r: &ExactBase, n: &Integer, limits: SparseLimits) -> Self {
        let m = n.unsigned_abs_ref();
        let power = pow_by_squaring(&SparseComplex::new(&r.numerator), m, |x, y| {
            x.mul(y, limits)
        });
        let denominator = (r.denominator != 1u32)
            .then(|| pow_by_squaring(&SparseReal::new(&r.denominator), m, |x, y| x.mul(y, limits)));
        if *n > 0u32 {
            Self {
                numerator: power,
                denominator,
            }
        } else {
            let abs_squared = power.abs_squared(limits);
            let mut numerator = power.conjugate();
            if let Some(d) = denominator {
                numerator.real = numerator.real.mul(&d, limits);
                numerator.imaginary = numerator.imaginary.mul(&d, limits);
            }
            Self {
                numerator,
                denominator: Some(abs_squared),
            }
        }
    }

    fn mul_i_pow(self, n: u64, limits: SparseLimits) -> Self {
        let unit = ComplexBigExponentFloat::ONE.mul_i_pow(n);
        Self {
            numerator: self.numerator.mul(&SparseComplex::new(&unit), limits),
            denominator: self.denominator,
        }
    }

    fn mul(self, other: Self, limits: SparseLimits) -> Self {
        Self {
            numerator: self.numerator.mul(&other.numerator, limits),
            denominator: match (self.denominator, other.denominator) {
                (Some(x), Some(y)) => Some(x.mul(&y, limits)),
                (x, None) => x,
                (None, y) => y,
            },
        }
    }

    // Numbers that round to the corresponding precisions in the same way as the parts, if they can
    // be found.
    fn unrounded(
        &self,
        (prec_re, prec_im): (u64, u64),
        limits: SparseLimits,
    ) -> (Option<BigExponentFloat>, Option<BigExponentFloat>) {
        let part = |x: &SparseReal, prec| match &self.denominator {
            None => x.unrounded(prec),
            Some(y) => x.unrounded_quotient(y, prec, limits),
        };
        (
            part(&self.numerator.real, prec_re),
            part(&self.numerator.imaginary, prec_im),
        )
    }
}

// The sum of the terms of degrees 0 to m of the binomial series for (1 + it / s)^((u + vi) / d),
// and its error, or `None` if it converges too slowly to be useful with a working precision of w
// bits. s is positive, t is nonzero, and d is a positive integer.
//
// Let x = it / s, let z = (u + vi) / d, and let b = max(1, |z|) |x|. If n >= 2, the term of degree
// n is at most |z| |z - 1| |x|^2 b^(n - 2) / 2 in absolute value, since |z - j| / (j + 1) <= max(1,
// |z|) if j >= 0. So if b <= 1/2, the sum of the other terms is at most |z| |z - 1| |x|^2 b^(m -
// 1).
//
// The sum is 1 + zx (1 + (z - 1)x/2 (1 + (z - 2)x/3 (1 + ...))). The denominator is m! (ds)^m, and
// then the terms of the numerator are exact, unless there are too many or they are too long.
fn sparse_binomial_series(
    [u, v, d]: &[BigExponentFloat; 3],
    s: &BigExponentFloat,
    t: &BigExponentFloat,
    limits: SparseLimits,
    w: u64,
) -> Option<SparseQuotient> {
    const MAX_TERMS: u64 = 40;
    // |x| < 2^`x_exponent`, |z| < 2^`z_exponent`, and b < 2^`b_exponent`
    let x_exponent = t.get_exponent().unwrap() - s.get_exponent().unwrap() + Integer::ONE;
    let d_exponent = d.get_exponent().unwrap();
    let z_exponent = max(u.get_exponent(), v.get_exponent()).unwrap() - d_exponent + Integer::TWO;
    let b_exponent = &x_exponent + max(&z_exponent, &Integer::ZERO);
    if b_exponent > -8i32 {
        return None;
    }
    let m = Integer::from(w) / -&b_exponent + const { Integer::const_from_unsigned(7) };
    if m > MAX_TERMS {
        return None;
    }
    let m = u64::exact_from(&m);
    // |z - 1| < 2^`z_minus_1_exponent`, if it isn't 0
    let z_minus_1_exponent =
        max(u.sub_prec_ref_ref(d, 10).0.get_exponent(), v.get_exponent()).unwrap() - d_exponent
            + const { Integer::const_from_unsigned(3) };
    let mut numerator = SparseComplex::new(&ComplexBigExponentFloat::ONE);
    let mut denominator = SparseReal::new(&BigExponentFloat::ONE);
    let minus_tv = SparseReal::new(&-(t * v));
    for n in (1..=m).rev() {
        // (z - (n - 1))dit
        let factor = SparseComplex {
            real: minus_tv.clone(),
            imaginary: SparseReal::from_terms(
                vec![t * u, -(t * d * BigExponentFloat::from(n - 1))],
                None,
                EXACT,
            ),
        };
        denominator = denominator.mul(
            &SparseReal::new(&(s * d * BigExponentFloat::from(n))),
            limits,
        );
        numerator = numerator.mul(&factor, limits);
        numerator.real = numerator.real.add(&denominator, limits);
    }
    let error_exponent =
        (z_exponent + z_minus_1_exponent + (x_exponent << 1u32) + denominator.exponent().unwrap())
            .add_mul(b_exponent, Integer::from(m - 1));
    numerator.real.add_error(error_exponent.clone());
    numerator.imaginary.add_error(error_exponent);
    Some(SparseQuotient {
        numerator,
        denominator: Some(denominator),
    })
}

// This is `unrounded_pow` from `pow_integer.rs` for an `ExactBase`. A part of the power may be a
// dyadic rational; then the terms are exact in the end, so the loop ends. No part may be 0.
fn unrounded_exact_pow(r: &ExactBase, n: &Integer, precs: (u64, u64)) -> ComplexBigExponentFloat {
    if r.denominator == 1u32 {
        return unrounded_pow(&r.numerator, n, precs);
    }
    let mut w = working_prec(max(precs.0, precs.1) + n.significant_bits());
    let mut terms = 4;
    loop {
        let limits = SparseLimits {
            terms,
            prec: Some(w),
        };
        if let (Some(real), Some(imaginary)) =
            SparseQuotient::pow(r, n, limits).unrounded(precs, limits)
        {
            return ComplexBigExponentFloat { real, imaginary };
        }
        terms <<= 1;
        w <<= 1;
    }
}

// A power of a point on an axis, computed exactly except for irrational parts
#[allow(clippy::large_enum_variant)]
enum AxisPow {
    Exact(ExactBase, Integer),
    Directed(DirectedPow),
}

// The parts of z^w = e^(w ln(z)), not yet rounded: rounding either part of the result to the
// corresponding precision, with any rounding mode, gives the same value and `Ordering` as rounding
// that part of the exact power. If a part of the power is 0, so is that of the result. z and w are
// finite, and z is nonzero. If `clamp` is true, parts that are far out of the range of `Float` may
// be replaced by others with the same signs that also are.
//
// Let z = a + bi and w = u + vi, and let L = ln|z|, and t be the argument of z. A part of the power
// can be rational only in these cases:
// - w = 0 or z = 1.
// - t is a multiple k pi/4 of pi/4, and uk is even, and v = 0 or |z| = 1. Then the power is i^(uk /
//   2) |z|^u or i^(uk / 2) e^(-vt), and a part of it is 0.
// - |z| = 1 and u = 0. Then the power is e^(-vt).
// - v = 0, and u is an integer or u = m / n, and the principal n-th root r of z is in Q(i). Then
//   the power is z^u or r^m.
// - v = 0, and t is a multiple of pi/4, and u is not dyadic. Then one part may be rational even if
//   the other isn't: for example, (-8)^(1/3) = 1 + sqrt(3) i. See `directed_pow`.
//
// Otherwise the parts are irrational. If v = 0 this can be proved using the conjugates of z^u, and
// if z is positive or |z| = 1, by the Gelfond-Schneider theorem. In the remaining cases it follows
// from Schanuel's conjecture. If the conjecture were false, this function might not return, but it
// would never return a wrong result. This has been formalized in Lean, as part of the Azurite
// project.
//
// The power is e^(w ln(z)), and that is usually accurate enough. But if a part of a float z or w is
// tiny, a part of the power may be extremely close to a number with few bits, or extremely small.
// (`GaussianRational`s with tiny parts take so much memory that a high precision is affordable.)
// Then it is written as an exact number, plus one that is known with a small relative error, in one
// of these ways:
// - z^w = i^(uk / 2) e^(uL - vt + ivL), if t = k pi/4 and uk is even. This is useful if v is tiny.
// - z^w = z^u e^(iv ln(z)), if z^u is known exactly. This is also useful if v is tiny.
// - z^w = Pe^A (1 + is / r)^w, if z = i^k (r + is) for a tiny s / r. If (i^k r)^u has a rational
//   part, P is this, and A = iv(ln(r) + ik pi/2). Otherwise, if ku is an integer, P = i^(ku) and A
//   = u ln(r) + iv(ln(r) + ik pi/2). Otherwise, P = 1 and A = w(ln(r) + ik pi/2). The last factor
//   is computed using its binomial series, with exact terms. There may be cancellations between
//   them: for example, if x is tiny, the real part of (1 + xi)^(2 - xi) is 1 + x^4/6 + ....
//
// If v = 0 and z^u isn't known to be rational, but has a rational part, this is computed with exact
// terms too.
pub(crate) fn unrounded_general_pow(
    z: &PowOperand,
    w: &PowOperand,
    precs: (u64, u64),
    clamp: bool,
) -> ComplexBigExponentFloat {
    let (u, v) = &w.parts();
    let v_is_zero = v.is_zero();
    if u.is_zero() && v_is_zero || z.is_one() {
        return ComplexBigExponentFloat::ONE;
    }
    // If the clamped value is used, the result is out of range.
    let clamped = |(x, e): Approximation| {
        if clamp && x.get_exponent().is_some_and(|e| *e > LOG_LIMIT) {
            let limit = BigExponentFloat::power_of_2(LOG_LIMIT);
            (if x > 0u32 { limit } else { -limit }, None)
        } else {
            (x, e)
        }
    };
    let octant = z.octant();
    let quarter_turns = octant.and_then(|k| u.quarter_turns(k));
    if v_is_zero || z.cmp_abs_with_1() == Equal {
        let exact_turns = if u.is_zero() { Some(0) } else { quarter_turns };
        if let Some(quarter_turns) = exact_turns {
            let prec = if quarter_turns.even() {
                precs.0
            } else {
                precs.1
            };
            let abs = if v_is_zero {
                unrounded_abs_pow(z, u, prec)
            } else {
                unrounded_exp_of_product(v, z, prec, |x| clamped((x, None)).0)
            };
            return ComplexBigExponentFloat::from(abs).mul_i_pow(quarter_turns);
        }
    }
    if v_is_zero && let Some((r, n)) = exact_pow_base(z, u) {
        return unrounded_exact_pow(&r, &n, precs);
    }
    // The logarithm of |z| is less than 2^`ln_exponent`, and its argument is less than 4.
    let w_exponent = max(u.get_exponent(), v.get_exponent()).unwrap();
    let extra_prec = if w_exponent > 0u32 {
        u64::exact_from(&w_exponent)
    } else {
        0
    } + z.ln_abs_exponent()
        + 6;
    let zero = BigExponentFloat::ZERO;
    let one = BigExponentFloat::ONE;
    let is_too_large =
        |x: &Approximation| clamp && x.0.get_exponent().is_some_and(|e| *e > LOG_LIMIT);
    // e^(uL - vt + i(ut + vL)), or, if `turns` is `Some`, i^`turns` e^(uL - vt + ivL)
    let direct = |turns: Option<u64>, limits, w: u64| {
        let prec = w + extra_prec;
        let ln = z.unrounded_ln_abs(prec);
        let arg = z.arg_prec(prec);
        let (u, v) = (u.approximation(prec), v.approximation(prec));
        let x = clamped(linear_combination(&u, &ln, &v, &arg, true, prec));
        let u = if turns.is_some() { &zero } else { &u };
        let y = linear_combination(u, &arg, &v, &ln, false, prec);
        let power = SparseQuotient {
            numerator: sparse_exp(&x, &y, limits, w)?,
            denominator: None,
        };
        Some(if let Some(turns) = turns {
            power.mul_i_pow(turns, limits)
        } else {
            power
        })
    };
    // z^u e^(iv ln(z)), if z^u = r^n
    let beside_exact_pow = |(r, n): &(ExactBase, Integer), limits, w: u64| {
        let prec = w + extra_prec;
        let v = v.approximation(prec);
        let x = linear_combination(&zero, &one, &v, &z.arg_prec(prec), true, prec);
        if is_too_large(&x) {
            return None;
        }
        let y = linear_combination(&zero, &one, &v, &z.unrounded_ln_abs(prec), false, prec);
        let exp = SparseQuotient {
            numerator: sparse_exp(&x, &y, limits, w)?,
            denominator: None,
        };
        Some(SparseQuotient::pow(r, n, limits).mul(exp, limits))
    };
    // i^k (r + is), if z is a float that is not on an axis
    let rotation = if let PowOperand::Float(z) = z
        && z.real != 0u32
        && z.imaginary != 0u32
    {
        Some(axis_rotation(&z.real, &z.imaginary))
    } else {
        None
    };
    // The numerators of u and v, and their denominator
    let exponent_parts = match w {
        PowOperand::Float(w) => [w.real.clone(), w.imaginary.clone(), one.clone()],
        PowOperand::Rational(w) => {
            let n = w.numerator_ref();
            [
                BigExponentFloat::from(&n.real),
                BigExponentFloat::from(&n.imaginary),
                BigExponentFloat::from(w.denominator_ref()),
            ]
        }
    };
    // Pe^A (1 + is / r)^w, where P = (i^k r)^u if this is given
    let near_axis = |axis_pow: &Option<AxisPow>, limits, w: u64| {
        let (k, r, s) = rotation.as_ref()?;
        let series = sparse_binomial_series(&exponent_parts, r, s, limits, w)?;
        let prec = w + extra_prec;
        let k_float = BigExponentFloat::from(*k);
        let ln = r.ln_prec_ref(prec).0;
        let half_pi = BigExponentFloat::pi_prec(prec).0 >> 1u32;
        let u_float = u.approximation(prec);
        let v = v.approximation(prec);
        let quarter_turns = u.quarter_turns(k << 1);
        let (u, angle) = if axis_pow.is_some() {
            (&zero, zero.clone())
        } else if quarter_turns.is_some() {
            (&u_float, zero.clone())
        } else {
            (&u_float, &u_float * &k_float)
        };
        let mut x = linear_combination(u, &ln, &(&v * k_float), &half_pi, true, prec);
        let y = linear_combination(&angle, &half_pi, &v, &ln, false, prec);
        if axis_pow.is_none() {
            x = clamped(x);
        } else if is_too_large(&x) {
            return None;
        }
        let product = series.mul(
            SparseQuotient {
                numerator: sparse_exp(&x, &y, limits, w)?,
                denominator: None,
            },
            limits,
        );
        Some(match axis_pow {
            None => product.mul_i_pow(quarter_turns.unwrap_or(0), limits),
            Some(AxisPow::Exact(r, n)) => {
                let mut power = SparseQuotient::pow(r, n, limits);
                if *k == -2 {
                    // r^n is a power of a negative number with the argument pi, not -pi.
                    power.numerator = power.numerator.conjugate();
                }
                power.mul(product, limits)
            }
            Some(AxisPow::Directed(power)) => power.to_quotient(limits, w).mul(product, limits),
        })
    };
    // z^u, if v = 0 and it has a rational part
    let directed = if v_is_zero
        && let RealOperand::Rational(u) = u
        && let Some(k) = octant
    {
        directed_pow(&abs_squared_and_shift(z, k), k, u)
    } else {
        None
    };
    let mut w = working_prec(max(precs.0, precs.1));
    let mut real = None;
    let mut imaginary = None;
    let mut exact_powers = None;
    let mut terms = 4;
    loop {
        let limits = SparseLimits {
            terms,
            prec: Some(w),
        };
        let mut attempt = |power: Option<SparseQuotient>| {
            if let Some(power) = power {
                let (new_real, new_imaginary) = power.unrounded(precs, limits);
                real = real.take().or(new_real);
                imaginary = imaginary.take().or(new_imaginary);
            }
            real.is_some() && imaginary.is_some()
        };
        if let Some(power) = &directed {
            if attempt(Some(power.to_quotient(limits, w))) {
                return ComplexBigExponentFloat {
                    real: real.unwrap(),
                    imaginary: imaginary.unwrap(),
                };
            }
        } else if attempt(direct(None, limits, w))
            || quarter_turns.is_some() && attempt(direct(quarter_turns, limits, w))
            || {
                let (z_pow, axis_pow) = exact_powers.get_or_insert_with(|| {
                    let z_pow = if v_is_zero {
                        None
                    } else {
                        exact_pow_base(z, u)
                    };
                    let axis_pow = rotation.as_ref().and_then(|(k, r, _)| {
                        let point =
                            ComplexBigExponentFloat::from(r).mul_i_pow(u64::exact_from(k & 3));
                        let point = PowOperand::Float(Cow::Owned(point));
                        match u {
                            RealOperand::Float(_) => {
                                exact_pow_base(&point, u).map(|(r, n)| AxisPow::Exact(r, n))
                            }
                            RealOperand::Rational(u) => {
                                let k = k << 1;
                                directed_pow(&abs_squared_and_shift(&point, k), k, u)
                                    .map(AxisPow::Directed)
                            }
                        }
                    });
                    (z_pow, axis_pow)
                });
                z_pow
                    .as_ref()
                    .is_some_and(|power| attempt(beside_exact_pow(power, limits, w)))
                    || attempt(near_axis(axis_pow, limits, w))
            }
        {
            return ComplexBigExponentFloat {
                real: real.unwrap(),
                imaginary: imaginary.unwrap(),
            };
        } else if v_is_zero
            && let PowOperand::Float(z) = z
            && let RealOperand::Rational(u) = u
            && let Some(r) = exact_root(z, u.denominator_ref(), w)
        {
            let n = Integer::from_sign_and_abs_ref(*u > 0u32, u.numerator_ref());
            return unrounded_exact_pow(&ExactBase::of_float(r), &n, precs);
        }
        terms <<= 1;
        w <<= 1;
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as e^(-vt), where t
// is the argument of z. v and t are nonzero. `clamp` is applied to the exponent.
fn unrounded_exp_of_product<F: Fn(BigExponentFloat) -> BigExponentFloat>(
    v: &RealOperand,
    z: &PowOperand,
    prec: u64,
    clamp: F,
) -> BigExponentFloat {
    // |t| < 4
    let exponent = v.get_exponent().unwrap() + Integer::TWO;
    if exponent < -Integer::from(prec + 3) {
        // The power is extremely close to 1.
        let v_is_positive = v.kind().sign() > 0;
        let t_is_positive = z.arg_prec(1) > 0u32;
        return beside(BigExponentFloat::ONE, v_is_positive != t_is_positive, prec);
    }
    let extra_prec = if exponent > 0u32 {
        u64::exact_from(&exponent)
    } else {
        0
    } + 2;
    let approximate = |w| {
        let p = w + extra_prec;
        let x = v.approximation(p).mul_prec(-z.arg_prec(p), p).0;
        clamp(x).exp_prec(w).0
    };
    let w = working_prec(prec);
    refine(approximate(w), prec, w, approximate)
}

// What matters about a real number when computing a special value: whether it is NaN, infinite,
// zero, or finite and nonzero, and its sign.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Kind {
    NaN,
    Zero,
    Infinite { is_positive: bool },
    Finite { is_positive: bool },
}

impl Kind {
    // `o` is the result of comparing the number with 0.
    pub(crate) const fn new(o: Option<Ordering>, is_finite: bool) -> Self {
        let is_positive = match o {
            None => return Self::NaN,
            Some(Equal) => return Self::Zero,
            Some(o) => matches!(o, Greater),
        };
        if is_finite {
            Self::Finite { is_positive }
        } else {
            Self::Infinite { is_positive }
        }
    }

    pub(crate) const fn sign(self) -> i32 {
        match self {
            Self::NaN | Self::Zero => 0,
            Self::Infinite { is_positive } | Self::Finite { is_positive } => {
                if is_positive {
                    1
                } else {
                    -1
                }
            }
        }
    }

    // A product with a zero is zero, even if the other factor is infinite or NaN.
    const fn mul(self, other: Self) -> Self {
        let is_positive = self.sign() == other.sign();
        match (self, other) {
            (Self::Zero, _) | (_, Self::Zero) => Self::Zero,
            (Self::NaN, _) | (_, Self::NaN) => Self::NaN,
            (Self::Finite { .. }, Self::Finite { .. }) => Self::Finite { is_positive },
            _ => Self::Infinite { is_positive },
        }
    }

    const fn neg(self) -> Self {
        match self {
            Self::NaN | Self::Zero => self,
            Self::Infinite { is_positive } => Self::Infinite {
                is_positive: !is_positive,
            },
            Self::Finite { is_positive } => Self::Finite {
                is_positive: !is_positive,
            },
        }
    }

    // The sum, but if it's finite, it is not known whether it is zero, or what its sign is, and
    // `Zero` is returned.
    const fn add(self, other: Self) -> Self {
        match (self, other) {
            (Self::NaN, _) | (_, Self::NaN) => Self::NaN,
            (Self::Infinite { is_positive: x }, Self::Infinite { is_positive: y }) => {
                if x == y {
                    self
                } else {
                    Self::NaN
                }
            }
            (Self::Infinite { .. }, _) => self,
            (_, Self::Infinite { .. }) => other,
            _ => Self::Zero,
        }
    }
}

// How the absolute value r and the argument t of a special power determine it.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum SpecialPow {
    // A part is r times the sign of cos(t) or sin(t), or 0 if that is 0. r is 0, infinite, or NaN.
    Direction(Kind),
    // The parts don't depend on t, since it is infinite or NaN. The imaginary part is NaN, unless
    // both parts are 0.
    NoDirection(Kind),
}

// z^w = e^(ul - vt) (cos(ut + vl) + i sin(ut + vl)), where w = u + vi, l = ln|z|, and t is the
// argument of z. At least one of the numbers is infinite or NaN, and w isn't 0.
pub(crate) const fn special_pow(l: Kind, t: Kind, u: Kind, v: Kind) -> SpecialPow {
    let r = match u.mul(l).add(v.mul(t).neg()) {
        Kind::Infinite { is_positive: false } => Kind::Zero,
        r @ Kind::Infinite { .. } => r,
        _ => Kind::NaN,
    };
    if matches!(u.mul(t).add(v.mul(l)), Kind::Zero) {
        SpecialPow::Direction(r)
    } else {
        SpecialPow::NoDirection(r)
    }
}

// The kind of ln|z|, where `cmp_abs_with_1` compares |z| with 1 if z is finite and nonzero.
pub(crate) fn ln_abs_kind<F: FnOnce() -> Ordering>(a: Kind, b: Kind, cmp_abs_with_1: F) -> Kind {
    let is_infinite = |x| matches!(x, Kind::Infinite { .. });
    if is_infinite(a) || is_infinite(b) {
        Kind::Infinite { is_positive: true }
    } else if a == Kind::NaN || b == Kind::NaN {
        Kind::NaN
    } else if a == Kind::Zero && b == Kind::Zero {
        Kind::Infinite { is_positive: false }
    } else {
        Kind::new(Some(cmp_abs_with_1()), true)
    }
}

pub(crate) fn cmp_abs_with_1(z: &ComplexBigExponentFloat) -> Ordering {
    let one = BigExponentFloat::ONE;
    BigExponentFloat::dot_prec(
        &[z.real.clone(), z.imaginary.clone(), one.clone()],
        &[z.real.clone(), z.imaginary.clone(), -one],
        1,
    )
    .0
    .sign()
}

pub(crate) fn pow_helper(
    z: &PowOperand,
    w: &PowOperand,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if w.is_zero() || z.is_one() {
        return (ComplexBigExponentFloat::ONE, Equal, Equal);
    }
    let z_is_finite = z.is_finite();
    let z_is_zero = z.is_zero();
    if z_is_finite && !z_is_zero && w.is_finite() {
        return unrounded_general_pow(z, w, (prec_re, prec_im), false)
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
    }
    let kinds = |x: &PowOperand| {
        let (x, y) = x.parts();
        (x.kind(), y.kind())
    };
    let (a, b) = kinds(z);
    let (u, v) = kinds(w);
    let l = ln_abs_kind(a, b, || z.cmp_abs_with_1());
    // A number with the argument of z
    let direction = match z {
        PowOperand::Float(z) if !z_is_finite => {
            PowOperand::Float(Cow::Owned(direction_of_infinite(z)))
        }
        _ if z_is_zero => PowOperand::Float(Cow::Owned(ComplexBigExponentFloat::ONE)),
        _ => z.clone(),
    };
    let (direction_a, direction_b) = kinds(&direction);
    // Whether the argument of z is -pi rather than pi, because b is finite and negative and a is
    // -Infinity
    let is_minus_pi = direction_b == Kind::Zero && direction_a.sign() < 0 && b.sign() < 0;
    let t = if a == Kind::NaN || b == Kind::NaN {
        Kind::NaN
    } else if direction_b != Kind::Zero {
        direction_b
    } else if direction_a.sign() > 0 {
        Kind::Zero
    } else {
        Kind::Finite {
            is_positive: !is_minus_pi,
        }
    };
    let nan = || BigExponentFloat::NAN;
    let (real, imaginary) = match special_pow(l, t, u, v) {
        // The sign of a zero z is unknown.
        _ if z_is_zero && u.sign() < 0 => (nan(), nan()),
        SpecialPow::NoDirection(Kind::Zero) => (BigExponentFloat::ZERO, BigExponentFloat::ZERO),
        SpecialPow::NoDirection(Kind::Infinite { .. }) => (BigExponentFloat::INFINITY, nan()),
        SpecialPow::NoDirection(_) => (nan(), nan()),
        SpecialPow::Direction(r) => {
            let w = direction_exponent(w, z_is_finite && !z_is_zero);
            let signs = if is_minus_pi {
                unrounded_general_pow(&direction, &w.conjugate(), (1, 1), true).conjugate()
            } else {
                unrounded_general_pow(&direction, &w, (1, 1), true)
            };
            let part = |x: BigExponentFloat| match (x.sign(), r) {
                (Equal, _) | (_, Kind::Zero) => BigExponentFloat::ZERO,
                (Greater, Kind::Infinite { .. }) => BigExponentFloat::INFINITY,
                (_, Kind::Infinite { .. }) => BigExponentFloat::NEGATIVE_INFINITY,
                _ => BigExponentFloat::NAN,
            };
            (part(signs.real), part(signs.imaginary))
        }
    };
    (ComplexBigExponentFloat { real, imaginary }, Equal, Equal)
}

// If the argument ut + vl of a special power is finite, any infinite or NaN factor in it is
// multiplied by 0. This is w with those parts replaced by 0. `ln_is_finite` is whether l is.
pub(crate) fn direction_exponent(w: &PowOperand, ln_is_finite: bool) -> PowOperand<'static> {
    match w {
        PowOperand::Float(w) => {
            let part = |x: &BigExponentFloat, keep: bool| {
                if keep && x.is_finite() {
                    x.clone()
                } else {
                    BigExponentFloat::ZERO
                }
            };
            PowOperand::Float(Cow::Owned(ComplexBigExponentFloat {
                real: part(&w.real, true),
                imaginary: part(&w.imaginary, ln_is_finite),
            }))
        }
        // If l isn't finite, the imaginary part is already 0.
        PowOperand::Rational(w) => PowOperand::Rational(Cow::Owned(w.as_ref().clone())),
    }
}

impl ComplexBigExponentFloat {
    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Both numbers are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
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
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_float(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The first number is taken by value and the
    /// second by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_val_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_float(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The first number is taken by reference and
    /// the second by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_ref_val`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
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
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_ref_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. The second number is taken by value. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(&other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. The second number is taken by reference.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_assign_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(other),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Both numbers are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        pow_helper(
            &PowOperand::of_float(&self),
            &PowOperand::of_float(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The first number is taken by value
    /// and the second by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded power are less than, equal to, or greater than those
    /// of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_val_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(&self),
            &PowOperand::of_float(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_ref_val`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Both numbers are taken by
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_ref_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. The second number is taken by
    /// value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(&other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. The second number is taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_assign_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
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
            &PowOperand::of_float(self),
            &PowOperand::of_float(other),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }
}

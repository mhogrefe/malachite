// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_rational::{finite_to_float, from_float_result};
use crate::big_exponent_float::trigonometric::sin_cos::{
    TrigFunction, float_exponent, trig_helper, trig_rational_helper, trig_with_period_helper,
    trig_with_period_rational_helper,
};
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{Abs, IsPowerOf2, NegAssign, Sign, Square};
use malachite_base::num::basic::traits::One;
use malachite_base::num::comparison::traits::OrdProduct;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

type B = BigExponentFloat;

// The cosine and sine of a number, in that order, and how each compares with the exact value.
type CosAndSin = [(B, Ordering); 2];

// A finite real number that is a part of an argument of a complex function: a `BigExponentFloat` or
// a `Rational`. The functions of nonzero numbers that have a precision argument round to nearest,
// and so have a relative error of at most 2^-prec.
pub(crate) trait RealArgument: Sized {
    // The number as a `BigExponentFloat`, if it can be represented exactly.
    fn to_dyadic(&self) -> Option<B>;

    fn approx(&self, prec: u64) -> Cow<'_, B>;

    // A number that rounds to `prec` bits in the same way as this one, with any rounding mode.
    fn unrounded(&self, prec: u64) -> B;

    // -1, 0, or 1, as an `Ordering`.
    fn signum(&self) -> Ordering;

    // The e such that the absolute value is at least 2^(e - 1) and less than 2^e, if the number is
    // nonzero.
    fn exponent(&self) -> Option<Integer>;

    fn product(&self, other: &Self) -> Self;

    // The exact product with a `BigExponentFloat`.
    fn times(&self, other: &B) -> Self;

    // |a + bi|
    fn hypot(a: &Self, b: &Self, prec: u64) -> B;

    // How t compares with u (if `is_u`) or v, where u = sqrt((|a + bi| + |a|) / 2), v = |b| / (2u),
    // a and b are not both zero, and t > 0. See `unrounded_sqrt`.
    fn cmp_sqrt_part(a: &Self, b: &Self, t: &B, is_u: bool) -> Ordering;

    fn exp(&self, prec: u64) -> B;

    // Whether e^a cos(b) > 1 (if n is 2), or e^a sin(b) / b > 1 (if n is 6), or `None` if it is too
    // close to call. b is nonzero, and |a| and |b| are at most 1/2.
    //
    // Taking logarithms, a is compared with -ln(cos(b)) = b^2/2 + b^4/12 + b^6/45 + ..., which is
    // greater than b^2/2 and less than b^2/2 + b^4/8, or with -ln(sin(b)/b) = b^2/6 + b^4/180 +
    // b^6/2835 + ..., which is greater than b^2/6 and less than b^2/6 + b^4/24. (All the
    // coefficients of both series are positive, and the bounds hold when |b| = 1/2.) So the answer
    // is no if na - b^2 <= 0, and yes if na - b^2 >= b^4/4.
    //
    // If the answer is `None`, then 0 < na - b^2 < b^4/4, and the precision of a or of b is at
    // least about -log_2|b|, since na - b^2 has a nonzero bit that is so much smaller than b^2.
    fn exceeds_limit(a: &Self, b: &Self, n: u32) -> Option<bool>;

    // The sine or cosine of the number as an angle, in radians if u is `None` and in uths of a turn
    // otherwise.
    fn trig(&self, f: TrigFunction, u: Option<u64>, prec: u64) -> (B, Ordering);

    // The cosine and sine from `Float`'s functions, which compute them together, unless a result is
    // out of `Float`'s range.
    fn float_cos_and_sin(&self, u: Option<u64>, prec: u64) -> Option<CosAndSin>;

    // The cosine and sine of the number, as in `trig`. The number is nonzero.
    fn cos_and_sin(&self, u: Option<u64>, prec: u64) -> CosAndSin {
        self.float_cos_and_sin(u, prec).unwrap_or_else(|| {
            [TrigFunction::Cos, TrigFunction::Sin].map(|f| self.trig(f, u, prec))
        })
    }
}

fn from_float_results((s, c, o_s, o_c): (Float, Float, Ordering, Ordering)) -> Option<CosAndSin> {
    Some([
        // The cosine can only be out of range if the angle has billions of bits.
        from_float_result((c, o_c), None)?,
        from_float_result((s, o_s), None)?,
    ])
}

impl RealArgument for BigExponentFloat {
    fn to_dyadic(&self) -> Option<Self> {
        Some(self.clone())
    }

    fn approx(&self, _prec: u64) -> Cow<'_, Self> {
        Cow::Borrowed(self)
    }

    fn unrounded(&self, _prec: u64) -> Self {
        self.clone()
    }

    fn signum(&self) -> Ordering {
        self.sign()
    }

    fn exponent(&self) -> Option<Integer> {
        self.get_exponent().cloned()
    }

    fn product(&self, other: &Self) -> Self {
        self * other
    }

    fn times(&self, other: &Self) -> Self {
        self * other
    }

    fn hypot(a: &Self, b: &Self, prec: u64) -> Self {
        a.hypot_prec_ref_ref(b, prec).0
    }

    fn cmp_sqrt_part(a: &Self, b: &Self, t: &Self, is_u: bool) -> Ordering {
        // 4t^4 - 4|a|t^2 - b^2 or 4t^4 + 4|a|t^2 - b^2
        let two_t_squared = t.square() << 1u32;
        let mut two_a = a.abs() << 1u32;
        if is_u {
            two_a.neg_assign();
        }
        Self::dot_prec(
            &[two_t_squared.clone(), two_t_squared.clone(), b.clone()],
            &[two_t_squared, two_a, -b],
            1,
        )
        .0
        .sign()
    }

    fn exp(&self, prec: u64) -> Self {
        self.exp_prec_ref(prec).0
    }

    fn exceeds_limit(a: &Self, b: &Self, n: u32) -> Option<bool> {
        let d = Self::dot_prec_round(&[a.clone(), b.clone()], &[Self::from(n), -b], 10, Floor).0;
        if d <= 0u32 {
            return Some(false);
        }
        let b_squared = b.round_to_prec_round_ref(10, Up).0.square();
        if d >= b_squared.round_to_prec_round(10, Up).0.square() >> 2u32 {
            Some(true)
        } else {
            None
        }
    }

    fn trig(&self, f: TrigFunction, u: Option<u64>, prec: u64) -> (Self, Ordering) {
        match u {
            None => trig_helper(f, self, prec, Nearest, true),
            Some(u) => trig_with_period_helper(f, self, u, prec, Nearest, true),
        }
    }

    fn float_cos_and_sin(&self, u: Option<u64>, prec: u64) -> Option<CosAndSin> {
        let x = finite_to_float(Cow::Borrowed(self), float_exponent(self)?);
        from_float_results(match u {
            None => x.sin_cos_prec_ref(prec),
            Some(u) => x.sin_cos_with_period_prec_ref(u, prec),
        })
    }
}

impl RealArgument for Rational {
    fn to_dyadic(&self) -> Option<B> {
        self.denominator_ref()
            .is_power_of_2()
            .then(|| B::exact_from(self))
    }

    fn approx(&self, prec: u64) -> Cow<'_, B> {
        Cow::Owned(B::from_rational_prec_ref(self, prec).0)
    }

    fn unrounded(&self, prec: u64) -> B {
        // If x has `prec` + 2 bits and is inexact, there is no number with `prec` + 1 bits between
        // x and the next number with `prec` + 2 bits, and x is not the midpoint of the two.
        let (x, o) = B::from_rational_prec_round_ref(self, prec + 2, Down);
        if o == Equal {
            return x;
        }
        let half_ulp = B::from_parts(
            x > 0u32,
            x.get_exponent().unwrap() - Integer::from(prec + 2),
            Natural::ONE,
        );
        x + half_ulp
    }

    fn signum(&self) -> Ordering {
        self.sign()
    }

    fn exponent(&self) -> Option<Integer> {
        (*self != 0u32).then(|| Integer::from(self.floor_log_base_2_abs() + 1))
    }

    fn product(&self, other: &Self) -> Self {
        self * other
    }

    fn times(&self, other: &B) -> Self {
        self * Self::exact_from(other)
    }

    fn hypot(a: &Self, b: &Self, prec: u64) -> B {
        B::hypot_rational_prec_ref_ref(a, b, prec).0
    }

    fn cmp_sqrt_part(a: &Self, b: &Self, t: &B, is_u: bool) -> Ordering {
        // As for `BigExponentFloat`s, divided by 4
        let t_squared = Self::exact_from(t).square();
        let mut a = a.abs();
        if is_u {
            a.neg_assign();
        }
        let sum = &t_squared + a;
        Self::cmp_product(&sum, &t_squared, &(b.square() >> 2u32))
    }

    fn exp(&self, prec: u64) -> B {
        B::exp_rational_prec_ref(self, prec).0
    }

    fn exceeds_limit(a: &Self, b: &Self, n: u32) -> Option<bool> {
        let b_squared = b.square();
        let d = a * Self::from(n) - &b_squared;
        if d <= 0u32 {
            Some(false)
        } else if d >= b_squared.square() >> 2u32 {
            Some(true)
        } else {
            None
        }
    }

    fn trig(&self, f: TrigFunction, u: Option<u64>, prec: u64) -> (B, Ordering) {
        match u {
            None => trig_rational_helper(f, self, prec, Nearest, true),
            Some(u) => trig_with_period_rational_helper(f, self, u, prec, Nearest, true),
        }
    }

    fn float_cos_and_sin(&self, u: Option<u64>, prec: u64) -> Option<CosAndSin> {
        from_float_results(match u {
            None => Float::sin_cos_rational_prec_ref(self, prec),
            Some(u) => Float::sin_cos_with_period_rational_prec_ref(self, u, prec),
        })
    }
}

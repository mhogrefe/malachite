// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Enclosures of real numbers by pairs of `BigExponentFloat`s, and Ziv's loop on them: what the
// functions ported from Azurite share.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use core::cmp::Ordering::{self, *};
use core::cmp::{max, min};
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::basic::traits::{NegativeOne, One, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The guard bits of the first working precision of the Ziv loops.
//
// This is equivalent to `zivGuardBits` from `AzFloat/Ziv.lean`, Azurite.
pub(crate) const ZIV_GUARD_BITS: u64 = 64;

// An enclosure [lo, hi] of a real number.
pub(crate) type Bracket = (BigExponentFloat, BigExponentFloat);

// The enclosure [lo, lo + ulp] of a value whose rounding down to `prec` bits is `lo`. A zero `lo`
// is taken to be exact: a `BigExponentFloat` does not underflow.
pub(crate) fn floor_bracket(lo: BigExponentFloat, prec: u64) -> Bracket {
    if lo == 0u32 {
        return (BigExponentFloat::ZERO, BigExponentFloat::ZERO);
    }
    let ulp = power_of_2_integer(lo.get_exponent().unwrap() - Integer::from(prec));
    let hi = lo.add_prec_round_ref_val(ulp, prec, Ceiling).0;
    (lo, hi)
}

// The product of two enclosures of nonnegative numbers, rounded outward at precision `prec`.
//
// This is equivalent to `Encl.mul` from `AzFloat/Interval.lean`, Azurite.
pub(crate) fn encl_mul(prec: u64, a: &Bracket, b: &Bracket) -> Bracket {
    (
        a.0.mul_prec_round_ref_ref(&b.0, prec, Floor).0,
        a.1.mul_prec_round_ref_ref(&b.1, prec, Ceiling).0,
    )
}

// The sum of two enclosures, rounded outward at precision `prec`.
//
// This is equivalent to `Encl.add` from `AzFloat/Interval.lean`, Azurite.
pub(crate) fn encl_add(prec: u64, a: &Bracket, b: &Bracket) -> Bracket {
    (
        a.0.add_prec_round_ref_ref(&b.0, prec, Floor).0,
        a.1.add_prec_round_ref_ref(&b.1, prec, Ceiling).0,
    )
}

// The difference of two enclosures, rounded outward at precision `prec`.
//
// This is equivalent to `Encl.sub` from `AzFloat/Interval.lean`, Azurite.
pub(crate) fn encl_sub(prec: u64, a: &Bracket, b: &Bracket) -> Bracket {
    (
        a.0.sub_prec_round_ref_ref(&b.1, prec, Floor).0,
        a.1.sub_prec_round_ref_ref(&b.0, prec, Ceiling).0,
    )
}

// The quotient of an enclosure of a nonnegative number by an enclosure of a positive number,
// rounded outward at precision `prec`.
//
// This is equivalent to `Encl.div` from `AzFloat/Interval.lean`, Azurite.
pub(crate) fn encl_div(prec: u64, a: &Bracket, b: &Bracket) -> Bracket {
    (
        a.0.div_prec_round_ref_ref(&b.1, prec, Floor).0,
        a.1.div_prec_round_ref_ref(&b.0, prec, Ceiling).0,
    )
}

// The precision of bounds that don't need to be tight.
pub(crate) const BOUND_PREC: u64 = 64;

pub(crate) fn lesser(x: BigExponentFloat, y: BigExponentFloat) -> BigExponentFloat {
    if x <= y { x } else { y }
}

pub(crate) fn greater(x: BigExponentFloat, y: BigExponentFloat) -> BigExponentFloat {
    if x >= y { x } else { y }
}

pub(crate) fn encl_exact(x: BigExponentFloat) -> Bracket {
    (x.clone(), x)
}

// A natural number, rounded outward at precision `prec`
pub(crate) fn natural_encl(x: &Natural, prec: u64) -> Bracket {
    let (lo, o) = BigExponentFloat::from_natural_prec_round_ref(x, prec, Floor);
    if o == Equal {
        encl_exact(lo)
    } else {
        floor_bracket(lo, prec)
    }
}

// The enclosure x, rounded outward at precision `prec`
pub(crate) fn encl_round(prec: u64, x: &Bracket) -> Bracket {
    (
        x.0.round_to_prec_round_ref(prec, Floor).0,
        x.1.round_to_prec_round_ref(prec, Ceiling).0,
    )
}

// The precision for the next term of a series, where the sum needs an absolute error of about
// 2^-`prec`, and `term` is an upper bound for the absolute value of the last term. The terms
// decrease, so if the last one is less than 2^-e, the next one needs e fewer bits than the sum. The
// power that the next term contains is found at the same precision: it loses more and more relative
// accuracy, but the errors are small after the multiplication by the other factors of the term.
//
// The result is only a matter of efficiency. An enclosure is valid at any precision.
//
// This is equivalent to `seriesPrec` from `AzBigExpFloat/LnGammaBracket.lean`, Azurite.
pub(crate) fn next_term_prec(prec: u64, term: &BigExponentFloat) -> u64 {
    let e = term.get_exponent().map_or(0, |e| u64::saturating_from(&-e));
    min(prec, max(BOUND_PREC, (prec + 8).saturating_sub(e)))
}

pub(crate) fn encl_neg(x: &Bracket) -> Bracket {
    (-&x.1, -&x.0)
}

// The enclosure x with its ends moved outward by d.
pub(crate) fn encl_widen(prec: u64, x: &Bracket, d: &BigExponentFloat) -> Bracket {
    (
        x.0.sub_prec_round_ref_ref(d, prec, Floor).0,
        x.1.add_prec_round_ref_ref(d, prec, Ceiling).0,
    )
}

// The product of two enclosures of numbers with any signs, rounded outward at precision `prec`.
pub(crate) fn encl_mul_signed(prec: u64, x: &Bracket, y: &Bracket) -> Bracket {
    if x.0 < 0u32 && x.1 <= 0u32 {
        return encl_neg(&encl_mul_signed(prec, &encl_neg(x), y));
    } else if y.0 < 0u32 && y.1 <= 0u32 {
        return encl_neg(&encl_mul_signed(prec, x, &encl_neg(y)));
    }
    let down = |x: &BigExponentFloat, y| x.mul_prec_round_ref_ref(y, prec, Floor).0;
    let up = |x: &BigExponentFloat, y| x.mul_prec_round_ref_ref(y, prec, Ceiling).0;
    match (x.0 >= 0u32, y.0 >= 0u32) {
        (true, true) => encl_mul(prec, x, y),
        (false, true) => (down(&x.0, &y.1), up(&x.1, &y.1)),
        (true, false) => (down(&x.1, &y.0), up(&x.1, &y.1)),
        (false, false) => (
            lesser(down(&x.0, &y.1), down(&x.1, &y.0)),
            greater(up(&x.0, &y.0), up(&x.1, &y.1)),
        ),
    }
}

// The quotient of an enclosure of a number with any sign by one of a positive number, rounded
// outward at precision `prec`.
pub(crate) fn encl_div_signed(prec: u64, x: &Bracket, y: &Bracket) -> Bracket {
    if x.0 >= 0u32 {
        encl_div(prec, x, y)
    } else if x.1 <= 0u32 {
        encl_neg(&encl_div(prec, &encl_neg(x), y))
    } else {
        (
            x.0.div_prec_round_ref_ref(&y.0, prec, Floor).0,
            x.1.div_prec_round_ref_ref(&y.0, prec, Ceiling).0,
        )
    }
}

pub(crate) fn encl_square_signed(prec: u64, x: &Bracket) -> Bracket {
    let (lo, hi) = if x.0 >= 0u32 {
        (&x.0, &x.1)
    } else if x.1 <= 0u32 {
        (&x.1, &x.0)
    } else {
        let hi = if x.1.ge_abs(&x.0) { &x.1 } else { &x.0 };
        return (
            BigExponentFloat::ZERO,
            hi.square_prec_round_ref(prec, Ceiling).0,
        );
    };
    (
        lo.square_prec_round_ref(prec, Floor).0,
        hi.square_prec_round_ref(prec, Ceiling).0,
    )
}

// Upper bounds for the width d of an enclosure and for d / lo, where the lower end lo is positive
pub(crate) fn encl_widths(x: &Bracket) -> (BigExponentFloat, BigExponentFloat) {
    let d = x.1.sub_prec_round_ref_ref(&x.0, BOUND_PREC, Ceiling).0;
    let r = d.div_prec_round_ref_ref(&x.0, BOUND_PREC, Ceiling).0;
    (d, r)
}

// The enclosure x of a positive number, with its upper end multiplied by 1 + r.
pub(crate) fn encl_raise(prec: u64, (lo, hi): Bracket, r: &BigExponentFloat) -> Bracket {
    let excess = hi.mul_prec_round_ref_ref(r, BOUND_PREC, Ceiling).0;
    (lo, hi.add_prec_round(excess, prec, Ceiling).0)
}

// If f is concave on the nonnegative numbers and f(0) = 0, f(x(1 + r)) <= f(x)(1 + r) for x, r >=
// 0. This applies to the arctangent, to the sine between 0 and pi, and to 1 - e^(-x). So these
// functions are evaluated at the lower end of the enclosure of a positive number, and the error is
// relative.

pub(crate) fn atan_encl(prec: u64, x: &Bracket) -> Bracket {
    if x.1 == 0u32 {
        return x.clone();
    }
    encl_raise(
        prec,
        floor_bracket(x.0.atan_prec_round_ref(prec, Floor).0, prec),
        &encl_widths(x).1,
    )
}

// 1 - e^(-x), where x is nonnegative
pub(crate) fn one_minus_exp_neg_encl(prec: u64, x: &Bracket) -> Bracket {
    if x.1 == 0u32 {
        return x.clone();
    }
    encl_raise(
        prec,
        floor_bracket(-(-&x.0).exp_x_minus_1_prec_round(prec, Ceiling).0, prec),
        &encl_widths(x).1,
    )
}

// The cosine and sine of x, or `None` if its enclosure is too wide. If the enclosure is between 0
// and 1, the errors are relative, and otherwise they are absolute.
pub(crate) fn cos_sin_encl(prec: u64, x: &Bracket) -> Option<[Bracket; 2]> {
    if x.1 == 0u32 && x.0 == 0u32 {
        return Some([encl_exact(BigExponentFloat::ONE), encl_exact(BigExponentFloat::ZERO)]);
    }
    let (s, c, _, _) = x.0.sin_cos_prec_round_ref(prec, Floor);
    let (s, c) = (floor_bracket(s, prec), floor_bracket(c, prec));
    if x.0 > 0u32 && x.1 <= 1u32 {
        let (d, r) = encl_widths(x);
        let c_lo = c.0.sub_prec_round_ref_ref(&d, prec, Floor).0;
        Some([(c_lo, c.1), encl_raise(prec, s, &r)])
    } else {
        let d = x.1.sub_prec_round_ref_ref(&x.0, BOUND_PREC, Ceiling).0;
        // Both functions change by at most d.
        (d <= 1u32).then(|| [encl_widen(prec, &c, &d), encl_widen(prec, &s, &d)])
    }
}

// e^x, or `None` if the enclosure of x is too wide. If d <= 1, e^d <= 1 + 2d.
pub(crate) fn exp_encl(prec: u64, x: &Bracket) -> Option<Bracket> {
    let d = x.1.sub_prec_round_ref_ref(&x.0, BOUND_PREC, Ceiling).0;
    if d > 1u32 {
        // The working precision accounts for the size of x.
        fail_on_untested_path("exp_encl, enclosure wider than 1");
        return None;
    }
    let e = floor_bracket(x.0.exp_prec_round_ref(prec, Floor).0, prec);
    Some(encl_raise(prec, e, &(d << 1u32)))
}

pub(crate) fn pi_encl(prec: u64) -> Bracket {
    floor_bracket(BigExponentFloat::pi_prec_round(prec, Floor).0, prec)
}

// A bracket at Ziv level `w` made strict on both sides: each end is moved outward by a 2^(-2w)-th
// of itself. When there is no bracket it is the dummy bracket [-1, 1], which Ziv's loop never
// accepts.
//
// This is equivalent to `gammaStrict` and `gammaApproxOf` from `AzFloat/GammaBracket.lean`,
// Azurite; it also stands in for `lnGammaApproxOf` from `AzFloat/LnGammaBracket.lean` and
// `lnAbsGammaApproxOf` from `AzFloat/LnGamma.lean`, which lower the lower end by 2^(-4w) instead.
pub(crate) fn strict_bracket(b: Option<Bracket>, w: u64) -> Bracket {
    let Some((mut lo, mut hi)) = b else {
        return (BigExponentFloat::NEGATIVE_ONE, BigExponentFloat::ONE);
    };
    let prec = (w << 1) + 64;
    let shift = w << 1;
    let lo_margin = (&lo).abs() >> shift;
    lo.sub_prec_round_assign(lo_margin, prec, Floor);
    let hi_margin = (&hi).abs() >> shift;
    hi.add_prec_round_assign(hi_margin, prec, Ceiling);
    (lo, hi)
}

// When the exact value lies in (l, h] (or is l = h), its rounding to precision `prec` is determined
// as soon as the two ends have the same (`prec` + 1)-bit truncation; the rounding is then that of
// h.
//
// This is equivalent to `roundingPossible` from `AzFloat/Ziv.lean`, Azurite.
pub(crate) fn rounding_possible<
    L: Fn(u64, RoundingMode) -> (BigExponentFloat, Ordering),
    H: Fn(u64, RoundingMode) -> (BigExponentFloat, Ordering),
>(
    l: &L,
    h: &H,
    prec: u64,
    rm: RoundingMode,
) -> Option<(BigExponentFloat, Ordering)> {
    if l(prec + 1, Floor).0 == h(prec + 1, Floor).0 {
        Some(h(prec, rm))
    } else {
        None
    }
}

// Ziv's loop: `approx(w)` brackets the exact value at working precision `w`, which starts at `prec`
// + `ZIV_GUARD_BITS` and doubles until rounding is possible.
//
// This is equivalent to `zivLoopCertified` from `AzFloat/Ziv.lean`, Azurite.
pub(crate) fn ziv_loop_certified<F: Fn(u64) -> Bracket>(
    approx: &F,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    ziv_loop_certified_from(approx, prec, rm, prec + ZIV_GUARD_BITS)
}

// Ziv's loop with the working precision starting at `start`.
//
// This is equivalent to `zivLoopCertified` from `AzFloat/Ziv.lean`, Azurite.
pub(crate) fn ziv_loop_certified_from<F: Fn(u64) -> Bracket>(
    approx: &F,
    prec: u64,
    rm: RoundingMode,
    start: u64,
) -> (BigExponentFloat, Ordering) {
    let mut w = start;
    loop {
        let (lo, hi) = approx(w);
        if let Some(r) = rounding_possible(
            &|p, m| lo.round_to_prec_round_ref(p, m),
            &|p, m| hi.round_to_prec_round_ref(p, m),
            prec,
            rm,
        ) {
            return r;
        }
        w <<= 1;
    }
}

// An exponent bound for |q|: |q| < 2^(bits(numerator) - bits(denominator) + 1), taken with one bit
// of margin.
//
// This is equivalent to `ratExpBound` from `AzFloat/PowRatBracket.lean`, Azurite.
pub(crate) fn rational_exponent_bound(q: &Rational) -> Integer {
    Integer::from(q.numerator_ref().significant_bits() + 2)
        - Integer::from(q.denominator_ref().significant_bits())
}

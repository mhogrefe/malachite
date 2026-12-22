// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2024 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

//! A minimal binary floating-point type with a chosen precision, for the Gram–Schmidt data of the
//! multiprecision $L^2$ algorithm. Every operation that takes a precision, except the approximate
//! dot product `dot`, rounds its exact result to nearest, ties to even; the exponent range is that
//! of an `i64`.

use crate::integer::Integer;
use crate::natural::InnerNatural::{Large, Small};
use crate::natural::Natural;
use crate::natural::arithmetic::add::limbs_slice_add_greater_in_place_left;
use crate::natural::arithmetic::mul::mul_high::{
    limbs_mul_high_same_length, limbs_mul_high_same_length_scratch_len,
};
use crate::natural::arithmetic::neg::limbs_neg_in_place;
use crate::natural::arithmetic::shl::limbs_slice_shl_in_place;
use crate::natural::arithmetic::shr::limbs_shr_to_out;
use crate::natural::arithmetic::sub::limbs_sub_greater_in_place_left;
use crate::platform::Limb;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{
    DivRem, Parity, PowerOf2, ShrRound, Sign, SqrtRem, UnsignedAbs,
};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleByPowerOf2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::split_into_chunks_mut;

// The limbs of `x`, in ascending order.
fn limbs_of(x: &Natural) -> &[Limb] {
    match x {
        Natural(Small(x)) => core::slice::from_ref(x),
        Natural(Large(xs)) => xs,
    }
}

// Adds `t >> bits`, or subtracts it if `negative` is true, to the two's complement accumulator `s`,
// whose low limbs `t` is aligned with. `tmp` must be at least as long as `t`.
fn add_shifted(s: &mut [Limb], t: &[Limb], bits: u64, negative: bool, tmp: &mut [Limb]) {
    let t = if bits == 0 {
        t
    } else {
        let tmp = &mut tmp[..t.len()];
        limbs_shr_to_out(tmp, t, bits);
        &*tmp
    };
    if negative {
        limbs_sub_greater_in_place_left(s, t);
    } else {
        limbs_slice_add_greater_in_place_left(s, t);
    }
}

crate_test_struct! {
// The number `mantissa * 2^exponent`. Zero has a zero exponent.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
LllFloat {
    pub mantissa: Integer,
    pub exponent: i64,
}}

impl LllFloat {
    crate_test_const! {
    ZERO: Self = Self {
        mantissa: Integer::ZERO,
        exponent: 0,
    };}

    // Rounds `mantissa * 2^exponent` to `prec` significant bits, to nearest.
    #[inline]
    fn round(mantissa: Integer, exponent: i64, prec: u64) -> Self {
        Self::round_rm(mantissa, exponent, prec, Nearest)
    }

    // Rounds `mantissa * 2^exponent` to `prec` significant bits in the direction `rm`, which is
    // `Floor`, `Ceiling`, or `Nearest`.
    fn round_rm(mantissa: Integer, exponent: i64, prec: u64, rm: RoundingMode) -> Self {
        let bits = mantissa.significant_bits();
        if bits == 0 {
            Self::ZERO
        } else if bits <= prec {
            Self { mantissa, exponent }
        } else {
            let s = bits - prec;
            Self {
                mantissa: mantissa.shr_round(s, rm).0,
                exponent: exponent + i64::exact_from(s),
            }
        }
    }

    crate_test_fn! {
    // `x` rounded to `prec` significant bits.
    #[inline]
    from_integer(x: &Integer, prec: u64) -> Self {
        Self::round(x.clone(), 0, prec)
    }}

    crate_test_fn! {
    // `x` exactly. `x` must be finite.
    from_f64(x: f64) -> Self {
        if x == 0.0 {
            Self::ZERO
        } else {
            let (m, e) = x.integer_mantissa_and_exponent();
            Self {
                mantissa: Integer::from_sign_and_abs(x > 0.0, Natural::from(m)),
                exponent: e,
            }
        }
    }}

    // The exponent of the leading bit, plus one: the `e` with `2^(e - 1) <= |x| < 2^e`. This is the
    // exponent that FLINT's `gr_get_d_2exp_si` returns. Zero gives zero.
    pub(crate) fn top(&self) -> i64 {
        let bits = self.mantissa.significant_bits();
        if bits == 0 {
            0
        } else {
            self.exponent + i64::exact_from(bits)
        }
    }

    crate_test_fn! {
    #[inline]
    sign(&self) -> Ordering {
        self.mantissa.sign()
    }}

    // The exact sum of x and (-1)^negate_y y, rounded to `prec` bits. An operand that lies far
    // below the rounding position of the sum only contributes a sticky bit, so that huge
    // differences of exponents do not produce huge integers.
    fn add_helper(
        x: &Self,
        x_negate: bool,
        y: &Self,
        y_negate: bool,
        prec: u64,
        rm: RoundingMode,
    ) -> Self {
        let signed = |z: &Self, negate: bool| {
            if negate {
                -&z.mantissa
            } else {
                z.mantissa.clone()
            }
        };
        if y.mantissa == 0u32 {
            return Self::round_rm(signed(x, x_negate), x.exponent, prec, rm);
        }
        if x.mantissa == 0u32 {
            return Self::round_rm(signed(y, y_negate), y.exponent, prec, rm);
        }
        let ((big, big_negate), (small, small_negate)) = if x.top() >= y.top() {
            ((x, x_negate), (y, y_negate))
        } else {
            ((y, y_negate), (x, x_negate))
        };
        let mut small_m = signed(small, small_negate);
        let mut small_e = small.exponent;
        // If |small| < 2^(e - 2), where e is the exponent of big's lowest bit, the sum has at least
        // top(big) - 1 significant bits above 2^(top(big) - 2), so it is rounded at a position no
        // lower than top(big) - 1 - prec; small may be truncated well below that.
        if small.top() <= big.exponent - 2 {
            let cut = big.exponent.min(big.top() - 1 - i64::exact_from(prec)) - 2;
            if small_e < cut {
                let s = u64::exact_from(cut - small_e);
                let positive = small_m > 0u32;
                let abs = small_m.unsigned_abs();
                let sticky = !(&abs).divisible_by_power_of_2(s);
                let mut t = (abs >> s) << 1u32;
                if sticky {
                    t += Natural::ONE;
                }
                small_m = Integer::from_sign_and_abs(positive, t);
                small_e = cut - 1;
            }
        }
        let big_m = signed(big, big_negate);
        let e = big.exponent.min(small_e);
        let sum = (big_m << u64::exact_from(big.exponent - e))
            + (small_m << u64::exact_from(small_e - e));
        Self::round_rm(sum, e, prec, rm)
    }

    crate_test_fn! {
    add(&self, other: &Self, prec: u64) -> Self {
        Self::add_helper(self, false, other, false, prec, Nearest)
    }}

    crate_test_fn! {
    sub(&self, other: &Self, prec: u64) -> Self {
        Self::add_helper(self, false, other, true, prec, Nearest)
    }}

    crate_test_fn! {
    mul(&self, other: &Self, prec: u64) -> Self {
        Self::round(
            &self.mantissa * &other.mantissa,
            self.exponent + other.exponent,
            prec,
        )
    }}

    crate_test_fn! {
    // self - x * y, with a single rounding.
    sub_mul(&self, x: &Self, y: &Self, prec: u64) -> Self {
        let p = Self {
            mantissa: &x.mantissa * &y.mantissa,
            exponent: x.exponent + y.exponent,
        };
        Self::add_helper(self, false, &p, true, prec, Nearest)
    }}

    crate_test_fn! {
    // self + x * y, with a single rounding.
    add_mul(&self, x: &Self, y: &Self, prec: u64) -> Self {
        let p = Self {
            mantissa: &x.mantissa * &y.mantissa,
            exponent: x.exponent + y.exponent,
        };
        Self::add_helper(self, false, &p, false, prec, Nearest)
    }}

    crate_test_fn! {
    // self / other, rounded to nearest. `other` must be nonzero.
    #[inline]
    div(&self, other: &Self, prec: u64) -> Self {
        self.div_rm(other, prec, Nearest)
    }}

    crate_test_fn! {
    // self / other, rounded in the direction `rm`. `other` must be nonzero.
    div_rm(&self, other: &Self, prec: u64, rm: RoundingMode) -> Self {
        assert_ne!(other.mantissa, 0u32);
        if self.mantissa == 0u32 {
            return Self::ZERO;
        }
        let n = self.mantissa.unsigned_abs_ref();
        let d = other.mantissa.unsigned_abs_ref();
        // Shift the numerator so that the quotient has at least prec + 1 bits; a sticky bit then
        // records whether the division was exact.
        let k = (prec + 1 + d.significant_bits()).saturating_sub(n.significant_bits());
        let (q, r) = (n << k).div_rem(d);
        let mut q = q << 1u32;
        if r != 0u32 {
            q += Natural::ONE;
        }
        Self::round_rm(
            Integer::from_sign_and_abs(self.sign() == other.sign(), q),
            self.exponent - other.exponent - i64::exact_from(k) - 1,
            prec,
            rm,
        )
    }}

    crate_test_fn! {
    // self + other, rounded in the direction `rm`.
    #[inline]
    add_rm(&self, other: &Self, prec: u64, rm: RoundingMode) -> Self {
        Self::add_helper(self, false, other, false, prec, rm)
    }}

    crate_test_fn! {
    // self - other, rounded in the direction `rm`.
    #[inline]
    sub_rm(&self, other: &Self, prec: u64, rm: RoundingMode) -> Self {
        Self::add_helper(self, false, other, true, prec, rm)
    }}

    crate_test_fn! {
    // self * other, rounded in the direction `rm`.
    #[inline]
    mul_rm(&self, other: &Self, prec: u64, rm: RoundingMode) -> Self {
        Self::round_rm(
            &self.mantissa * &other.mantissa,
            self.exponent + other.exponent,
            prec,
            rm,
        )
    }}

    crate_test_fn! {
    // self + x * y, with a single rounding in the direction `rm`.
    add_mul_rm(&self, x: &Self, y: &Self, prec: u64, rm: RoundingMode) -> Self {
        let p = Self {
            mantissa: &x.mantissa * &y.mantissa,
            exponent: x.exponent + y.exponent,
        };
        Self::add_helper(self, false, &p, false, prec, rm)
    }}

    crate_test_fn! {
    // The square root of self, which must be nonnegative, rounded in the direction `rm`.
    sqrt_rm(&self, prec: u64, rm: RoundingMode) -> Self {
        assert_ne!(self.sign(), Less);
        if self.mantissa == 0u32 {
            return Self::ZERO;
        }
        let n = self.mantissa.unsigned_abs_ref();
        // Shift the mantissa left by k, with self.exponent - k even, so that it has at least 2 prec
        // + 2 bits and its square root at least prec + 1; a sticky bit then records whether the
        // root was exact.
        let mut k = ((prec + 1) << 1).saturating_sub(n.significant_bits());
        if (self.exponent - i64::exact_from(k)).odd() {
            k += 1;
        }
        let (root, rem) = (n << k).sqrt_rem();
        let mut root = root << 1u32;
        if rem != 0u32 {
            root += Natural::ONE;
        }
        Self::round_rm(
            Integer::from(root),
            ((self.exponent - i64::exact_from(k)) >> 1) - 1,
            prec,
            rm,
        )
    }}

    // self * 2^e, exactly.
    pub(crate) fn mul_2exp(&self, e: i64) -> Self {
        if self.mantissa == 0u32 {
            Self::ZERO
        } else {
            Self {
                mantissa: self.mantissa.clone(),
                exponent: self.exponent + e,
            }
        }
    }

    crate_test_fn! {
    // |self|, exactly.
    abs(&self) -> Self {
        Self {
            mantissa: Integer::from(self.mantissa.unsigned_abs_ref()),
            exponent: self.exponent,
        }
    }}

    crate_test_fn! {
    // -self, exactly.
    neg(&self) -> Self {
        Self {
            mantissa: -&self.mantissa,
            exponent: self.exponent,
        }
    }}

    // Writes the top `out.len() * Limb::WIDTH` bits of the absolute value of the mantissa of self,
    // which must be nonzero, to `out`, shifted so that its top bit is the top bit of `out`; lower
    // bits are truncated.
    fn normalized_limbs(&self, out: &mut [Limb]) {
        let abs = self.mantissa.unsigned_abs_ref();
        let xs = limbs_of(abs);
        let len = out.len();
        let bits = abs.significant_bits();
        let cap = u64::exact_from(len) << Limb::LOG_WIDTH;
        if bits <= cap {
            let (lo, hi) = out.split_at_mut(len - xs.len());
            lo.fill(0);
            hi.copy_from_slice(xs);
            let zeros = xs.last().unwrap().leading_zeros();
            if zeros != 0 {
                limbs_slice_shl_in_place(out, u64::from(zeros));
            }
        } else {
            let excess = bits - cap;
            let xs = &xs[usize::exact_from(excess >> Limb::LOG_WIDTH)..];
            let shift = excess & Limb::WIDTH_MASK;
            if shift == 0 {
                out.copy_from_slice(xs);
            } else {
                let co_shift = Limb::WIDTH - shift;
                for (o, w) in out.iter_mut().zip(xs.windows(2)) {
                    *o = (w[0] >> shift) | (w[1] << co_shift);
                }
            }
        }
    }

    crate_test_fn! {
    // An approximation of initial - sum(x_i * y_i) if `subtract` is true, or of initial + sum(x_i *
    // y_i) otherwise, where a missing initial value is zero, rounded to `prec` bits to nearest.
    #[inline]
    dot(
        initial: Option<&Self>,
        subtract: bool,
        xs: &[Self],
        ys: &[Self],
        prec: u64,
    ) -> Self {
        Self::dot_rm(initial, subtract, xs, ys, prec, Nearest)
    }}

    crate_test_fn! {
    // An approximation of initial - sum(x_i * y_i) if `subtract` is true, or of initial + sum(x_i *
    // y_i) otherwise, where a missing initial value is zero, rounded to `prec` bits in the
    // direction `rm`, which is `Floor`, `Ceiling`, or `Nearest`. With `Floor` or `Ceiling`, the
    // result is a lower or upper bound for the exact value.
    //
    // As in FLINT, the terms are accumulated in fixed point with n + 1 limbs, where n = ceil(prec /
    // Limb::WIDTH), the top limb having weight 2^s, where s exceeds the exponent of the largest
    // term by floor(log_2(len + 1)) + 2 bits, or one more with directed rounding. A term shifted by
    // d whole limbs below the accumulator contributes the high k = n + 1 - d limbs of the
    // approximate high product of the top k limbs of the two mantissas, whose error is less than k
    // + 3 units of the lowest limb of the accumulator, plus one for the shift; an initial value has
    // an error of less than 2 units. Before the final rounding, the error is therefore less than
    // len (n + 5) + 2 units, and with directed rounding the accumulator is moved by that much in
    // the direction of rounding first.
    //
    // This is equivalent to `_nfloat_vec_dot` from `nfloat/dot.c`, FLINT 3.7.0-dev, for a context
    // without infinities or NaNs and with more than one limb, except that the result is rounded
    // rather than truncated, that the mantissas may have more bits than the precision, and that the
    // error bound allows for that and for the high product used.
    dot_rm(
        initial: Option<&Self>,
        subtract: bool,
        xs: &[Self],
        ys: &[Self],
        prec: u64,
        rm: RoundingMode,
    ) -> Self {
        let initial = initial.filter(|x| x.mantissa != 0u32);
        let mut sexp = initial.map_or(i64::MIN, Self::top);
        for (x, y) in xs.iter().zip(ys) {
            if x.mantissa != 0u32 && y.mantissa != 0u32 {
                sexp = sexp.max(x.top() + y.top());
            }
        }
        if sexp == i64::MIN {
            return Self::ZERO;
        }
        let len = xs.len().min(ys.len());
        sexp += i64::exact_from(u64::exact_from(len + 1).significant_bits()) + 1;
        if rm != Nearest {
            sexp += 1;
        }
        let n = usize::exact_from(prec.div_ceil(Limb::WIDTH));
        let m = n + 1;
        // The accumulator s, which becomes the mantissa of the result, followed by scratch space
        // for the normalized operands, their product, and a shifted copy of it.
        let mut buffer = vec![0; 6 * m];
        split_into_chunks_mut!(buffer, m, [s, xn, yn], rest);
        let (product, tmp) = rest.split_at_mut(m << 1);
        let mut scratch = Vec::new();
        if let Some(x) = initial {
            x.normalized_limbs(xn);
            let delta = u64::exact_from(sexp - x.top());
            let limbs = usize::exact_from(delta >> Limb::LOG_WIDTH);
            if limbs < m {
                add_shifted(
                    s,
                    &xn[limbs..],
                    delta & Limb::WIDTH_MASK,
                    x.mantissa < 0u32,
                    tmp,
                );
            }
        }
        for (x, y) in xs.iter().zip(ys) {
            if x.mantissa == 0u32 || y.mantissa == 0u32 {
                continue;
            }
            let delta = u64::exact_from(sexp - x.top() - y.top());
            let limbs = usize::exact_from(delta >> Limb::LOG_WIDTH);
            if limbs >= m {
                // The term lies entirely below the accumulator.
                continue;
            }
            x.normalized_limbs(xn);
            y.normalized_limbs(yn);
            let k = m - limbs;
            let scratch_len = limbs_mul_high_same_length_scratch_len(k);
            if scratch.len() < scratch_len {
                scratch.resize(scratch_len, 0);
            }
            let product = &mut product[..k << 1];
            limbs_mul_high_same_length(product, &xn[limbs..], &yn[limbs..], &mut scratch);
            add_shifted(
                s,
                &product[k..],
                delta & Limb::WIDTH_MASK,
                ((x.mantissa < 0u32) != (y.mantissa < 0u32)) != subtract,
                tmp,
            );
        }
        if rm != Nearest {
            let error = [Limb::exact_from(len * (n + 5) + 2)];
            if rm == Floor {
                limbs_sub_greater_in_place_left(s, &error);
            } else {
                limbs_slice_add_greater_in_place_left(s, &error);
            }
        }
        let negative = s[n].get_highest_bit();
        if negative {
            limbs_neg_in_place(s);
        }
        buffer.truncate(m);
        Self::round_rm(
            Integer::from_sign_and_abs(!negative, Natural::from_owned_limbs_asc(buffer)),
            sexp - (i64::exact_from(m) << Limb::LOG_WIDTH),
            prec,
            rm,
        )
    }}

    // Compares |self| with |other|, assuming both are nonzero.
    fn cmp_abs_nonzero(&self, other: &Self) -> Ordering {
        let c = self.top().cmp(&other.top());
        if c != Equal {
            return c;
        }
        let e = self.exponent.min(other.exponent);
        (self.mantissa.unsigned_abs_ref() << u64::exact_from(self.exponent - e))
            .cmp(&(other.mantissa.unsigned_abs_ref() << u64::exact_from(other.exponent - e)))
    }

    crate_test_fn! {
    // Compares |self| with |other|.
    cmp_abs(&self, other: &Self) -> Ordering {
        match (self.mantissa == 0u32, other.mantissa == 0u32) {
            (true, true) => Equal,
            (true, false) => Less,
            (false, true) => Greater,
            (false, false) => self.cmp_abs_nonzero(other),
        }
    }}

    crate_test_fn! {
    // Compares the values of self and other. This is not an `Ord` implementation, since equal
    // values may have different representations.
    cmp_value(&self, other: &Self) -> Ordering {
        let (s, t) = (self.sign(), other.sign());
        if s != t {
            return s.cmp(&t);
        }
        match s {
            Equal => Equal,
            Greater => self.cmp_abs_nonzero(other),
            Less => other.cmp_abs_nonzero(self),
        }
    }}

    crate_test_fn! {
    // The integer nearest to self, with ties rounded away from zero: floor(x + 1/2) for nonnegative
    // x and ceil(x - 1/2) for negative x.
    round_to_integer(&self) -> Integer {
        if self.exponent >= 0 {
            return &self.mantissa << u64::exact_from(self.exponent);
        }
        if self.top() < 0 {
            // |x| < 1/2
            return Integer::ZERO;
        }
        let s = u64::exact_from(-self.exponent);
        let abs = (self.mantissa.unsigned_abs_ref() + Natural::power_of_2(s - 1)) >> s;
        Integer::from_sign_and_abs(self.sign() != Less, abs)
    }}

    crate_test_fn! {
    // The value of self, which must be an integer.
    to_integer(&self) -> Integer {
        if self.exponent >= 0 {
            &self.mantissa << u64::exact_from(self.exponent)
        } else {
            let s = u64::exact_from(-self.exponent);
            assert!((&self.mantissa).divisible_by_power_of_2(s));
            &self.mantissa >> s
        }
    }}
}

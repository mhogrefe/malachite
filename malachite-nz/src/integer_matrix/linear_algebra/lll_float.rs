// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

//! A minimal binary floating-point type with a chosen precision, for the Gram–Schmidt data of the
//! multiprecision $L^2$ algorithm. Every operation that takes a precision rounds its exact result
//! to nearest, ties to even; the exponent range is that of an `i64`.

use crate::integer::Integer;
use crate::natural::Natural;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{DivRem, PowerOf2, ShrRound, Sign, UnsignedAbs};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, IntegerMantissaAndExponent};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleByPowerOf2;
use malachite_base::rounding_modes::RoundingMode::*;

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

    // Rounds `mantissa * 2^exponent` to `prec` significant bits.
    fn round(mantissa: Integer, exponent: i64, prec: u64) -> Self {
        let bits = mantissa.significant_bits();
        if bits == 0 {
            Self::ZERO
        } else if bits <= prec {
            Self { mantissa, exponent }
        } else {
            let s = bits - prec;
            Self {
                mantissa: mantissa.shr_round(s, Nearest).0,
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
    fn add_helper(x: &Self, x_negate: bool, y: &Self, y_negate: bool, prec: u64) -> Self {
        let signed = |z: &Self, negate: bool| {
            if negate {
                -&z.mantissa
            } else {
                z.mantissa.clone()
            }
        };
        if y.mantissa == 0u32 {
            return Self::round(signed(x, x_negate), x.exponent, prec);
        }
        if x.mantissa == 0u32 {
            return Self::round(signed(y, y_negate), y.exponent, prec);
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
        Self::round(sum, e, prec)
    }

    crate_test_fn! {
    add(&self, other: &Self, prec: u64) -> Self {
        Self::add_helper(self, false, other, false, prec)
    }}

    crate_test_fn! {
    sub(&self, other: &Self, prec: u64) -> Self {
        Self::add_helper(self, false, other, true, prec)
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
        Self::add_helper(self, false, &p, true, prec)
    }}

    crate_test_fn! {
    // self + x * y, with a single rounding.
    add_mul(&self, x: &Self, y: &Self, prec: u64) -> Self {
        let p = Self {
            mantissa: &x.mantissa * &y.mantissa,
            exponent: x.exponent + y.exponent,
        };
        Self::add_helper(self, false, &p, false, prec)
    }}

    crate_test_fn! {
    // self / other. `other` must be nonzero.
    div(&self, other: &Self, prec: u64) -> Self {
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
        Self::round(
            Integer::from_sign_and_abs(self.sign() == other.sign(), q),
            self.exponent - other.exponent - i64::exact_from(k) - 1,
            prec,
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

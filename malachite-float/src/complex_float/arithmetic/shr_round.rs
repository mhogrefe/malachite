// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::float::arithmetic::shr_round::{
    shr_round_assign_primitive_int, shr_round_primitive_int_ref,
};
use core::cmp::Ordering;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2), taking the [`ComplexFloat`] by
    /// value, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`, and leaving their precisions unchanged. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the returned value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,m_r,m_i) = x2^{-k}.
    /// $$
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float`](crate::Float)'s [`ShrRound`](malachite_base::num::arithmetic::traits::ShrRound).
    ///
    /// The result is exact unless a part overflows or underflows. If you don't care about the
    /// rounding in those cases, consider using `>>` instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::shr_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` and the corresponding part of the result overflows or
    /// underflows.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_round).
    #[inline]
    pub fn shr_round<T: PrimitiveInt>(
        mut self,
        bits: T,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (o_re, o_im) = self.shr_round_assign(bits, rm_re, rm_im);
        (self, o_re, o_im)
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2), taking the [`ComplexFloat`] by
    /// reference, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`, and leaving their precisions unchanged. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the returned value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,m_r,m_i) = x2^{-k}.
    /// $$
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float`](crate::Float)'s [`ShrRound`](malachite_base::num::arithmetic::traits::ShrRound).
    ///
    /// The result is exact unless a part overflows or underflows. If you don't care about the
    /// rounding in those cases, consider using `>>` instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::shr_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` and the corresponding part of the result overflows or
    /// underflows.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_round).
    pub fn shr_round_ref<T: PrimitiveInt>(
        &self,
        bits: T,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = shr_round_primitive_int_ref(&self.real, bits, rm_re);
        let (imaginary, o_im) = shr_round_primitive_int_ref(&self.imaginary, bits, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2) in place, rounding the real
    /// part of the result with `rm_re` and the imaginary part with `rm_im`, and leaving their
    /// precisions unchanged. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the assigned value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x2^{-k}.
    /// $$
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float`](crate::Float)'s [`ShrRound`](malachite_base::num::arithmetic::traits::ShrRound).
    ///
    /// The result is exact unless a part overflows or underflows. If you don't care about the
    /// rounding in those cases, consider using `>>` instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::shr_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` and the corresponding part of the result overflows or
    /// underflows.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_round_assign).
    pub fn shr_round_assign<T: PrimitiveInt>(
        &mut self,
        bits: T,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            shr_round_assign_primitive_int(&mut self.real, bits, rm_re),
            shr_round_assign_primitive_int(&mut self.imaginary, bits, rm_im),
        )
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2), taking the [`ComplexFloat`] by
    /// value, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the returned value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,p_r,p_i,m_r,m_i) = x2^{-k}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x2^{-k})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x2^{-k})|\rfloor-p_r+1}$.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x2^{-k})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x2^{-k})$, $p_i$, and $m_i$ in place of
    ///   $\Re(x2^{-k})$, $p_r$, and $m_r$.
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float::shr_prec_round`](crate::Float::shr_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::shr_prec`] instead. If you want to keep the precisions of the parts,
    /// consider using [`ComplexFloat::shr_round`] instead. If both of these things are true,
    /// consider using `>>` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result overflows or underflows, or cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_prec_round).
    #[inline]
    pub fn shr_prec_round<T: PrimitiveInt>(
        mut self,
        bits: T,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (o_re, o_im) = self.shr_prec_round_assign(bits, prec_re, prec_im, rm_re, rm_im);
        (self, o_re, o_im)
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2), taking the [`ComplexFloat`] by
    /// reference, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the returned value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,k,p_r,p_i,m_r,m_i) = x2^{-k}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x2^{-k})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x2^{-k})|\rfloor-p_r+1}$.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x2^{-k})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x2^{-k})$, $p_i$, and $m_i$ in place of
    ///   $\Re(x2^{-k})$, $p_r$, and $m_r$.
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float::shr_prec_round`](crate::Float::shr_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::shr_prec`] instead. If you want to keep the precisions of the parts,
    /// consider using [`ComplexFloat::shr_round`] instead. If both of these things are true,
    /// consider using `>>` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result overflows or underflows, or cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_prec_round).
    pub fn shr_prec_round_ref<T: PrimitiveInt>(
        &self,
        bits: T,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.shr_prec_round_ref(bits, prec_re, rm_re);
        let (imaginary, o_im) = self.imaginary.shr_prec_round_ref(bits, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2) in place, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the assigned value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x2^{-k}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x2^{-k})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x2^{-k})|\rfloor-p_r+1}$.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x2^{-k})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x2^{-k})$, $p_i$, and $m_i$ in place of
    ///   $\Re(x2^{-k})$, $p_r$, and $m_r$.
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float::shr_prec_round`](crate::Float::shr_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::shr_prec`] instead. If you want to keep the precisions of the parts,
    /// consider using [`ComplexFloat::shr_round`] instead. If both of these things are true,
    /// consider using `>>` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result overflows or underflows, or cannot be represented exactly
    /// with the given precision.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_prec_round_assign).
    pub fn shr_prec_round_assign<T: PrimitiveInt>(
        &mut self,
        bits: T,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real.shr_prec_round_assign(bits, prec_re, rm_re),
            self.imaginary.shr_prec_round_assign(bits, prec_im, rm_im),
        )
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2), taking the [`ComplexFloat`] by
    /// value, rounding each part of the result to the nearest value of the specified precision:
    /// `prec_re` for the real part and `prec_im` for the imaginary part. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the returned value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,k,p_r,p_i) = x2^{-k}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x2^{-k})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x2^{-k})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x2^{-k})$ and $p_i$ in place of
    ///   $\Re(x2^{-k})$ and $p_r$.
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float::shr_prec`](crate::Float::shr_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::shr_prec_round`]
    /// instead. If you want to keep the precisions of the parts, consider using `>>` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_prec).
    #[inline]
    pub fn shr_prec<T: PrimitiveInt>(
        mut self,
        bits: T,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (o_re, o_im) = self.shr_prec_assign(bits, prec_re, prec_im);
        (self, o_re, o_im)
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2), taking the [`ComplexFloat`] by
    /// reference, rounding each part of the result to the nearest value of the specified precision:
    /// `prec_re` for the real part and `prec_im` for the imaginary part. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the returned value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,k,p_r,p_i) = x2^{-k}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x2^{-k})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x2^{-k})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x2^{-k})$ and $p_i$ in place of
    ///   $\Re(x2^{-k})$ and $p_r$.
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float::shr_prec`](crate::Float::shr_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::shr_prec_round`]
    /// instead. If you want to keep the precisions of the parts, consider using `>>` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_prec).
    pub fn shr_prec_ref<T: PrimitiveInt>(
        &self,
        bits: T,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.shr_prec_ref(bits, prec_re);
        let (imaginary, o_im) = self.imaginary.shr_prec_ref(bits, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Right-shifts a [`ComplexFloat`] (divides it by a power of 2) in place, rounding each part of
    /// the result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the assigned value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x2^{-k}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x2^{-k})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x2^{-k})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x2^{-k})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x2^{-k})$ and $p_i$ in place of
    ///   $\Re(x2^{-k})$ and $p_r$.
    ///
    /// Special cases, overflow, and underflow are handled, for each part, as in
    /// [`Float::shr_prec`](crate::Float::shr_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::shr_prec_round`]
    /// instead. If you want to keep the precisions of the parts, consider using `>>` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// See [here](super::shr_round#shr_prec_assign).
    pub fn shr_prec_assign<T: PrimitiveInt>(
        &mut self,
        bits: T,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        (
            self.real.shr_prec_assign(bits, prec_re),
            self.imaginary.shr_prec_assign(bits, prec_im),
        )
    }
}
